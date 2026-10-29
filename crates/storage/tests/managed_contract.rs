use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    managed::{ManagedVault, ManagedVaultError},
    vault::DatabaseKey,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct FixtureKeys(Mutex<HashMap<String, u8>>);

impl KeyRepository for FixtureKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut slots = self.0.lock().unwrap();
        if slots.contains_key(&id.to_string()) {
            return Err(CredentialError::AlreadyExists);
        }
        // Deterministic synthetic keys only; never used by a runtime adapter.
        let seed = u8::try_from(slots.len() + 61).unwrap();
        slots.insert(id.to_string(), seed);
        Ok(DatabaseKey::from_bytes([seed; 32]))
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.0
            .lock()
            .unwrap()
            .get(&id.to_string())
            .map(|seed| DatabaseKey::from_bytes([*seed; 32]))
            .ok_or(CredentialError::Missing)
    }
}

#[derive(Default)]
struct SwitchableKeys {
    inner: FixtureKeys,
    deny_load: AtomicBool,
}
impl KeyRepository for SwitchableKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.inner.create_random(id)
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        if self.deny_load.load(Ordering::SeqCst) {
            Err(CredentialError::Unavailable)
        } else {
            self.inner.load(id)
        }
    }
}

#[test]
fn a_failed_key_readback_keeps_the_previous_generation_active() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("managed");
    let keys = Arc::new(SwitchableKeys::default());
    let mut vault = ManagedVault::create(&root, keys.clone()).unwrap();
    vault
        .database()
        .write(|tx| {
            tx.execute_batch(
                "CREATE TABLE sample(value TEXT); INSERT INTO sample VALUES ('recover-me');",
            )
        })
        .unwrap();
    keys.deny_load.store(true, Ordering::SeqCst);
    assert!(vault.rotate_key().is_err());
    assert_eq!(vault.revision(), 1);
    drop(vault);
    keys.deny_load.store(false, Ordering::SeqCst);
    let mut reopened = ManagedVault::open(&root, keys).unwrap();
    assert_eq!(reopened.revision(), 1);
    let value: String = reopened
        .database()
        .read(|conn| conn.query_row("SELECT value FROM sample", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(value, "recover-me");
    reopened.rotate_key().unwrap();
    assert_eq!(reopened.revision(), 2);
}

#[test]
fn an_interrupted_initialization_can_resume_using_its_existing_key_and_database() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("managed");
    let keys = Arc::new(SwitchableKeys::default());
    keys.deny_load.store(true, Ordering::SeqCst);
    assert!(ManagedVault::create(&root, keys.clone()).is_err());
    keys.deny_load.store(false, Ordering::SeqCst);
    let recovered = ManagedVault::open(&root, keys).expect("resume the prepared generation");
    assert_eq!(recovered.revision(), 1);
}

#[test]
fn reopening_restores_the_same_vault_and_prevents_a_second_owner() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("managed");
    let keys = Arc::new(FixtureKeys::default());
    let mut vault = ManagedVault::create(&root, keys.clone()).unwrap();
    vault
        .database()
        .write(|tx| {
            tx.execute_batch(
                "CREATE TABLE sample(value TEXT); INSERT INTO sample VALUES ('211.75');",
            )
        })
        .unwrap();
    assert!(matches!(
        ManagedVault::open(&root, keys.clone()),
        Err(ManagedVaultError::InUse)
    ));
    drop(vault);
    let mut reopened = ManagedVault::open(&root, keys).unwrap();
    let value: String = reopened
        .database()
        .read(|conn| conn.query_row("SELECT value FROM sample", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(value, "211.75");
}

#[test]
fn rotation_publishes_a_verified_generation_and_reopen_uses_it() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("managed");
    let keys = Arc::new(FixtureKeys::default());
    let mut vault = ManagedVault::create(&root, keys.clone()).unwrap();
    vault
        .database()
        .write(|tx| {
            tx.execute_batch(
                "CREATE TABLE sample(value TEXT); INSERT INTO sample VALUES ('321.09');",
            )
        })
        .unwrap();
    vault.rotate_key().unwrap();
    assert_eq!(vault.revision(), 2);
    drop(vault);
    let mut reopened = ManagedVault::open(&root, keys).unwrap();
    assert_eq!(reopened.revision(), 2);
    let value: String = reopened
        .database()
        .read(|conn| conn.query_row("SELECT value FROM sample", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(value, "321.09");
}

#[test]
fn a_missing_key_is_not_replaced_and_a_damaged_latest_head_is_not_skipped() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("managed");
    let keys = Arc::new(FixtureKeys::default());
    let mut vault = ManagedVault::create(&root, keys.clone()).unwrap();
    vault.rotate_key().unwrap();
    drop(vault);
    let empty = Arc::new(FixtureKeys::default());
    assert!(ManagedVault::open(&root, empty.clone()).is_err());
    assert!(empty.0.lock().unwrap().is_empty());
    let latest = root.join("heads/00000000000000000002.json");
    let original = std::fs::read(&latest).unwrap();
    std::fs::write(&latest, b"incomplete-record").unwrap();
    assert!(matches!(
        ManagedVault::open(&root, keys.clone()),
        Err(ManagedVaultError::InvalidHead)
    ));
    let mut head: serde_json::Value = serde_json::from_slice(&original).unwrap();
    head["key_id"] = serde_json::Value::String("../outside".into());
    std::fs::write(&latest, serde_json::to_vec(&head).unwrap()).unwrap();
    assert!(matches!(
        ManagedVault::open(&root, keys.clone()),
        Err(ManagedVaultError::InvalidHead)
    ));
    std::fs::write(&latest, original).unwrap();
    assert_eq!(ManagedVault::open(&root, keys).unwrap().revision(), 2);
}

#[test]
fn lost_publication_records_do_not_reinitialize_or_revert_a_rotated_vault() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("managed");
    let keys = Arc::new(FixtureKeys::default());
    let mut vault = ManagedVault::create(&root, keys.clone()).unwrap();
    vault.rotate_key().unwrap();
    drop(vault);
    // Simulate missing records and newest data only within the owned fixture.
    let latest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join("heads/00000000000000000002.json")).unwrap(),
    )
    .unwrap();
    std::fs::remove_file(root.join(format!("data-{}.db", latest["key_id"].as_str().unwrap())))
        .unwrap();
    std::fs::remove_file(root.join("heads/00000000000000000001.json")).unwrap();
    std::fs::remove_file(root.join("heads/00000000000000000002.json")).unwrap();
    assert!(matches!(
        ManagedVault::open(&root, keys),
        Err(ManagedVaultError::InvalidHead)
    ));
    assert_eq!(std::fs::read_dir(root.join("heads")).unwrap().count(), 0);
}
