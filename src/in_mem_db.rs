use std::collections::HashMap;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// This is the CodeSignal assessment from Circle for Senior Software Engineer Role

#[derive(Debug, Clone)]
struct InMemDb {
    // HashMap<key, HashMap<field, value>>
    items: HashMap<String, HashMap<String, String>>,
    // HashMap<(key, field), (timestamp, ttl)>
    // add timestamp and ttl without breaking the basic functionalities
    set_time: HashMap<(String, String), (u64, i64)>,
}

impl InMemDb {
    fn new() -> Self {
        Self {
            items: HashMap::new(),
            set_time: HashMap::new(),
        }
    }

    fn set(&mut self, key: String, field: String, value: String) {
        if let Some(inner_map) = self.items.get_mut(&key) {
            inner_map.insert(field, value);
        } else {
            // as long as the new key, initial an inner_map for this new key
            let mut inner_map = HashMap::new();
            inner_map.insert(field, value);
            self.items.insert(key, inner_map);
        }
    }

    fn get(&mut self, key: String, field: String) -> Option<String> {
        if let Some(inner_map) = self.items.get(&key) {
            if let Some(v) = inner_map.get(&field) {
                // if data is set without the timestamp and ttl, return ttl as -1 as data never expires
                let (timestamp, ttl) = self.set_time.get(&(key, field)).unwrap_or(&(0u64, -1i64));
                if !self.ttl_checker(*timestamp, *ttl) {
                    return None; // if ttl expires, data shouldn't be returned as it is not available anymore, should be removed from storage after
                }
                return Some(v.clone());
            }
        }
        None
    }

    fn remove(&mut self, key: String, field: String) -> bool {
        if let Some(node) = self.items.get_mut(&key) {
            if let Some(_) = node.get_mut(&field) {
                node.remove(&field);
                return true;
            }
        }
        false
    }

    fn scan(&mut self, key: String, field: String) -> Vec<String> {
        let mut result = Vec::new();
        if let Some(node) = self.items.get(&key) {
            if let Some(v) = node.get(&field) {
                let (timestamp, ttl) = self
                    .set_time
                    .get(&(key, field.clone()))
                    .unwrap_or(&(0u64, -1i64));
                if self.ttl_checker(*timestamp, *ttl) {
                    let data = format!("{}({})", field, v);
                    result.push(data);
                }
            }
        }

        result.sort();

        result
    }

    fn scan_with_filter(&mut self, key: String, prefix: String) -> Vec<String> {
        let mut result = Vec::new();
        if let Some(inner_map) = self.items.get(&key) {
            for (f, v) in inner_map {
                if f.starts_with(&prefix) {
                    let (timestamp, ttl) = self
                        .set_time
                        .get(&(key.clone(), f.clone()))
                        .unwrap_or(&(0u64, -1i64));
                    if self.ttl_checker(*timestamp, *ttl) {
                        let data = format!("{}({})", f, v);
                        result.push(data);
                    }
                }
            }
        }

        result.sort();

        result
    }

    fn ttl_checker(&self, timestamp: u64, ttl: i64) -> bool {
        if ttl == -1 {
            return true;
        }
        let now = SystemTime::now();
        let timestamp_now = now.duration_since(UNIX_EPOCH).unwrap().as_secs();

        if timestamp_now - timestamp > ttl as u64 {
            return false;
        }

        true
    }

    // set_at only set timestamp, ttl will be -1 meaning data never expires
    fn set_at(&mut self, key: String, field: String, value: String, timestamp: u64) {
        self.set(key.clone(), field.clone(), value);

        if let Some((old_timestamp, _)) = self.set_time.get_mut(&(key.clone(), field.clone())) {
            *old_timestamp = timestamp;
        } else {
            self.set_time.insert((key, field), (timestamp, -1));
        }
    }

    // set_ttl update the existing data with the timestamp of now, and set ttl
    fn set_ttl(&mut self, key: String, field: String, value: String, ttl: i64) {
        self.set(key.clone(), field.clone(), value);

        let now = SystemTime::now();
        let timestamp = now.duration_since(UNIX_EPOCH).unwrap().as_secs();

        if let Some((old_timestamp, old_ttl)) = self.set_time.get_mut(&(key.clone(), field.clone()))
        {
            *old_timestamp = timestamp;
            *old_ttl = ttl;
        } else {
            self.set_time.insert((key, field), (timestamp, ttl));
        }
    }
}

