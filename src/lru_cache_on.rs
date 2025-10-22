// we need a LinkedList to keep track the usage order
// we need a HashMap to store the key-value pairs

// LinkedList: store key
// HashMap: store key-value

// This LRUCache is O(n) bcs it uses LinkedList::retain() which will scan the entire LinkedList

// In Rust, LinkedList is a doubly-linked list. It allows for efficient insertion and removal of
// elements at both ends of the list. LinkedList is part of the standard library's std::collections
// module and is useful when you need a list with fast, flexible insertion and deletion operations.
use std::collections::{HashMap, LinkedList};

#[derive(Clone, Debug)]
pub struct LRUCacheOn {
    cap: u32,
    order_tracker: LinkedList<i32>, // keep track the usage order by key
    cache_store: HashMap<i32, i32>, // cache stores the key-value pair key - value
}

impl LRUCacheOn {
    fn new(cap: u32) -> Self {
        if cap == 0 {
            panic!("capacity cannot be 0");
        }

        Self {
            cap,
            order_tracker: LinkedList::new(),
            cache_store: HashMap::new(),
        }
    }

    // get value by key and update the usage order
    // if key not found, return -1
    fn get(&mut self, key: i32) -> i32 {
        match self.cache_store.get(&key) {
            Some(&value) => {
                self.order_tracker.retain(|x| *x != key);
                self.order_tracker.push_front(key);
                value
            }
            None => -1,
        }
    }

    // put will always be successful, so no return type
    fn put(&mut self, key: i32, value: i32) {
        // insert regardless key existing or not
        // could be None if key not present
        // could be old value if key present
        let insert_result = self.cache_store.insert(key, value);

        if insert_result.is_some() {
            // remove all elements that not fulfill my rule => remove the key element
            self.order_tracker.retain(|x| *x != key);
        }
        // insert the key to the front position
        self.order_tracker.push_front(key);

        // if cap is full and insert a new key
        if self.cache_store.len() as u32 > self.cap {
            // toss: get the least recently used one by checking the order tracker
            // the_least_used_key can not be None bcs cap must be > 0
            if let Some(the_least_used_key) = self.order_tracker.pop_back() {
                self.cache_store.remove(&the_least_used_key);
            }
        }
    }
}

#[test]
fn test_lru_cache_new() {
    let lru_cache = LRUCacheOn::new(5);
    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 0);
    assert_eq!(lru_cache.order_tracker.len(), 0);
}

#[test]
fn test_lru_cache_put_less_than_capacity() {
    let mut lru_cache = LRUCacheOn::new(5);

    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 3);
    assert_eq!(lru_cache.order_tracker.len(), 3);
}

#[test]
fn test_lru_cache_put_greater_than_capacity() {
    let mut lru_cache = LRUCacheOn::new(5);
    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);
    lru_cache.put(4, 44);
    lru_cache.put(5, 55);

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 5);
    assert_eq!(lru_cache.order_tracker.len(), 5);

    lru_cache.put(6, 66);

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 5);
    assert_eq!(lru_cache.order_tracker.len(), 5);

    assert_eq!(lru_cache.get(1), -1);

    dbg!(lru_cache);
}

#[test]
fn test_lru_cache_get_by_pop() {
    let mut lru_cache = LRUCacheOn::new(5);
    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);
    lru_cache.put(4, 44);
    lru_cache.put(5, 55);

    lru_cache.get(3);
    // dbg!(lru_cache);

    assert_eq!(
        lru_cache
            .order_tracker
            .pop_front()
            .expect("lru cache should return 3"),
        3
    );
    assert_eq!(
        lru_cache
            .order_tracker
            .pop_front()
            .expect("lru cache should return 5"),
        5
    );

    assert_eq!(lru_cache.get(2), 22);
    assert_eq!(
        lru_cache
            .order_tracker
            .pop_front()
            .expect("lru cache should return 2"),
        2
    );
}

#[test]
fn test_lru_cache_get() {
    let mut lru_cache = LRUCacheOn::new(5);
    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);
    lru_cache.put(4, 44);
    lru_cache.put(5, 55);

    lru_cache.get(3);
    assert_eq!(lru_cache.get(2), 22);
    assert_eq!(lru_cache.get(3), 33);
    assert_eq!(lru_cache.get(2), 22);
    assert_eq!(lru_cache.get(1), 11);
    assert_eq!(lru_cache.get(4), 44);

    assert_eq!(
        lru_cache
            .order_tracker
            .pop_back()
            .expect("lru cache should return 5"),
        5
    );
    assert_eq!(
        lru_cache
            .order_tracker
            .pop_back()
            .expect("lru cache should return 3"),
        3
    );
    assert_eq!(
        lru_cache
            .order_tracker
            .pop_back()
            .expect("lru cache should return 2"),
        2
    );
    assert_eq!(
        lru_cache
            .order_tracker
            .pop_back()
            .expect("lru cache should return 1"),
        1
    );
    assert_eq!(
        lru_cache
            .order_tracker
            .pop_back()
            .expect("lru cache should return 4"),
        4
    );
    assert_eq!(lru_cache.order_tracker.pop_back(), None);

    dbg!(lru_cache);
}
