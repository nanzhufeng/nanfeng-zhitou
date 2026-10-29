#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_core::auth::OwnerIdentity;
use nanfeng_storage::{
    credentials::{KeyId, KeyRepository, WindowsKeyStore},
    identity_access::{self, register_owner_identity},
    vault::{EncryptedDatabase, Migration},
};
use std::{
    os::windows::process::CommandExt,
    process::{Command, Output},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

struct Fixture {
    dir: tempfile::TempDir,
    key_id: KeyId,
    keys: WindowsKeyStore,
    principal: String,
}
impl Fixture {
    fn new() -> Self {
        let value = Self {
            dir: tempfile::tempdir().unwrap(),
            key_id: KeyId::generate().unwrap(),
            keys: WindowsKeyStore::new().unwrap(),
            principal: id(2),
        };
        let key = value.keys.create_random(&value.key_id).unwrap();
        let mut db =
            EncryptedDatabase::create(&value.dir.path().join("identity.db"), Some(&key)).unwrap();
        db.migrate(&[Migration {
            version: 1,
            name: "identity_access",
            sql: identity_access::SCHEMA,
        }])
        .unwrap();
        register_owner_identity(
            &mut db,
            &OwnerIdentity::register(id(1), value.principal.clone(), "synthetic-test".into(), 100)
                .unwrap(),
        )
        .unwrap();
        value
    }
    fn run(&self, mode: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_identity-access-process-probe"))
            .arg(mode)
            .arg(self.dir.path().join("identity.db"))
            .arg(self.key_id.to_string())
            .arg(&self.principal)
            .creation_flags(0x08000000)
            .output()
            .unwrap()
    }
    fn read(&self) -> serde_json::Value {
        let output = self.run("read");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.keys
            .remove(&self.key_id)
            .expect("remove only this random test credential")
    }
}

#[test]
fn uncommitted_revocation_rolls_back_and_committed_revocation_survives_an_independent_process() {
    let fixture = Fixture::new();
    let before = fixture.read();
    assert_eq!(before["state"], "active");
    assert_eq!(fixture.run("before").status.code(), Some(91));
    assert_eq!(fixture.read(), before);
    assert_eq!(fixture.run("after").status.code(), Some(92));
    let after = fixture.read();
    assert_eq!(after["state"], "revoked");
    assert_eq!(after["audit"]["access_records"], 2);
    assert_ne!(
        before["audit"]["facts_sha256"],
        after["audit"]["facts_sha256"]
    );
}
