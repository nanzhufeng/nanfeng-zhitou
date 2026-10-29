use nanfeng_storage::{
    fx_rates,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;

#[test]
fn uncommitted_fx_insert_rolls_back_and_committed_observation_reopens() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fx.db");
    let mut database =
        EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([8; 32]))).unwrap();
    database
        .migrate(&[Migration {
            version: 1,
            name: "fx",
            sql: fx_rates::SCHEMA,
        }])
        .unwrap();
    drop(database);
    let probe = env!("CARGO_BIN_EXE_fx-rates-process-probe");
    assert_eq!(
        Command::new(probe)
            .arg("before")
            .arg(&path)
            .status()
            .unwrap()
            .code(),
        Some(97)
    );
    assert_eq!(
        String::from_utf8(
            Command::new(probe)
                .arg("read")
                .arg(&path)
                .output()
                .unwrap()
                .stdout,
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
        Some(98)
    );
    assert_eq!(
        String::from_utf8(
            Command::new(probe)
                .arg("read")
                .arg(&path)
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap()
        .trim(),
        "1"
    );
}
