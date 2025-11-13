// Definition for singly-linked list.

#[derive(PartialEq, Eq, Clone, Debug)]
struct Node {
    val: i32,
    next: Option<Box<Node>>,
}

impl Node {
    #[inline]
    fn new(val: i32) -> Self {
        Node { next: None, val }
    }

    // return a mutable reference
    fn link(&mut self, next: Node) -> &mut Node {
        self.next = Some(Box::new(next));
        // as_deref_mut() turns Option<Box<Node>> into Option<&mut Node>.
        self.next.as_deref_mut().unwrap()
    }
}

#[derive(Debug, Clone)]
struct ChainList {
    head: Option<Box<Node>>,
    len: usize,
}

impl ChainList {
    fn new(head: Option<Box<Node>>, len: usize) -> Self {
        Self { head, len }
    }

    fn swap_node(&self) -> Option<Box<Node>> {
        if self.len == 0 {
            return None;
        }

        if self.len == 1 {
            return self.head.clone();
        }

        let mut dummy = Node::new(0);
        let mut result = &mut dummy;
        let mut current = self.head.clone();

        while let Some(mut first) = current {
            let second_opt = first.next.take();

            match second_opt {
                Some(mut second) => {
                    // save what comes after the pair
                    let rest = second.next.take();

                    // swap: make second point to first
                    second.next = Some(first.clone());

                    // swap: make the first point to the rest
                    first.next = rest.clone();

                    // attach the swapped pair to the result chain
                    result.next = Some(Box::new(*second));

                    // move tail pointer forward to past second and first
                    result = result.next.as_mut().unwrap();
                    result = result.next.as_mut().unwrap();

                    // move to the next pair
                    current = rest;
                }
                None => {
                    result.next = Some(first);
                    break;
                }
            }
        }

        // dummy node is the Node(0), the actual node strats from the dummy.next
        dummy.next
    }
}

fn make_a_chain_and_swap_nodes() {
    let mut node_a = Node::new(1);
    let node_b = Node::new(2);
    let node_c = Node::new(3);
    let node_d = Node::new(4);
    let node_e = Node::new(5);
    let node_f = Node::new(6);
    let node_g = Node::new(7);

    // link all nodes together
    node_a
        .link(node_b)
        .link(node_c)
        .link(node_d)
        .link(node_e)
        .link(node_f)
        .link(node_g);

    // make it a chain
    let chain = ChainList::new(Some(Box::new(node_a)), 7);

    dbg!(chain.clone());
    println!("=========");

    if let Some(new_head) = chain.swap_node() {
        dbg!(new_head);
    } else {
        println!("new chain head is None");
    }
}

#[test]
fn test_link() {
    make_a_chain_and_swap_nodes();
}
