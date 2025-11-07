use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;
use std::rc::Rc;

// O(1) solution with
// std::HashMap to store the key-Node reference
// customized DoublyLinkedList to store the node usage order with key-value

// Doubly linked list:
//  None <--- node <---> node <---> node <---> node <---> node ---> None
//            key         key        key        key        key
//            value       value      value      value      value
//             ^           ^          ^          ^          ^
//             |           |          |          |          |
//             |           |          |          |          |
//
// hashmap:   key         key        key        key        key

// Rc: A single-threaded reference-counting pointer. 'Rc' stands for 'Reference Counted'.
// Allows multiple owners of the same heap-allocated data.
// Keeps a reference count:
// When you clone() an Rc, the count increases.
// When a Rc is dropped, the count decreases.
// When the count reaches 0, the data is freed.

// RefCell: A mutable memory location with dynamically checked borrow rules
// Provides interior mutability: you can mutate data even when it’s behind an immutable reference.
// At runtime, it enforces Rust’s borrowing rules:
// borrow() → immutable borrow (like &T)
// borrow_mut() → mutable borrow (like &mut T)
// Panics at runtime if you violate the rules (e.g., two borrow_mut() at the same time, or a borrow() while a borrow_mut() is active).

// Rc<RefCell<Node>>: a shared node that multiple owners can point to, where the node’s contents (prev, next, value) can still be mutated when needed.
// It's a very common Rust pattern when building linked lists, trees, or caches like LRU, because it balances ownership, mutability, and safety.

// Rc allows shared ownership of a node across your list and hashmap.
// RefCell allows mutation of that node even though Rc only gives you immutable access.
// Together:
//
// Multiple parts of your program can hold the same node.
// Any of them can mutate it safely via borrow_mut().

/// e.g.
/// let node = Rc::new(RefCell::new(Node { key, value, prev: None, next: None }));
/// self.cache_store.insert(key, node.clone());
/// self.order_tracker.push_front(node);
///
/// Rc::new(...) allocates the Node on the heap.
/// Wrapping in RefCell allows future mutation.
/// The hashmap owns a reference (clone).
/// The doubly-linked list owns another reference (clone).
/// Both can mutate the node (borrow_mut) when they need to adjust links.

#[derive(Debug, PartialEq)]
struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<Rc<RefCell<Node<K, V>>>>,
    next: Option<Rc<RefCell<Node<K, V>>>>,
}

#[derive(Debug)]
struct DoublyLinkedList<K, V> {
    head: Option<Rc<RefCell<Node<K, V>>>>,
    tail: Option<Rc<RefCell<Node<K, V>>>>,
}

#[derive(Debug)]
pub struct LRUCacheRefCell<K, V> {
    cap: usize,
    order_tracker: DoublyLinkedList<K, V>, // order tracker with key-value pair
    cache_store: HashMap<K, Rc<RefCell<Node<K, V>>>>, // key -> node mapping
    len: usize,
}

impl<K, V> DoublyLinkedList<K, V>
where
    K: Display,
{
    fn new() -> Self {
        Self {
            head: None,
            tail: None,
        }
    }

    fn push_front(&mut self, node: Rc<RefCell<Node<K, V>>>) {
        // this node will be the in the front
        // so the prev should be None and the next should be the current head
        node.borrow_mut().prev = None;
        node.borrow_mut().next = self.head.clone();

        // if the current head is not None
        if let Some(h) = &self.head {
            // assign its prev to this node
            h.borrow_mut().prev = Some(node.clone());
        }
        // assign the new head
        self.head = Some(node.clone());

        // we don't care about tail unless the current tail is None, which means there was not node at all
        // in such case the new tail would be this node
        if self.tail.is_none() {
            self.tail = Some(node);
        }
    }

    // remove one of the nodes
    fn detach(&mut self, node: Rc<RefCell<Node<K, V>>>) {
        // get the prev and next node of the target
        let prev = node.borrow().prev.clone();
        let next = node.borrow().next.clone();

        if let Some(p) = &prev {
            p.borrow_mut().next = next.clone();
        } else {
            self.head = next.clone();
        }

        if let Some(n) = next {
            n.borrow_mut().prev = prev.clone();
        } else {
            self.tail = prev.clone();
        }

        // cut this node off
        node.borrow_mut().next = None;
        node.borrow_mut().prev = None;
    }

    fn pop_back(&mut self) -> Option<Rc<RefCell<Node<K, V>>>> {
        // take the current tail
        let tail = self.tail.clone();

        // if current tail exists
        if let Some(t) = tail {
            // get the prev node of the tail
            let prev = t.borrow().prev.clone();
            // if the prev exists
            if let Some(p) = prev {
                // it would be the new tail
                self.tail = Some(p.clone());
                // we also need to cut the link for this new tail node
                p.borrow_mut().next = None;
            } else {
                // if the prev is None, means there is only one node in the list, and we are popping it out
                // the leaving an empty list, so the new tail and new head is None
                self.tail = None;
                self.head = None;
            }

            // current tail exists and cut this node off and return it
            t.borrow_mut().next = None;
            t.borrow_mut().prev = None;
            Some(t.clone())
        } else {
            // current tail not exist
            None
        }
    }

    fn print_all(&self) {
        let mut start = self.head.clone();

        while let Some(h) = start {
            println!("key: {}", h.borrow().key);

            start = h.borrow().next.clone();
        }
    }
}

