use crc32fast::Hasher;
use std::collections::LinkedList;
use std::sync::Arc;
use tokio::sync::{RwLock, RwLockWriteGuard};

#[derive(Clone)]
struct Tx {
    nonce: u64,
    gas_price: u64,
    payload: Vec<u8>,
}

#[derive(Clone)]
struct TxPool {
    txs: Arc<RwLock<LinkedList<(u64, Tx)>>>,
    cap: u32,
}

trait TxValidation {
    fn validate(&self) -> bool;
}

trait TxHasher {
    fn hash(&self) -> u64;
}

impl TxValidation for Tx {
    fn validate(&self) -> bool {
        true
    }
}

impl TxHasher for Tx {
    fn hash(&self) -> u64 {
        let mut hasher = Hasher::new();
        hasher.update(self.payload.as_slice());
        hasher.finalize() as u64
    }
}

impl TxPool {
    fn new(cap: u32) -> Self {
        Self {
            txs: Arc::new(RwLock::new(LinkedList::new())),
            cap,
        }
    }

    async fn insert(&self, tx: Tx) -> Result<(), String> {
        if tx.validate() {
            let mut w_lock: RwLockWriteGuard<LinkedList<(u64, Tx)>> = self.txs.write().await;
            w_lock.push_back((tx.hash(), tx));
            return Ok(());
        }
        Err("tx is invalid".to_string())
    }

    async fn pop_front(&self) -> Result<(u64, Tx), String> {
        // pop_front mutate the linkedlist so we need a write lock here
        let mut r_lock: RwLockWriteGuard<LinkedList<(u64, Tx)>>  = self.txs.write().await;
        if let Some(tx) = r_lock.pop_front() {
            return Ok(tx);
        }
        Err("tx pool is empty".to_string())
    }

    async fn select_tx_by_priority(&self) -> Result<(u64, Tx), String> {
        // we clone the tx that we found out from Linkedlist, so no mutation happened, so we only need read lock
        // however, this is not logically correct, bcs the txpool should remove the tx once the it selected to be included in the next block
        // so insert and pop are both mutating the linkedlist, so we need write lock in both methods
        let r_lock = self.txs.read().await;

        let best = r_lock
            .iter()
            .max_by_key(|(_, tx)| tx.gas_price)// get the element with the highest gas price
            .map(|(_, tx)| tx); // parse tx out from (u64, Tx)

        if let Some(tx) = best {
            return Ok((tx.hash(), tx.clone()));
        }
        Err("tx pool is empty".to_string())
    }
}
