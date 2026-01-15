use crate::{MoleculeCheck, Productor};
use log::info;
use std::cmp::PartialEq;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug, Copy, Eq, PartialEq)]
pub enum Element {
    Oxygen,
    Hydrogen,
}

#[derive(Debug, Clone)]
pub struct H2O {
    elements: Vec<Element>,
}

#[derive(Debug, Clone)]
pub struct O2 {
    elements: Vec<Element>,
}

impl H2O {
    pub fn new(e: Vec<Element>) -> Self {
        let s = Self { elements: e };

        assert!(s.check());

        s
    }
}

impl O2 {
    pub fn new(e: Vec<Element>) -> Self {
        let s = Self { elements: e };

        assert!(s.check());

        s
    }
}

impl MoleculeCheck for O2 {
    fn check(&self) -> bool {
        assert_eq!(self.elements.len(), 2);

        let o = self
            .elements
            .iter()
            .filter(|&&x| x == Element::Oxygen)
            .count();

        o == 2
    }
}

impl MoleculeCheck for H2O {
    fn check(&self) -> bool {
        assert_eq!(self.elements.len(), 3);

        let o = self
            .elements
            .iter()
            .filter(|&&x| x == Element::Oxygen)
            .count();
        let h = self
            .elements
            .iter()
            .filter(|&&x| x == Element::Hydrogen)
            .count();

        o == 1 && h == 2
    }
}

struct OxygenFactory;
impl Productor for OxygenFactory {
    fn produce(&self) -> Element {
        Element::Oxygen
    }
}

struct HydrogenFactory;
impl Productor for HydrogenFactory {
    fn produce(&self) -> Element {
        Element::Hydrogen
    }
}

struct HydrogenLab;
impl Productor for HydrogenLab {
    fn produce(&self) -> Element {
        Element::Hydrogen
    }
}

pub struct H2OFactory<O, H> {
    oxygen_factory: O,
    hydrogen_factory: H,

    oxygen_cond: Arc<Condvar>,
    oxygen_produce_flag: Arc<Mutex<u8>>,
    hydrogen_cond: Arc<Condvar>,
    hydrogen_produce_flag: Arc<Mutex<u8>>,
}

