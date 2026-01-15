/// Depth-First Search
/// Data structure: Stack / Recursion

struct Node {
    children: Vec<Node>,
    value: u8,
}

fn dfs(node: &Node) {
    println!("{}", node.value);

    for child in &node.children {
        dfs(&child);
    }
}

#[test]
fn test_dfs() {
    // Create a simple tree:
    //       1
    //      / \
    //     2   3
    //    / \
    //   4   5
    //  / \   \
    // 6  7    10
    //   /|\
    //  8 11 9
    //    / \
    //   12 13
    //       \
    //       14

    let node8 = Node {
        children: vec![],
        value: 8,
    };
    let node9 = Node {
        children: vec![],
        value: 9,
    };
    let node14 = Node {
        children: vec![],
        value: 14,
    };
    let node12 = Node {
        children: vec![],
        value: 12,
    };
    let node13 = Node {
        children: vec![node14],
        value: 13,
    };
    let node11 = Node {
        children: vec![node12, node13],
        value: 11,
    };
    let node7 = Node {
        children: vec![node8, node11, node9],
        value: 7,
    };
    let node6 = Node {
        children: vec![],
        value: 6,
    };
    let node10 = Node {
        children: vec![],
        value: 10,
    };
    let node5 = Node {
        children: vec![node10],
        value: 5,
    };
    let node4 = Node {
        children: vec![node6, node7],
        value: 4,
    };
    let node2 = Node {
        children: vec![node4, node5],
        value: 2,
    };
    let node3 = Node {
        children: vec![],
        value: 3,
    };
    let node1 = Node {
        children: vec![node2, node3],
        value: 1,
    };

    dfs(&node1);
}
