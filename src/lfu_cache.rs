use linked_hash_map::LinkedHashMap;
use std::collections::HashMap;
use std::fmt::{Debug, Formatter};
use std::hash::Hash;

// cache hashmap:   key         key        key        key        key
//                   |           |          |          |          |
//                   |           |          |          |          |
//                   v           v          v          v          v
//                 value       value      value      value      value
//                  freq        freq      freq       freq        freq

// freq_map:         freq        freq       freq       freq       freq
//                    |           |          |          |          |
//                    |           |          |          |          |
//                    v           v          v          v          v
// LinkedHashSet <-- keys <--->  keys <---> keys <---> keys <---> keys ---> None
//                    |           |          |          |          |
//                    |           |          |          |          |
//                    v           v          v          v          v
//                    ()         ()         ()          ()         ()

pub struct LFUCache<K, V> {
    cap: usize,
    min_freq: usize,
    cache: HashMap<K, (V, usize)>, // key -> (value, frequency)
    freq_map: HashMap<usize, LinkedHashMap<K, ()>>, // frequency -> (keys in insertion order)
}

impl<K, V> Debug for LFUCache<K, V>
where
    K: Eq + Hash + Clone + Debug,
    V: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LFUCache")
            .field("cap", &self.cap)
            .field("min_freq", &self.min_freq)
            .field("cache", &self.cache)
            .field("freq_map", &self.freq_map)
            .finish()
    }
}

impl<K, V> LFUCache<K, V>
where
    K: Eq + Hash + Clone + Debug,
    V: Debug,
{
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0);
        Self {
            cap,
            min_freq: 0, // when initial the cache, the min_freq is 0
            cache: HashMap::with_capacity(cap),
            freq_map: HashMap::new(),
        }
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        // get the current frequency of the key and the new frequency
        let (freq, new_freq) = {
            let (_, freq) = self.cache.get(key)?;
            (*freq, *freq + 1)
        };

        // remove the key from the current frequency map
        if let Some(keys) = self.freq_map.get_mut(&freq) {
            keys.remove(key); // O(1)
            if keys.is_empty() {
                self.freq_map.remove(&freq);
                // if the current frequency map is empty and the current freq is the min_freq, we need to update the min_freq
                if self.min_freq == freq {
                    self.min_freq += 1;
                }
            }
        }

        // insert the key into the new frequency map
        self.freq_map
            .entry(new_freq)
            .or_insert_with(LinkedHashMap::new)
            .insert(key.clone(), ());

        // update the frequency of the key in the cache
        if let Some((_, f)) = self.cache.get_mut(key) {
            *f = new_freq;
        }

        // return the value of the key
        self.cache.get(key).map(|(v, _)| v)
    }

    pub fn put(&mut self, key: K, value: V) {
        // if the key exists
        if let Some((old_val, freq)) = self.cache.get_mut(&key) {
            // if the key exists, update the value and frequency
            *old_val = value;
            let old_freq = *freq;
            *freq += 1;

            // remove the key from the old frequency map
            if let Some(keys) = self.freq_map.get_mut(&old_freq) {
                keys.remove(&key); // O(1)
                if keys.is_empty() {
                    self.freq_map.remove(&old_freq);
                    if self.min_freq == old_freq {
                        self.min_freq += 1;
                    }
                }
            }

            // insert the key into the new frequency map
            self.freq_map
                .entry(old_freq + 1)
                .or_insert_with(LinkedHashMap::new)
                .insert(key, ());
            // returns here if the key exists, and the frequency is updated
            return;
        }

        // if key not exist, first evict the least frequently used key if full, and then insert the new key
        //
        // evict the least frequently used key
        if self.cache.len() == self.cap {
            if let Some(keys) = self.freq_map.get_mut(&self.min_freq) {
                if let Some(evict_key) = keys.front().map(|(k, _)| k.clone()) {
                    keys.pop_front(); // O(1) removal from front
                    if keys.is_empty() {
                        self.freq_map.remove(&self.min_freq);
                    }
                    self.cache.remove(&evict_key);
                }
            }
        }

        // insert the key into the cache
        self.cache.insert(key.clone(), (value, 1)); // new key with frequency 1
        self.freq_map
            .entry(1) // new frequency 1 in frequency map
            .or_insert_with(LinkedHashMap::new)
            .insert(key, ());
        // whenever inserting a new key will always reset min_freq to 1
        self.min_freq = 1;
    }
}

#[test]
fn test_lfu_cache() {
    let mut cache = LFUCache::<i32, i32>::new(5);
    cache.put(1, 1);
    cache.put(2, 2);
    cache.put(3, 3);
    cache.put(4, 4);
    cache.put(5, 5);

    assert_eq!(cache.get(&1), Some(&1));
    assert_eq!(cache.get(&2), Some(&2));
    assert_eq!(cache.get(&3), Some(&3));
    assert_eq!(cache.get(&4), Some(&4));
    assert_eq!(cache.get(&6), None);

    cache.put(6, 6);

    // remove 5 which has frequency as 1
    assert_eq!(cache.get(&5), None);

    cache.put(7, 7);

    // Key 6 should be evicted (it had frequency 1, and key 7 just replaced it)
    assert_eq!(cache.get(&6), None);

    // Key 7 should be present
    assert_eq!(cache.get(&7), Some(&7)); // 7 has frequency 2 now

    // since all elements have frequency 2 now, if put a new element, anyone could be evicted
    cache.put(8, 8);

    cache.put(9, 9);

    dbg!(cache);
}
