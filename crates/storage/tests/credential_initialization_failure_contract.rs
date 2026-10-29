//! Faults are synthetic and memory-only: never call the OS credential store.
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    identity_workspace::IdentityCache,
    vault::DatabaseKey,
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct FaultKeys(Mutex<(bool, Option<String>)>);
impl KeyRepository for FaultKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut state = self.0.lock().unwrap();
        if state.0 {
            return Err(CredentialError::ResourceUnavailable);
        }
        if state.1.is_some() {
            return Err(CredentialError::AlreadyExists);
        }
        state.1 = Some(id.to_string());
        Ok(DatabaseKey::from_bytes([73; 32]))
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        match self.0.lock().unwrap().1.as_deref() {
            Some(existing) if existing == id.to_string() => Ok(DatabaseKey::from_bytes([73; 32])),
            _ => Err(CredentialError::Missing),
        }
    }
}

#[test]
fn identity_cache_failure_preserves_the_same_key_id_and_resumes_without_a_false_success() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("sessions");
    let keys = Arc::new(FaultKeys::default());
    keys.0.lock().unwrap().0 = true;
    for attempt in 0..2 {
        let result = IdentityCache::open(&root, keys.clone());
        let error = match result { Err(error) => error, Ok(_) => panic!("failed write cannot open a cache") };
        assert_eq!(error, CredentialError::ResourceUnavailable.to_string());
        assert!(!root.join("initialized.json").exists());
        assert_eq!(std::fs::read_dir(root.join("heads")).unwrap().count(), 0);
        assert!(!std::fs::read_dir(&root).unwrap().any(|entry| {
            entry.unwrap().path().extension().is_some_and(|ext| ext == "db")
        }));
        let record = std::fs::read(root.join("initializing.json")).unwrap();
        if attempt == 0 { std::fs::write(parent.path().join("before.json"), &record).unwrap(); }
        else { assert_eq!(record, std::fs::read(parent.path().join("before.json")).unwrap()); }
    }
    let before = std::fs::read(root.join("initializing.json")).unwrap();
    let head: serde_json::Value = serde_json::from_slice(&before).unwrap();
    keys.0.lock().unwrap().0 = false;
    let mut cache = IdentityCache::open(&root, keys.clone()).expect("same directory can resume when storage recovers");
    assert!(cache.profiles().unwrap().is_empty());
    assert_eq!(keys.0.lock().unwrap().1.as_deref(), head["key_id"].as_str());
    assert!(root.join("initialized.json").exists());
    drop(cache);
    let mut reopened = IdentityCache::open(&root, keys).expect("same key must remain usable");
    assert!(reopened.profiles().unwrap().is_empty());
    assert_eq!(std::fs::read(root.join("initializing.json")).unwrap(), before);
}
