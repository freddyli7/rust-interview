use log::info;
use rand::Rng;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

struct Worker {
    name: String,
}
impl Worker {
    fn new(name: String) -> Self {
        Self { name }
    }

    pub fn do_job<T: TaskInfo + Default>(
        &self,
        job_queue: Arc<Mutex<mpsc::Receiver<T>>>,
        job_record_board: Arc<Mutex<HashMap<String, u8>>>,
    ) {
        info!("[Worker {}] start", self.name);
        loop {
            let job_queue_lock = job_queue.lock().unwrap();

            let mut job: T = T::default();
            info!("[Worker {}] is waiting for a job", self.name);
            if let Ok(j) = job_queue_lock.recv() {
                job = j;
                info!("[Worker {}] received a job, id {}", self.name, job.get_id());
                drop(job_queue_lock);
            } else {
                info!("[Work {}] receive job error, worker ends", self.name);
                return;
            }

            // do the job
            info!(
                "[worker {}] is working on job id {} for {} sec",
                self.name,
                job.get_id(),
                job.get_complexity()
            );
            thread::sleep(Duration::from_secs(job.get_complexity() as u64));

            // update the job record board
            let mut jrb = job_record_board.lock().unwrap();
            if let Some(record) = jrb.get_mut(&self.name) {
                *record += 1;
            }
            drop(jrb)
        }
    }
}

trait TaskInfo {
    fn get_id(&self) -> u8;
    fn get_complexity(&self) -> u8;
}

#[derive(Clone)]
struct Job {
    id: u8,
    complexity: u8,
}
impl Job {
    fn new(id: u8) -> Self {
        let mut rng = rand::rng();
        let complexity: u8 = rng.random_range(1..5);

        Self { id, complexity }
    }
}

impl TaskInfo for Job {
    fn get_id(&self) -> u8 {
        self.id
    }
    fn get_complexity(&self) -> u8 {
        self.complexity
    }
}

impl Default for Job {
    fn default() -> Self {
        Self {
            id: 0,
            complexity: 0,
        }
    }
}

fn start() {
    let worker_a = Worker::new("A".to_string());
    let worker_b = Worker::new("B".to_string());
    let worker_c = Worker::new("C".to_string());

    let mut job_record_board = HashMap::<String, u8>::new();
    job_record_board.insert("A".to_string(), 0);
    job_record_board.insert("B".to_string(), 0);
    job_record_board.insert("C".to_string(), 0);

    let job_record_board_lock: Arc<Mutex<HashMap<String, u8>>> =
        Arc::new(Mutex::new(job_record_board));
    let job_record_board_lock_1 = Arc::clone(&job_record_board_lock);
    let job_record_board_lock_2 = Arc::clone(&job_record_board_lock);
    let job_record_board_lock_3 = Arc::clone(&job_record_board_lock);

    // only one sender but multiple receiver leveraging by Arc<Mutex<Job>>
    let (pool_tx, pool_rx) = mpsc::sync_channel::<Job>(5); // bounded channel
    let pool_rx_lock = Arc::new(Mutex::new(pool_rx));
    let pool_rx_1 = Arc::clone(&pool_rx_lock);
    let pool_rx_2 = Arc::clone(&pool_rx_lock);
    let pool_rx_3 = Arc::clone(&pool_rx_lock);

    // worker threads
    thread::spawn(move || worker_a.do_job(pool_rx_1, job_record_board_lock_1));
    thread::spawn(move || worker_b.do_job(pool_rx_2, job_record_board_lock_2));
    thread::spawn(move || worker_c.do_job(pool_rx_3, job_record_board_lock_3));

    // manager control
    let manager_command_shutdown_flag = Arc::new(Mutex::new(false));
    let manager_command_shutdown_flag_job_creator = Arc::clone(&manager_command_shutdown_flag);

    // job creator
    thread::spawn(move || {
        info!("[Job creator] start");

        // metrics
        let mut total_job_created = 1u8;

        loop {
            let mcsf = manager_command_shutdown_flag_job_creator.lock().unwrap();
            if *mcsf {
                info!("[Job creator] Manager termination command received");
                drop(pool_tx); // drop the sender so that the receiver will be signal to close
                break;
            }
            drop(mcsf); // must drop the lock so that the main thread can acquire it

            let job = Job::new(total_job_created);
            if pool_tx.send(job).is_err() {
                break;
            }
            info!("[Job creator] New job created, id {}", total_job_created);

            total_job_created += 1;

            thread::sleep(Duration::from_secs(1));
        }
    });

    // main system
    // how long the entire system runs in sec
    thread::sleep(Duration::from_secs(20));

    info!("[Main] Terminating Job Creator");
    let mut mcsf = manager_command_shutdown_flag.lock().unwrap();
    *mcsf = true;
    drop(mcsf);

    // ideally, we don't know the complexity of the job, only the worker knows, so it is better to \
    // let the worker finish the last job and send the signal
    for i in (1..=5).rev() {
        info!(
            "[Main] shutting down in {}, workers finishing the remaining jobs in the pip",
            i
        );
        thread::sleep(Duration::from_secs(1));
    }
    thread::sleep(Duration::from_secs(2));

    let jrb = job_record_board_lock.lock().unwrap();
    info!("[Main] Final Job record board {:?}", jrb);
    drop(jrb); // not necessary but clearer to have
}

#[test]
fn test_worker_pool() {
    env_logger::init();

    start()
}
