#[path = "../test-support/market_intake_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{market_intake::*, research::bytes_hash};
use nanfeng_storage::{events::audit_cash_store, market_intake as store};
use rusqlite::params;
#[test]
fn reviewed_market_reads_share_callers_transaction_without_publishing() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let q = query();
    let expected = serde_json::to_vec(&store::reviewed_inputs(&db, &q).unwrap()).unwrap();
    let before = counts(&db);
    let (actual, owned) = db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let actual = store::reviewed_inputs(&db, &q);
        let owned = !cn.is_autocommit();
        tx.rollback()?;
        Ok((actual, owned))
    }).unwrap();
    assert_eq!(serde_json::to_vec(&actual.unwrap()).unwrap(), expected);
    assert!(owned);
    assert!(db.read(|cn| Ok(cn.is_autocommit())).unwrap());
    assert_eq!(counts(&db), before);
}

#[test]
fn raw_inputs_require_human_acknowledgement_before_publishing_canonical_observations() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    assert_eq!(counts(&db), [2, 0, 0, 0, 0, 0]);
    let a = audit_cash_store(&db).unwrap();
    assert_eq!(
        (a.audit_version, a.market_inputs, a.market_snapshots),
        (45, 2, 0)
    );
    let v = store::inspect(&db, &query()).unwrap();
    let c = command(&v);
    let snap = store::confirm_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(snap.view, v);
    assert_eq!(counts(&db), [3, 1, 1, 0, 0, 0]);
    assert_eq!(store::load_snapshot(&db, &c.id).unwrap(), snap);
    assert_eq!(
        store::confirm_snapshot(&mut db, &c, &human()).unwrap(),
        snap
    );
    prepare(&mut db);
    assert_eq!(counts(&db), [3, 1, 1, 0, 0, 0]);
    let r = records().remove(0);
    assert_eq!(store::load_input(&db, &r.request.id).unwrap(), r);
    assert_eq!(audit_cash_store(&db).unwrap().market_snapshots, 1);
}
#[test]
fn automated_foreign_or_unlicensed_confirmation_cannot_publish_even_on_retry() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let c = command(&store::inspect(&db, &query()).unwrap());
    for actor in [
        MarketActor::Automated,
        MarketActor::Human { user_id: id(15999) },
    ] {
        assert!(store::confirm_snapshot(&mut db, &c, &actor).is_err())
    }
    assert_eq!(counts(&db), [2, 0, 0, 0, 0, 0]);
    store::confirm_snapshot(&mut db, &c, &human()).unwrap();
    assert!(store::confirm_snapshot(&mut db, &c, &MarketActor::Automated).is_err());
    let mut req = input(15120, DataKind::Quote);
    req.source.permission = Permission::Unknown;
    store::archive_input(&mut db, &req, &serde_json::to_vec(&quote()).unwrap()).unwrap();
    let v = store::inspect(&db, &query()).unwrap();
    assert!(v.blocked);
    let mut c = command(&v);
    c.id = id(15220);
    assert!(store::confirm_snapshot(&mut db, &c, &human()).is_err());
    assert_eq!(counts(&db), [4, 1, 1, 0, 0, 0]);
}
#[test]
fn later_conflict_invalidates_current_cache_without_rewriting_historical_snapshot() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    let v = store::refresh_preview(&mut db, &query()).unwrap();
    assert_eq!(store::load_preview(&db, &query()).unwrap(), v);
    late(&mut db);
    assert!(store::load_preview(&db, &query()).is_err());
    assert!(audit_cash_store(&db).is_err());
    assert_eq!(store::load_snapshot(&db, &old.command.id).unwrap(), old);
    assert_eq!(
        store::confirm_snapshot(&mut db, &old.command, &human()).unwrap(),
        old
    );
    let new = store::refresh_preview(&mut db, &query()).unwrap();
    assert_eq!(new.quality, Quality::Conflict);
    assert_eq!(new.value, None);
    let mut c = command(&new);
    c.id = id(15201);
    let s = store::confirm_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(s.view, new);
    assert!(audit_cash_store(&db).is_ok());
    assert_eq!(counts(&db), [5, 2, 1, 0, 0, 0]);
}
#[test]
fn estimates_and_official_nav_keep_distinct_dates_in_persisted_snapshots() {
    use nanfeng_core::fund_nav::FundNavKind;
    let (_dir, mut db) = database();
    let req = input(15130, DataKind::Nav);
    let wire = WireObservation::Nav {
        value: "1.5".parse().unwrap(),
        nav_kind: FundNavKind::Estimate,
        nav_date_ms: None,
        disclosure_date_ms: None,
        qdii: true,
    };
    store::archive_input(&mut db, &req, &serde_json::to_vec(&wire).unwrap()).unwrap();
    let mut q = query();
    q.kind = DataKind::Nav;
    let v = store::inspect(&db, &q).unwrap();
    assert_eq!(v.quality, Quality::Estimate);
    let first = store::confirm_snapshot(&mut db, &command(&v), &human()).unwrap();
    assert_eq!(first.view.nav_date_ms, None);
    let mut req = input(15131, DataKind::Nav);
    req.received_ms = DAY + 240;
    let wire = WireObservation::Nav {
        value: "1.4".parse().unwrap(),
        nav_kind: FundNavKind::OfficialDisclosed,
        nav_date_ms: Some(DAY),
        disclosure_date_ms: Some(DAY + 220),
        qdii: true,
    };
    store::archive_input(&mut db, &req, &serde_json::to_vec(&wire).unwrap()).unwrap();
    let v = store::inspect(&db, &q).unwrap();
    assert_eq!(v.quality, Quality::DeclaredOfficialNav);
    let mut c = command(&v);
    c.id = id(15231);
    store::confirm_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(store::load_snapshot(&db, &first.command.id).unwrap(), first);
    assert_eq!(counts(&db), [4, 0, 0, 2, 0, 0]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn self_hashed_forged_cache_receipt_or_canonical_source_fails_replay() {
    for kind in ["cache", "receipt", "price_metadata", "nav_metadata"] {
        let (_dir, mut db) = database();
        let s = populate(&mut db);
        store::refresh_preview(&mut db, &query()).unwrap();
        db.write(|tx|{
            match kind {
                "cache"=>{let mut v=s.view.clone();v.quality=Quality::DeclaredOfficialRealtime;let b=serde_json::to_vec(&v).unwrap();tx.execute("UPDATE market_intake_preview_cache SET report_json=?1,report_sha256=?2",params![b,bytes_hash(&b)])?;},
                "receipt"=>{let mut s=s.clone();s.command.reason="forged by automation".into();s.command.confirmed_by=id(15999);let b=serde_json::to_vec(&MarketFact::Snapshot(Box::new(s))).unwrap();tx.execute_batch("DROP TRIGGER market_intake_facts_no_update")?;tx.execute("UPDATE market_intake_facts SET fact_json=?1,fact_sha256=?2 WHERE kind='snapshot'",params![b,bytes_hash(&b)])?;},
                "price_metadata"=>{tx.execute_batch("DROP TRIGGER market_price_observations_no_update; UPDATE market_price_observations SET source='other-source'")?;},
                _=>{let v=nanfeng_core::fund_nav::FundNavObservation{id:id(15998),catalog:id(15001),fund:id(15002),currency:"USD".into(),kind:nanfeng_core::fund_nav::FundNavKind::Estimate,nav:"1.0".parse().unwrap(),nav_date_ms:None,disclosure_date_ms:None,collected_ms:DAY,qdii:false,source:"synthetic".into(),raw_fingerprint:bytes_hash(b"synthetic"),confidence:"estimate".into()};let b=serde_json::to_vec(&v).unwrap();tx.execute("INSERT INTO fund_nav_observations VALUES(?1,?2,?3,'EUR',?4,?5,?6)",params![v.id,v.catalog,v.fund,v.collected_ms,b,bytes_hash(&b)])?;}
            };Ok(())
        }).unwrap();
        assert!(audit_cash_store(&db).is_err(), "{kind}");
        if kind != "nav_metadata" {
            assert!(store::load_preview(&db, &query()).is_err(), "{kind}");
        }
    }
}
#[test]
fn raw_input_facts_reject_update_delete_replace_and_forged_normalization() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    for sql in [
        "UPDATE market_intake_facts SET recorded_ms=1",
        "DELETE FROM market_intake_facts",
        "INSERT OR REPLACE INTO market_intake_facts SELECT * FROM market_intake_facts",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err());
    }
    let mut r = records().remove(1);
    r.request.currency = "EUR".into();
    let b = serde_json::to_vec(&MarketFact::Input(Box::new(r.clone()))).unwrap();
    db.write(|tx| {
        tx.execute_batch("DROP TRIGGER market_intake_facts_no_update")?;
        tx.execute(
            "UPDATE market_intake_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
            params![b, bytes_hash(&b), r.request.id],
        )?;
        Ok(())
    })
    .unwrap();
    assert!(store::load_input(&db, &r.request.id).is_err());
    assert!(audit_cash_store(&db).is_err());
}

