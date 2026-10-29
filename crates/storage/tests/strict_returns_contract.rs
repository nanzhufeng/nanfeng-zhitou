#[path = "../test-support/strict_returns_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::strict_returns::*;
use nanfeng_storage::{events::audit_cash_store, strict_returns as store};
#[test]
fn strict_report_cache_and_idempotent_save_do_not_write_cash() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let before = counts(&db);
    let spec = fixture().1;
    let r = store::preview(&db, &spec).unwrap();
    assert_eq!(counts(&db), before);
    assert_eq!(r.money_pnl.unwrap().to_string(), "310");
    assert_eq!(store::save(&mut db, &spec).unwrap(), r);
    assert_eq!(store::save(&mut db, &spec).unwrap(), r);
    assert_eq!(
        store::refresh(&mut db, &context(), &spec.analysis.id).unwrap(),
        r
    );
    assert_eq!(
        store::load_cache(&db, &context(), &spec.analysis.id).unwrap(),
        r
    );
    assert_eq!(counts(&db), [3, 3, 1]);
    let a = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            a.audit_version,
            a.strict_return_reports,
            a.strict_return_caches
        ),
        (49, 1, 1)
    );
}
#[test]
fn later_confirmed_revision_preserves_old_report_and_cache() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &context(), &id(17300)).unwrap();
    let s = correct(&mut db);
    let new = store::save(&mut db, &s).unwrap();
    assert_eq!(new.cash.unwrap().closing.to_string(), "2360");
    assert_eq!(store::load(&db, &context(), &id(17300)).unwrap(), old);
    assert_eq!(store::load_cache(&db, &context(), &id(17300)).unwrap(), old);
    assert_eq!(counts(&db), [4, 4, 2]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn saved_unavailable_capital_or_fx_states_never_upgrade_to_computed() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    for (n, kind) in ["leverage", "fx", "estimated"].iter().enumerate() {
        let mut s = fixture().1;
        s.analysis.id = id(17310 + n as u32);
        match *kind {
            "leverage" => s.capital_regime = CapitalRegime::Leveraged,
            "fx" => s.report_currency = "EUR".into(),
            _ => s.analysis.valuations[0].confirmed = false,
        }
        let r = store::save(&mut db, &s).unwrap();
        assert!(matches!(r.twr, StrictTwrStatus::NotAvailable { .. }));
        assert_eq!(
            store::refresh(&mut db, &context(), &s.analysis.id).unwrap(),
            r
        );
    }
    assert_eq!(counts(&db), [3, 3, 3]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn self_hashed_result_or_omitted_cash_reference_fails_source_replay() {
    for kind in ["cache", "result", "records"] {
        let (_dir, mut db) = database();
        populate(&mut db);
        store::refresh(&mut db, &context(), &id(17300)).unwrap();
        forge(&mut db, kind);
        assert!(audit_cash_store(&db).is_err());
        assert!(store::load_cache(&db, &context(), &id(17300)).is_err());
        if kind == "cache" {
            store::refresh(&mut db, &context(), &id(17300)).unwrap();
            assert!(audit_cash_store(&db).is_ok());
        }
    }
}
#[test]
fn immutable_inputs_reject_overwrite_replacement_delete_and_cross_account_reads() {
    let (_dir, mut db) = database();
    populate(&mut db);
    for sql in [
        "UPDATE strict_return_reports SET recorded_ms=0",
        "DELETE FROM strict_return_reports",
        "INSERT OR REPLACE INTO strict_return_reports SELECT * FROM strict_return_reports",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err())
    }
    let mut s = fixture().1;
    s.report_currency = "EUR".into();
    assert!(store::save(&mut db, &s).is_err());
    let mut wrong = context();
    wrong.owner = id(17999);
    assert!(store::load(&db, &wrong, &id(17300)).is_err());
}
#[test]
fn report_and_cached_root_intervals_survive_database_reopen() {
    let (dir, mut db) = database();
    let r = populate(&mut db);
    store::refresh(&mut db, &context(), &id(17300)).unwrap();
    let expected = audit_cash_store(&db).unwrap();
    drop(db);
    let db = nanfeng_storage::vault::EncryptedDatabase::open(
        &dir.path().join("returns.db"),
        Some(&nanfeng_storage::vault::DatabaseKey::from_bytes([27; 32])),
    )
    .unwrap();
    assert_eq!(store::load_cache(&db, &context(), &id(17300)).unwrap(), r);
    assert_eq!(audit_cash_store(&db).unwrap(), expected);
}
