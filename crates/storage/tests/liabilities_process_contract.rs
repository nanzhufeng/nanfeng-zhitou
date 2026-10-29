#[path = "../test-support/registry_fixture.rs"]
mod registry;

use nanfeng_core::events::AccountContext;
use nanfeng_storage::{
    accounts, events, liabilities,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}

fn setup(path: &std::path::Path) {
    let mut db = EncryptedDatabase::create(path, Some(&DatabaseKey::from_bytes([43; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash facts",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account registry",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "liability events",
            sql: liabilities::SCHEMA,
        },
    ])
    .unwrap();
    registry::ready_account(&mut db, &context()).unwrap();
}

fn probe(binary: &str) -> Command {
    let command = Command::new(binary);
    #[cfg(windows)]
    let command = {
        let mut command = command;
        command.creation_flags(CREATE_NO_WINDOW);
        command
    };
    command
}

#[test]
fn crash_before_commit_rolls_back_and_committed_liability_reopens() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("liability-process.db");
    setup(&path);
    let binary = env!("CARGO_BIN_EXE_liabilities-process-probe");

    assert_eq!(
        probe(binary)
            .arg("before")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(121)
    );
    let output = probe(binary).arg("read").arg(&path).output().unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "0:0:0");

    assert_eq!(
        probe(binary)
            .arg("after")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(122)
    );
    let output = probe(binary).arg("read").arg(&path).output().unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "1:1000:1000"
    );
}
