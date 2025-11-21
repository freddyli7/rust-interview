use std::collections::HashMap;

struct WorkDictionary {
    store: HashMap<String, ()>,
}

impl WorkDictionary {
    fn new() -> Self {
        Self {
            store: HashMap::<String, ()>::new(),
        }
    }

    fn add_word(&mut self, word: String) {
        self.store.insert(word, ());
    }

    fn search_word(&self, word: String) -> bool {
        self.store.get(&word).is_some()
    }
}

#[test]
fn test_word_dictionary() {
    let mut dic = WorkDictionary::new();
    dic.add_word("word1".to_string());
    dic.add_word("word2".to_string());
    dic.add_word("word3".to_string());
    dic.add_word("word3".to_string());

    assert!(dic.search_word("word1".to_string()));
    assert!(!dic.search_word("word6".to_string()));
}
