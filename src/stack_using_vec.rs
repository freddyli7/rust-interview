use std::fmt::Debug;

pub struct StackVec<T> {
    store: Vec<T>,
}

impl<T> StackVec<T>
where
    T: Clone + PartialEq + Debug,
{
    pub fn new() -> Self {
        Self { store: Vec::new() }
    }

    pub fn push(&mut self, value: T) {
        self.store.push(value);
    }

    pub fn top(&self) -> Option<&T> {
        self.store.last()
    }

    pub fn pop(&mut self) -> Option<T> {
        self.store.pop()
    }

    pub fn empty(&self) -> bool {
        self.store.is_empty()
    }
}

#[test]
fn test_stackvec_string() {
    let mut s = StackVec::<String>::new();
    assert!(s.empty());

    s.push(String::from("123"));
    s.push(String::from("abc"));
    s.push(String::from("456"));
    s.push(String::from("def"));

    assert_eq!(s.top(), Some(&String::from("def")));
    assert_eq!(s.pop(), Some(String::from("def")));
    assert_eq!(s.top(), Some(&String::from("456")));
    assert!(!s.empty());
}

#[test]
fn test_stackvec_u32() {
    let mut s = StackVec::<u32>::new();

    s.push(1);
    s.push(2);
    s.push(3);
    s.push(4);
    s.push(5);

    assert_eq!(s.top(), Some(&5));
    assert_eq!(s.pop(), Some(5));
    assert_eq!(s.top(), Some(&4));
    assert!(!s.empty());
}

#[test]
fn test_stackvec_customized() {
    #[derive(Clone, PartialEq, Debug, PartialOrd)]
    struct People {
        name: String,
        age: u8,
    }

    let mut s = StackVec::<People>::new();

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

    assert_eq!(
        s.top(),
        Some(&People {
            name: String::from("John"),
            age: 18
        })
    );
    assert_eq!(
        s.pop(),
        Some(People {
            name: String::from("John"),
            age: 18
        })
    );
    assert_eq!(
        s.top(),
        Some(&People {
            name: String::from("David"),
            age: 24
        })
    );
    assert!(!s.empty());
}
