#[path = "../test-support/fx_reporting_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    fx_reporting::{ACTION_MARKET_VALUE_VERSION, ConversionStatus, FxReportStatus, PATH_VERSION},
    portfolio_projection::ProjectionActor,
    strict_returns::StrictTwrStatus,
};
use nanfeng_storage::{
    events::audit_cash_store,
    fx_reporting as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
#[test]
fn human_confirmation_is_idempotent_and_readonly_reports_keep_native_facts() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let before = counts(&db);
    let c = command(&db, &request(), 22700);
    assert_eq!(counts(&db), before);
    assert!(store::save_snapshot(&mut db, &c, &ProjectionActor::Automated).is_err());
    assert!(store::save_context(&mut db, &fx().contexts[0], &ProjectionActor::Automated).is_err());
    let s = store::save_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(store::save_snapshot(&mut db, &c, &human()).unwrap(), s);
    assert!(!store::save_context(&mut db, &fx().contexts[0], &human()).unwrap());
    let r = store::refresh(&mut db, &id(22750), &request()).unwrap();
    assert_eq!(r.status, FxReportStatus::Ready);
    assert_eq!(r.holding_total.unwrap().to_string(), "3562.5");
    assert_eq!(r.cash_total.unwrap().to_string(), "590");
    assert_eq!(&counts(&db)[..2], &before[..2]);
    let a = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            a.audit_version,
            a.fx_reporting_contexts,
            a.fx_reporting_snapshots,
            a.fx_reporting_caches
        ),
        (53, 1, 1, 1)
    );
}

#[test]
fn action_market_value_binding_replays_from_two_confirmed_snapshots_after_reopen() {
    let (dir, mut db) = database();
    prepare_action_market_value(&mut db);
    let request = action_market_value_request();
    let report = store::inspect(&db, &request).unwrap();
    assert_eq!(report.version, ACTION_MARKET_VALUE_VERSION);
    assert_eq!(report.status, FxReportStatus::Ready, "{:?}", report.issues);
    assert_eq!(
        report.holdings[0].native_amount.unwrap().to_string(),
        "2000"
    );
    assert_eq!(
        report.holdings[0]
            .conversion
            .as_ref()
            .unwrap()
            .amount
            .unwrap()
            .to_string(),
        "1800"
    );
    let command = command(&db, &request, 22720);
    let frozen = store::save_snapshot(&mut db, &command, &human()).unwrap();
    assert_eq!(
        store::refresh(&mut db, &id(22760), &request).unwrap(),
        frozen.report
    );
    let mut missing_market = request.clone();
    missing_market.action_market_value_bindings[0].market_snapshot_id = id(19699);
    assert!(store::inspect(&db, &missing_market).is_err());

    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("fx.db"),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22720)).unwrap(),
        frozen
    );
    assert_eq!(store::inspect(&db, &request).unwrap(), report);
}
#[test]
fn shanghai_context_is_human_confirmed_audited_and_frozen_with_exact_totals() {
    let (_dir, mut db) = database();
    prepare_native(&mut db);
    for r in shanghai_fx().rates {
        nanfeng_storage::fx_rates::save(&mut db, &r).unwrap();
    }
    let context = shanghai_fx().contexts.remove(0);
    assert!(store::save_context(&mut db, &context, &ProjectionActor::Automated).is_err());
    assert!(store::save_context(&mut db, &context, &human()).unwrap());
    let q = request();
    let report = store::inspect(&db, &q).unwrap();
    assert_eq!(report.status, FxReportStatus::Ready, "{:?}", report.issues);
    assert_eq!(report.holding_total.unwrap().to_string(), "3562.5");
    assert_eq!(report.cash_total.unwrap().to_string(), "590");
    let command = command(&db, &q, 22710);
    let frozen = store::save_snapshot(&mut db, &command, &human()).unwrap();
    assert_eq!(
        frozen.report.inputs.fx.contexts[0].timezone,
        "Asia/Shanghai"
    );
    assert_eq!(frozen.report.inputs.fx.contexts[0].utc_offset_minutes, 480);
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22710)).unwrap(),
        frozen
    );
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn explicit_path_snapshot_cache_and_reopen_freeze_every_leg_then_stale_on_conflict() {
    let (dir, mut db) = database();
    prepare_path(&mut db);
    let q = path_request();
    let current = store::inspect(&db, &q).unwrap();
    assert_eq!(current.version, PATH_VERSION);
    assert_eq!(
        current.status,
        FxReportStatus::Ready,
        "{:?}",
        current.issues
    );
    let conversion = current
        .cash
        .iter()
        .find(|component| component.native_currency == "USD")
        .unwrap()
        .conversion
        .as_ref()
        .unwrap();
    assert_eq!(conversion.status, ConversionStatus::ExplicitPath);
    assert_eq!(conversion.currency_path, vec!["USD", "GBP", "EUR"]);
    assert_eq!(conversion.legs.len(), 2);

    let command = command(&db, &q, 22700);
    let frozen = store::save_snapshot(&mut db, &command, &human()).unwrap();
    store::refresh(&mut db, &id(22750), &q).unwrap();
    let audit = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            audit.fx_reporting_contexts,
            audit.fx_reporting_snapshots,
            audit.fx_reporting_caches
        ),
        (2, 1, 1)
    );

    late_path_conflict(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(22750)).is_err());
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22700)).unwrap(),
        frozen
    );
    let conflicted = store::refresh(&mut db, &id(22750), &q).unwrap();
    assert_eq!(conflicted.status, FxReportStatus::Partial);
    assert!(conflicted.holding_total.is_none() && conflicted.cash_total.is_none());
    assert!(audit_cash_store(&db).is_ok());

    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("fx.db"),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22700)).unwrap(),
        frozen
    );
    assert_eq!(store::inspect(&db, &q).unwrap(), conflicted);
}

