#[path = "../test-support/portfolio_projection_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{portfolio_projection::*, research::bytes_hash};
use nanfeng_storage::{events::audit_cash_store, portfolio_projection as store};
use rusqlite::params;
#[test]
fn local_projection_persists_without_creating_trade_or_cash_facts() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let before = counts(&db);
    let r = store::refresh(&mut db, &request()).unwrap();
    assert_eq!(r.position.as_ref().unwrap().book_cost.to_string(), "16515");
    assert_eq!(store::load(&db, &request()).unwrap(), r);
    assert_eq!(counts(&db), before);
    let s = store::save_snapshot(&mut db, &command(&r), &human()).unwrap();
    assert_eq!(s.report, r);
    assert_eq!(store::load_snapshot(&db, &s.command.id).unwrap(), s);
    assert_eq!(
        store::save_snapshot(&mut db, &s.command, &human()).unwrap(),
        s
    );
    assert_eq!(counts(&db), [3, 0, 1]);
    let a = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            a.audit_version,
            a.portfolio_snapshots,
            a.portfolio_report_caches
        ),
        (47, 1, 1)
    );
}
#[test]
fn append_only_correction_rebuilds_current_cost_and_preserves_old_source_cursor() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &request()).unwrap();
    correct(&mut db);
    assert!(store::load(&db, &request()).is_err());
    assert!(audit_cash_store(&db).is_err());
    assert_eq!(store::load_snapshot(&db, &old.command.id).unwrap(), old);
    assert_eq!(
        store::save_snapshot(&mut db, &old.command, &human()).unwrap(),
        old
    );
    let r = store::refresh(&mut db, &request()).unwrap();
    assert_eq!(r.position.as_ref().unwrap().book_cost.to_string(), "17616");
    assert_eq!(r.position.as_ref().unwrap().realized_pnl.to_string(), "786");
    assert_eq!(r.net_trade_cash.unwrap().to_string(), "-16830");
    assert_eq!(counts(&db), [5, 0, 1]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn human_gate_applies_to_retries_and_stale_preview_cannot_be_acknowledged() {
    let (_dir, mut db) = database();
    let s = populate(&mut db);
    assert!(store::save_snapshot(&mut db, &s.command, &ProjectionActor::Automated).is_err());
    assert!(
        store::save_snapshot(
            &mut db,
            &s.command,
            &ProjectionActor::Human { user_id: id(16999) }
        )
        .is_err()
    );
    correct(&mut db);
    let mut c = s.command;
    c.id = id(16201);
    assert!(store::save_snapshot(&mut db, &c, &human()).is_err());
    assert_eq!(counts(&db), [5, 0, 1]);
}
#[test]
fn missing_market_and_fx_keep_known_cost_but_do_not_fill_valuation() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let mut q = request();
    q.market_snapshot_id = None;
    let r = store::refresh(&mut db, &q).unwrap();
    assert_eq!(r.cost_status, CostStatus::Ready);
    assert!(r.market_value.is_none());
    q = request();
    q.report_currency = "CNY".into();
    let r = store::refresh(&mut db, &q).unwrap();
    assert!(r.market_value.is_some() && r.translated_market_value.is_none());
    assert_eq!(counts(&db), [3, 0, 0]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn forged_cache_snapshot_omission_and_trade_metadata_fail_independent_replay() {
    for kind in ["cache", "snapshot", "source"] {
        let (_dir, mut db) = database();
        let s = populate(&mut db);
        store::refresh(&mut db, &request()).unwrap();
        if kind == "snapshot" {
            forge_omission(&mut db);
        } else {
            db.write(|tx|{match kind{
    "cache"=>{let mut r=s.report.clone();r.position.as_mut().unwrap().realized_pnl="999".parse().unwrap();let b=serde_json::to_vec(&r).unwrap();tx.execute("UPDATE portfolio_projection_cache SET report_json=?1,report_sha256=?2",params![b,bytes_hash(&b)])?;},

    _=>{tx.execute_batch("DROP TRIGGER trade_executions_no_update; UPDATE trade_executions SET quantity='999'")?;}
};Ok(())}).unwrap();
        }
        assert!(audit_cash_store(&db).is_err(), "{kind}");
        if kind != "cache" {
            assert!(store::load_snapshot(&db, &s.command.id).is_err());
        }
    }
}
#[test]
fn immutable_history_and_future_knowledge_survive_reopen() {
    let (dir, mut db) = database();
    let s = populate(&mut db);
    for sql in [
        "DELETE FROM portfolio_projection_snapshots",
        "UPDATE portfolio_projection_snapshots SET recorded_ms=0",
        "INSERT OR REPLACE INTO portfolio_projection_snapshots SELECT * FROM portfolio_projection_snapshots",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err())
    }
    let mut t = trade(
        99,
        nanfeng_core::trade_executions::TradeSide::Buy,
        "1",
        "1",
        DAY + 40,
    );
    t.recorded_ms = DAY + 999;
    nanfeng_storage::trade_executions::save(&mut db, &t).unwrap();
    assert_eq!(store::inspect(&db, &request()).unwrap(), s.report);
    drop(db);
    let db = nanfeng_storage::vault::EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&nanfeng_storage::vault::DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(store::load_snapshot(&db, &s.command.id).unwrap(), s);
}
