use std::collections::VecDeque;
use std::fmt::Debug;

pub struct StackVecDeque<T, L> {
    store: VecDeque<T>,
    len: L,
}

impl<T, L> StackVecDeque<T, L>
where
    T: Clone,
    L: PartialEq + PartialOrd + Default + Debug,
{
    pub fn new() -> Self {
        Self {
            store: VecDeque::new(),
            len: Default::default(),
        }
    }

    pub fn push(&mut self, value: T) {
        self.store.push_front(value);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.store.pop_front()
    }

    pub fn top(&self) -> Option<&T> {
        self.store.front()
    }

    pub fn empty(&self) -> bool {
        self.store.is_empty()
    }

    pub fn len(&self) -> &L {
        &self.len
    }
}

#[test]
fn test_char() {
    #[derive(PartialEq, PartialOrd, Default, Debug)]
    struct TestLen(Vec<u32>);

    let mut q = StackVecDeque::<char, TestLen>::new();
    assert!(q.empty());

    dbg!(q.len());

    q.push('a');
    q.push('b');
    q.push('c');
    q.push('d');
    q.push('e');

    assert!(!q.empty());

    assert_eq!(q.top(), Some(&'e'));
    assert_eq!(q.pop(), Some('e'));
    assert_eq!(q.pop(), Some('d'));
    q.push('f');
    assert_eq!(q.top(), Some(&'f'));
    assert_eq!(q.pop(), Some('f'));
    assert_eq!(q.pop(), Some('c'));
    assert_eq!(q.pop(), Some('b'));
    assert_eq!(q.pop(), Some('a'));
    assert_eq!(q.pop(), None);
    assert!(q.empty());
}

#[test]
fn test_customized() {
    #[derive(Clone, Debug, PartialEq)]
    struct People {
        name: String,
        age: u8,
    }

    #[derive(PartialEq, PartialOrd, Default, Debug)]
    struct TestLen(u32);

    let mut s = StackVecDeque::<People, TestLen>::new();
    assert!(s.empty());

    s.push(People {
        name: String::from("Alice"),
        age: 31,
    });
    s.push(People {
        name: String::from("Bob"),
        age: 34,
    });
    s.push(People {
        name: String::from("Charlie"),
        age: 27,
    });
    s.push(People {
        name: String::from("David"),
        age: 24,
    });
    s.push(People {
        name: String::from("John"),
        age: 18,
    });

    assert!(!s.empty());

    assert_eq!(
        s.top(),
        Some(&People {
            name: String::from("John"),
            age: 18,
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("John"),
            age: 18,
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("David"),
            age: 24,
        })
    );
    s.push(People {
        name: String::from("Ela"),
        age: 22,
    });
    assert_eq!(
        s.top(),
        Some(&People {
            name: String::from("Ela"),
            age: 22,
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("Ela"),
            age: 22,
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("Charlie"),
            age: 27,
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("Bob"),
            age: 34,
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("Alice"),
            age: 31,
        })
    );
    assert_eq!(s.pop(), None);
    assert!(s.empty());
}
