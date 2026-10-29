use nanfeng_core::research::*;
use nanfeng_storage::research as store;
#[path = "../test-support/research_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn encrypted_evidence_thesis_and_decision_roundtrip_is_immutable_and_idempotent() {
    let (dir, mut db) = database();
    assert_ne!(
        &std::fs::read(dir.path().join("research.db")).unwrap()[..16],
        b"SQLite format 3\0"
    );
    let cmd = command(&db);
    assert!(store::publish(&mut db, &cmd, &ai()).is_err());
    let p = store::publish(&mut db, &cmd, &human()).unwrap();
    assert_eq!(store::publish(&mut db, &cmd, &human()).unwrap(), p);
    let d = decision(&p);
    assert!(store::save_decision(&mut db, &d, &ai()).is_err());
    store::save_decision(&mut db, &d, &human()).unwrap();
    store::save_decision(&mut db, &d, &human()).unwrap();
    assert_eq!(
        store::load_fact(&db, &d.id).unwrap(),
        ResearchFact::Decision(d.clone())
    );
    for sql in [
        "UPDATE research_facts SET recorded_ms=0",
        "DELETE FROM research_facts",
        "REPLACE INTO research_facts SELECT * FROM research_facts",
        "INSERT OR REPLACE INTO research_facts SELECT * FROM research_facts",
    ] {
        assert!(db.write(|tx| tx.execute(sql, [])).is_err(), "{sql}");
    }
    let before: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    let r = store::refresh_report(&mut db, &request()).unwrap();
    assert_eq!(store::load_report(&db, &request()).unwrap(), r);
    let after: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(after - before, 1);
    assert_eq!(r.latest_publication, Some(p));
    assert_eq!(r.decisions, vec![d]);
}
#[test]
fn late_evidence_rejects_stale_approval_and_cache_without_changing_published_version() {
    let (_dir, mut db) = database();
    let stale = command(&db);
    let mut e = evidence(21);
    e.collected_ms = 45;
    store::save_evidence(&mut db, &e).unwrap();
    assert!(store::publish(&mut db, &stale, &human()).is_err());
    let cmd = command(&db);
    let p = store::publish(&mut db, &cmd, &human()).unwrap();
    let first = store::refresh_report(&mut db, &request()).unwrap();
    let mut e = evidence(20);
    e.id = id(22);
    e.title = "更正标题，保留原文字节与定位".into();
    e.collected_ms = 60;
    e.supersedes = Some(id(20));
    store::save_evidence(&mut db, &e).unwrap();
    assert!(store::load_report(&db, &request()).is_err());
    let next = store::refresh_report(&mut db, &request()).unwrap();
    assert_eq!(next.latest_publication, Some(p.clone()));
    assert_ne!(next.input_fingerprint, first.input_fingerprint);
    assert!(next.pending_evidence_ids.contains(&id(22)));
    assert_eq!(store::publish(&mut db, &cmd, &human()).unwrap(), p); // Historical exact retry remains idempotent.
}
#[test]
fn metadata_and_frozen_anchor_tampering_is_rejected_even_with_self_consistent_hash() {
    for kind in 0..3 {
        let (_dir, mut db) = database();
        let cmd = command(&db);
        let p = store::publish(&mut db, &cmd, &human()).unwrap();
        store::refresh_report(&mut db, &request()).unwrap();
        let mut forged = store::load_fact(&db, &p.id).unwrap();
        let ResearchFact::Publication(v) = &mut forged else {
            panic!()
        };
        if kind == 0 {
            v.frozen_candidate.body = "forged".into();
            v.candidate_fingerprint = fingerprint(&v.frozen_candidate);
        } else if kind == 1 {
            v.review_fingerprint = "0".repeat(64);
        }
        let bytes = if kind == 2 {
            serde_json::to_vec_pretty(&forged).unwrap()
        } else {
            serde_json::to_vec(&forged).unwrap()
        };
        let digest = bytes_hash(&bytes);
        db.write(|tx| {
            tx.execute_batch("DROP TRIGGER research_facts_no_update")?;
            tx.execute(
                "UPDATE research_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                rusqlite::params![bytes, digest, p.id],
            )
        })
        .unwrap();
        assert!(store::load_fact(&db, &id(40)).is_err());
        assert!(store::load_report(&db, &request()).is_err());
        assert!(store::refresh_report(&mut db, &request()).is_err());
    }
}
#[test]
fn forged_report_hash_does_not_bypass_full_replay() {
    for kind in 0..3 {
        let (_dir, mut db) = database();
        let cmd = command(&db);
        store::publish(&mut db, &cmd, &human()).unwrap();
        let original = store::refresh_report(&mut db, &request()).unwrap();
        let mut forged = original.clone();
        match kind {
            0 => forged.evidence_sets[0].independent_reports = 99,
            1 => forged.input_fingerprint = "0".repeat(64),
            _ => forged.version = "future".into(),
        }
        let bytes = serde_json::to_vec(&forged).unwrap();
        let digest = bytes_hash(&bytes);
        db.write(|tx| {
            tx.execute(
                "UPDATE research_report_cache SET report_json=?1,report_sha256=?2",
                rusqlite::params![bytes, digest],
            )
        })
        .unwrap();
        assert!(store::load_report(&db, &request()).is_err());
        assert_eq!(
            store::refresh_report(&mut db, &request()).unwrap(),
            original
        );
    }
}
#[test]
fn wrong_scope_missing_reference_and_execution_without_evidence_are_rejected() {
    let (_dir, mut db) = database();
    let mut c = candidate(&evidence(20));
    c.id = id(33);
    c.scope.entity = id(99);
    assert!(store::save_candidate(&mut db, &c).is_err());
    c = candidate(&evidence(20));
    c.id = id(33);
    c.evidence[0].anchor.fingerprint = "0".repeat(64);
    assert!(store::save_candidate(&mut db, &c).is_err());
    let cmd = command(&db);
    let p = store::publish(&mut db, &cmd, &human()).unwrap();
    let mut d = decision(&p);
    d.stage = DecisionStage::ExecutionFact;
    assert!(store::save_decision(&mut db, &d, &human()).is_err());
    d.execution_evidence = Some(anchor(&evidence(20)));
    store::save_decision(&mut db, &d, &human()).unwrap();
}
