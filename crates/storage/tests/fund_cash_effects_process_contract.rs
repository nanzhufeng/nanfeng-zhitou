use nanfeng_storage::{
    fund_cash_effects, fund_orders,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;
#[test]
fn crashed_fund_cash_cache_write_rolls_back_and_committed_cache_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cash.db");
    let mut db =
        EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([12; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "fund orders",
            sql: fund_orders::SCHEMA,
        },
        Migration {
            version: 2,
            name: "fund cash",
            sql: fund_cash_effects::SCHEMA,
        },
    ])
    .unwrap();
    let exe = env!("CARGO_BIN_EXE_fund-cash-effects-process-probe");
    for (mode, code, expected) in [("before", 171, "0"), ("after", 172, "1")] {
        assert_eq!(
            Command::new(exe)
                .arg(mode)
                .arg(&path)
                .status()
                .unwrap()
                .code(),
            Some(code)
        );
        assert_eq!(
            String::from_utf8(
                Command::new(exe)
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
