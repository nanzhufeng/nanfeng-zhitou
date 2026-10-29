use nanfeng_storage::{
    fund_platform_profiles,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use std::process::Command;
#[test]
fn crashed_platform_profile_write_rolls_back_and_committed_profile_reopens() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("p.db");
    let mut db = EncryptedDatabase::create(&p, Some(&DatabaseKey::from_bytes([14; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "profiles",
        sql: fund_platform_profiles::SCHEMA,
    }])
    .unwrap();
    let e = env!("CARGO_BIN_EXE_fund-platform-profiles-process-probe");
    for (m, x, n) in [("before", 191, "0"), ("after", 192, "1")] {
        assert_eq!(
            Command::new(e).arg(m).arg(&p).status().unwrap().code(),
            Some(x)
        );
        assert_eq!(
            String::from_utf8(
                Command::new(e)
                    .arg("count")
                    .arg(&p)
                    .output()
                    .unwrap()
                    .stdout
            )
            .unwrap()
            .trim(),
            n
        )
    }
}
