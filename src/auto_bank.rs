use serde::de::DeserializeOwned;
use serde_json;
use std::io;

#[derive(Debug, Clone)]
pub struct Bank {
    balance: Vec<i64>,
}

impl Bank {
    pub fn new(init_balance: Vec<i64>) -> Self {
        Bank {
            balance: init_balance,
        }
    }

    // in the atomic way
    // checking first and then commit the changes at once
    pub fn transfer(&mut self, account1: i32, account2: i32, money: i64) -> bool {
        let account1_idx = (account1 - 1) as usize;
        let account2_idx = (account2 - 1) as usize;

        // check if accounts exist first
        if self.balance.get(account1_idx).is_none() || self.balance.get(account2_idx).is_none() {
            return false;
        }

        if self.balance[account1_idx] < money {
            return false;
        }

        self.balance[account1_idx] -= money;
        self.balance[account2_idx] += money;

        true
    }

    /// account should be starting from 1
    pub fn deposit(&mut self, account: i32, money: i64) -> bool {
        let account_idx = (account - 1) as usize;

        if self.balance.get(account_idx).is_none() {
            return false;
        }

        self.balance[account_idx] += money;

        true
    }

    /// account should be starting from 1
    pub fn withdraw(&mut self, account: i32, money: i64) -> bool {
        let account_idx = (account - 1) as usize;

        if self.balance.get(account_idx).is_none() || self.balance[account_idx] < money {
            return false;
        }

        self.balance[account_idx] -= money;

        true
    }
}

fn parse_input<T: DeserializeOwned>(input: &String) -> T {
    serde_json::from_str(input).expect("failed to parse input")
}

pub fn call_bank() {
    // Input
    // ["Bank", ["withdraw", "transfer", "deposit", "transfer", "withdraw"]
    // [[10, 100, 20, 50, 30], [3, 10], [5, 1, 20], [5, 20], [3, 4, 15], [10, 50]]
    // Output
    // [null, true, true, true, false, false]

    let mut input1 = String::new();
    println!("enter input1:");
    io::stdin()
        .read_line(&mut input1)
        .expect("failed to read input1");

    let mut input2 = String::new();
    println!("enter input2:");
    io::stdin()
        .read_line(&mut input2)
        .expect("failed to read input2");

    let operations: Vec<String> = parse_input(&input1);
    // dbg!(operations.clone());
    let data: Vec<Vec<i64>> = parse_input(&input2);
    // dbg!(data.clone());

    // 2. check operation length see if match
    if operations.len() != data.len() {
        panic!("operation length mismatch with data length")
    }
    if operations[0] != "Bank" {
        panic!("operations first not bank")
    }

    let bank_init_balance_data: Vec<i64> = data[0].clone();
    let mut bank = Bank::new(bank_init_balance_data);

    let mut results: Vec<bool> = Vec::new();

    // 3. create a loop to feed the input operation with data
    // 4. record the result of each operation
    for (i, o) in operations.iter().enumerate().skip(1) {
        match o.as_str() {
            "withdraw" => {
                results.push(bank.withdraw(data[i][0] as i32, data[i][1]));
            }
            "transfer" => {
                results.push(bank.transfer(data[i][0] as i32, data[i][1] as i32, data[i][2]));
            }
            "deposit" => {
                results.push(bank.deposit(data[i][0] as i32, data[i][1]));
            }
            _ => {}
        }
    }

    println!("results: {:?}", results);
}

#[test]
fn test_new_bank() {
    let bank = Bank::new(vec![10, 100, 20, 50, 30]);
    dbg!(bank.clone());

    assert_eq!(bank.balance, vec![10, 100, 20, 50, 30]);
}

#[test]
fn test_deposit() {
    let mut bank = Bank::new(vec![10, 100, 20, 50, 30]);
    dbg!(bank.clone());

    assert_eq!(bank.deposit(5, 20), true);
    assert_eq!(bank.balance, vec![10, 100, 20, 50, 50]);

    assert_eq!(bank.deposit(1, 20), true);
    assert_eq!(bank.balance, vec![30, 100, 20, 50, 50]);

    assert_eq!(bank.deposit(6, 20), false);
    assert_eq!(bank.balance, vec![30, 100, 20, 50, 50]);

    assert_eq!(bank.deposit(0, 20), false);
    assert_eq!(bank.balance, vec![30, 100, 20, 50, 50]);
}

#[test]
fn test_withdraw() {
    let mut bank = Bank::new(vec![10, 100, 20, 50, 30]);
    dbg!(bank.clone());

    assert_eq!(bank.withdraw(5, 20), true);
    assert_eq!(bank.balance, vec![10, 100, 20, 50, 10]);

    assert_eq!(bank.withdraw(1, 10), true);
    assert_eq!(bank.balance, vec![0, 100, 20, 50, 10]);

    assert_eq!(bank.withdraw(1, 10), false);
    assert_eq!(bank.balance, vec![0, 100, 20, 50, 10]);

    assert_eq!(bank.withdraw(0, 10), false);
    assert_eq!(bank.balance, vec![0, 100, 20, 50, 10]);
}

#[test]
fn test_transfer() {
    let mut bank = Bank::new(vec![10, 100, 20, 50, 30]);
    dbg!(bank.clone());

    assert_eq!(bank.transfer(1, 2, 10), true);
    assert_eq!(bank.balance, vec![0, 110, 20, 50, 30]);

    // accounts exist but sender doesn't have enough balance
    assert_eq!(bank.transfer(1, 2, 10), false);
    assert_eq!(bank.balance, vec![0, 110, 20, 50, 30]);

    // recipient not exist
    assert_eq!(bank.transfer(3, 6, 10), false);
    assert_eq!(bank.balance, vec![0, 110, 20, 50, 30]);

    // sender not exist
    assert_eq!(bank.transfer(0, 3, 10), false);
    assert_eq!(bank.balance, vec![0, 110, 20, 50, 30]);

    // atomic test, sender have enough balance but recipient not exist
    assert_eq!(bank.transfer(2, 6, 10), false);
    assert_eq!(bank.balance, vec![0, 110, 20, 50, 30]);
}
