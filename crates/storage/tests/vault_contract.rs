use nanfeng_core::decimal::DecimalValue;
use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase};
use std::fs;

#[test]
fn an_encrypted_sample_survives_close_and_reopen_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.db");
    let key = DatabaseKey::from_bytes([19; 32]);
    let amount: DecimalValue = "9007199254740993.12345678".parse().unwrap();
    let mut database =
        EncryptedDatabase::create(&path, Some(&key)).expect("create encrypted database");
    database
        .write(|tx| {
            tx.execute_batch("CREATE TABLE sample (value TEXT NOT NULL, note TEXT NOT NULL)")?;
            tx.execute(
                "INSERT INTO sample VALUES (?1, ?2)",
                [amount.to_string(), "private-evidence-fixture".to_owned()],
            )?;
            Ok(())
        })
        .unwrap();
    drop(database);
    let database = EncryptedDatabase::open(&path, Some(&key)).expect("reopen with correct key");
    let restored: String = database
        .read(|conn| conn.query_row("SELECT value FROM sample", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(restored, "9007199254740993.12345678");
    drop(database);
    let bytes = fs::read(&path).unwrap();
    assert!(!bytes.starts_with(b"SQLite format 3"));
    assert!(
        !bytes
            .windows(b"private-evidence-fixture".len())
            .any(|x| x == b"private-evidence-fixture")
    );
}

#[test]
fn missing_or_wrong_keys_never_create_or_replace_a_vault() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("protected.db");
    assert!(EncryptedDatabase::create(&path, None).is_err());
    assert!(!path.exists());
    let key = DatabaseKey::from_bytes([21; 32]);
    drop(EncryptedDatabase::create(&path, Some(&key)).unwrap());
    let original = fs::read(&path).unwrap();
    assert!(EncryptedDatabase::open(&path, None).is_err());
    assert!(EncryptedDatabase::open(&path, Some(&DatabaseKey::from_bytes([22; 32]))).is_err());
    assert!(EncryptedDatabase::create(&path, Some(&key)).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(EncryptedDatabase::open(&path, Some(&key)).is_ok());
}

#[test]
fn a_plaintext_database_is_rejected_without_modification() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("foreign.db");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE foreign_data(value TEXT); INSERT INTO foreign_data VALUES ('retain-me');",
        )
        .unwrap();
    drop(connection);
    let original = fs::read(&path).unwrap();
    let key = DatabaseKey::from_bytes([23; 32]);
    assert!(EncryptedDatabase::open(&path, Some(&key)).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn a_failed_write_rolls_back_the_entire_operation() {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::from_bytes([24; 32]);
    let mut database =
        EncryptedDatabase::create(&dir.path().join("rollback.db"), Some(&key)).unwrap();
    database
        .write(|tx| {
            tx.execute_batch("CREATE TABLE accounts (id INTEGER PRIMARY KEY, amount TEXT NOT NULL)")
        })
        .unwrap();
    assert!(
        database
            .write(|tx| {
                tx.execute("INSERT INTO accounts VALUES (1, '200.50')", [])?;
                tx.execute("INSERT INTO accounts VALUES (1, '300.75')", [])?;
                Ok(())
            })
            .is_err()
    );
    let count: i64 = database
        .read(|conn| conn.query_row("SELECT count(*) FROM accounts", [], |row| row.get(0)))
        .unwrap();
    assert_eq!(count, 0);
}