#[test]
fn reviewed_input_selection_replays_acknowledged_snapshot_before_later_keep() {
    use nanfeng_storage::{
        market_review::{self, Choice, Decision},
        vault::Migration,
    };
    let (_dir, mut db) = database();
    let mut schema = migrations();
    schema.push(Migration {
        version: 10,
        name: "review fixture",
        sql: market_review::SCHEMA,
    });
    db.migrate(&schema).unwrap();
    prepare(&mut db);
    let req = input(15500, DataKind::Quote);
    let bad = store::archive_input(&mut db, &req, b"invalid retained raw").unwrap();
    assert!(store::inspect(&db, &query()).unwrap().blocked);
    let decision = Decision {
        version: 1,
        id: id(15501),
        owner: req.owner.clone(),
        input_id: req.id.clone(),
        raw_sha256: bad.raw_sha256.clone(),
        previous: None,
        choice: Choice::Exclude,
        reason: "explicit invalid input exclusion".into(),
        recorded_ms: DAY + 310,
        confirmed_by: req.owner.clone(),
    };
    market_review::append(&mut db, &decision, &human()).unwrap();
    assert!(store::inspect(&db, &query()).unwrap().blocked);
    let mut q = query();
    q.known_at_ms = DAY + 320;
    let view = store::inspect(&db, &q).unwrap();
    assert!(!view.blocked && view.value.is_some());
    let snap = store::confirm_snapshot(&mut db, &command(&view), &human()).unwrap();
    let keep = Decision {
        id: id(15502),
        previous: Some(decision.id.clone()),
        choice: Choice::Keep,
        reason: "restore participation after snapshot".into(),
        recorded_ms: DAY + 410,
        ..decision.clone()
    };
    market_review::append(&mut db, &keep, &human()).unwrap();
    q.known_at_ms = DAY + 420;
    assert!(store::inspect(&db, &q).unwrap().blocked);
    assert_eq!(store::load_snapshot(&db, &snap.command.id).unwrap(), snap);
    assert_eq!(store::load_input(&db, &bad.request.id).unwrap(), bad);
    assert!(
        db.write(|tx| {
            tx.execute(
                "DELETE FROM market_input_decisions WHERE id=?1",
                [&decision.id],
            )?;
            Ok(())
        })
        .is_err()
    );
    assert!(
        db.write(|tx| {
            tx.execute(
                "UPDATE market_input_decisions SET decision_sha256='changed' WHERE id=?1",
                [&decision.id],
            )?;
            Ok(())
        })
        .is_err()
    );
}
