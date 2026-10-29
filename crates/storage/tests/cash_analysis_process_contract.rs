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
            EncryptedDatabase::create(&f.dir.path().join("analysis.db"), Some(&key)).unwrap();
        fixture::populate(&mut db);
        f
    }
    fn run(&self, mode: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cash-analysis-process-probe"))
            .arg(mode)
            .arg(self.dir.path().join("analysis.db"))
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
fn calculation_input_and_references_rollback_before_seal_and_survive_commit_exit() {
    let f = Fixture::new();
    let before = f.read();
    assert_eq!(before["audit"]["cash_analyses"], 1);
    assert_eq!(f.run("before").status.code(), Some(81));
    assert_eq!(f.read(), before);
    assert_eq!(f.run("after").status.code(), Some(82));
    let after = f.read();
    assert_eq!(after["audit"]["cash_analyses"], 2);
    assert_eq!(after["original"], before["original"]);
    assert_ne!(
        after["audit"]["facts_sha256"],
        before["audit"]["facts_sha256"]
    );
    assert!(f.run("retry").status.success());
    assert_eq!(f.read(), after);
}
