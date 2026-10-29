#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, WindowsKeyStore},
    events::{CashStoreAudit, audit_cash_store},
    managed::ManagedVault,
    recovery::{BackupPolicy, RecoveryCode},
};
use std::{
    io::Write,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Output, Stdio},
    sync::Arc,
};
#[path = "../test-support/cash_recovery_fixture.rs"]
mod fixture;
struct TestDir(tempfile::TempDir);
impl TestDir {
    fn path(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }
    fn keys(&self, root: &str) -> Vec<KeyId> {
        let mut ids = vec![];
        if let Ok(rows) = std::fs::read_dir(self.path(root)) {
            for row in rows.flatten() {
                let name = row.file_name();
                if let Some(id) = name
                    .to_str()
                    .and_then(|s| s.strip_prefix("data-"))
                    .and_then(|s| s.strip_suffix(".db"))
                {
                    ids.push(id.parse().unwrap())
                }
            }
        }
        if let Ok(bytes) = std::fs::read(self.path(root).join("restore-candidate.json")) {
            let record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            ids.push(record["key_id"].as_str().unwrap().parse().unwrap());
        }
        ids
    }
    fn clean(&self) {
        let store = WindowsKeyStore::new().unwrap();
        for root in ["source", "restored", "bad-target"] {
            for id in self.keys(root) {
                match store.remove(&id) {
                    Ok(()) | Err(CredentialError::Missing) => {}
                    Err(e) => panic!("scoped cleanup failed: {e}"),
                }
            }
        }
    }
    fn run(&self, mode: &str, root: &str, package: &str, code: Option<&RecoveryCode>) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cash-recovery-process-probe"))
            .arg(mode)
            .arg(self.path(root))
            .arg(self.path(package))
            .arg(self.path("scratch"))
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if let Some(code) = code {
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(code.expose().as_bytes())
                .unwrap();
        }
        drop(child.stdin.take());
        child.wait_with_output().unwrap()
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        self.clean()
    }
}
#[test]
fn cash_recovery_and_rejection_survive_independent_processes_without_original_keys() {
    let dir = TestDir(tempfile::tempdir().unwrap());
    std::fs::create_dir(dir.path("scratch")).unwrap();
    let keys = Arc::new(WindowsKeyStore::new().unwrap());
    let mut source = ManagedVault::create(&dir.path("source"), keys.clone()).unwrap();
    fixture::populate(source.database());
    let expected = audit_cash_store(source.database()).unwrap();
    let catalog = fixture::catalog();
    let policy = BackupPolicy {
        data_version: 5,
        algorithm_version: 1,
        catalog: &catalog,
    };
    let (_, code) = source
        .create_recovery_backup(&dir.path("good"), &policy)
        .unwrap();
    source.database().write(|tx|tx.execute_batch("DROP TRIGGER cash_commands_no_update; UPDATE cash_commands SET receipt=X'7B7D'; CREATE TRIGGER cash_commands_no_update BEFORE UPDATE ON cash_commands BEGIN SELECT RAISE(ABORT,'immutable cash command'); END;")).unwrap();
    let (_, bad_code) = source
        .create_recovery_backup(&dir.path("bad"), &policy)
        .unwrap();
    drop(source);
    for id in dir.keys("source") {
        keys.remove(&id).unwrap();
    }
    assert!(ManagedVault::open(&dir.path("source"), keys).is_err());
    let package = std::fs::read(dir.path("good")).unwrap();
    let source_files: Vec<_> = std::fs::read_dir(dir.path("source"))
        .unwrap()
        .flatten()
        .filter(|r| r.path().is_file())
        .map(|r| (r.path(), std::fs::read(r.path()).unwrap()))
        .collect();
    assert_eq!(
        dir.run("restore", "bad-target", "bad", Some(&bad_code))
            .status
            .code(),
        Some(1)
    );
    assert!(!dir.path("bad-target").exists());
    assert_eq!(
        dir.run("after", "restored", "good", Some(&code))
            .status
            .code(),
        Some(43)
    );
    let reopened = dir.run("read", "restored", "good", None);
    assert!(
        reopened.status.success(),
        "{}",
        String::from_utf8_lossy(&reopened.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<CashStoreAudit>(&reopened.stdout).unwrap(),
        expected
    );
    assert_eq!(std::fs::read(dir.path("good")).unwrap(), package);
    for (path, bytes) in source_files {
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}
