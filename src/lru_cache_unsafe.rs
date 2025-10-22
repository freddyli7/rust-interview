// we need a LinkedList to keep track the usage order
// we need a HashMap to store the key-value pairs

// However std::LinkedList does not provide the ability to remove element with O(1), it has to look through all to find which one to remove O(n)
// so we will need to build our customized DoublyLinkedList, providing the Node pointer

// LinkedList stores actual key-value in each Node
// HashMap store key - LinkedList node pointer reference

// Doubly linked list:
//  None <--- node <---> node <---> node <---> node <---> node ---> None
//            key         key        key        key        key
//            value       value      value      value      value
//             ^           ^          ^          ^          ^
//             |           |          |          |          |
//             |           |          |          |          |
//
// hashmap:   key         key        key        key        key

use std::collections::HashMap;

#[derive(Debug)]
struct Node {
    key: i32,
    value: i32,
    prev: Option<*mut Node>,
    next: Option<*mut Node>,
}

#[derive(Debug)]
struct DoublyLinkedList {
    head: Option<*mut Node>, // MRU
    tail: Option<*mut Node>, // LRU
}

#[derive(Debug)]
pub struct LRUCacheUnsafe {
    cap: usize,

    order_tracker: DoublyLinkedList,      // key - value in each Node
    cache_store: HashMap<i32, *mut Node>, // key - LinkedList node pointer reference

    // current cache size
    len: usize,
}

impl DoublyLinkedList {
    fn new() -> Self {
        Self {
            head: None,
            tail: None,
        }
    }

    unsafe fn print_all(&self) {
        let mut start = self.head;

        while let Some(node) = start {
            println!("key: {}, value: {}", (*node).key, (*node).value);
            start = (*node).next;
        }
    }

    /// Push a node at the front (most-recent)
    unsafe fn push_front(&mut self, node: *mut Node) {
        // link the node to the DoublyLinkedList
        (*node).prev = None;
        (*node).next = self.head;

        // change the head
        // if current head is not None, link its prev to node
        if let Some(h) = self.head {
            (*h).prev = Some(node);
        }
        // node will be the head whether current head is None or not
        self.head = Some(node);

        // change tail
        // if current tail is None, this new node will be the tail
        // if not None, do nothing
        if self.tail.is_none() {
            self.tail = Some(node);
        }
    }

    /// Detach a node from the list
    unsafe fn detach(&mut self, node: *mut Node) {
        // get the node's prev and next nodes
        let prev = (*node).prev;
        let next = (*node).next;

        // if prev node is not None, set its next to the node after
        if let Some(p) = prev {
            (*p).next = next;
        } else {
            // if prev node is None, means the deleted node is the current head, then next node will be the head
            self.head = next;
        }

        // if next node is not None, set its prev to the node before
        if let Some(n) = next {
            (*n).prev = prev;
        } else {
            // if next node is None, means we are deleting the current tail, then prev node will be the tail
            self.tail = prev;
        }

        // set both prev and next of the deleted node to None
        (*node).prev = None;
        (*node).next = None;
    }

    /// Pop the least-recent (tail) node
    unsafe fn pop_back(&mut self) -> Option<*mut Node> {
        // get the current tail node ptr, and the prev node
        let tail_ptr = self.tail?;
        let prev = (*tail_ptr).prev;

        // if the prev node is not None
        if let Some(n) = prev {
            // clean the next of the prev
            (*n).next = None;
            // set the new tail with prev node
            self.tail = Some(n);
        } else {
            // if the prev node is None, means there are only one node in the list
            // after pop, there is an empty list
            self.head = None;
            self.tail = None;
        }

        // cut the link between current tail node with link
        (*tail_ptr).prev = None;
        // and return it
        Some(tail_ptr)
    }
}

impl LRUCacheUnsafe {
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0);

        Self {
            cap,
            cache_store: HashMap::with_capacity(cap), // better than new()
            order_tracker: DoublyLinkedList::new(),
            len: 0,
        }
    }

    pub fn get(&mut self, key: i32) -> Option<i32> {
        // get the target key, value would be the node pointer in the DoublyLinkedList
        let node_prt = *self.cache_store.get(&key)?;

        unsafe {
            // remove the node from order tracker
            self.order_tracker.detach(node_prt);
            // push it to the front as it is recently used
            self.order_tracker.push_front(node_prt);

            Some((*node_prt).value)
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        // try to get the cache by key
        let node = self.cache_store.get(&key);

        // old node: remove it from order tracker, push it to the front of order tracker
        if let Some(&n) = node {
            unsafe {
                self.order_tracker.detach(n);
                self.order_tracker.push_front(n);

                // update the value
                (*n).value = value;
            }
        } else {
            // new node: store it in the map, and push it to the front of order tracker
            // allocate heap memory using Box
            let boxed = Box::new(Node {
                key,
                value,
                prev: None,
                next: None,
            });
            let node_prt = Box::into_raw(boxed);
            self.cache_store.insert(key, node_prt);
            unsafe {
                self.order_tracker.push_front(node_prt);
            }
            self.len += 1;

            // if store > cap, remove from back of the order tacker
            // remove this node from lru_cache
            if self.len > self.cap {
                unsafe {
                    if let Some(removed_node_ptr) = self.order_tracker.pop_back() {
                        let key = (*removed_node_ptr).key;
                        self.cache_store.remove(&key);
                        self.len -= 1;
                    }
                }
            }
        }
    }
}

impl Drop for LRUCacheUnsafe {
    fn drop(&mut self) {
        for &ptr in self.cache_store.values() {
            unsafe {
                drop(Box::from_raw(ptr));
            }
        }
    }
}

#[test]
fn test_lru_cache_new() {
    let lru_cache = LRUCacheUnsafe::new(5);
    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 0);
    assert_eq!(lru_cache.order_tracker.head, None);
    assert_eq!(lru_cache.order_tracker.tail, None);
    dbg!(lru_cache);
}

#[test]
fn test_lru_cache_put_less_than_capacity() {
    let mut lru_cache = LRUCacheUnsafe::new(5);

    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 3);
    assert_eq!(lru_cache.order_tracker.head.is_some(), true);

    dbg!(lru_cache);
}

#[test]
fn test_lru_cache_put_greater_than_capacity() {
    let mut lru_cache = LRUCacheUnsafe::new(5);
    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);
    lru_cache.put(4, 44);
    lru_cache.put(5, 55);

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 5);

    lru_cache.put(6, 66);
    assert_eq!(lru_cache.get(1), None);

    lru_cache.get(4);
    lru_cache.get(3);
    lru_cache.get(6);
    lru_cache.get(5);

    lru_cache.put(6, 66);
    lru_cache.put(7, 77);
    unsafe {
        lru_cache.order_tracker.print_all();
    }
    assert_eq!(lru_cache.get(2), None);
}
