use std::collections::HashMap;
use std::str::Chars;
// Trie
// h
//  ├─ e (end)
//  │   ├─ l
//  │   │   └─ l
//  │   │       └─ o (end)
//  │   └─ a
//  │       ├─ p (end)
//  │       │   └─ p
//  │       │       └─ y (end)
//  │       └─ o
//  │           └─ l
//  │               └─ y (end)
// a
//  └─ p
//      └─ p
//          └─ l
//              └─ e (end)

#[derive(Default, Debug)]
struct Node {
    children: HashMap<char, Box<Node>>,
    // this only marks if a word ends here, does not stop traversal the longer words
    // so when both "hello" and "he" exist in trie, both "e" and "o" have is_end as true
    is_end: bool,
}

#[derive(Debug)]
struct Trie {
    root: Node,
}

impl Trie {
    fn new() -> Self {
        Self {
            // HashMap is initialized by default()
            root: Node::default(),
        }
    }

    fn insert(&mut self, word: String) {
        // trie will be mutated by creating a new node when a char path not existing
        // so we need &mut self.root here
        // for the variable "node", why it needs to be let mut node:
        // reassign node at every step of walking down the trie.
        // not because the node contents are changing — but because the variable binding is changing.
        let mut node = &mut self.root;
        // check if each char existing as a child
        // if so, move to that child which is the next iteration
        // if not, create a new node and insert under that char
        for ch in word.chars() {
            node = node.children.entry(ch).or_insert(Box::new(Node::default()));
        }
        // mark the last char as the end
        node.is_end = true;
    }

    /// search for a specific word
    /// the last letter must have is_end flag as true
    fn search(&self, word: String) -> bool {
        // only read the trie, so we need &self.root not &mut self.root here
        // however, the variable node will be reassigned at every step of walking down the trie,
        // so it's defined as let mut node
        let mut node = &self.root;
        for ch in word.chars() {
            match node.children.get(&ch) {
                // Deref Coercion happens here when the assignment node = child
                // Box<T> implements:
                // impl<T> Deref for Box<T> {
                //     type Target = T;
                // }
                // So Rust automatically converts: &Box<Node>  →  &Node
                Some(child) => node = child,
                None => return false,
            }
        }
        node.is_end
    }

    /// Return true if there is any word in the trie that starts with the given prefix.
    // Same logic as search method
    // only difference is as long as each node existing in the trie, always return true regardless if the last node's is_end flag
    fn prefix_search(&self, prefix: String) -> bool {
        let mut node = &self.root;
        for ch in prefix.chars() {
            match node.children.get(&ch) {
                Some(child) => node = child,
                None => return false,
            }
        }
        true
    }

    // wildcard means using "." to match any char once
    fn wildcard_search(&self, word: String) -> bool {
        Self::wildcard_match(word.chars(), &self.root)
    }

    // notes:
    // each .next() method will consume one char,
    // for example:
    // let mut it = "hello".chars();
    // it.next();  // consumes 'h', chars now are "ello"
    // it.next();  // consumes 'e', chars now are "llo"
    fn wildcard_match(mut chars: Chars, node: &Node) -> bool {
        if let Some(ch) = chars.next() {
            if ch == '.' {
                // search all children
                for child in node.children.values() {
                    if Self::wildcard_match(chars.clone(), child) {
                        return true;
                    }
                }
                return false;
            } else {
                // normal search
                if let Some(child) = node.children.get(&ch) {
                    return Self::wildcard_match(chars, child);
                } else {
                    return false;
                }
            }
        }

        // all chars are consumed.
        // if one . represents one char, this is the end for both chars and nodes
        // if one . represents multiple chars, this is the end of the chars but not necessarily the end of the nodes
        node.is_end
    }

