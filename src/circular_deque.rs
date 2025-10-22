// circular deque is a double-ended queue AKA Deque
// even it is double-ended, it still remains the same head and tail as the regular queue, which means the looping direction is the same as regular queue

//    ---------->---------->-----------
//    ^                               |
//    |                               v
//  Node <-- Node <-- Node <-- Node <--
//  (head)                     (tail)

use crate::LoopPrint;
use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;

struct Node<T> {
    data: T,
    next: Option<Rc<RefCell<Node<T>>>>,
    prev: Option<Rc<RefCell<Node<T>>>>,
}

struct CircularDeque<T> {
    cap: usize,
    size: usize,
    head: Option<Rc<RefCell<Node<T>>>>,
    tail: Option<Rc<RefCell<Node<T>>>>,
}

impl<T: Display> LoopPrint for CircularDeque<T> {
    fn loop_print(&self) {
        if self.size == 0 {
            return;
        }

        let mut start = self.head.clone().unwrap();

        for _ in 0..self.size {
            let n = start.borrow();

            println!("node ----");
            println!("data: {}", n.data);
            println!("next: {}", n.next.clone().unwrap().borrow().data);

            let next = n.next.clone().unwrap();
            drop(n);

            start = next;
        }
    }
}

impl<T: Clone> CircularDeque<T> {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            size: 0,
            head: None,
            tail: None,
        }
    }

    pub fn insert_front(&mut self, data: T) -> bool {
        // construct the new node to be inserted
        let node = Rc::new(RefCell::new(Node {
            data,
            next: None,
            prev: None,
        }));

        if self.is_empty() {
            // change node
            node.borrow_mut().prev = Some(node.clone());
            node.borrow_mut().next = Some(node.clone());

            // change queue
            self.head = Some(node.clone());
            self.tail = Some(node.clone());

            self.size += 1;

            return true;
        }

        // if queue is not empty
        if self.size >= self.cap {
            self.delete_back();
        }

        // grab the current node prev and next
        let prev = self.tail.clone().unwrap();
        let next = self.head.clone().unwrap();

        // change node
        node.borrow_mut().prev = Some(prev.clone());
        node.borrow_mut().next = Some(next.clone());

        // change queue
        prev.borrow_mut().next = Some(node.clone());
        next.borrow_mut().prev = Some(node.clone());

        // set new head
        self.head = Some(node.clone());

        self.size += 1;

        true
    }

    pub fn insert_back(&mut self, data: T) -> bool {
        // construct the new node
        let node = Rc::new(RefCell::new(Node {
            data,
            prev: None,
            next: None,
        }));

        if self.is_empty() {
            // change node
            node.borrow_mut().prev = Some(node.clone());
            node.borrow_mut().next = Some(node.clone());

            // change queue
            self.head = Some(node.clone());
            self.tail = Some(node.clone());

            self.size += 1;

            return true;
        }

        // if queue is not empty
        if self.size >= self.cap {
            self.delete_front();
        }

        let prev = self.tail.clone().unwrap();
        let next = self.head.clone().unwrap();

        // change node
        node.borrow_mut().prev = Some(prev.clone());
        node.borrow_mut().next = Some(next.clone());

        // change queue
        prev.borrow_mut().next = Some(node.clone());
        next.borrow_mut().prev = Some(node.clone());

        // set new tail
        self.tail = Some(node.clone());

        self.size += 1;

        true
    }

    pub fn delete_front(&mut self) -> bool {
        if self.is_empty() {
            return false;
        };

        // grab the current node, and its prev and next
        let deleted_node = self.head.clone().unwrap();
        let prev = deleted_node.borrow().prev.clone().unwrap();
        let next = deleted_node.borrow().next.clone().unwrap();

        // change current node
        deleted_node.borrow_mut().prev = None;
        deleted_node.borrow_mut().next = None;

        // change queue
        prev.borrow_mut().next = Some(next.clone());
        next.borrow_mut().prev = Some(prev.clone());

        // set new head
        self.head = Some(next.clone());

        self.size -= 1;

        true
    }

    pub fn delete_back(&mut self) -> bool {
        if self.is_empty() {
            return false;
        };

        // grab the current node, and its prev and next
        let deleted_node = self.tail.clone().unwrap();
        let prev = deleted_node.borrow().prev.clone().unwrap();
        let next = deleted_node.borrow().next.clone().unwrap();

        // change the current node
        deleted_node.borrow_mut().prev = None;
        deleted_node.borrow_mut().next = None;

        // change queue
        prev.borrow_mut().next = Some(next.clone());
        next.borrow_mut().prev = Some(prev.clone());

        // set new tail
        self.tail = Some(prev.clone());

        self.size -= 1;

        true
    }

    pub fn get_front(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        if let Some(h) = &self.head {
            return Some(h.borrow().data.clone());
        }
        None
    }

    pub fn get_back(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        if let Some(b) = &self.tail {
            return Some(b.borrow().data.clone());
        }
        None
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn is_full(&self) -> bool {
        self.size == self.cap
    }
}

