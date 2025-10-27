use log::info;
use rand::Rng;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct Table {
    chopstick_1_cond: Arc<Condvar>,
    chopstick_1_status: Arc<Mutex<bool>>,

    chopstick_2_cond: Arc<Condvar>,
    chopstick_2_status: Arc<Mutex<bool>>,

    chopstick_3_cond: Arc<Condvar>,
    chopstick_3_status: Arc<Mutex<bool>>,
}

impl Table {
    fn new() -> Self {
        Self {
            chopstick_1_cond: Arc::new(Default::default()),
            chopstick_1_status: Arc::new(Mutex::new(false)),
            chopstick_2_cond: Arc::new(Default::default()),
            chopstick_2_status: Arc::new(Mutex::new(false)),
            chopstick_3_cond: Arc::new(Default::default()),
            chopstick_3_status: Arc::new(Mutex::new(false)),
        }
    }
}

struct Philosopher {
    id: u8,
}

impl Philosopher {
    fn new(id: u8) -> Self {
        Self { id }
    }

    fn thinking(&self) {
        let mut rng = rand::rng();
        let philosopher_thinking_time: u64 = rng.random_range(1..5);

        info!(
            "[philosopher {}] is thinking for {} sec",
            self.id, philosopher_thinking_time
        );

        thread::sleep(Duration::from_secs(philosopher_thinking_time));
    }

    fn eating(&self) {
        let mut rng = rand::rng();
        let philosopher_eating_time: u64 = rng.random_range(1..2);

        info!(
            "[philosopher {}] is eating for {} sec",
            self.id, philosopher_eating_time
        );

        thread::sleep(Duration::from_secs(philosopher_eating_time));
    }
}

fn philosopher_run(philosopher: Philosopher, table: Arc<Table>) {
    let mut philosopher_chopstick_a = Arc::new(Mutex::new(false));
    let mut philosopher_chopstick_b = Arc::new(Mutex::new(false));
    let who: u8 = philosopher.id;
    match philosopher.id {
        1 => {
            philosopher_chopstick_a = table.chopstick_1_status.clone();
            philosopher_chopstick_b = table.chopstick_3_status.clone();
        }
        2 => {
            philosopher_chopstick_a = table.chopstick_1_status.clone();
            philosopher_chopstick_b = table.chopstick_2_status.clone();
        }
        3 => {
            philosopher_chopstick_a = table.chopstick_2_status.clone();
            philosopher_chopstick_b = table.chopstick_3_status.clone();
        }
        _ => unimplemented!("not supported yet"),
    };

    info!("[philosopher {}] starting", &who);
    loop {
        let mut rng = rand::rng();
        let philosopher_status: bool = rng.random();

        // philosopher_status == true => thinking
        if philosopher_status {
            philosopher.thinking()
        } else {
            // check chopstick status
            // if both chopsticks are available, start eating otherwise skip
            {
                info!("[philosopher {}] wants to eat", who);
                let mut chopstick_1_status = philosopher_chopstick_a.lock().unwrap();
                let mut chopstick_3_status = philosopher_chopstick_b.lock().unwrap();
                if !*chopstick_1_status && !*chopstick_3_status {
                    *chopstick_1_status = true;
                    *chopstick_3_status = true;
                    info!("[philosopher {}] hold both chopsticks", who);
                } else {
                    info!("[philosopher {}] can not eat, chopstick not available", who);
                    continue;
                }
            }

            philosopher.eating();
            {
                let mut chopstick_1_status = philosopher_chopstick_a.lock().unwrap();
                let mut chopstick_3_status = philosopher_chopstick_b.lock().unwrap();
                *chopstick_1_status = false;
                *chopstick_3_status = false;
                info!(
                    "[philosopher {}] is done eating and put chopsticks back",
                    who
                );
            }
        }
    }
}

fn start() {
    let table = Arc::new(Table::new());
    let table_1 = Arc::clone(&table);
    let table_2 = Arc::clone(&table);
    let table_3 = Arc::clone(&table);

    let philosopher_1 = Philosopher::new(1);
    let philosopher_2 = Philosopher::new(2);
    let philosopher_3 = Philosopher::new(3);

    thread::spawn(move || philosopher_run(philosopher_1, table_1));
    thread::spawn(move || philosopher_run(philosopher_2, table_2));
    thread::spawn(move || philosopher_run(philosopher_3, table_3));

    loop {}
}

#[test]
fn test_philosopher_eat() {
    env_logger::init();

    start()
}
