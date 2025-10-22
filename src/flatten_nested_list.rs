use std::collections::VecDeque;

pub enum NestedInteger<T> {
    Int(T),
    List(Vec<NestedInteger<T>>),
}

#[derive(Debug, Clone)]
struct NestedIterator<T> {
    // integer_list: Vec<T>,
    integer_list: VecDeque<T>,
}

impl<T> NestedIterator<T> {
    // new takes a Vec<NestedInteger> and turn it into a flattened integer list
    fn new(nested_list: Vec<NestedInteger<T>>) -> Self {
        // new() will create a owned list here, but we need to append element so we need it to be mut
        let mut list = VecDeque::<T>::new();

        // here we provide a mutable ref of list to flatten()
        // so we do all kinds of mutation with list with its mutable ref
        flatten(&mut list, nested_list);

        Self { integer_list: list }
    }

    // remove the first element from the list and return it
    // performance not good if using Vec, as remove() Removes and returns the element at a
    // specified index, shifting elements after it to the left.
    // using VedDeque instead
    fn customized_next(&mut self) -> Option<T> {
        self.integer_list.pop_front()
    }

    fn has_next(&self) -> bool {
        !self.integer_list.is_empty()
    }
}

fn flatten<T>(list: &mut VecDeque<T>, nested_list: Vec<NestedInteger<T>>) {
    for i in nested_list {
        match i {
            // we will pop from the front in self.next(), so we need to push new element from back here
            NestedInteger::Int(i) => list.push_back(i),
            NestedInteger::List(l) => flatten(list, l),
        }
    }
}

impl<T> Iterator for NestedIterator<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.integer_list.pop_front()
    }
}

#[test]
fn test() {
    let nested_integer_list: Vec<NestedInteger<u64>> = vec![
        NestedInteger::List(vec![NestedInteger::Int(1), NestedInteger::Int(2)]),
        NestedInteger::Int(3),
        NestedInteger::List(vec![NestedInteger::Int(4), NestedInteger::Int(5)]),
        NestedInteger::Int(6),
        NestedInteger::Int(7),
        NestedInteger::List(vec![NestedInteger::List(vec![
            NestedInteger::Int(8),
            NestedInteger::List(vec![
                NestedInteger::Int(9),
                NestedInteger::Int(10),
                NestedInteger::List(vec![NestedInteger::Int(11)]),
            ]),
        ])]),
    ];

    let mut list = NestedIterator::new(nested_integer_list);
    dbg!(list.clone());

    // customized impl
    // let mut res = Vec::new();
    // while list.has_next() {
    //     if let Some(n) = list.customized_next() {
    //         res.push(n);
    //     }
    // }
    // dbg!(res);

    // Iterator impl
    let mut res2 = Vec::new();
    while let Some(a) = list.next() {
        res2.push(a)
    }
    dbg!(res2);
}
