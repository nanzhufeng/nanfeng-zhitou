use nanfeng_core::{
    accounts::AccountState,
    securities::*,
    trade_executions::{TradeExecution, TradeSide},
};
use nanfeng_storage::{
    accounts::*,
    declared_cash_balances,
    events::audit_cash_store,
    import_duplicate_reviews, import_reconciliation, import_sessions, position_projection,
    securities::*,
    trade_cash_effects,
    trade_executions::{self, list, save},
    trade_ledger,
    vault::*,
};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn trade(n: u32) -> TradeExecution {
    TradeExecution {
        id: id(n),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        instrument: id(5),
        listing: id(6),
        listing_revision: 1,
        side: TradeSide::Buy,
        quantity: "1.25".parse().unwrap(),
        execution_price: "12.50".parse().unwrap(),
        fee: "0.10".parse().unwrap(),
        tax: "0".parse().unwrap(),
        currency: "USD".into(),
        trade_ms: 10,
        settlement_ms: 11,
        recorded_ms: 20,
        source: "synthetic".into(),
        dedup_id: format!("order-{n}"),
        source_version: "v1".into(),
        reverses: None,
    }
}
fn fixture() -> (tempfile::TempDir, EncryptedDatabase) {
    let d = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &d.path().join("t.db"),
        Some(&DatabaseKey::from_bytes([8; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "events",
            sql: nanfeng_storage::events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "securities",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "projection",
            sql: position_projection::SCHEMA,
        },
        Migration {
            version: 6,
            name: "trade cash effects",
            sql: trade_cash_effects::SCHEMA,
        },
        Migration {
            version: 7,
            name: "declared balances",
            sql: declared_cash_balances::SCHEMA,
        },
        Migration {
            version: 8,
            name: "trade ledger",
            sql: trade_ledger::SCHEMA,
        },
        Migration {
            version: 9,
            name: "import sessions",
            sql: import_sessions::SCHEMA,
        },
        Migration {
            version: 10,
            name: "duplicate reviews",
            sql: import_duplicate_reviews::SCHEMA,
        },
        Migration {
            version: 11,
            name: "import reconciliation",
            sql: import_reconciliation::SCHEMA,
        },
    ])
    .unwrap();
    register_currency(&mut db, &id(1), "USD", 2, 1).unwrap();
    set_currency_enabled(&mut db, &id(1), "USD", 1, true, 2).unwrap();
    open_account(&mut db, &id(1), &id(2), "USD", 3).unwrap();
    set_account_state(&mut db, &id(1), &id(2), 1, AccountState::Active, 4).unwrap();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(3),
            label: "local".into(),
        },
    )
    .unwrap();
    save_evidence(
        &mut db,
        IdentityEvidence {
            catalog: id(3),
            id: id(4),
            source: "synthetic".into(),
            record_key: "trade".into(),
            source_version: "v1".into(),
            raw: vec![1],
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_instrument(
        &mut db,
        Instrument {
            catalog: id(3),
            id: id(5),
            kind: InstrumentKind::Stock,
            name: "synthetic".into(),
            evidence: id(4),
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_listing(
        &mut db,
        ListingVersion {
            catalog: id(3),
            id: id(6),
            instrument: id(5),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: "Asia/Shanghai".into(),
            revision: 1,
            periods: vec![SymbolPeriod {
                symbol: "SYN".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(4),
            reason: "fixture".into(),
            recorded_ms: 2,
        },
    )
    .unwrap();
    (d, db)
}
#[test]
fn trades_are_immutable_deduplicated_and_not_positions() {
    let (_d, mut db) = fixture();
    let a = trade(10);
    assert!(save(&mut db, &a).unwrap());
    assert!(!save(&mut db, &a).unwrap());
    assert_eq!(list(&db, &id(1), &id(2)).unwrap(), vec![a]);
    let projection =
        position_projection::refresh(&mut db, &id(1), &id(2), &id(3), &id(5), "USD", 30).unwrap();
    assert_eq!(
        position_projection::load(&db, &id(1), &id(2), &id(3), &id(5), "USD", 30).unwrap(),
        projection
    );
    let context = nanfeng_core::events::AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    };
    let cash_effects =
        trade_cash_effects::refresh(&mut db, &context, 30, "100".parse().unwrap()).unwrap();
    assert_eq!(
        trade_cash_effects::load(&db, &context, 30, "100".parse().unwrap()).unwrap(),
        cash_effects
    );
    let opening = nanfeng_core::cash_reconciliation::DeclaredCashBalance {
        id: id(50),
        context: context.clone(),
        amount: "100".parse().unwrap(),
        effective_ms: 1,
        recorded_ms: 2,
        evidence: nanfeng_core::events::Evidence {
            source: "synthetic".into(),
            natural_key: "opening".into(),
            version: "v1".into(),
            raw: vec![1],
        },
        confidence: nanfeng_core::cash_reconciliation::BalanceConfidence::Confirmed,
    };
    let stated = nanfeng_core::cash_reconciliation::DeclaredCashBalance {
        id: id(51),
        context: context.clone(),
        amount: "84.275".parse().unwrap(),
        effective_ms: 30,
        recorded_ms: 31,
        evidence: nanfeng_core::events::Evidence {
            source: "synthetic".into(),
            natural_key: "cutoff".into(),
            version: "v1".into(),
            raw: vec![2],
        },
        confidence: nanfeng_core::cash_reconciliation::BalanceConfidence::Confirmed,
    };
    assert!(declared_cash_balances::save(&mut db, &opening).unwrap());
    assert!(declared_cash_balances::save(&mut db, &stated).unwrap());
    assert_eq!(
        declared_cash_balances::list(&db, &context).unwrap(),
        vec![opening.clone(), stated.clone()]
    );
    assert!(matches!(
        nanfeng_core::cash_reconciliation::reconcile(&opening, &stated, 30, &cash_effects.effects)
            .unwrap(),
        nanfeng_core::cash_reconciliation::Reconciliation::Matched { .. }
    ));
    let ledger = trade_ledger::refresh(&mut db, &context, 30, &opening.id, &stated.id).unwrap();
    assert_eq!(
        trade_ledger::load(&db, &context, 30, &opening.id, &stated.id).unwrap(),
        ledger
    );
    let audit = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            audit.audit_version,
            audit.trade_executions,
            audit.position_projection_caches,
            audit.trade_cash_effect_views,
            audit.declared_cash_balances,
            audit.trade_ledger_views,
            audit.import_sessions,
            audit.events
        ),
        (20, 1, 1, 1, 2, 1, 0, 0)
    );
    let raw=b"id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms\n00000000000000000000000000000031,buy,1,10,0,0,20,21,import-31,22";
    let preview =
        nanfeng_core::import_sessions::preview("session-1".into(), "synthetic.csv".into(), raw)
            .unwrap();
    assert!(import_sessions::save_preview(&mut db, &preview).unwrap());
    let template = nanfeng_core::import_sessions::SyntheticTradeTemplate {
        owner: id(1),
        account: id(2),
        catalog: id(3),
        instrument: id(5),
        listing: id(6),
        listing_revision: 1,
        currency: "USD".into(),
        source: "synthetic-import".into(),
        source_version: "v1".into(),
    };
    let confirmed = import_sessions::confirm_session(
        &mut db,
        "session-1",
        &preview.fingerprint,
        raw,
        &template,
    )
    .unwrap();
    assert_eq!(
        confirmed.state,
        nanfeng_core::import_sessions::ImportState::Confirmed
    );
    assert_eq!(list(&db, &id(1), &id(2)).unwrap().len(), 2);
    assert_eq!(
        import_sessions::confirm_session(
            &mut db,
            "session-1",
            &preview.fingerprint,
            raw,
            &template
        )
        .unwrap(),
        confirmed
    );
    assert!(
        import_sessions::confirm_session(
            &mut db,
            "session-1",
            &preview.fingerprint,
            b"bad",
            &template
        )
        .is_err()
    );
    assert_eq!(list(&db, &id(1), &id(2)).unwrap().len(), 2);
    let unavailable = import_reconciliation::refresh(
        &mut db,
        &context,
        "session-1",
        raw,
        &template,
        30,
        &opening.id,
        &stated.id,
    )
    .unwrap();
    assert!(matches!(
        unavailable.reconciliation_status,
        nanfeng_core::import_reconciliation::ReconciliationStatus::LedgerUnavailable { .. }
    ));
    // The import changes deterministic ledger inputs, so refresh that derived
    // view before producing the separate read-only import report.
    trade_ledger::refresh(&mut db, &context, 30, &opening.id, &stated.id).unwrap();
    let report = import_reconciliation::refresh(
        &mut db,
        &context,
        "session-1",
        raw,
        &template,
        30,
        &opening.id,
        &stated.id,
    )
    .unwrap();
    assert_eq!(report.execution_ids, vec![format!("{:032x}", 0x31)]);
    assert!(matches!(
        report.reconciliation_status,
        nanfeng_core::import_reconciliation::ReconciliationStatus::Difference { .. }
    ));
    assert_eq!(
        import_reconciliation::load(
            &db,
            &context,
            "session-1",
            raw,
            &template,
            30,
            &opening.id,
            &stated.id,
        )
        .unwrap(),
        report
    );
    assert!(
        import_reconciliation::load(
            &db,
            &context,
            "session-1",
            b"bad",
            &template,
            30,
            &opening.id,
            &stated.id,
        )
        .is_err()
    );
    let second = trade(17);
    save(&mut db, &second).unwrap();
    assert!(position_projection::load(&db, &id(1), &id(2), &id(3), &id(5), "USD", 30).is_err());
    assert!(trade_cash_effects::load(&db, &context, 30, "100".parse().unwrap()).is_err());
    assert!(trade_ledger::load(&db, &context, 30, &opening.id, &stated.id).is_err());
    assert!(
        import_reconciliation::load(
            &db,
            &context,
            "session-1",
            raw,
            &template,
            30,
            &opening.id,
            &stated.id,
        )
        .is_err()
    );
    assert_eq!(
        position_projection::refresh(&mut db, &id(1), &id(2), &id(3), &id(5), "USD", 30)
            .unwrap()
            .input_count,
        3
    );
    assert!(
        db.write(|tx| tx.execute("UPDATE trade_executions SET side='sell'", []))
            .is_err()
    );
    let mut duplicate = trade(11);
    duplicate.dedup_id = "order-10".into();
    assert!(save(&mut db, &duplicate).is_err());
}
#[test]
fn identity_currency_reversal_and_numeric_errors_are_rejected() {
    let (_d, mut db) = fixture();
    let mut wrong = trade(12);
    wrong.currency = "CNY".into();
    assert!(save(&mut db, &wrong).is_err());
    let mut numeric = trade(13);
    numeric.tax = "-0.01".parse().unwrap();
    assert!(save(&mut db, &numeric).is_err());
    let mut reverse = trade(14);
    reverse.reverses = Some(id(99));
    assert!(save(&mut db, &reverse).is_err());
    let original = trade(15);
    save(&mut db, &original).unwrap();
    let mut reversal = trade(16);
    reversal.reverses = Some(id(15));
    reversal.recorded_ms = 21;
    assert!(save(&mut db, &reversal).unwrap());
}
#[test]
fn tampered_json_or_relational_values_fail_read() {
    let (_d, mut db) = fixture();
    save(&mut db, &trade(20)).unwrap();
    db.write(|tx| {
        tx.execute("DROP TRIGGER trade_executions_no_update", [])?;
        tx.execute("UPDATE trade_executions SET currency='CNY'", [])
    })
    .unwrap();
    assert!(list(&db, &id(1), &id(2)).is_err());
}

#[test]
fn forged_near_review_rejects_all_but_exact_import_decision_confirms() {
    let (_d, mut db) = fixture();
    let raw=b"id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms\n00000000000000000000000000000031,buy,1,10,0,0,20,21,near-31,22\n00000000000000000000000000000032,buy,1,10,0,0,21,22,near-32,23";
    let template = nanfeng_core::import_sessions::SyntheticTradeTemplate {
        owner: id(1),
        account: id(2),
        catalog: id(3),
        instrument: id(5),
        listing: id(6),
        listing_revision: 1,
        currency: "USD".into(),
        source: "synthetic-import".into(),
        source_version: "v1".into(),
    };
    let bad =
        nanfeng_core::import_sessions::preview("near-bad".into(), "synthetic.csv".into(), raw)
            .unwrap();
    import_sessions::save_preview(&mut db, &bad).unwrap();
    let mapped = nanfeng_core::import_sessions::map_synthetic_csv(&bad, raw, &template).unwrap();
    let mut forged =
        nanfeng_core::import_duplicate_review::signals(&mapped[0], &mapped[1]).unwrap();
    forged.quantity_delta = "0.0000005".parse().unwrap();
    let record = nanfeng_core::import_duplicate_review::DuplicateReviewRecord {
        id: "review-bad".into(),
        session_id: "near-bad".into(),
        candidate_id: bad.candidates[1].id.clone(),
        against_candidate_id: bad.candidates[2].id.clone(),
        signals: forged,
        decision: nanfeng_core::import_duplicate_review::ReviewDecision::Import,
        reviewer_reason: "synthetic".into(),
        recorded_ms: 30,
        supersedes: None,
    };
    import_duplicate_reviews::save(&mut db, &record).unwrap();
    assert!(
        import_sessions::confirm_session(&mut db, "near-bad", &bad.fingerprint, raw, &template)
            .is_err()
    );
    assert_eq!(list(&db, &id(1), &id(2)).unwrap().len(), 0);
    assert!(import_sessions::load(&db, "near-bad", 2).is_err());
    let good =
        nanfeng_core::import_sessions::preview("near-good".into(), "synthetic.csv".into(), raw)
            .unwrap();
    import_sessions::save_preview(&mut db, &good).unwrap();
    let context = nanfeng_core::events::AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    };
    assert!(
        import_reconciliation::refresh(
            &mut db,
            &context,
            "near-good",
            raw,
            &template,
            30,
            &id(50),
            &id(51),
        )
        .is_err()
    );
    let exact = nanfeng_core::import_duplicate_review::signals(&mapped[0], &mapped[1]).unwrap();
    let ok = nanfeng_core::import_duplicate_review::DuplicateReviewRecord {
        id: "review-good".into(),
        session_id: "near-good".into(),
        candidate_id: good.candidates[1].id.clone(),
        against_candidate_id: good.candidates[2].id.clone(),
        signals: exact,
        decision: nanfeng_core::import_duplicate_review::ReviewDecision::Import,
        reviewer_reason: "synthetic".into(),
        recorded_ms: 31,
        supersedes: None,
    };
    import_duplicate_reviews::save(&mut db, &ok).unwrap();
    import_sessions::confirm_session(&mut db, "near-good", &good.fingerprint, raw, &template)
        .unwrap();
    assert_eq!(list(&db, &id(1), &id(2)).unwrap().len(), 2);
    assert_eq!(
        import_sessions::load(&db, "near-good", 2).unwrap().state,
        nanfeng_core::import_sessions::ImportState::Confirmed
    );
    let first_report = import_reconciliation::refresh(
        &mut db,
        &context,
        "near-good",
        raw,
        &template,
        30,
        &id(50),
        &id(51),
    )
    .unwrap();
    assert!(matches!(
        first_report.reconciliation_status,
        nanfeng_core::import_reconciliation::ReconciliationStatus::DeclaredBalanceUnavailable { .. }
    ));
    let revised = nanfeng_core::import_duplicate_review::DuplicateReviewRecord {
        id: "review-good-keep".into(),
        decision: nanfeng_core::import_duplicate_review::ReviewDecision::Keep,
        reviewer_reason: "changed after confirmation".into(),
        recorded_ms: 32,
        supersedes: Some(ok.id.clone()),
        ..ok
    };
    import_duplicate_reviews::save(&mut db, &revised).unwrap();
    assert!(
        import_reconciliation::load(
            &db,
            &context,
            "near-good",
            raw,
            &template,
            30,
            &id(50),
            &id(51),
        )
        .is_err()
    );
}
