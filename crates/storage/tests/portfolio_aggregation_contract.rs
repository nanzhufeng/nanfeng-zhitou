#[path = "../test-support/portfolio_aggregation_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    portfolio_aggregation::{AggregateStatus, TransferBoundary},
    portfolio_projection::ProjectionActor,
};
use nanfeng_storage::{
    events::audit_cash_store,
    portfolio_aggregation as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
#[test]
fn late_trade_or_cash_requires_new_account_snapshot_without_changing_old_portfolio() {
    for kind in ["trade", "cash"] {
        let (_dir, mut db) = database();
        let old = populate(&mut db);
        store::refresh(&mut db, &id(31450), &request()).unwrap();
        if kind == "trade" {
            let mut t = holding(0).report.inputs.trades.remove(0);
            t.id = id(31980);
            t.dedup_id = "synthetic-late-account-trade".into();
            t.trade_ms = END - 50;
            t.settlement_ms = END - 49;
            t.recorded_ms = KNOWN - 1;
            nanfeng_storage::trade_executions::save(&mut db, &t).unwrap();
        } else {
            use nanfeng_core::events::{Action, CashFact, Command, NewEvent};
            nanfeng_storage::events::append(
                &mut db,
                &Command {
                    context: context(0),
                    id: id(31992),
                    events: vec![NewEvent {
                        id: id(31991),
                        evidence: evidence(31991),
                        action: Action::Record {
                            fact: CashFact {
                                amount: "1".parse().unwrap(),
                                currency: "USD".into(),
                                effective_ms: END - 50,
                                order: 1,
                                order_domain: "confirmed".into(),
                            },
                        },
                    }],
                },
                || Ok(KNOWN - 1),
            )
            .unwrap();
        }
        assert!(store::load_cache(&db, &id(15000), &id(31450)).is_err());
        assert_eq!(
            store::load_snapshot(&db, &id(15000), &id(31400)).unwrap(),
            old
        );
        let r = store::refresh(&mut db, &id(31450), &request()).unwrap();
        assert_eq!(r.status, AggregateStatus::Blocked);
        assert!(r.holding_total.is_none() && r.cash_total.is_none() && r.money_pnl.is_none());
        assert!(
            r.members[0]
                .issues
                .iter()
                .any(|s| s.starts_with("uncovered_account_")),
            "{kind}"
        );
        assert!(audit_cash_store(&db).is_ok());
    }
}
#[test]
fn complete_explicit_accounts_aggregate_without_writing_financial_facts() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let before = counts(&db);
    let c = command(&db, &request(), 31400);
    assert_eq!(counts(&db), before);
    assert!(store::save_snapshot(&mut db, &c, &ProjectionActor::Automated).is_err());
    let old = store::save_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(store::save_snapshot(&mut db, &c, &human()).unwrap(), old);
    let r = store::refresh(&mut db, &id(31450), &request()).unwrap();
    assert_eq!(r.status, AggregateStatus::Ready, "{:?}", r.issues);
    assert_eq!(r.holding_total.unwrap().to_string(), "3562.5");
    assert_eq!(r.cash_total.unwrap().to_string(), "590");
    assert_eq!(r.money_pnl.unwrap().to_string(), "352.5");
    assert_eq!(&counts(&db)[..3], &before[..3]);
    let a = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            a.audit_version,
            a.portfolio_aggregate_snapshots,
            a.portfolio_aggregate_caches
        ),
        (55, 1, 1)
    );
}
#[test]
fn appended_account_does_not_expand_selection_and_late_fx_does_not_rewrite_old_report() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &id(31450), &request()).unwrap();
    append_account(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(31450)).is_err());
    let r = store::refresh(&mut db, &id(31450), &request()).unwrap();
    assert_eq!(r, old.report);
    late_fx(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(31450)).is_err());
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(31400)).unwrap(),
        old
    );
    assert!(audit_cash_store(&db).is_err());
    let r = store::refresh(&mut db, &id(31450), &request()).unwrap();
    assert_eq!(r.status, AggregateStatus::Blocked);
    assert!(r.money_pnl.is_none());
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn missing_foreign_or_uncertain_member_keeps_explicit_blocking_reasons() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    for case in ["missing", "foreign", "boundary", "period"] {
        let mut q = request();
        match case {
            "missing" => q.members[1].fx_snapshot_id = id(39999),
            "foreign" => q.members[1].context.owner = id(99999),
            "boundary" => q.boundary = TransferBoundary::Unknown,
            _ => q.from_ms += 1,
        };
        let r = store::inspect(&db, &q).unwrap();
        assert_eq!(r.status, AggregateStatus::Blocked, "{case}");
        assert!(r.holding_total.is_none() && r.cash_total.is_none() && r.money_pnl.is_none());
        if case == "foreign" {
            assert!(r.inputs.members[1].snapshot.is_none());
            assert!(r.inputs.members[1].account.is_none());
        }
    }
}
#[test]
fn forged_cache_snapshot_member_and_omission_fail_complete_source_replay() {
    for kind in ["cache", "snapshot", "member", "omission"] {
        let (_dir, mut db) = database();
        populate(&mut db);
        store::refresh(&mut db, &id(31450), &request()).unwrap();
        assert!(audit_cash_store(&db).is_ok());
        forge(&mut db, kind);
        assert!(audit_cash_store(&db).is_err(), "{kind}");
        if kind == "cache" {
            store::refresh(&mut db, &id(31450), &request()).unwrap();
            assert!(audit_cash_store(&db).is_ok());
        } else {
            assert!(store::load_snapshot(&db, &id(15000), &id(31400)).is_err());
        }
    }
}
#[test]
fn account_closure_preserves_old_registry_revision_and_snapshot_knowledge() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    let c = context(0);
    let a = nanfeng_storage::accounts::read_account(&db, &c.owner, &c.account).unwrap();
    nanfeng_storage::accounts::set_account_state(
        &mut db,
        &c.owner,
        &c.account,
        a.revision,
        nanfeng_core::accounts::AccountState::Closed,
        KNOWN - 1,
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(31400)).unwrap(),
        old
    );
    let r = store::inspect(&db, &request()).unwrap();
    assert_eq!(r.status, AggregateStatus::Ready);
    assert_eq!(r.members[0].account_revision, Some(3));
    assert_eq!(old.report.members[0].account_revision, Some(2));
    assert_eq!(r.money_pnl, old.report.money_pnl);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn immutable_owner_bound_snapshot_survives_reopen_and_rejects_early_confirmation() {
    let (dir, mut db) = database();
    prepare(&mut db);
    let mut c = command(&db, &request(), 31400);
    c.confirmed_ms = KNOWN;
    assert!(store::save_snapshot(&mut db, &c, &human()).is_err());
    c.confirmed_ms = KNOWN + 2;
    let old = store::save_snapshot(&mut db, &c, &human()).unwrap();
    assert!(store::load_snapshot(&db, &id(15001), &id(31400)).is_err());
    for sql in [
        "DELETE FROM portfolio_aggregate_snapshots",
        "UPDATE portfolio_aggregate_snapshots SET owner=owner",
        "INSERT OR REPLACE INTO portfolio_aggregate_snapshots SELECT * FROM portfolio_aggregate_snapshots",
    ] {
        assert!(db.write(|tx| tx.execute(sql, [])).is_err());
    }
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("fx.db"),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(31400)).unwrap(),
        old
    );
    assert!(audit_cash_store(&db).is_ok());
}
