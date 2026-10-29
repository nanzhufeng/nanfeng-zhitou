#[path = "../test-support/registry_fixture.rs"]
mod registry;

use nanfeng_core::{
    cash_projection::BusinessPoint,
    events::{AccountContext, Action, CashFact, Command, Evidence, NewEvent},
    liabilities::{
        LiabilityAction, LiabilityEvent, LiabilityFact, LiabilityHistory, LiabilityHistoryAction,
        LiabilityHistoryEvent, LiabilityKind,
    },
    liability_cash_reconciliation::{BindingAction, BindingEvent, Status},
};
use nanfeng_storage::{
    accounts, events, liabilities, liability_cash_bindings as bindings,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};

fn id(value: u32) -> String {
    format!("{value:032x}")
}
fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}
fn evidence(value: u32) -> Evidence {
    Evidence {
        source: "encrypted liability cash pairing".into(),
        natural_key: format!("binding-{value}"),
        version: "1".into(),
        raw: format!("synthetic encrypted pairing {value}").into_bytes(),
    }
}
fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("liability-cash.db"),
        Some(&DatabaseKey::from_bytes([44; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "liabilities",
            sql: liabilities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "liability histories",
            sql: liabilities::HISTORY_SCHEMA,
        },
        Migration {
            version: 5,
            name: "liability cash bindings",
            sql: bindings::SCHEMA,
        },
    ])
    .unwrap();
    registry::ready_account(&mut db, &context()).unwrap();
    (dir, db)
}
fn liability(value: u32, kind: LiabilityKind, amount: &str, ms: i64) -> LiabilityEvent {
    LiabilityEvent {
        id: id(100 + value),
        context: context(),
        evidence: evidence(value),
        action: LiabilityAction::Record {
            fact: LiabilityFact {
                kind,
                amount: amount.parse().unwrap(),
                at: BusinessPoint {
                    effective_ms: ms,
                    order: value,
                    order_domain: "liability-sequence".into(),
                },
            },
        },
        recorded_ms: ms + 10,
    }
}
fn binding(value: u32, liability_event: &str, cash_root: &str) -> BindingEvent {
    BindingEvent {
        id: id(300 + value),
        context: context(),
        evidence: evidence(300 + value),
        action: BindingAction::Pair {
            liability_event: liability_event.into(),
            cash_root: cash_root.into(),
        },
        recorded_ms: 1_000 + i64::from(value),
    }
}

#[test]
fn encrypted_pairing_is_append_only_and_reconciles_without_writing_cash() {
    let (dir, mut db) = database();
    let history = LiabilityHistoryEvent {
        id: id(90),
        context: context(),
        evidence: evidence(90),
        action: LiabilityHistoryAction::Declare {
            history: LiabilityHistory {
                flat_at: BusinessPoint {
                    effective_ms: 0,
                    order: 1,
                    order_domain: "liability-sequence".into(),
                },
                recorded_ms: 50,
                evidence: evidence(91),
            },
        },
        recorded_ms: 50,
    };
    liabilities::save_history(&mut db, &history).unwrap();
    let borrow = liability(1, LiabilityKind::Borrow, "100", 100);
    let repay = liability(2, LiabilityKind::PrincipalRepayment, "20", 300);
    liabilities::save(&mut db, &borrow).unwrap();
    liabilities::save(&mut db, &repay).unwrap();
    for (value, amount, ms) in [(1, "100", 100), (2, "-20", 300)] {
        events::append(
            &mut db,
            &Command {
                context: context(),
                id: id(400 + value),
                events: vec![NewEvent {
                    id: id(200 + value),
                    evidence: evidence(200 + value),
                    action: Action::Record {
                        fact: CashFact {
                            amount: amount.parse().unwrap(),
                            currency: "USD".into(),
                            effective_ms: ms,
                            order: value,
                            order_domain: "cash-sequence".into(),
                        },
                    },
                }],
            },
            || Ok(500 + i64::from(value)),
        )
        .unwrap();
    }
    let first = binding(1, &borrow.id, &id(201));
    let second = binding(2, &repay.id, &id(202));
    assert!(bindings::save(&mut db, &first).unwrap());
    assert!(!bindings::save(&mut db, &first).unwrap());
    assert!(bindings::save(&mut db, &second).unwrap());
    let report = bindings::report(&db, &context(), 2_000).unwrap();
    assert_eq!(
        (report.exact, report.unpaired, report.review_required),
        (2, 0, 0)
    );
    assert!(report.items.iter().all(|item| item.status == Status::Exact));
    let revoke = BindingEvent {
        id: id(303),
        context: context(),
        evidence: evidence(303),
        action: BindingAction::Revoke {
            target: second.id.clone(),
            reason: "cash statement association was incorrect".into(),
        },
        recorded_ms: 1_100,
    };
    bindings::save(&mut db, &revoke).unwrap();
    let after = bindings::report(&db, &context(), 2_000).unwrap();
    assert_eq!((after.exact, after.unpaired), (1, 1));
    for sql in [
        "UPDATE liability_cash_binding_events SET recorded_ms=0",
        "DELETE FROM liability_cash_binding_events",
        "INSERT OR REPLACE INTO liability_cash_binding_events SELECT * FROM liability_cash_binding_events",
    ] {
        assert!(
            db.write(|connection| connection.execute_batch(sql))
                .is_err()
        );
    }
    let frozen = bindings::list(&db, &context()).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("liability-cash.db"),
        Some(&DatabaseKey::from_bytes([44; 32])),
    )
    .unwrap();
    assert_eq!(bindings::list(&db, &context()).unwrap(), frozen);
    assert_eq!(bindings::report(&db, &context(), 2_000).unwrap(), after);
}
