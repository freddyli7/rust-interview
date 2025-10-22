use std::sync::{Arc, Condvar, Mutex};
use std::thread;

// concurrency coordination problem (classic “print in order” pattern)
// using Rust’s synchronization primitives:
// Arc: Atomic Reference Counting. Allows shared ownership of data across threads. Similar to Rc<T>, but thread-safe (Arc stands for Atomic Rc).
// Mutex: Ensures that only one thread at a time can mutate or read a piece of data.
// Condvar(Condition Variable): A Condvar allows a thread to wait for a condition to become true while atomically releasing the mutex during wait.

pub struct Foo {
    step: Arc<Mutex<i32>>,
    cond: Arc<Condvar>,
}

impl Foo {
    pub fn new() -> Self {
        Self {
            // shard state
            // acts like a progress flag:
            // 0: not started
            // 1: first done
            // 2: second done
            step: Arc::new(Mutex::new(0)),

            // condition
            // let threads wait until the flag changes — without busy looping.
            cond: Arc::new(Condvar::new()),
        }
    }

    pub fn first(&self, i: i32) {
        // execute the logic here anyway since it is the first one to execute
        println!("first: {:?}", i);

        // acquires the lock to make changes to the step; if lock is in use, block here
        let mut step = self.step.lock().unwrap();
        *step = 1;
        // Automatically releases the lock when step goes out of scope.

        // Signals everyone waiting on cond that “the condition changed.”
        self.cond.notify_all();
    }

    pub fn second(&self, i: i32) {
        // acquires the lock to make changes to the step; if lock is in use, block here
        let mut step = self.step.lock().unwrap();
        // check if the step is ready
        while *step < 1 {
            // if step is not ready
            // self.cond put thread on wait and release the mutex (since it is unnecessary for now)
            step = self.cond.wait(step).unwrap();
        }

        // when step is ready, execute the thread logic
        println!("second: {:?}", i);

        // here mutex is locked so we can make changes to step
        *step = 2;

        // Signals everyone waiting on cond that “the condition changed.”
        self.cond.notify_all();
    }

    pub fn third(&self, i: i32) {
        // acquires the lock to make changes to the step; if lock is in use, block here
        let mut step = self.step.lock().unwrap();
        // check if the step is ready
        while *step < 2 {
            // if step is not ready
            // self.cond put thread on wait and release the mutex (since it is unnecessary for now)
            step = self.cond.wait(step).unwrap();
        }

        println!("third: {:?}", i);
    }
}

pub fn multi_thread_foo() {
    let order = vec![1, 2, 3];
    let order_0 = order[0]; // order_0 does not take the ownership, it is a copy of the data
    let order_1 = order[1];
    let order_2 = order[2];

    let foo = Arc::new(Foo::new());
    // all threads share the same underlying Foo using Arc, not a copy
    // When the last one drops, the data is freed.
    let foo1 = Arc::clone(&foo);
    let foo2 = Arc::clone(&foo);
    let foo3 = Arc::clone(&foo);

    let handle_1 = thread::spawn(move || foo1.first(order_0));

    let handle_2 = thread::spawn(move || foo2.second(order_1));

    let handle_3 = thread::spawn(move || foo3.third(order_2));

    // wait in the main thread here for all the sub threads to finish
    handle_1.join().unwrap();
    handle_2.join().unwrap();
    handle_3.join().unwrap();
}

#[test]
fn test() {
    multi_thread_foo()
}
