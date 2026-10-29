use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase};

#[test]
fn changing_the_database_key_preserves_values_and_the_prior_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let backup = dir.path().join("before-rotation.db");
    let old_key = DatabaseKey::from_bytes([51; 32]);
    let new_key = DatabaseKey::from_bytes([52; 32]);
    let recovery_key = DatabaseKey::from_bytes([53; 32]);
    let mut database = EncryptedDatabase::create(&path, Some(&old_key)).unwrap();
    database.write(|tx| tx.execute_batch("CREATE TABLE sample(value TEXT); INSERT INTO sample VALUES ('preserve-this-value');")).unwrap();
    database.backup_to(&backup, &recovery_key).unwrap();
    database.rotate_key(&new_key).unwrap();
    drop(database);
    assert!(EncryptedDatabase::open(&path, Some(&old_key)).is_err());
    let current = EncryptedDatabase::open(&path, Some(&new_key)).unwrap();
    let saved = EncryptedDatabase::open(&backup, Some(&recovery_key)).unwrap();
    for vault in [current, saved] {
        let value: String = vault
            .read(|conn| conn.query_row("SELECT value FROM sample", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(value, "preserve-this-value");
    }
}
