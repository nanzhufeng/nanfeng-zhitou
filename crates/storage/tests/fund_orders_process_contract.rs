use nanfeng_storage::{
    fund_orders,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;

#[test]
fn crash_rolls_back_and_committed_fund_confirmation_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fund.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([9; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "fund_orders",
        sql: fund_orders::SCHEMA,
    }])
    .unwrap();

    let executable = env!("CARGO_BIN_EXE_fund-orders-process-probe");
    for (mode, exit, expected) in [("before", 151, "0:0"), ("after", 152, "1:1")] {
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
