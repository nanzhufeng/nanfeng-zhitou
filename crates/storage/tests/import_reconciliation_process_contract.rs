use nanfeng_storage::{
    accounts, declared_cash_balances, events, import_duplicate_reviews, import_reconciliation,
    import_sessions, securities, trade_executions, vault::*,
};
use std::process::Command;

#[test]
fn crash_rolls_back_and_committed_report_reopens_with_the_same_frozen_input() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("report.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([4; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "events",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "securities",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "sessions",
            sql: import_sessions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "reviews",
            sql: import_duplicate_reviews::SCHEMA,
        },
        Migration {
            version: 6,
            name: "trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 7,
            name: "balances",
            sql: declared_cash_balances::SCHEMA,
        },
        Migration {
            version: 8,
            name: "reports",
            sql: import_reconciliation::SCHEMA,
        },
    ])
    .unwrap();
    let probe = env!("CARGO_BIN_EXE_import-reconciliation-process-probe");
    assert_eq!(
        Command::new(probe)
            .arg("before")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(117)
    );
    let count = Command::new(probe)
        .arg("count")
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(count.stdout).unwrap().trim(), "0");
    let after = Command::new(probe)
        .arg("after")
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(
        after.status.code(),
        Some(118),
        "{}",
        String::from_utf8_lossy(&after.stderr)
    );
    let first = Command::new(probe).arg("read").arg(&path).output().unwrap();
    let second = Command::new(probe).arg("read").arg(&path).output().unwrap();
    assert!(first.status.success() && second.status.success());
    assert_eq!(first.stdout, second.stdout);
}
