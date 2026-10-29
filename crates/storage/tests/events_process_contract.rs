#![cfg(all(target_os = "windows", feature = "platform-credential-tests"))]
use nanfeng_core::events::{AccountContext, RecordedEvent};
use nanfeng_storage::{
    credentials::{KeyId, KeyRepository, WindowsKeyStore},
    events::SCHEMA,
    vault::{EncryptedDatabase, Migration},
};
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    process::{Child, Command, Output, Stdio},
};
struct Fixture {
    dir: tempfile::TempDir,
    id: KeyId,
    keys: WindowsKeyStore,
}
#[path = "../test-support/registry_fixture.rs"]
mod registry_fixture;
use registry_fixture::ready_account as register_account;
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let id = KeyId::generate().unwrap();
        let keys = WindowsKeyStore::new().unwrap();
        let fixture = Self { dir, id, keys };
        let key = fixture.keys.create_random(&fixture.id).unwrap();
        let mut db =
            EncryptedDatabase::create(&fixture.dir.path().join("events.db"), Some(&key)).unwrap();
        db.migrate(&[
            Migration {
                version: 1,
                name: "isolated_process_events",
                sql: SCHEMA,
            },
            Migration {
                version: 2,
                name: "account_registry",
                sql: nanfeng_storage::accounts::SCHEMA,
            },
        ])
        .unwrap();
        register_account(
            &mut db,
            &AccountContext {
                owner: format!("{:032x}", 1),
                account: format!("{:032x}", 2),
                currency: "USD".into(),
            },
        )
        .unwrap();
        fixture
    }
    fn spawn(&self, mode: &str) -> Child {
        Command::new(env!("CARGO_BIN_EXE_events-process-probe"))
            .arg(mode)
            .arg(self.dir.path().join("events.db"))
            .arg(self.id.to_string())
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    }
    fn ready(&self, mode: &str) -> Child {
        let mut child = self.spawn(mode);
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(line.trim(), "READY");
        child
    }
    fn start(child: &mut Child) {
        child.stdin.take().unwrap().write_all(b"G").unwrap();
    }
    fn run(&self, mode: &str) -> Output {
        let mut child = self.ready(mode);
        Self::start(&mut child);
        child.wait_with_output().unwrap()
    }
    fn read(&self) -> Vec<RecordedEvent> {
        let out = self.spawn("read").wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn registry(&self) -> serde_json::Value {
        let out = self.spawn("registry").wait_with_output().unwrap();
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
            .expect("remove this fixture credential only");
    }
}
#[test]
fn independent_process_crash_rollback_and_concurrent_idempotency() {
    let f = Fixture::new();
    assert_eq!(f.run("before").status.code(), Some(41));
    assert!(f.read().is_empty());
    let mut first = f.ready("write");
    let mut second = f.ready("write");
    Fixture::start(&mut first);
    Fixture::start(&mut second);
    let a = first.wait_with_output().unwrap();
    let b = second.wait_with_output().unwrap();
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    assert_eq!(a.stdout, b.stdout);
    let records = f.read();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].seq, 1);
    assert_eq!(records[1].seq, 2);
    assert_eq!(records[0].event.evidence.raw, vec![0, 255, 16, 128]);
    assert_eq!(
        records[0].event.action.fact().unwrap().amount.to_string(),
        "9007199254740993.12345678"
    );
    assert_eq!(f.run("conflict").status.code(), Some(1));
    assert_eq!(f.read(), records);
}
#[test]
fn committed_command_survives_exit_before_acknowledgement() {
    let f = Fixture::new();
    assert_eq!(f.run("after").status.code(), Some(42));
    let before = f.read();
    assert_eq!(before.len(), 2);
    assert!(f.run("write").status.success());
    assert_eq!(f.read(), before);
}

#[test]
fn lifecycle_rows_and_history_commit_atomically_and_gate_new_process_writes() {
    let f = Fixture::new();
    assert!(f.run("write").status.success());
    let facts = f.read();
    let before = f.registry();
    assert_eq!(f.run("close-before").status.code(), Some(61));
    assert_eq!(f.registry(), before);
    assert!(f.run("disable").status.success());
    assert_eq!(f.registry()["currency"]["enabled"], false);
    assert_eq!(f.run("new").status.code(), Some(1));
    assert!(f.run("write").status.success());
    assert_eq!(f.run("close-after").status.code(), Some(62));
    let after = f.registry();
    assert_eq!(after["account"]["state"], "closed");
    assert_eq!(after["account"]["revision"], 3);
    assert_eq!(after["audit"]["registry_revisions"], 6);
    assert_eq!(f.run("new").status.code(), Some(1));
    assert!(f.run("write").status.success());
    assert_eq!(f.read(), facts);
}
