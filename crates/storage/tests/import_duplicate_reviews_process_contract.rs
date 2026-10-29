use nanfeng_storage::{import_duplicate_reviews, import_sessions, vault::*};
use std::process::Command;
#[test]
fn crash_rolls_back_and_commit_reopens_reviews() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("r.db");
    let mut db = EncryptedDatabase::create(&p, Some(&DatabaseKey::from_bytes([3; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "sessions",
            sql: import_sessions::SCHEMA,
        },
        Migration {
            version: 2,
            name: "reviews",
            sql: import_duplicate_reviews::SCHEMA,
        },
    ])
    .unwrap();
    let x = env!("CARGO_BIN_EXE_import-duplicate-reviews-process-probe");
    for (m, c, n) in [("before", 107, "0"), ("after", 108, "1")] {
        assert_eq!(
            Command::new(x).arg(m).arg(&p).status().unwrap().code(),
            Some(c)
        );
        let o = Command::new(x).arg("read").arg(&p).output().unwrap();
        assert_eq!(String::from_utf8(o.stdout).unwrap().trim(), n)
    }
}
