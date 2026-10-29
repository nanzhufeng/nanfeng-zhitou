#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, WindowsKeyStore},
    managed::ManagedVault,
    recovery::{BackupPolicy, RecoveryCode},
    vault::Migration,
};
use std::os::windows::process::CommandExt;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::Arc,
};

struct Fixture(tempfile::TempDir);
impl Fixture {
    fn path(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }
    fn key_ids(&self, root: &str) -> Vec<KeyId> {
        let mut result = vec![];
        if let Ok(entries) = std::fs::read_dir(self.path(root)) {
            for e in entries.flatten() {
                let name = e.file_name();
                if let Some(id) = name
                    .to_str()
                    .and_then(|s| s.strip_prefix("data-"))
                    .and_then(|s| s.strip_suffix(".db"))
                {
                    result.push(id.parse().unwrap());
                }
            }
        }
        for name in ["initializing.json", "restore-candidate.json"] {
            if let Ok(bytes) = std::fs::read(self.path(root).join(name)) {
                let record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
                result.push(record["key_id"].as_str().unwrap().parse().unwrap());
            }
        }
        result
    }
    fn clean_keys(&self) -> Result<(), CredentialError> {
        let store = WindowsKeyStore::new()?;
        for root in ["source", "restored", "before", "after"] {
            for id in self.key_ids(root) {
                match store.remove(&id) {
                    Ok(()) | Err(CredentialError::Missing) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if self.clean_keys().is_err() {
            eprintln!("isolated recovery credential cleanup failed");
        }
    }
}

fn run(fixture: &Fixture, mode: &str, root: &Path, code: Option<&RecoveryCode>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_recovery-process-probe"))
        .arg(mode)
        .arg(root)
        .arg(fixture.path("backup"))
        .arg(fixture.path("scratch"))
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

#[test]
fn separate_process_recovers_without_original_credentials_and_never_opens_unpublished_data() {
    let fixture = Fixture(tempfile::tempdir().unwrap());
    std::fs::create_dir(fixture.path("scratch")).unwrap();
    let store = Arc::new(WindowsKeyStore::new().unwrap());
    let mut source = ManagedVault::create(&fixture.path("source"), store.clone()).unwrap();
    let catalog = [Migration {
        version: 1,
        name: "recovery_process",
        sql: "CREATE TABLE process_recovery(amount TEXT NOT NULL, raw BLOB NOT NULL); INSERT INTO process_recovery VALUES ('9007199254740993.12345678', X'00FF1080');",
    }];
    source.database().migrate(&catalog).unwrap();
    source.rotate_key().unwrap();
    let (_, code) = source
        .create_recovery_backup(
            &fixture.path("backup"),
            &BackupPolicy {
                data_version: 1,
                algorithm_version: 1,
                catalog: &catalog,
            },
        )
        .unwrap();
    drop(source);
    let old_files: Vec<_> = std::fs::read_dir(fixture.path("source"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|s| s == "db"))
        .map(|e| (e.path(), std::fs::read(e.path()).unwrap()))
        .collect();
    assert_eq!(old_files.len(), 2);
    for id in fixture.key_ids("source") {
        match store.remove(&id) {
            Ok(()) | Err(CredentialError::Missing) => {}
            Err(e) => panic!("{e}"),
        }
    }
    assert!(ManagedVault::open(&fixture.path("source"), store).is_err());
    let bytes = std::fs::read(fixture.path("backup")).unwrap();
    let restored = fixture.path("restored");
    assert!(
        run(&fixture, "restore", &restored, Some(&code))
            .status
            .success()
    );
    let result = run(&fixture, "read", &restored, None);
    assert!(result.status.success());
    let record: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(record, serde_json::json!({"revision":1, "verified":true}));
    assert_eq!(
        std::fs::read_dir(fixture.path("scratch")).unwrap().count(),
        0
    );
    let before = fixture.path("before");
    assert_eq!(
        run(&fixture, "crash-before-publish", &before, Some(&code))
            .status
            .code(),
        Some(31)
    );
    assert_eq!(std::fs::read_dir(before.join("heads")).unwrap().count(), 0);
    assert!(!run(&fixture, "read", &before, None).status.success());
    let after = fixture.path("after");
    assert_eq!(
        run(&fixture, "crash-after-publish", &after, Some(&code))
            .status
            .code(),
        Some(32)
    );
    assert!(run(&fixture, "read", &after, None).status.success());
    assert!(
        !run(&fixture, "restore", &restored, Some(&code))
            .status
            .success()
    );
    assert!(run(&fixture, "read", &restored, None).status.success());
    for (path, contents) in old_files {
        assert_eq!(std::fs::read(path).unwrap(), contents);
    }
    assert_eq!(std::fs::read(fixture.path("backup")).unwrap(), bytes);
    fixture.clean_keys().unwrap();
    // Owned crash leftovers are encrypted and confined to this TempDir. Normal
    // product retention/cleanup needs its own reviewed lifecycle, not this fixture.
}
