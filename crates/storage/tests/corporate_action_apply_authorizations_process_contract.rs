use nanfeng_storage::{corporate_action_apply_authorizations, corporate_action_reviews, vault::*};
use std::process::Command;
#[test]
fn crash_rolls_back_and_committed_authorization_reopens() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.db");
    let mut db = EncryptedDatabase::create(&p, Some(&DatabaseKey::from_bytes([8; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "reviews",
            sql: corporate_action_reviews::SCHEMA,
        },
        Migration {
            version: 2,
            name: "auth",
            sql: corporate_action_apply_authorizations::SCHEMA,
        },
    ])
    .unwrap();
    let x = env!("CARGO_BIN_EXE_corporate-action-apply-authorizations-process-probe");
    for (m, c, n) in [("before", 141, "0"), ("after", 142, "1")] {
        assert_eq!(
            Command::new(x).arg(m).arg(&p).status().unwrap().code(),
            Some(c)
        );
        assert_eq!(
            String::from_utf8(Command::new(x).arg("read").arg(&p).output().unwrap().stdout)
                .unwrap()
                .trim(),
            n
        )
    }
}
