use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase, Migration};

#[test]
fn a_live_backup_restores_to_a_new_vault_with_an_independent_key() {
    let dir = tempfile::tempdir().unwrap();
    let source_path = dir.path().join("source.db");
    let backup_path = dir.path().join("备份 ' sample.db");
    let restored_path = dir.path().join("restored.db");
    let key = DatabaseKey::from_bytes([41; 32]);
    let backup_key = DatabaseKey::from_bytes([42; 32]);
    let restore_key = DatabaseKey::from_bytes([43; 32]);
    let mut source = EncryptedDatabase::create(&source_path, Some(&key)).unwrap();
    let migrations = [Migration {
        version: 1,
        name: "sample",
        sql: "CREATE TABLE sample(amount TEXT NOT NULL, note TEXT); INSERT INTO sample VALUES ('9007199254740993.12345678','private-backup-marker');",
    }];
    source.migrate(&migrations).unwrap();
    source.backup_to(&backup_path, &backup_key).unwrap();
    // A later source edit must not change the captured snapshot.
    source
        .write(|tx| tx.execute("UPDATE sample SET amount='1'", []))
        .unwrap();
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    assert!(!backup_bytes.starts_with(b"SQLite format 3"));
    assert!(
        !backup_bytes
            .windows(b"private-backup-marker".len())
            .any(|bytes| bytes == b"private-backup-marker")
    );
    assert!(EncryptedDatabase::open(&backup_path, Some(&key)).is_err());
    let mut restored =
        EncryptedDatabase::restore_to_new(&backup_path, &backup_key, &restored_path, &restore_key)
            .unwrap();
    restored.migrate(&migrations).unwrap();
    let amount: String = restored
        .read(|conn| conn.query_row("SELECT amount FROM sample", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(amount, "9007199254740993.12345678");
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
    drop(restored);
    assert!(EncryptedDatabase::open(&restored_path, Some(&backup_key)).is_err());
    assert!(EncryptedDatabase::open(&restored_path, Some(&restore_key)).is_ok());
}

#[test]
fn invalid_backup_or_existing_destination_never_replaces_user_files() {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::from_bytes([44; 32]);
    let backup_key = DatabaseKey::from_bytes([45; 32]);
    let source_path = dir.path().join("source.db");
    let backup_path = dir.path().join("snapshot.db");
    let existing = dir.path().join("keep.txt");
    let rejected_destination = dir.path().join("must-not-appear.db");
    std::fs::write(&existing, b"user-file-to-preserve").unwrap();
    let mut source = EncryptedDatabase::create(&source_path, Some(&key)).unwrap();
    source.backup_to(&backup_path, &backup_key).unwrap();
    assert!(source.backup_to(&existing, &backup_key).is_err());
    assert!(EncryptedDatabase::restore_to_new(&backup_path, &backup_key, &existing, &key).is_err());
    assert_eq!(std::fs::read(&existing).unwrap(), b"user-file-to-preserve");
    assert!(
        EncryptedDatabase::restore_to_new(&backup_path, &key, &rejected_destination, &key).is_err()
    );
    assert!(!rejected_destination.exists());
    let mut corrupt = std::fs::read(&backup_path).unwrap();
    corrupt[100] ^= 1;
    std::fs::write(&backup_path, &corrupt).unwrap();
    assert!(
        EncryptedDatabase::restore_to_new(&backup_path, &backup_key, &rejected_destination, &key)
            .is_err()
    );
    assert!(!rejected_destination.exists());
    assert_eq!(std::fs::read(&backup_path).unwrap(), corrupt);
    assert!(std::fs::read_dir(dir.path()).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".nf-backup-")
    }));
}
