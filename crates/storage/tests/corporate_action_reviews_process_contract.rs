use nanfeng_storage::{corporate_action_reviews, vault::*};
use std::process::Command;
#[test]
fn crash_rolls_back_and_committed_review_reopens() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("review.db");
    let mut db = EncryptedDatabase::create(&p, Some(&DatabaseKey::from_bytes([9; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "reviews",
        sql: corporate_action_reviews::SCHEMA,
    }])
    .unwrap();
    let x = env!("CARGO_BIN_EXE_corporate-action-reviews-process-probe");
    for (m, code, count) in [("before", 131, "0"), ("after", 132, "1")] {
        assert_eq!(
            Command::new(x).arg(m).arg(&p).status().unwrap().code(),
            Some(code)
        );
        let out = Command::new(x).arg("read").arg(&p).output().unwrap();
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), count)
    }
}
