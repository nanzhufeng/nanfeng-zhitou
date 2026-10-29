#[path = "../test-support/registry_fixture.rs"]
mod registry;

use nanfeng_core::{
    cash_projection::BusinessPoint,
    events::{AccountContext, Evidence},
    liabilities::{
        LiabilityAction, LiabilityEvent, LiabilityFact, LiabilityHistory, LiabilityHistoryAction,
        LiabilityHistoryEvent, LiabilityKind, LiabilitySpec,
    },
};
use nanfeng_storage::{
    accounts, events, liabilities as store,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};

const DAY: i64 = 86_400_000;

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}

fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "independent encrypted liability fixture".into(),
        natural_key: format!("liability-store-{n}"),
        version: "1".into(),
        raw: format!("synthetic encrypted liability evidence {n}").into_bytes(),
    }
}

fn fact(n: u32, kind: LiabilityKind, amount: &str, day: i64) -> LiabilityEvent {
    LiabilityEvent {
        id: id(100 + n),
        context: context(),
        evidence: evidence(n),
        action: LiabilityAction::Record {
            fact: LiabilityFact {
                kind,
                amount: amount.parse().unwrap(),
                at: BusinessPoint {
                    effective_ms: day * DAY,
                    order: 1,
                    order_domain: "confirmed-liability-sequence".into(),
                },
            },
        },
        recorded_ms: day * DAY + 100,
    }
}

fn spec(known_ms: i64) -> LiabilitySpec {
    LiabilitySpec {
        context: context(),
        history: Some(LiabilityHistory {
            flat_at: BusinessPoint {
                effective_ms: 0,
                order: 0,
                order_domain: "confirmed-liability-sequence".into(),
            },
            recorded_ms: 50,
            evidence: evidence(90),
        }),
        to: BusinessPoint {
            effective_ms: 60 * DAY,
            order: u32::MAX,
            order_domain: "confirmed-liability-sequence".into(),
        },
        known_ms,
    }
}

fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("liabilities.db"),
        Some(&DatabaseKey::from_bytes([42; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash facts",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account registry",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "liability events",
            sql: store::SCHEMA,
        },
        Migration {
            version: 4,
            name: "liability history events",
            sql: store::HISTORY_SCHEMA,
        },
    ])
    .unwrap();
    registry::ready_account(&mut db, &context()).unwrap();
    (dir, db)
}

#[test]
fn zero_liability_history_revisions_are_immutable_and_survive_reopen() {
    let (dir, mut db) = database();
    let initial = LiabilityHistoryEvent {
        id: id(201),
        context: context(),
        evidence: evidence(201),
        action: LiabilityHistoryAction::Declare {
            history: LiabilityHistory {
                flat_at: BusinessPoint {
                    effective_ms: DAY,
                    order: 1,
                    order_domain: "confirmed-liability-history".into(),
                },
                recorded_ms: 10 * DAY,
                evidence: evidence(211),
            },
        },
        recorded_ms: 10 * DAY,
    };
    let revised = LiabilityHistoryEvent {
        id: id(202),
        context: context(),
        evidence: evidence(202),
        action: LiabilityHistoryAction::Revise {
            target: initial.id.clone(),
            history: LiabilityHistory {
                flat_at: BusinessPoint {
                    effective_ms: 2 * DAY,
                    order: 1,
                    order_domain: "confirmed-liability-history".into(),
                },
                recorded_ms: 20 * DAY,
                evidence: evidence(212),
            },
            reason: "new statement closes one more historical day".into(),
        },
        recorded_ms: 20 * DAY,
    };

    assert!(store::save_history(&mut db, &initial).unwrap());
    assert!(!store::save_history(&mut db, &initial).unwrap());
    assert_eq!(
        store::active_history(&db, &context(), 15 * DAY)
            .unwrap()
            .unwrap()
            .flat_at
            .effective_ms,
        DAY
    );
    assert!(store::save_history(&mut db, &revised).unwrap());
    assert_eq!(
        store::active_history(&db, &context(), 25 * DAY)
            .unwrap()
            .unwrap()
            .flat_at
            .effective_ms,
        2 * DAY
    );
    assert_eq!(store::audit_history(&db).unwrap().0, 2);
    let audit = events::audit_cash_store(&db).unwrap();
    assert_eq!(audit.audit_version, 59);
    assert_eq!(audit.liability_history_events, 2);

    let mut stale_branch = revised.clone();
    stale_branch.id = id(203);
    stale_branch.evidence = evidence(203);
    stale_branch.recorded_ms += 1;
    if let LiabilityHistoryAction::Revise {
        target, history, ..
    } = &mut stale_branch.action
    {
        *target = initial.id.clone();
        history.recorded_ms = stale_branch.recorded_ms;
    }
    assert!(store::save_history(&mut db, &stale_branch).is_err());

    for sql in [
        "UPDATE liability_history_events SET recorded_ms=0",
        "DELETE FROM liability_history_events",
        "INSERT OR REPLACE INTO liability_history_events SELECT * FROM liability_history_events",
    ] {
        assert!(
            db.write(|connection| connection.execute_batch(sql))
                .is_err()
        );
    }

    let before = store::list_history(&db, &context()).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("liabilities.db"),
        Some(&DatabaseKey::from_bytes([42; 32])),
    )
    .unwrap();
    assert_eq!(store::list_history(&db, &context()).unwrap(), before);
    assert_eq!(
        store::active_history(&db, &context(), 25 * DAY)
            .unwrap()
            .unwrap()
            .flat_at
            .effective_ms,
        2 * DAY
    );
}

