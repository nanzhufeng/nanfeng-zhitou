use nanfeng_core::auth::AuthenticatedSession;
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    identity_workspace::{ADAPTER, Profile},
    vault::DatabaseKey,
};
use std::{collections::HashMap, sync::Mutex};
#[derive(Default)]
pub(crate) struct TestKeys(pub(crate) Mutex<HashMap<String, [u8; 32]>>);
impl KeyRepository for TestKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut all = self.0.lock().unwrap();
        if all.contains_key(&id.to_string()) {
            return Err(CredentialError::AlreadyExists);
        }
        let mut b = [0; 32];
        getrandom::fill(&mut b).unwrap();
        all.insert(id.to_string(), b);
        Ok(DatabaseKey::from_bytes(b))
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.0
            .lock()
            .unwrap()
            .get(&id.to_string())
            .copied()
            .map(DatabaseKey::from_bytes)
            .ok_or(CredentialError::Missing)
    }
}
pub(crate) fn profile(id: &str) -> Profile {
    Profile {
        authority: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        user_id: id.into(),
        username: id.into(),
        email: "fixture@example.test".into(),
        device_id: "dddddddddddddddddddddddddddddddd".into(),
        device_label: "test".into(),
        verified_ms: 100,
        expires_ms: 200,
    }
}
// Only these storage contracts constructs a session fixture. Runtime verifies Better Auth over HTTP.
pub(crate) fn session(p: &Profile) -> AuthenticatedSession {
    AuthenticatedSession::new(
        p.user_id.clone(),
        ADAPTER.into(),
        p.device_id.clone(),
        p.verified_ms,
    )
    .unwrap()
}