impl<O, H> H2OFactory<O, H>
where
    O: Productor + Send + Sync + 'static,
    H: Productor + Send + Sync + 'static,
{
    pub fn new(o_source: O, h_source: H) -> Self {
        Self {
            oxygen_cond: Arc::new(Condvar::new()),
            oxygen_produce_flag: Arc::new(Mutex::new(0)),
            hydrogen_cond: Arc::new(Condvar::new()),
            hydrogen_produce_flag: Arc::new(Mutex::new(0)),
            oxygen_factory: o_source,
            hydrogen_factory: h_source,
        }
    }

    pub fn oxygen_thread(&self, tx: mpsc::SyncSender<Vec<Element>>) {
        'outer: loop {
            // acquire the lock
            let mut o_p_f = self.oxygen_produce_flag.lock().unwrap();
            while *o_p_f == 1 {
                info!("[Thread Oxygen] hold up here");
                o_p_f = self.oxygen_cond.wait(o_p_f).unwrap();

                if *o_p_f == 10 {
                    info!("[Thread Oxygen] termination signal received");
                    break 'outer;
                }
            }

            let e = vec![self.oxygen_factory.produce()];

            info!("[Thread Oxygen] send");
            if tx.send(e).is_err() {
                info!("[Thread Oxygen] channel closed. exiting...");
                break;
            }

            *o_p_f = 1;
            info!("[Thread Oxygen] Oxygen flag = true");

            // drop the lock here, end of the scope
        }
    }

    pub fn hydrogen_thread(&self, tx: mpsc::SyncSender<Vec<Element>>) {
        let mut h_v: Vec<Element> = vec![];
        'outer: loop {
            let mut h_p_f = self.hydrogen_produce_flag.lock().unwrap();
            while *h_p_f == 1 {
                info!("[Thread Hydrogen] hold up here");
                h_p_f = self.hydrogen_cond.wait(h_p_f).unwrap();

                if *h_p_f == 10 {
                    info!("[Thread Hydrogen] termination signal received");
                    break 'outer;
                }
            }

            h_v.push(self.hydrogen_factory.produce());
            if h_v.len() == 2 {
                info!("[Thread Hydrogen] send");
                if tx.send(h_v.clone()).is_err() {
                    info!("[Thread Hydrogen] channel closed. exiting...");
                    break;
                }
                h_v.clear();

                *h_p_f = 1;
                info!("[Thread Hydrogen] hydrogen flag = true");
            }
            // drop the lock here, end of the scope
        }
    }

    pub fn bond_thread(
        &self,
        requires: usize,
        oxygen_rx: mpsc::Receiver<Vec<Element>>,
        hydrogen_rx: mpsc::Receiver<Vec<Element>>,
        h2o_tx: mpsc::SyncSender<H2O>,
    ) {
        let mut elements: Vec<Element> = vec![];

        let mut hydrogen_ready = false;
        let mut oxygen_ready = false;

        let mut i = 0;
        loop {
            if !oxygen_ready {
                // we use recv() instead of try_recv()
                // try_recv() will not block the receiver sending, so it will keep looping between oxygen and hydrogen thread to see whichever is available first
                // the empty loop is not necessary, by using recv() we can just block here if the element is not ready to bond
                if let Ok(mut v) = oxygen_rx.recv() {
                    info!("[Thread Bond] received oxygen");

                    elements.append(&mut v);
                    oxygen_ready = true;
                }
            }
            if !hydrogen_ready {
                if let Ok(mut v) = hydrogen_rx.recv() {
                    info!("[Thread Bond] received hydrogen");

                    elements.append(&mut v);
                    hydrogen_ready = true;
                }
            }

            // both ready
            if oxygen_ready && hydrogen_ready {
                info!("[Thread Bond] bonding H2O");
                // bond the h2o here
                let water = H2O::new(elements.clone());
                elements.clear();

                info!("[Thread Bond] send H2O");
                if h2o_tx.send(water).is_err() {
                    info!("[Thread Bond] H20 channel closed, exiting...");
                    break;
                }

                // break here so that producer threads will not be awakened
                i += 1;
                if i == requires {
                    info!("[Thread Bond] enough H2O");
                    break;
                }

                {
                    // element threads can continue producing after one H20 is in the store
                    let mut o_p_f = self.oxygen_produce_flag.lock().unwrap();
                    *o_p_f = 0; // reset

                    oxygen_ready = false;
                    info!("[Thread Bond] Oxygen flag reset");

                    self.oxygen_cond.notify_all();
                }
                {
                    let mut h_p_f = self.hydrogen_produce_flag.lock().unwrap();
                    *h_p_f = 0;

                    hydrogen_ready = false;
                    info!("[Thread Bond] Hydrogen flag reset");

                    self.hydrogen_cond.notify_all();
                }
            }
        }
    }

    pub fn faucet(self, volume: u8) -> Vec<H2O> {
        let mut water_store: Vec<H2O> = vec![];

        let water_factory = Arc::new(self);
        let water_factory_1 = Arc::clone(&water_factory);
        let water_factory_2 = Arc::clone(&water_factory);
        let water_factory_3 = Arc::clone(&water_factory);

        // channels
        let (oxygen_tx, oxygen_rx) = mpsc::sync_channel::<Vec<Element>>(1); // bounded channel
        let (hydrogen_tx, hydrogen_rx) = mpsc::sync_channel::<Vec<Element>>(1);
        let (h2o_tx, h2o_rx) = mpsc::sync_channel::<H2O>(1);

        let handle_oxygen = thread::spawn(move || water_factory_1.oxygen_thread(oxygen_tx));
        let handle_hydrogen = thread::spawn(move || water_factory_2.hydrogen_thread(hydrogen_tx));
        let handle_bond = thread::spawn(move || {
            water_factory_3.bond_thread(volume as usize, oxygen_rx, hydrogen_rx, h2o_tx)
        });

        for h2o in h2o_rx {
            water_store.push(h2o);
            info!("[Main Thread] H20 stored");

            let v = water_store.len();
            if v == volume as usize {
                info!("[Thread Bond] final all elements threads");
                // enough H20, we need to tell elements threads to end
                let mut o_p_f = water_factory.oxygen_produce_flag.lock().unwrap();
                *o_p_f = 10;
                water_factory.oxygen_cond.notify_all();

                let mut h_p_f = water_factory.hydrogen_produce_flag.lock().unwrap();
                *h_p_f = 10;
                water_factory.hydrogen_cond.notify_all();
            }
        }

        // wait for the bond thread to finish
        handle_bond.join().unwrap();
        // Now producers see closed channels and exit
        handle_oxygen.join().unwrap();
        handle_hydrogen.join().unwrap();

        thread::sleep(Duration::new(4, 0));

        dbg!(water_store.clone());

        water_store
    }
}

#[test]
fn test_h2o() {
    env_logger::init();

    let oxygen_source = OxygenFactory;
    let hydrogen_source = HydrogenLab;

    let water_factory = H2OFactory::new(oxygen_source, hydrogen_source);

    assert_eq!(water_factory.faucet(5).len(), 5);
}