#[test]
fn self_hashed_path_source_omission_cannot_rewrite_the_frozen_route() {
    let (_dir, mut db) = database();
    prepare_path(&mut db);
    let q = path_request();
    let command = command(&db, &q, 22700);
    store::save_snapshot(&mut db, &command, &human()).unwrap();
    assert!(audit_cash_store(&db).is_ok());
    forge(&mut db, "omission");
    assert!(store::load_snapshot(&db, &id(15000), &id(22700)).is_err());
    assert!(audit_cash_store(&db).is_err());
}

#[test]
fn mixed_context_append_stales_cache_and_blocks_current_without_changing_shanghai_snapshot() {
    let (_dir, mut db) = database();
    prepare_shanghai(&mut db);
    let q = request();
    let command = command(&db, &q, 22710);
    let frozen = store::save_snapshot(&mut db, &command, &human()).unwrap();
    store::refresh(&mut db, &id(22750), &q).unwrap();
    conflicting_utc_context(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(22750)).is_err());
    assert!(audit_cash_store(&db).is_err());
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22710)).unwrap(),
        frozen
    );
    let current = store::refresh(&mut db, &id(22750), &q).unwrap();
    assert_eq!(current.status, FxReportStatus::Partial);
    assert!(current.holding_total.is_none() && current.cash_total.is_none());
    assert!(current.holdings.iter().any(|v| {
        v.conversion.as_ref().and_then(|c| c.issue.as_deref()) == Some("fx_context_conflict")
    }));
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn backdated_fx_append_invalidates_cache_and_preserves_frozen_report() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &id(22750), &request()).unwrap();
    let native = counts(&db)[..2].to_vec();
    late(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(22750)).is_err());
    assert!(audit_cash_store(&db).is_err());
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22700)).unwrap(),
        old
    );
    let current = store::refresh(&mut db, &id(22750), &request()).unwrap();
    assert_eq!(current.status, FxReportStatus::Partial);
    assert!(current.holding_total.is_none());
    assert!(current.cash_total.is_none());
    assert_eq!(&counts(&db)[..2], &native);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn historical_fx_replays_strict_cash_backed_returns_without_rewriting_journal() {
    let (_dir, mut db) = database();
    let q = prepare_return(&mut db);
    let before = counts(&db);
    let c = command(&db, &q, 22701);
    let s = store::save_snapshot(&mut db, &c, &human()).unwrap();
    let r = &s.report.returns[0];
    assert_eq!(r.report_money_pnl.unwrap().to_string(), "6240");
    assert!(
        matches!(&r.twr,StrictTwrStatus::Certified{numerator,denominator,..} if numerator=="96"&&denominator=="25")
    );
    assert_eq!(
        s.report.inputs.returns[0].money_pnl.unwrap().to_string(),
        "310"
    );
    assert_eq!(&counts(&db)[..2], &before[..2]);
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22701)).unwrap(),
        s
    );
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn missing_context_or_opening_cash_stays_unavailable_and_native_values_survive() {
    let (_dir, mut db) = database();
    prepare_native(&mut db);
    for r in fx().rates {
        nanfeng_storage::fx_rates::save(&mut db, &r).unwrap();
    }
    let mut q = request();
    q.cash[0].opening = None;
    let r = store::inspect(&db, &q).unwrap();
    assert_eq!(r.status, FxReportStatus::Partial);
    assert!(r.cash_total.is_none());
    assert!(r.holding_total.is_none());
    assert!(r.holdings.iter().all(|v| v.native_amount.is_some()));
    let c = command(&db, &q, 22700);
    let s = store::save_snapshot(&mut db, &c, &human()).unwrap();
    prepare_fx(&mut db);
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22700)).unwrap(),
        s
    );
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn self_hashed_forged_cache_context_snapshot_and_source_omissions_fail_replay() {
    for kind in ["cache", "context", "snapshot", "omission"] {
        let (_dir, mut db) = database();
        populate(&mut db);
        store::refresh(&mut db, &id(22750), &request()).unwrap();
        assert!(audit_cash_store(&db).is_ok());
        forge(&mut db, kind);
        assert!(audit_cash_store(&db).is_err(), "{kind}");
        if kind == "cache" {
            store::refresh(&mut db, &id(22750), &request()).unwrap();
            assert!(audit_cash_store(&db).is_ok());
        } else {
            assert!(store::load_snapshot(&db, &id(15000), &id(22700)).is_err());
        }
    }
}
#[test]
fn immutable_facts_owner_scope_and_reopen_preserve_report() {
    let (dir, mut db) = database();
    let old = populate(&mut db);
    for table in ["fx_reporting_contexts", "fx_reporting_snapshots"] {
        for sql in [
            format!("DELETE FROM {table}"),
            format!("UPDATE {table} SET owner=owner"),
            format!("INSERT OR REPLACE INTO {table} SELECT * FROM {table}"),
        ] {
            assert!(db.write(|tx| tx.execute(&sql, [])).is_err());
        }
    }
    assert!(store::load_snapshot(&db, &id(15001), &id(22700)).is_err());
    let mut q = request();
    q.owner = id(15001);
    assert!(store::inspect(&db, &q).is_err());
    q.cash.clear();
    assert!(
        store::inspect(&db, &q).is_err(),
        "holding-only requests must not expose another owner's frozen facts"
    );
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("fx.db"),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(22700)).unwrap(),
        old
    );
    assert!(audit_cash_store(&db).is_ok());
}
