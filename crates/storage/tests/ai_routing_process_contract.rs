use nanfeng_storage::{
    ai_routing,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;
#[test]
fn uncommitted_plan_rolls_back_and_committed_plan_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("r.db");
    let mut db = EncryptedDatabase::create(&p, Some(&DatabaseKey::from_bytes([7; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "r",
        sql: ai_routing::SCHEMA,
    }])
    .unwrap();
    drop(db);
    let x = env!("CARGO_BIN_EXE_ai-routing-process-probe");
    assert_eq!(
        Command::new(x)
            .arg("before")
            .arg(&p)
            .status()
            .unwrap()
            .code(),
        Some(95)
    );
    assert!(
        Command::new(x)
            .arg("read")
            .arg(&p)
            .status()
            .unwrap()
            .code()
            .is_some()
    );
    assert_eq!(
        Command::new(x)
            .arg("after")
            .arg(&p)
            .status()
            .unwrap()
            .code(),
        Some(96)
    );
    let out = Command::new(x).arg("read").arg(&p).output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "2");
}
