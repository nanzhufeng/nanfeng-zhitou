use nanfeng_core::{
    decimal::DecimalValue,
    import_duplicate_review::{
        DuplicateReviewRecord, NearDuplicateSignals, ReviewDecision, SIGNAL_VERSION,
    },
    import_sessions::preview,
};
use nanfeng_storage::{import_duplicate_reviews::*, import_sessions, vault::*};
fn record(
    id: &str,
    a: &str,
    b: &str,
    supersedes: Option<&str>,
    decision: ReviewDecision,
) -> DuplicateReviewRecord {
    DuplicateReviewRecord {
        id: id.into(),
        session_id: "session".into(),
        candidate_id: a.into(),
        against_candidate_id: b.into(),
        signals: NearDuplicateSignals {
            same_identity: true,
            trade_time_delta_ms: 1,
            quantity_delta: "0".parse::<DecimalValue>().unwrap(),
            price_delta: "0".parse().unwrap(),
            near: true,
            version: SIGNAL_VERSION.into(),
        },
        decision,
        reviewer_reason: "synthetic review".into(),
        recorded_ms: 1,
        supersedes: supersedes.map(str::to_owned),
    }
}
#[test]
fn decisions_are_bound_to_preview_and_immutable() {
    let d = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &d.path().join("r.db"),
        Some(&DatabaseKey::from_bytes([1; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "sessions",
            sql: import_sessions::SCHEMA,
        },
        Migration {
            version: 2,
            name: "reviews",
            sql: SCHEMA,
        },
    ])
    .unwrap();
    let p = preview("session".into(), "synthetic.txt".into(), b"one\ntwo").unwrap();
    import_sessions::save_preview(&mut db, &p).unwrap();
    let a = &p.candidates[0].id;
    let b = &p.candidates[1].id;
    let first = record("r1", a, b, None, ReviewDecision::Keep);
    assert!(save(&mut db, &first).unwrap());
    let next = record("r2", a, b, Some("r1"), ReviewDecision::Import);
    assert!(save(&mut db, &next).unwrap());
    assert!(
        db.write(|tx| tx.execute(
            "UPDATE import_duplicate_review_history SET decision='reject'",
            []
        ))
        .is_err()
    );
    assert!(
        save(
            &mut db,
            &record("bad", "fake", b, None, ReviewDecision::Import)
        )
        .is_err()
    );
    let mut far = record("far", a, b, None, ReviewDecision::Import);
    far.signals.near = false;
    assert!(save(&mut db, &far).is_err());
}
