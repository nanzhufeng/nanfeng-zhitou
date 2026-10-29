use nanfeng_storage::{
    fund_nav,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;

#[test]
fn crashed_nav_resolution_cache_write_rolls_back_and_committed_cache_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fund-nav.db");
    let mut db =
        EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([13; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "fund nav",
            sql: fund_nav::SCHEMA,
        },
        Migration {
            version: 2,
            name: "fund nav resolution",
            sql: fund_nav::RESOLUTION_SCHEMA,
        },
    ])
    .unwrap();
    let executable = env!("CARGO_BIN_EXE_fund-nav-process-probe");
    for (mode, exit, expected) in [("before", 181, "0"), ("after", 182, "1")] {
        assert_eq!(
            Command::new(executable)
                .arg(mode)
                .arg(&path)
                .status()
                .unwrap()
                .code(),
            Some(exit)
        );
        assert_eq!(
            String::from_utf8(
                Command::new(executable)
                    .arg("read")
                    .arg(&path)
                    .output()
                    .unwrap()
                    .stdout
            )
            .unwrap()
            .trim(),
            expected
        );
    }
}
