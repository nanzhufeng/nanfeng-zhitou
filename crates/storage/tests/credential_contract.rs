#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_storage::{
    credentials::{KeyId, WindowsKeyStore},
    vault::{DatabaseKey, EncryptedDatabase},
};

struct FixtureCredential(KeyId);
impl Drop for FixtureCredential {
    fn drop(&mut self) {
        if let Ok(store) = WindowsKeyStore::new() {
            let _ = store.remove(&self.0);
        }
    }
}

#[test]
fn an_app_owned_local_key_survives_adapter_recreation_without_exporting_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("credential-probe.db");
    let fixture = FixtureCredential(KeyId::generate().unwrap());
    let store = WindowsKeyStore::new().unwrap();
    assert!(store.load(&fixture.0).is_err());
    let key = DatabaseKey::generate().unwrap();
    drop(EncryptedDatabase::create(&path, Some(&key)).unwrap());
    store.create(&fixture.0, &key).unwrap();
    assert!(
        store
            .create(&fixture.0, &DatabaseKey::generate().unwrap())
            .is_err()
    );
    drop(store);
    drop(key);
    let recreated = WindowsKeyStore::new().unwrap();
    let restored_key = recreated.load(&fixture.0).unwrap();
    assert!(EncryptedDatabase::open(&path, Some(&restored_key)).is_ok());
    recreated.remove(&fixture.0).unwrap();
    assert!(recreated.load(&fixture.0).is_err());
}
