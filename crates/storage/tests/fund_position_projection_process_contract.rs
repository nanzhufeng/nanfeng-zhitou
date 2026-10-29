use nanfeng_storage::{
    fund_orders, fund_position_projection,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;

#[test]
fn crashed_projection_cache_write_rolls_back_and_committed_cache_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fund-position.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([6; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "fund orders",
            sql: fund_orders::SCHEMA,
        },
        Migration {
            version: 2,
            name: "fund projection",
            sql: fund_position_projection::SCHEMA,
        },
    ])
    .unwrap();
    let executable = env!("CARGO_BIN_EXE_fund-position-projection-process-probe");
    for (mode, exit, expected) in [("before", 161, "0"), ("after", 162, "1")] {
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
