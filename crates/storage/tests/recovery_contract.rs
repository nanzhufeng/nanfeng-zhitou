use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    managed::ManagedVault,
    recovery::{BackupPolicy, RecoveryCode, VerifiedBackup},
    vault::{DatabaseKey, EncryptedDatabase, Migration, VaultError},
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Default)]
struct Keys {
    slots: Mutex<HashMap<String, [u8; 32]>>,
    deny_load: AtomicBool,
}
impl KeyRepository for Keys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut slots = self.slots.lock().unwrap();
        let mut key = [0; 32];
        getrandom::fill(&mut key).unwrap();
        assert!(slots.insert(id.to_string(), key).is_none());
        Ok(DatabaseKey::from_bytes(key))
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        if self.deny_load.load(Ordering::SeqCst) {
            return Err(CredentialError::Unavailable);
        }
        self.slots
            .lock()
            .unwrap()
            .get(&id.to_string())
            .copied()
            .map(DatabaseKey::from_bytes)
            .ok_or(CredentialError::Missing)
    }
}

fn catalog() -> [Migration<'static>; 1] {
    [Migration {
        version: 1,
        name: "recovery_sample",
        sql: "CREATE TABLE recovery_sample(amount TEXT NOT NULL, raw BLOB NOT NULL); INSERT INTO recovery_sample VALUES ('9007199254740993.12345678', X'00FF1080');",
    }]
}
fn policy<'a, 'b>(catalog: &'a [Migration<'b>]) -> BackupPolicy<'a, 'b> {
    BackupPolicy {
        data_version: 1,
        algorithm_version: 1,
        catalog,
    }
}
fn verify(db: &EncryptedDatabase) -> Result<(), VaultError> {
    let sample: (String, Vec<u8>) = db.read(|c| {
        c.query_row("SELECT amount, raw FROM recovery_sample", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
    })?;
    if sample != ("9007199254740993.12345678".into(), vec![0, 255, 16, 128]) {
        return Err(VaultError::InvalidVault);
    }
    Ok(())
}
fn files(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut result = vec![];
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            result.extend(files(&path).into_iter().map(|(p, b)| {
                (
                    format!("{}/{p}", path.file_name().unwrap().to_string_lossy()),
                    b,
                )
            }));
        } else {
            result.push((
                path.file_name().unwrap().to_string_lossy().into(),
                std::fs::read(path).unwrap(),
            ));
        }
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}

#[test]
fn portable_recovery_survives_lost_platform_keys_and_preserves_old_generations() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("source");
    let package = dir.path().join("可移交备份.nfzbackup");
    let keys = Arc::new(Keys::default());
    let catalog = catalog();
    let mut source = ManagedVault::create(&root, keys.clone()).unwrap();
    source.database().migrate(&catalog).unwrap();
    source.rotate_key().unwrap();
    let (manifest, code) = source
        .create_recovery_backup(&package, &policy(&catalog))
        .unwrap();
    assert_eq!(manifest.source_revision, 2);
    assert_eq!(manifest.schema_version, 1);
    source
        .database()
        .write(|tx| tx.execute("UPDATE recovery_sample SET amount='7'", []))
        .unwrap();
    drop(source);
    let old = files(&root);
    assert_eq!(old.iter().filter(|(p, _)| p.ends_with(".db")).count(), 2);
    keys.slots.lock().unwrap().clear();
    assert!(ManagedVault::open(&root, keys).is_err());
    let text = code.expose();
    let code = RecoveryCode::parse(&text).unwrap();
    let package_bytes = std::fs::read(&package).unwrap();
    assert!(
        !package_bytes
            .windows(b"9007199254740993.12345678".len())
            .any(|b| b == b"9007199254740993.12345678")
    );
    let verified = VerifiedBackup::open(&package, &code, &policy(&catalog)).unwrap();
    assert_eq!(verified.manifest(), &manifest);
    let new_keys = Arc::new(Keys::default());
    let destination = dir.path().join("restored");
    let mut restored = verified
        .restore_to_new(&destination, new_keys.clone(), verify)
        .unwrap();
    assert_eq!(restored.revision(), 1);
    verify(restored.database()).unwrap();
    drop(restored);
    verify(
        ManagedVault::open(&destination, new_keys)
            .unwrap()
            .database(),
    )
    .unwrap();
    assert_eq!(files(&root), old);
    assert_eq!(std::fs::read(&package).unwrap(), package_bytes);
}