#[test]
fn exact_liability_projection_survives_encrypted_reopen_without_cash_writes() {
    let (dir, mut db) = database();
    let facts = vec![
        fact(1, LiabilityKind::Borrow, "1000", 1),
        fact(2, LiabilityKind::InterestAccrual, "30", 30),
        fact(3, LiabilityKind::InterestPayment, "10", 40),
        fact(4, LiabilityKind::PrincipalRepayment, "250", 50),
    ];
    for event in &facts {
        assert!(store::save(&mut db, event).unwrap());
        assert!(!store::save(&mut db, event).unwrap());
    }
    let report = store::project(&db, &spec(70 * DAY)).unwrap();
    let audit = store::audit(&db).unwrap();
    assert_eq!(audit.0, 4);
    let global_audit = events::audit_cash_store(&db).unwrap();
    assert_eq!(global_audit.audit_version, 59);
    assert_eq!(global_audit.liability_events, 4);
    assert_eq!(report.outstanding_principal.to_string(), "750");
    assert_eq!(report.accrued_interest.to_string(), "20");
    assert_eq!(report.interest_expense.to_string(), "30");
    assert_eq!(report.cash_effect.to_string(), "740");
    assert_eq!(
        db.read(|connection| connection
            .query_row("SELECT COUNT(*) FROM cash_events", [], |row| row
                .get::<_, i64>(0)))
            .unwrap(),
        0
    );

    let mut changed = facts[0].clone();
    if let LiabilityAction::Record { fact } = &mut changed.action {
        fact.amount = "1001".parse().unwrap();
    }
    assert!(store::save(&mut db, &changed).is_err());
    for sql in [
        "UPDATE liability_events SET recorded_ms=0",
        "DELETE FROM liability_events",
        "INSERT OR REPLACE INTO liability_events SELECT * FROM liability_events",
    ] {
        assert!(
            db.write(|connection| connection.execute_batch(sql))
                .is_err()
        );
    }

    let before = store::list(&db, &context()).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("liabilities.db"),
        Some(&DatabaseKey::from_bytes([42; 32])),
    )
    .unwrap();
    assert_eq!(store::list(&db, &context()).unwrap(), before);
    assert_eq!(store::project(&db, &spec(70 * DAY)).unwrap(), report);
    assert_eq!(store::audit(&db).unwrap(), audit);
    assert_eq!(events::audit_cash_store(&db).unwrap(), global_audit);
}

#[test]
fn late_reversal_is_append_only_and_preserves_the_old_knowledge_prefix() {
    let (_, mut db) = database();
    let borrow = fact(1, LiabilityKind::Borrow, "1000", 1);
    let accrual = fact(2, LiabilityKind::InterestAccrual, "30", 30);
    store::save(&mut db, &borrow).unwrap();
    store::save(&mut db, &accrual).unwrap();

    let reversal = LiabilityEvent {
        id: id(103),
        context: context(),
        evidence: evidence(3),
        action: LiabilityAction::Reverse {
            target: accrual.id.clone(),
            reason: "late corrected interest statement".into(),
        },
        recorded_ms: 45 * DAY + 1,
    };
    store::save(&mut db, &reversal).unwrap();
    let mut replacement = fact(4, LiabilityKind::InterestAccrual, "25", 30);
    replacement.recorded_ms = 45 * DAY + 2;
    store::save(&mut db, &replacement).unwrap();

    assert_eq!(
        store::project(&db, &spec(40 * DAY))
            .unwrap()
            .accrued_interest
            .to_string(),
        "30"
    );
    assert_eq!(
        store::project(&db, &spec(70 * DAY))
            .unwrap()
            .accrued_interest
            .to_string(),
        "25"
    );

    let mut duplicate_reverse = reversal;
    duplicate_reverse.id = id(105);
    duplicate_reverse.evidence = evidence(5);
    duplicate_reverse.recorded_ms += 1;
    assert!(store::save(&mut db, &duplicate_reverse).is_err());
}

#[test]
fn missing_active_account_and_unknown_reversal_target_are_rejected_before_insert() {
    let (_, mut db) = database();
    let mut wrong = fact(1, LiabilityKind::Borrow, "100", 1);
    wrong.context.account = id(99);
    assert!(store::save(&mut db, &wrong).is_err());

    let reverse = LiabilityEvent {
        id: id(102),
        context: context(),
        evidence: evidence(2),
        action: LiabilityAction::Reverse {
            target: id(999),
            reason: "unknown target must fail".into(),
        },
        recorded_ms: 2 * DAY,
    };
    assert!(store::save(&mut db, &reverse).is_err());
    assert!(store::list(&db, &context()).unwrap().is_empty());
}

#[test]
fn global_financial_audit_rejects_liability_column_tampering() {
    let (_, mut db) = database();
    store::save(&mut db, &fact(1, LiabilityKind::Borrow, "100", 1)).unwrap();
    assert_eq!(events::audit_cash_store(&db).unwrap().liability_events, 1);

    db.write(|connection| {
        connection.execute_batch("DROP TRIGGER liability_events_no_update")?;
        connection.execute("UPDATE liability_events SET amount='999'", [])?;
        Ok(())
    })
    .unwrap();
    assert!(store::list(&db, &context()).is_err());
    assert!(events::audit_cash_store(&db).is_err());
}

#[test]
fn pre_history_liability_schema_retains_the_v58_audit_contract() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("liabilities-v58.db"),
        Some(&DatabaseKey::from_bytes([43; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash facts",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account registry",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "liability events",
            sql: store::SCHEMA,
        },
    ])
    .unwrap();
    registry::ready_account(&mut db, &context()).unwrap();
    let audit = events::audit_cash_store(&db).unwrap();
    assert_eq!(audit.audit_version, 58);
    assert_eq!(audit.liability_history_events, 0);
}