#[test]
fn test_deque() {
    let mut drb = CircularDeque::<String>::new(5);

    assert_eq!(drb.size, 0);
    assert_eq!(drb.cap, 5);
    assert_eq!(drb.is_full(), false);
    assert_eq!(drb.is_empty(), true);

    assert_eq!(drb.delete_front(), false);
    assert_eq!(drb.delete_back(), false);

    let s1 = String::from("1");
    assert_eq!(drb.insert_back(s1.clone()), true);
    assert_eq!(drb.size, 1);
    assert_eq!(drb.get_front(), Some(s1.clone()));
    assert_eq!(drb.get_back(), Some(s1));

    assert_eq!(drb.delete_back(), true);
    assert_eq!(drb.size, 0);
    assert_eq!(drb.get_front(), None);
    assert_eq!(drb.get_back(), None);

    let s2 = String::from("2");
    assert_eq!(drb.insert_front(s2.clone()), true);
    assert_eq!(drb.size, 1);
    assert_eq!(drb.get_front(), Some(s2.clone()));
    assert_eq!(drb.get_back(), Some(s2));

    assert_eq!(drb.delete_front(), true);
    assert_eq!(drb.size, 0);
    assert_eq!(drb.get_front(), None);
    assert_eq!(drb.get_back(), None);
}

#[test]
fn test_deque_more_node() {
    let mut drb = CircularDeque::<&str>::new(5);

    assert_eq!(drb.insert_front("1"), true);
    assert_eq!(drb.insert_front("2"), true);
    assert_eq!(drb.insert_front("3"), true);
    assert_eq!(drb.insert_front("4"), true);
    assert_eq!(drb.insert_front("5"), true);
    assert_eq!(drb.insert_front("6"), true);
    assert_eq!(drb.get_front(), Some("6"));
    assert_eq!(drb.get_back(), Some("2"));
    assert_eq!(drb.is_full(), true);

    assert_eq!(drb.insert_back("a"), true);
    assert_eq!(drb.insert_back("b"), true);
    assert_eq!(drb.is_full(), true);
    assert_eq!(drb.get_front(), Some("4"));
    assert_eq!(drb.get_back(), Some("b"));

    assert_eq!(drb.insert_back("c"), true);
    assert_eq!(drb.insert_back("d"), true);
    assert_eq!(drb.insert_back("e"), true);
    assert_eq!(drb.is_full(), true);
    assert_eq!(drb.get_front(), Some("a"));
    assert_eq!(drb.get_back(), Some("e"));

    assert_eq!(drb.delete_front(), true);
    assert_eq!(drb.get_front(), Some("b"));
    assert_eq!(drb.is_full(), false);
    assert_eq!(drb.delete_back(), true);
    assert_eq!(drb.get_back(), Some("d"));
    assert_eq!(drb.is_full(), false);

    drb.loop_print()
}