#[test]
fn malformed_code_wrong_package_damage_and_unsupported_versions_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = catalog();
    let mut source =
        ManagedVault::create(&dir.path().join("source"), Arc::new(Keys::default())).unwrap();
    source.database().migrate(&catalog).unwrap();
    let package = dir.path().join("backup");
    let (_, code) = source
        .create_recovery_backup(&package, &policy(&catalog))
        .unwrap();
    let (_, other) = source
        .create_recovery_backup(&dir.path().join("other"), &policy(&catalog))
        .unwrap();
    assert!(VerifiedBackup::open(&package, &other, &policy(&catalog)).is_err());
    assert!(RecoveryCode::parse("NFZR1-bad").is_err());
    let mut typo = code.expose();
    typo.replace_range(10..11, "!");
    assert!(RecoveryCode::parse(&typo).is_err());
    let original = std::fs::read(&package).unwrap();
    for offset in [0, 9, 20, original.len() - 1] {
        let mut damaged = original.clone();
        damaged[offset] ^= 1;
        let path = dir.path().join(format!("damaged-{offset}"));
        std::fs::write(&path, &damaged).unwrap();
        assert!(VerifiedBackup::open(&path, &code, &policy(&catalog)).is_err());
        assert_eq!(std::fs::read(path).unwrap(), damaged);
    }
    for bytes in [&original[..8], &original[..original.len() - 1]] {
        let path = dir.path().join(format!("truncated-{}", bytes.len()));
        std::fs::write(&path, bytes).unwrap();
        assert!(VerifiedBackup::open(&path, &code, &policy(&catalog)).is_err());
    }
    let mut future = policy(&catalog);
    future.data_version = 2;
    assert!(VerifiedBackup::open(&package, &code, &future).is_err());
    let changed = [Migration {
        version: 1,
        name: "recovery_sample",
        sql: "CREATE TABLE different(value TEXT);",
    }];
    assert!(VerifiedBackup::open(&package, &code, &policy(&changed)).is_err());
    assert_eq!(std::fs::read(&package).unwrap(), original);
}

#[test]
fn existing_targets_and_readback_or_domain_failure_never_publish_or_replace() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = catalog();
    let keys = Arc::new(Keys::default());
    let root = dir.path().join("source");
    let mut source = ManagedVault::create(&root, keys.clone()).unwrap();
    source.database().migrate(&catalog).unwrap();
    let package = dir.path().join("backup");
    let (_, code) = source
        .create_recovery_backup(&package, &policy(&catalog))
        .unwrap();
    let package_bytes = std::fs::read(&package).unwrap();
    assert!(
        source
            .create_recovery_backup(&package, &policy(&catalog))
            .is_err()
    );
    drop(source);
    let before = files(&root);
    let backup = || VerifiedBackup::open(&package, &code, &policy(&catalog)).unwrap();
    assert!(
        backup()
            .restore_to_new(&root, keys.clone(), verify)
            .is_err()
    );
    assert_eq!(files(&root), before);
    let empty = dir.path().join("existing-empty");
    std::fs::create_dir(&empty).unwrap();
    assert!(
        backup()
            .restore_to_new(&empty, keys.clone(), verify)
            .is_err()
    );
    assert_eq!(std::fs::read_dir(empty).unwrap().count(), 0);
    for fail_keys in [false, true] {
        let destination = dir.path().join(format!("failed-{fail_keys}"));
        let keys = Arc::new(Keys::default());
        keys.deny_load.store(fail_keys, Ordering::SeqCst);
        let result = backup().restore_to_new(&destination, keys.clone(), |db| {
            verify(db)?;
            if fail_keys {
                Ok(())
            } else {
                Err(VaultError::InvalidVault)
            }
        });
        assert!(result.is_err());
        assert_eq!(
            std::fs::read_dir(destination.join("heads"))
                .unwrap()
                .count(),
            0
        );
        keys.deny_load.store(false, Ordering::SeqCst);
        assert!(ManagedVault::open(&destination, keys).is_err());
    }
    assert_eq!(files(&root), before);
    assert_eq!(std::fs::read(&package).unwrap(), package_bytes);
}

fn rebind_fixture_code(code: &RecoveryCode, package: &[u8]) -> RecoveryCode {
    // Only this synthetic fault fixture possesses the recovery material. Rebind
    // the public digest to reach inner format/source checks instead of stopping
    // at the outer hash. No code or secret is printed or persisted.
    let mut text = code.expose();
    text.replace_range(104..168, &format!("{:x}", Sha256::digest(package)));
    let checksum = format!("{:x}", Sha256::digest(&text.as_bytes()[..168]));
    text.replace_range(169..177, &checksum[..8]);
    RecoveryCode::parse(&text).unwrap()
}