impl<K, V> LRUCacheRefCell<K, V>
where
    K: Display + Eq + Hash + Clone,
    V: Clone + Copy,
{
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            order_tracker: DoublyLinkedList::<K, V>::new(),
            cache_store: HashMap::with_capacity(cap),
            len: 0,
        }
    }

    pub fn get(&mut self, key: K) -> Option<V> {
        // get the node by key, if exists, detach it from the order tracker and push it to the front, return the value
        // if not exist, return None

        if let Some(k) = self.cache_store.get(&key) {
            self.order_tracker.detach(k.clone());
            self.order_tracker.push_front(k.clone());
            Some(k.borrow().value)
        } else {
            None
        }
    }

    pub fn put(&mut self, key: K, value: V) {
        // get the node by key
        // if old key, update value in lru_cache store, detach it and push to the front of the order tracker
        // if new key, insert to the lru_cache store, len+1, only push to the front of the order tracker, AND
        // check if len > cap, if so, pop back from the order tracker list and remove that node from lru_cache store

        if let Some(node) = self.cache_store.get(&key) {
            self.order_tracker.detach(node.clone());
            self.order_tracker.push_front(node.clone());

            node.borrow_mut().value = value;
        } else {
            let node = Rc::new(RefCell::new(Node {
                key: key.clone(),
                value,
                prev: None,
                next: None,
            }));

            self.cache_store.insert(key, node.clone());
            self.order_tracker.push_front(node);
            self.len += 1;

            if self.len > self.cap {
                if let Some(n) = self.order_tracker.pop_back() {
                    self.cache_store.remove(&n.borrow().key);
                    self.len -= 1;
                }
            }
        }
    }
}

#[test]
fn test_lru_cache_new() {
    let lru_cache = LRUCacheRefCell::<i32, i32>::new(5);
    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 0);
    assert_eq!(lru_cache.order_tracker.head, None);
    assert_eq!(lru_cache.order_tracker.tail, None);

    dbg!(lru_cache);
}

#[test]
fn test_lru_cache_put_less_than_capacity() {
    let mut lru_cache = LRUCacheRefCell::<u64, u128>::new(5);

    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);

    lru_cache.order_tracker.print_all();

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.cache_store.len(), 3);
    assert_eq!(lru_cache.order_tracker.head.is_some(), true);
    assert_eq!(lru_cache.order_tracker.tail.is_some(), true);
}

#[test]
fn test_lru_cache_put_greater_than_capacity() {
    let mut lru_cache = LRUCacheRefCell::<i32, i32>::new(5);
    lru_cache.put(1, 11);
    lru_cache.put(2, 22);
    lru_cache.put(3, 33);
    lru_cache.put(4, 44);
    lru_cache.put(5, 55);

    assert_eq!(lru_cache.cap, 5);
    assert_eq!(lru_cache.len, 5);

    lru_cache.put(6, 66);
    assert_eq!(lru_cache.get(1), None);

    lru_cache.get(4);

    lru_cache.get(3);

    lru_cache.get(6);

    lru_cache.get(5);

    lru_cache.put(6, 66);
    lru_cache.put(7, 77);
    lru_cache.order_tracker.print_all();
    assert_eq!(lru_cache.get(2), None);
}
