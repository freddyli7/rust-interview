use log::info;
use rand::Rng;
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct Resource {
    in_use: bool,
    usage_by_worker: HashMap<String, u8>,
}

impl Resource {
    fn new(init_usage: HashMap<String, u8>) -> Self {
        Self {
            in_use: false,
            usage_by_worker: init_usage,
        }
    }
}

fn work(resource_lock: Arc<Mutex<Resource>>, r_cond: Arc<Condvar>, worker_id: &str) {
    info!("[worker {}] is online", worker_id);
    loop {
        {
            let mut lock = resource_lock.lock().unwrap();
            while (*lock).in_use {
                info!("[worker {}] is on hold", worker_id);
                lock = r_cond.wait(lock).unwrap();

                info!("[worker {}] wake up", worker_id);
            }
            (*lock).in_use = true;
        }

        // occupy the resource and do the work
        let mut rng = rand::rng();
        let working_time: u64 = rng.random_range(2..4);
        info!("[worker {}] is working for {} sec", worker_id, working_time);
        thread::sleep(Duration::from_secs(working_time));

        let mut lock = resource_lock.lock().unwrap();
        if let Some(v) = (*lock).usage_by_worker.get_mut(&worker_id.to_string()) {
            *v += 1;
        }
        (*lock).in_use = false;
        info!(
            "[worker {}] finish the work and return the resource",
            worker_id
        );
        r_cond.notify_all();

        drop(lock); // explicitly release the lock

        // rest a bit so that the other worker can acquire the resource
        info!("[worker {}] rest", worker_id);
        thread::sleep(Duration::from_secs(1));
    }
}

fn start() {
    let mut init_usage = HashMap::new();
    init_usage.insert("A".to_string(), 0);
    init_usage.insert("B".to_string(), 0);
    init_usage.insert("C".to_string(), 0);

    let r = Resource::new(init_usage);
    let resource_lock: Arc<Mutex<Resource>> = Arc::new(Mutex::new(r));

    let resource_lock1 = Arc::clone(&resource_lock);
    let resource_lock2 = Arc::clone(&resource_lock);
    let resource_lock3 = Arc::clone(&resource_lock);

    let r_cond1: Arc<Condvar> = Arc::new(Default::default());
    let r_cond2 = Arc::clone(&r_cond1);
    let r_cond3 = Arc::clone(&r_cond1);

    thread::spawn(move || work(resource_lock1, r_cond1, "A"));
    thread::spawn(move || work(resource_lock2, r_cond2, "B"));
    thread::spawn(move || work(resource_lock3, r_cond3, "C"));

    loop {
        thread::sleep(Duration::from_secs(1));
        let lock = resource_lock.lock().unwrap();
        info!("[Main] {:?}", lock.usage_by_worker.clone());
    }
}

#[test]
fn test_single_resource() {
    env_logger::init();

    start()
}
