use std::collections::LinkedList;

// using build-in LinkedList to implement a Stack, with:
// void push(int x) Pushes element x to the top of the stack.
// int pop() Removes the element on the top of the stack and returns it.
// int top() Returns the element on the top of the stack.
// boolean empty() Returns true if the stack is empty, false otherwise.

pub struct StackLinkedList {
    store: LinkedList<i32>,
}

impl StackLinkedList {
    pub fn new() -> Self {
        Self {
            store: LinkedList::new(),
        }
    }

    pub fn push(&mut self, v: i32) {
        // push to the front side
        self.store.push_front(v);
    }

    pub fn pop(&mut self) -> Option<i32> {
        self.store.pop_front()
    }

    pub fn top(&self) -> Option<&i32> {
        // get from the front side
        self.store.front()
    }

    pub fn empty(&self) -> bool {
        self.store.len() == 0
    }
}

#[test]
fn test() {
    let mut s = StackLinkedList::new();
    assert_eq!(s.empty(), true);

    s.push(1);
    s.push(2);
    s.push(3);
    s.push(4);
    s.push(5);

    assert_eq!(s.empty(), false);
    assert_eq!(s.top(), Some(&5));
    assert_eq!(s.pop(), Some(5));
    assert_eq!(s.top(), Some(&4));

    s.push(6);

    assert_eq!(s.top(), Some(&6));
    assert_eq!(s.pop(), Some(6));
    assert_eq!(s.top(), Some(&4));
}
