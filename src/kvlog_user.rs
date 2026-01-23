use kvlog::{KVLog, KVStore};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn demo_wal_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before epoch")
        .as_nanos();
    path.push(format!("kvlog_demo_{nanos}.wal"));
    path
}

async fn kvlog_user() {
    let path = demo_wal_path();
    println!("wal path: {:?}", path);

    let log = KVLog::<String, String>::load(path.to_str().expect("wal path is not valid UTF-8"))
        .await
        .expect("load kv-log ok");

    let re_test1 = log.get("test1".to_string()).await.expect("test1 gets");
    assert!(re_test1.is_none());

    log.set_with_flush("test1".to_string(), "test1_value".to_string())
        .await
        .expect("set test1 ok");
    let re_test1 = log.get("test1".to_string()).await.expect("test1 gets");
    assert_eq!(re_test1.unwrap(), "test1_value".to_string());

    log.set_with_flush("delete_key".to_string(), "delete_key_value".to_string())
        .await
        .expect("set delete_key ok");
    let re_delete_key = log
        .get("delete_key".to_string())
        .await
        .expect("delete_key gets");
    assert_eq!(re_delete_key.unwrap(), "delete_key_value".to_string());

    // write_all to OS buffer and update memory HashMap so the latest k-v can be visible by get()
    log.set_without_flush("test1".to_string(), "test1_new_value".to_string())
        .await
        .expect("update test1 ok");
    log.set_without_flush("test2".to_string(), "test2_value".to_string())
        .await
        .expect("set test2 ok");
    log.set_without_flush("test3".to_string(), "test3_value".to_string())
        .await
        .expect("set test3 ok");
    let re_test1 = log.get("test1".to_string()).await.expect("test1 gets");
    assert_eq!(
        re_test1.unwrap(),
        "test1_new_value".to_string(),
        "test1 value should be test1_new_value now"
    );

    // this delete will flush all prior sets even if they are called by different threads
    // BUT set_without_flush operations are visible if you read the file.
    // shows in the log file ≠ definitely persisted to disk.
    log.delete_with_flush("delete_key1".to_string())
        .await
        .expect("delete delete_key1 ok");

    log.flush().await.expect("flush ok");

    let re_test1 = log.get("test1".to_string()).await.expect("test1 gets");
    assert_eq!(
        re_test1.unwrap(),
        "test1_new_value".to_string(),
        "test1 value should be test1_new_value now"
    );
}

#[tokio::test]
async fn test_kvlog_user() {
    kvlog_user().await;
}
