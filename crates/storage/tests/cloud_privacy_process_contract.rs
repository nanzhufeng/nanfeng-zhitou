use nanfeng_storage::{
    cloud_privacy,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;
#[test]
fn uncommitted_denial_rolls_back_and_committed_metadata_survives_new_process() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("privacy.db");
    let mut db =
        EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([12; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "privacy",
        sql: cloud_privacy::SCHEMA,
    }])
    .unwrap();
    drop(db);
    let probe = env!("CARGO_BIN_EXE_cloud-privacy-process-probe");
    assert_eq!(
        Command::new(probe)
            .arg("before")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(93)
    );
    let first = Command::new(probe).arg("read").arg(&path).output().unwrap();
    assert_eq!(String::from_utf8(first.stdout).unwrap().trim(), "0");
    assert_eq!(
        Command::new(probe)
            .arg("after")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(94)
    );
    let second = Command::new(probe).arg("read").arg(&path).output().unwrap();
    assert_eq!(String::from_utf8(second.stdout).unwrap().trim(), "1");
}
