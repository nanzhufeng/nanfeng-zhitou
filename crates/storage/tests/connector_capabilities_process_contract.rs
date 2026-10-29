use nanfeng_storage::{connector_capabilities, vault::*};
use std::process::Command;
#[test]
fn crash_rolls_back_and_committed_capability_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("connector.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([5; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "connector",
        sql: connector_capabilities::SCHEMA,
    }])
    .unwrap();
    let probe = env!("CARGO_BIN_EXE_connector-capabilities-process-probe");
    assert_eq!(
        Command::new(probe)
            .arg("before")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(121)
    );
    assert_eq!(
        String::from_utf8(
            Command::new(probe)
                .arg("count")
                .arg(&path)
                .output()
                .unwrap()
                .stdout
        )
        .unwrap()
        .trim(),
        "0"
    );
    assert_eq!(
        Command::new(probe)
            .arg("after")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(122)
    );
    let result = Command::new(probe).arg("read").arg(&path).output().unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), "Allowed");
}
