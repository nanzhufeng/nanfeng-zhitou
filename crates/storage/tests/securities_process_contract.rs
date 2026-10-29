#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_storage::{
    credentials::{KeyId, KeyRepository, WindowsKeyStore},
    vault::EncryptedDatabase,
};
use std::{
    os::windows::process::CommandExt,
    process::{Command, Output},
};
#[path = "../test-support/cash_recovery_fixture.rs"]
mod fixture;
struct Fixture {
    dir: tempfile::TempDir,
    id: KeyId,
    keys: WindowsKeyStore,
}
impl Fixture {
    fn new() -> Self {
        let f = Self {
            dir: tempfile::tempdir().unwrap(),
            id: KeyId::generate().unwrap(),
            keys: WindowsKeyStore::new().unwrap(),
        };
        let key = f.keys.create_random(&f.id).unwrap();
        let mut db =
            EncryptedDatabase::create(&f.dir.path().join("identity.db"), Some(&key)).unwrap();
        fixture::populate(&mut db);
        f
    }
    fn run(&self, mode: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_securities-process-probe"))
            .arg(mode)
            .arg(self.dir.path().join("identity.db"))
            .arg(self.id.to_string())
            .creation_flags(0x08000000)
            .output()
            .unwrap()
    }
    fn read(&self) -> serde_json::Value {
        let out = self.run("read");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.keys
            .remove(&self.id)
            .expect("remove only this random test credential")
    }
}
#[test]
fn listing_seal_and_manual_decisions_rollback_or_survive_independent_process_exit() {
    let f = Fixture::new();
    let before = f.read();
    assert_eq!(before["audit"]["audit_version"], 5);
    assert_eq!(f.run("before").status.code(), Some(71));
    assert_eq!(f.read(), before);
    assert_eq!(f.run("after").status.code(), Some(72));
    let committed = f.read();
    assert_eq!(committed["audit"]["listing_versions"], 3);
    assert_ne!(
        committed["audit"]["facts_sha256"],
        before["audit"]["facts_sha256"]
    );
    assert!(f.run("retry").status.success());
    assert_eq!(f.read(), committed);
    assert_eq!(f.run("review-before").status.code(), Some(74));
    assert_eq!(f.read(), committed);
    assert_eq!(f.run("review-after").status.code(), Some(73));
    let reviewed = f.read();
    assert_eq!(reviewed["audit"]["mapping_versions"], 3);
    assert_eq!(
        reviewed["identity"]["mapping_versions"][2]["state"],
        "revoked"
    );
    assert_eq!(
        reviewed["identity"]["instruments"],
        before["identity"]["instruments"]
    );
    assert_ne!(
        reviewed["audit"]["facts_sha256"],
        committed["audit"]["facts_sha256"]
    );
}
