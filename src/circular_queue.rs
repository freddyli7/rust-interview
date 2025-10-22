// circular queue AKA ring buffer

// A ring buffer is a fixed-size, FIFO (First-In–First-Out) data structure that uses a single, circularly wrapped array.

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

pub struct CircularQueue<T> {
    cap: usize,
    size: usize,
    head: Option<Rc<RefCell<Node<T>>>>,
    tail: Option<Rc<RefCell<Node<T>>>>,
}

impl<T: Display> LoopPrint for CircularQueue<T> {
    fn loop_print(&self) {
        let mut start = self.head.as_ref().unwrap().clone();
        for _ in 0..self.size {
            let n = start.borrow();

            println!("node ----");
            println!("data: {}", n.data);
            println!("next: {}", n.next.as_ref().unwrap().clone().borrow().data);

            let r = n.next.as_ref().unwrap().clone();

            drop(n);

            start = r
        }
    }
}

impl<T> CircularQueue<T>
where
    T: Clone,
{
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            size: 0,
            head: None,
            tail: None,
        }
    }

    /// en_queue inserts element at the tail of the queue(FIFO)
    pub fn en_queue(&mut self, data: T) -> bool {
        // we allow overwrite when queue is full:
        // most queue implementations allow overwrite behavior

        let mut node = Rc::new(RefCell::new(Node {
            data,
            next: None,
            prev: None,
        }));

        // queue is empty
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

        // queue is not empty

        // if queue is full, dequeue first and then enqueue to overwrite
        if self.size >= self.cap {
            self.de_queue();
        }

        let tail = self.tail.as_ref().unwrap().clone();
        let head = self.head.as_ref().unwrap().clone();

        // change node
        node.borrow_mut().prev = Some(tail.clone());
        node.borrow_mut().next = Some(head.clone());

        // change queue
        tail.borrow_mut().next = Some(node.clone());
        head.borrow_mut().prev = Some(node.clone());

        // set new tail
        self.tail = Some(node.clone());

        self.size += 1;

        true
    }

    /// de_queue removes the element from the head of the queue(FIFO)
    pub fn de_queue(&mut self) -> bool {
        if self.is_empty() {
            return false;
        };

        let mut deleted_node = self.head.clone().unwrap();

        let next = deleted_node.borrow().next.clone().unwrap();
        let prev = deleted_node.borrow().prev.clone().unwrap();

        // change queue
        next.borrow_mut().prev = Some(prev.clone());
        prev.borrow_mut().next = Some(next.clone());

        // change node
        deleted_node.borrow_mut().prev = None;
        deleted_node.borrow_mut().next = None;

        // set new head
        self.head = Some(next);

        self.size -= 1;

        true
    }

    /// front returns the element at the head of the queue
    pub fn front(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        };

        if let Some(h) = &self.head {
            return Some(h.borrow().data.clone());
        };
        None
    }

    /// rear returns the element at the tail of the queue
    pub fn rear(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        };

        if let Some(t) = &self.tail {
            return Some(t.borrow().data.clone());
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
fn test_ring_buffer() {
    let mut rb = CircularQueue::<u32>::new(5);
    assert_eq!(rb.is_empty(), true);
    assert_eq!(rb.is_full(), false);

    assert_eq!(rb.front(), None);
    assert_eq!(rb.rear(), None);

    assert_eq!(rb.en_queue(1), true);
    assert_eq!(rb.en_queue(2), true);
    assert_eq!(rb.en_queue(3), true);
    assert_eq!(rb.en_queue(4), true);
    assert_eq!(rb.en_queue(5), true);

    assert_eq!(rb.front(), Some(1));
    assert_eq!(rb.rear(), Some(5));

    assert_eq!(rb.de_queue(), true);
    assert_eq!(rb.de_queue(), true);

    assert_eq!(rb.front(), Some(3));
    assert_eq!(rb.rear(), Some(5));

    assert_eq!(rb.en_queue(6), true);
    assert_eq!(rb.en_queue(7), true);

    assert_eq!(rb.front(), Some(3));
    assert_eq!(rb.rear(), Some(7));

    assert_eq!(rb.de_queue(), true);

    assert_eq!(rb.front(), Some(4));
    assert_eq!(rb.rear(), Some(7));

    assert_eq!(rb.size, 4);

    assert_eq!(rb.en_queue(8), true);

    assert_eq!(rb.size, 5);

    assert_eq!(rb.en_queue(9), true);
    assert_eq!(rb.en_queue(10), true);
    assert_eq!(rb.size, 5);

    assert_eq!(rb.front(), Some(6));
    assert_eq!(rb.rear(), Some(10));

    rb.loop_print();
}