#[test]
fn matching_outer_digest_does_not_bypass_format_source_schema_or_cipher_checks() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = catalog();
    let mut source =
        ManagedVault::create(&dir.path().join("source"), Arc::new(Keys::default())).unwrap();
    source.database().migrate(&catalog).unwrap();
    let package = dir.path().join("backup");
    let (_, code) = source
        .create_recovery_backup(&package, &policy(&catalog))
        .unwrap();
    let original = std::fs::read(&package).unwrap();
    let size = u32::from_le_bytes(original[8..12].try_into().unwrap()) as usize;
    let manifest: serde_json::Value = serde_json::from_slice(&original[12..12 + size]).unwrap();
    let cases = [
        ("format_version", serde_json::json!(9)),
        (
            "source_vault_id",
            serde_json::json!("00000000000000000000000000000000"),
        ),
        ("source_revision", serde_json::json!(9)),
        ("schema_sha256", serde_json::json!("0".repeat(64))),
        ("schema_version", serde_json::json!(9)),
        ("encryption_profile", serde_json::json!("unsupported")),
        ("encrypted_bytes", serde_json::json!(u64::MAX)),
        ("encrypted_sha256", serde_json::json!("0".repeat(64))),
        ("created_at_ms", serde_json::json!(0)),
        (
            "../outside",
            serde_json::json!("unrecognized manifest field"),
        ),
    ];
    for (index, (field, value)) in cases.into_iter().enumerate() {
        let mut changed = manifest.clone();
        changed[field] = value;
        let encoded = serde_json::to_vec(&changed).unwrap();
        let mut bytes = b"NFZBKP01".to_vec();
        bytes.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&encoded);
        bytes.extend_from_slice(&original[12 + size..]);
        let path = dir.path().join(format!("altered-{index}"));
        std::fs::write(&path, &bytes).unwrap();
        assert!(
            VerifiedBackup::open(
                &path,
                &rebind_fixture_code(&code, &bytes),
                &policy(&catalog)
            )
            .is_err()
        );
    }
    let mut excessive = original.clone();
    excessive[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    let path = dir.path().join("excessive-header");
    std::fs::write(&path, &excessive).unwrap();
    assert!(
        VerifiedBackup::open(
            &path,
            &rebind_fixture_code(&code, &excessive),
            &policy(&catalog)
        )
        .is_err()
    );
    let mut wrong_key = code.expose();
    wrong_key.replace_range(39..103, &"0".repeat(64));
    let checksum = format!("{:x}", Sha256::digest(&wrong_key.as_bytes()[..168]));
    wrong_key.replace_range(169..177, &checksum[..8]);
    assert!(
        VerifiedBackup::open(
            &package,
            &RecoveryCode::parse(&wrong_key).unwrap(),
            &policy(&catalog)
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&package).unwrap(), original);
}

#[test]
fn backup_refuses_broken_relations_and_restore_never_applies_missing_migrations() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = catalog();
    let mut source =
        ManagedVault::create(&dir.path().join("source"), Arc::new(Keys::default())).unwrap();
    source.database().migrate(&catalog).unwrap();
    let path = dir.path().join("backup");
    let (_, code) = source
        .create_recovery_backup(&path, &policy(&catalog))
        .unwrap();
    let newer = [
        Migration {
            version: 1,
            name: catalog[0].name,
            sql: catalog[0].sql,
        },
        Migration {
            version: 2,
            name: "future",
            sql: "CREATE TABLE future_only(value TEXT);",
        },
    ];
    let backup = VerifiedBackup::open(&path, &code, &policy(&newer)).unwrap();
    assert_eq!(backup.manifest().schema_version, 1);
    backup
        .restore_to_new(
            &dir.path().join("restored"),
            Arc::new(Keys::default()),
            |db| {
                verify(db)?;
                let count: i64 = db.read(|c| {
                    c.query_row(
                        "SELECT count(*) FROM sqlite_schema WHERE name='future_only'",
                        [],
                        |r| r.get(0),
                    )
                })?;
                assert_eq!(count, 0);
                Ok(())
            },
        )
        .unwrap();
    assert!(VerifiedBackup::open(&path, &code, &policy(&[])).is_err());
    source.database().read(|c| c.execute_batch("PRAGMA foreign_keys=OFF; CREATE TABLE parent(id INTEGER PRIMARY KEY); CREATE TABLE child(id INTEGER REFERENCES parent(id)); INSERT INTO child VALUES(99);")).unwrap();
    let invalid = dir.path().join("invalid-relations");
    assert!(
        source
            .create_recovery_backup(&invalid, &policy(&catalog))
            .is_err()
    );
    assert!(!invalid.exists());
}
