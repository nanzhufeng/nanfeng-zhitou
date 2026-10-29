use nanfeng_core::{
    fund_overlap::*,
    securities::{Instrument, InstrumentKind},
};
use nanfeng_storage::{fund_overlap as store, securities};
use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase};
use sha2::{Digest, Sha256};
#[path = "../test-support/fund_overlap_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn immutable_facts_replay_in_encrypted_store_without_financial_writes() {
    let (dir, mut db) = database();
    assert_ne!(
        &std::fs::read(dir.path().join("overlap.db")).unwrap()[..16],
        b"SQLite format 3\0"
    );
    let d = disclosure(100, 10, 100);
    let h = direct();
    assert_eq!(store::load_disclosure(&db, &d.id).unwrap(), d);
    assert_eq!(store::load_direct(&db, &h.id).unwrap(), h);
    store::save_disclosure(&mut db, &d).unwrap();
    store::save_direct(&mut db, &h).unwrap();
    for sql in [
        "UPDATE fund_overlap_facts SET scope='other'",
        "DELETE FROM fund_overlap_facts",
        "REPLACE INTO fund_overlap_facts SELECT * FROM fund_overlap_facts",
        "INSERT OR REPLACE INTO fund_overlap_facts SELECT * FROM fund_overlap_facts",
    ] {
        assert!(db.write(|tx| tx.execute(sql, [])).is_err(), "{sql}");
    }
    let mut conflict = d.clone();
    conflict.id = id(102);
    assert!(store::save_disclosure(&mut db, &conflict).is_err()); // Same source row, different ID.
    let mut conflict = h.clone();
    conflict.positions[0].shares = Some("11".parse().unwrap());
    assert!(store::save_direct(&mut db, &conflict).is_err());
    let before: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    let report = store::refresh(&mut db, &request()).unwrap();
    assert_eq!(report.status, OverlapStatus::Comparable);
    assert_eq!(report.funds[0].matched_known_weight, "0.4".parse().unwrap());
    assert_eq!(store::load(&db, &request()).unwrap(), report);
    let after: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(after - before, 1);
    assert_eq!(store::load_disclosure(&db, &d.id).unwrap(), d);
    assert_eq!(store::load_direct(&db, &h.id).unwrap(), h);
}
#[test]
fn recursive_explicit_disclosures_refresh_cache_and_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut parent = disclosure(102, 12, 100);
    parent.components = vec![
        FundComponent {
            instrument: id(13),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: id(1),
                fund: id(13),
            }),
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut child = disclosure(103, 13, 100);
    child.components = vec![
        FundComponent {
            instrument: id(14),
            nav_weight: Some("0.4".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: id(1),
                fund: id(14),
            }),
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.6".parse().unwrap()),
            nested_fund: None,
        },
    ];
    let mut grandchild = disclosure(104, 14, 100);
    grandchild.components = vec![
        FundComponent {
            instrument: id(20),
            nav_weight: Some("0.25".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: id(21),
            nav_weight: Some("0.75".parse().unwrap()),
            nested_fund: None,
        },
    ];
    store::save_disclosure(&mut db, &parent).unwrap();
    store::save_disclosure(&mut db, &child).unwrap();
    store::save_disclosure(&mut db, &grandchild).unwrap();
    let mut recursive_request = request();
    recursive_request.funds = vec![id(12)];
    let report = store::refresh(&mut db, &recursive_request).unwrap();
    assert_eq!(report.version, OVERLAP_VERSION);
    assert_eq!(report.status, OverlapStatus::Comparable);
    assert_eq!(report.funds[0].disclosure_ids, vec![id(102), id(103), id(104)]);
    assert_eq!(report.funds[0].matched_known_weight, "0.05".parse().unwrap());
    assert_eq!(store::load(&db, &recursive_request).unwrap(), report);
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("overlap.db"),
        Some(&DatabaseKey::from_bytes([19; 32])),
    )
    .unwrap();
    assert_eq!(store::load(&db, &recursive_request).unwrap(), report);
}
#[test]
fn new_fact_refreshes_cache_atomically_but_identity_catalog_changes_reject_stale_cache() {
    for identity_change in [false, true] {
        let (_dir, mut db) = database();
        let before = store::refresh(&mut db, &request()).unwrap();
        if identity_change {
            securities::save_instrument(
                &mut db,
                Instrument {
                    catalog: id(1),
                    id: id(23),
                    kind: InstrumentKind::Stock,
                    name: "另一个合成标的".into(),
                    evidence: id(2),
                    recorded_ms: 5,
                },
            )
            .unwrap();
        } else {
            store::save_disclosure(&mut db, &disclosure(102, 10, 100)).unwrap();
        }
        let after = if identity_change {
            assert!(store::load(&db, &request()).is_err());
            store::refresh(&mut db, &request()).unwrap()
        } else {
            store::load(&db, &request()).unwrap()
        };
        assert_eq!(after.status, before.status);
        assert_eq!(
            after.funds[0].matched_known_weight,
            before.funds[0].matched_known_weight
        );
        assert_ne!(after.input_fingerprint, before.input_fingerprint);
    }
}
#[test]
fn valid_hash_cannot_hide_forged_report_request_key_or_noncanonical_encoding() {
    for kind in 0..5 {
        let (_dir, mut db) = database();
        let report = store::refresh(&mut db, &request()).unwrap();
        let mut forged = report.clone();
        match kind {
            0 => forged.funds[0].matched_known_weight = "1".parse().unwrap(),
            1 => forged.input_fingerprint = "0".repeat(64),
            2 => forged.version = "future".into(),
            _ => {}
        }
        let b = if kind == 3 {
            serde_json::to_vec_pretty(&forged).unwrap()
        } else {
            serde_json::to_vec(&forged).unwrap()
        };
        let h = format!("{:x}", Sha256::digest(&b));
        db.write(|tx| {
            tx.execute(
                "UPDATE fund_overlap_cache SET report_json=?1,report_sha256=?2",
                rusqlite::params![b, h],
            )?;
            if kind == 4 {
                tx.execute(
                    "UPDATE fund_overlap_cache SET request_key=?1",
                    ["0".repeat(64)],
                )?;
            }
            Ok(())
        })
        .unwrap();
        assert!(store::load(&db, &request()).is_err(), "{kind}");
    }
}
#[test]
fn fact_scope_hash_and_canonical_encoding_are_validated_before_report_replay() {
    for kind in 0..3 {
        let (_dir, mut db) = database();
        store::refresh(&mut db, &request()).unwrap();
        db.write(|tx| {
            tx.execute_batch("DROP TRIGGER fund_overlap_facts_no_update")?;
            if kind == 0 {
                tx.execute(
                    "UPDATE fund_overlap_facts SET scope='forged' WHERE id=?1",
                    [id(100)],
                )?;
            } else if kind == 1 {
                tx.execute(
                    "UPDATE fund_overlap_facts SET fact_sha256=?1 WHERE id=?2",
                    rusqlite::params!["0".repeat(64), id(100)],
                )?;
            } else {
                let b: Vec<u8> = tx.query_row(
                    "SELECT fact_json FROM fund_overlap_facts WHERE id=?1",
                    [id(100)],
                    |r| r.get(0),
                )?;
                let value: serde_json::Value = serde_json::from_slice(&b).unwrap();
                let b = serde_json::to_vec_pretty(&value).unwrap();
                let h = format!("{:x}", Sha256::digest(&b));
                tx.execute(
                    "UPDATE fund_overlap_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                    rusqlite::params![b, h, id(100)],
                )?;
            }
            Ok(())
        })
        .unwrap();
        assert!(store::load_disclosure(&db, &id(100)).is_err());
        assert!(store::load(&db, &request()).is_err());
        assert!(store::refresh(&mut db, &request()).is_err());
    }
}
#[test]
fn repository_rejects_unregistered_securities_and_keeps_unknown_or_conflicting_facts_explicit() {
    let (_dir, mut db) = database();
    let mut bad = disclosure(103, 10, 100);
    bad.components[0].instrument = id(9);
    assert!(store::save_disclosure(&mut db, &bad).is_err());
    let mut conflict = disclosure(103, 10, 100);
    conflict.coverage = Coverage::Partial;
    conflict.components.pop();
    store::save_disclosure(&mut db, &conflict).unwrap();
    let report = store::refresh(&mut db, &request()).unwrap();
    assert_eq!(report.status, OverlapStatus::Unknown);
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.kind == OverlapIssueKind::ConflictingDisclosures)
    );
}