    /// Remove a word from the trie. Returns true if the word was present and removed.
    /// This implementation prunes nodes that are no longer needed.
    fn remove(&mut self, word: String) -> bool {
        // check if the word presents
        if !self.search(word.clone()) {
            return false;
        }

        // recursive helper method
        fn remove_helper(node: &mut Node, chars: &mut Chars) -> bool {
            if let Some(ch) = chars.next() {
                if let Some(child_box) = node.children.get_mut(&ch) {
                    let should_delete_child = remove_helper(child_box, chars);
                    if should_delete_child {
                        node.children.remove(&ch);
                    }
                    // prune condition:
                    // 1. no children
                    // 2. not marked as a word end
                    node.children.is_empty() && !node.is_end
                } else {
                    // this else branch represents the middle of the input word
                    // path doesn't exist, word not presents
                    false
                }
            } else {
                // this else branch represents the end of the input word
                // reach the end of the input word
                // if is_end set, unset it and signal whether the node can be pruned
                if node.is_end {
                    node.is_end = false;
                    // prune if no children
                    node.children.is_empty()
                } else {
                    // word doesn't present as an exact word, but we checked at the beginning of the method, so this won't happen
                    false
                }
            }
        }

        let mut chars = word.chars();
        remove_helper(&mut self.root, &mut chars);

        true
    }
}

#[test]
fn test_prefix_trie() {
    let mut tree = Trie::new();

    assert!(!tree.search(String::from("Hello")));

    tree.insert(String::from("Hello"));
    assert!(tree.search(String::from("Hello")));

    tree.insert(String::from("He"));
    // both Hello and He exists
    assert!(tree.search(String::from("He")));
    assert!(tree.search(String::from("Hello")));
    // but Hel does not exist, as is_end is false on "l" chat in the trie
    assert!(!tree.search(String::from("Hel")));

    assert!(tree.prefix_search(String::from("Hel")));
    assert!(tree.prefix_search(String::from("Hello")));
    assert!(!tree.prefix_search(String::from("Hello world")));

    tree.insert(String::from("Hello world"));
    assert!(tree.search(String::from("Hello world")));
    assert!(tree.prefix_search(String::from("Hello world")));
}

#[test]
fn test_prefix_trie_remove() {
    let mut tree = Trie::new();

    tree.insert(String::from("Hello"));
    assert!(tree.search(String::from("Hello")));

    assert!(tree.remove(String::from("Hello")));
    assert!(!tree.search(String::from("Hello")));

    tree.insert(String::from("Hello"));
    tree.insert(String::from("He"));
    assert!(tree.search(String::from("Hello")));
    assert!(tree.search(String::from("He")));
    assert!(tree.remove(String::from("Hello")));
    assert!(!tree.search(String::from("Hello")));
    assert!(tree.search(String::from("He")));

    tree.insert(String::from("Hello"));
    assert!(tree.search(String::from("Hello")));
    assert!(tree.search(String::from("He")));
    assert!(tree.remove(String::from("He")));
    assert!(tree.search(String::from("Hello")));
    assert!(!tree.search(String::from("He")));

    // remove not existing word
    assert!(!tree.remove(String::from("abd")));
}

#[test]
fn test_wildcard_trie() {
    let mut trie = Trie::new();

    trie.insert(String::from("hello"));
    trie.insert(String::from("apple"));
    trie.insert(String::from("hpplo"));
    trie.insert(String::from("hepl"));

    assert!(trie.wildcard_search(String::from("he..o")));
    assert!(trie.wildcard_search(String::from("hel..")));
    assert!(trie.wildcard_search(String::from("he...")));
    assert!(trie.wildcard_search(String::from("he..")));
    assert!(!trie.wildcard_search(String::from("h.")));
    assert!(trie.wildcard_search(String::from("h..lo")));
    assert!(!trie.wildcard_search(String::from("he..a")));
    assert!(!trie.wildcard_search(String::from("..a")));
    assert!(!trie.wildcard_search(String::from("..o")));
    assert!(trie.wildcard_search(String::from("..llo")));
    assert!(trie.wildcard_search(String::from(".....")));
    assert!(trie.wildcard_search(String::from("....")));
    assert!(!trie.wildcard_search(String::from("...")));
}
