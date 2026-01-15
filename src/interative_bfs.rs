use std::collections::VecDeque;

/// Breadth-First Search
/// Data structure: Queue

struct Node {
    children: Vec<Node>,
    value: u8,
}

fn bfs(root: &Node) {
    let mut queue = VecDeque::new();
    queue.push_back(root);

    while let Some(node) = queue.pop_front() {
        println!("{}", node.value);

        for child in &node.children {
            queue.push_back(&child);
        }
    }
}

#[test]
fn bfs_test() {
    //     1
    //    / \
    //   2   3
    //      / \
    //     4   5
    //    / \  / \
    //   6  7 8   9
    //  /    / \
    // 10   11 12
    //     /
    //    13

    let node13 = Node {
        children: vec![],
        value: 13,
    };
    let node12 = Node {
        children: vec![],
        value: 12,
    };
    let node11 = Node {
        children: vec![node13],
        value: 11,
    };
    let node10 = Node {
        children: vec![],
        value: 10,
    };
    let node9 = Node {
        children: vec![],
        value: 9,
    };
    let node8 = Node {
        children: vec![node11, node12],
        value: 8,
    };
    let node7 = Node {
        children: vec![],
        value: 7,
    };
    let node6 = Node {
        children: vec![node10],
        value: 6,
    };
    let node4 = Node {
        children: vec![node6, node7],
        value: 4,
    };
    let node5 = Node {
        children: vec![node8, node9],
        value: 5,
    };
    let node3 = Node {
        children: vec![node4, node5],
        value: 3,
    };
    let node2 = Node {
        children: vec![],
        value: 2,
    };
    let node1 = Node {
        children: vec![node2, node3],
        value: 1,
    };

    bfs(&node1);
}