#[test]
fn test_inmem_db_set_get_remove() {
    let mut db = InMemDb::new();

    db.set(
        "key1".to_string(),
        "field1".to_string(),
        "value1".to_string(),
    ); // set the new key, new field
    db.set(
        "key1".to_string(),
        "field2".to_string(),
        "value2".to_string(),
    ); // set old key, new field
    db.set(
        "key1".to_string(),
        "field2".to_string(),
        "value3".to_string(),
    ); // set old key, old field
    assert_eq!(
        db.get("key1".to_string(), "field1".to_string()),
        Some("value1".to_string())
    );
    assert_eq!(
        db.get("key1".to_string(), "field2".to_string()),
        Some("value3".to_string())
    );
    db.set(
        "key2".to_string(),
        "field2".to_string(),
        "value2".to_string(),
    ); // set new key, old field
    assert_eq!(
        db.get("key2".to_string(), "field2".to_string()),
        Some("value2".to_string())
    );
    assert_eq!(db.get("key2".to_string(), "field3".to_string()), None);

    assert!(db.remove("key2".to_string(), "field2".to_string()));
    assert_eq!(db.get("key2".to_string(), "field2".to_string()), None);
}

#[test]
fn inmem_db_scan_and_filter() {
    let mut db = InMemDb::new();
    db.set(
        "key1".to_string(),
        "field1".to_string(),
        "value1".to_string(),
    );
    db.set(
        "key1".to_string(),
        "field2".to_string(),
        "value2".to_string(),
    );
    db.set(
        "key1".to_string(),
        "field3".to_string(),
        "value3".to_string(),
    );
    db.set(
        "key2".to_string(),
        "field1".to_string(),
        "value1".to_string(),
    );

    dbg!(db.clone());

    assert_eq!(
        db.scan("key1".to_string(), "field1".to_string()),
        vec!["field1(value1)".to_string()]
    );
    assert_eq!(
        db.scan_with_filter("key1".to_string(), "f".to_string()),
        vec![
            "field1(value1)".to_string(),
            "field2(value2)".to_string(),
            "field3(value3)".to_string()
        ]
    );
}

#[test]
fn inmem_db_set_timestamp() {
    let mut db = InMemDb::new();

    let mut now = SystemTime::now();
    let mut timestamp = now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    db.set_at(
        "key1".to_string(),
        "field1".to_string(),
        "value1".to_string(),
        timestamp,
    );
    dbg!(db.clone());

    thread::sleep(Duration::from_secs(2));

    // update the timestamp for the existing key and field
    now = SystemTime::now();
    timestamp = now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    db.set_at(
        "key1".to_string(),
        "field1".to_string(),
        "value1".to_string(),
        timestamp,
    );
    dbg!(db.clone());

    assert_eq!(
        db.get("key1".to_string(), "field1".to_string()),
        Some("value1".to_string())
    );

    now = SystemTime::now();
    timestamp = now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    db.set_at(
        "key2".to_string(),
        "field1".to_string(),
        "value1".to_string(),
        timestamp,
    );
    dbg!(db.clone());

    assert_eq!(
        db.get("key2".to_string(), "field1".to_string()),
        Some("value1".to_string())
    );
}

#[test]
fn test_inmem_db_ttl() {
    let mut db = InMemDb::new();

    // ttl 2 seconds
    db.set_ttl(
        "key1".to_string(),
        "field1".to_string(),
        "value1".to_string(),
        2,
    );
    assert_eq!(
        db.get("key1".to_string(), "field1".to_string()),
        Some("value1".to_string())
    );
    assert_eq!(
        db.scan("key1".to_string(), "field1".to_string()),
        vec!["field1(value1)".to_string()]
    );
    assert_eq!(
        db.scan_with_filter("key1".to_string(), "f".to_string()),
        vec!["field1(value1)".to_string(),]
    );

    thread::sleep(Duration::from_secs(3));

    assert_eq!(db.get("key1".to_string(), "field1".to_string()), None);
    assert_eq!(
        db.scan("key1".to_string(), "field1".to_string()),
        Vec::<String>::new(),
    );
    assert_eq!(
        db.scan_with_filter("key1".to_string(), "f".to_string()),
        Vec::<String>::new()
    );
}
