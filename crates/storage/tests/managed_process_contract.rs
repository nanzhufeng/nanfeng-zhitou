#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_storage::credentials::{CredentialError, KeyId, WindowsKeyStore};
use std::os::windows::process::CommandExt;
use std::{
    collections::BTreeSet,
    path::Path,
    process::{Command, Output},
};

struct Fixture {
    directory: tempfile::TempDir,
}
impl Fixture {
    fn root(&self) -> std::path::PathBuf {
        self.directory.path().join("managed")
    }
    fn clean_keys(&self) -> Result<(), CredentialError> {
        let mut ids = BTreeSet::new();
        if let Ok(entries) = std::fs::read_dir(self.root()) {
            for entry in entries.flatten() {
                if let Some(id) = entry
                    .file_name()
                    .to_str()
                    .and_then(|s| s.strip_prefix("data-"))
                    .and_then(|s| s.strip_suffix(".db"))
                {
                    ids.insert(id.to_owned());
                }
            }
        }
        if let Ok(bytes) = std::fs::read(self.root().join("initializing.json"))
            && let Ok(record) = serde_json::from_slice::<serde_json::Value>(&bytes)
            && let Some(id) = record["key_id"].as_str()
        {
            ids.insert(id.to_owned());
        }
        let store = WindowsKeyStore::new()?;
        for id in ids {
            let id: KeyId = id.parse()?;
            match store.remove(&id) {
                Ok(()) | Err(CredentialError::Missing) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if self.clean_keys().is_err() {
            eprintln!("isolated credential cleanup failed");
        }
    }
}

fn run(mode: &str, root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vault-process-probe"))
        .arg(mode)
        .arg(root)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW: test helpers must not open console windows.
        .output()
        .unwrap()
}
fn successful(mode: &str, root: &Path) -> serde_json::Value {
    let output = run(mode, root);
    assert!(
        output.status.success(),
        "fixture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn separate_processes_recover_committed_data_and_both_sides_of_key_rotation() {
    let fixture = Fixture {
        directory: tempfile::tempdir().unwrap(),
    };
    let root = fixture.root();
    assert_eq!(successful("create", &root)["revision"], 1);
    assert_eq!(
        successful("read", &root)["amount"],
        "9007199254740993.12345678"
    );
    assert_eq!(run("crash-write", &root).status.code(), Some(23));
    assert_eq!(successful("read", &root)["amount"], "272.50");
    assert_eq!(run("crash-before-publish", &root).status.code(), Some(24));
    assert_eq!(
        successful("read", &root),
        serde_json::json!({"revision":1,"amount":"272.50"})
    );
    assert_eq!(run("crash-after-publish", &root).status.code(), Some(25));
    assert_eq!(
        successful("read", &root),
        serde_json::json!({"revision":2,"amount":"272.50"})
    );
    fixture.clean_keys().unwrap();
}
