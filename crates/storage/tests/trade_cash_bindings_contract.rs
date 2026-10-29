use nanfeng_core::{
    accounts::AccountState,
    events::{AccountContext, Action, CashFact, Command, Evidence, NewEvent},
    fx_rates::{FxRateObservation, FxStatus},
    fx_reporting::FxContext,
    market_sessions::MarketSessionStatus,
    portfolio_projection::ProjectionActor,
    securities::{
        IdentityEvidence, Instrument, InstrumentKind, ListingVersion, LocalCatalog, SymbolPeriod,
    },
    trade_cash_reconciliation::{BindingAction, BindingEvent, Status},
    trade_executions::{TradeExecution, TradeSide},
};
use nanfeng_storage::{
    accounts, events, fx_rates, fx_reporting, securities, trade_cash_bindings as bindings,
    trade_executions,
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
        source: "encrypted trade cash pairing".into(),
        natural_key: format!("binding-{value}"),
        version: "1".into(),
        raw: format!("synthetic encrypted trade pairing {value}").into_bytes(),
    }
}
fn trade(
    value: u32,
    side: TradeSide,
    quantity: &str,
    price: &str,
    fee: &str,
    tax: &str,
    settlement_ms: i64,
) -> TradeExecution {
    TradeExecution {
        id: id(100 + value),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        instrument: id(5),
        listing: id(6),
        listing_revision: 1,
        side,
        quantity: quantity.parse().unwrap(),
        execution_price: price.parse().unwrap(),
        fee: fee.parse().unwrap(),
        tax: tax.parse().unwrap(),
        currency: "USD".into(),
        trade_ms: settlement_ms - 10,
        settlement_ms,
        recorded_ms: settlement_ms - 5,
        source: "confirmed synthetic execution".into(),
        dedup_id: format!("execution-{value}"),
        source_version: "1".into(),
        reverses: None,
    }
}
fn binding(value: u32, trade_event: &str, cash_root: &str) -> BindingEvent {
    BindingEvent {
        id: id(300 + value),
        context: context(),
        evidence: evidence(300 + value),
        action: BindingAction::Pair {
            trade_event: trade_event.into(),
            cash_root: cash_root.into(),
        },
        recorded_ms: 1_000 + i64::from(value),
    }
}

fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("trade-cash.db"),
        Some(&DatabaseKey::from_bytes([45; 32])),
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
            name: "securities",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "trade cash bindings",
            sql: bindings::SCHEMA,
        },
        Migration {
            version: 6,
            name: "fx rates",
            sql: fx_rates::SCHEMA,
        },
        Migration {
            version: 7,
            name: "fx reporting facts",
            sql: fx_reporting::FACT_SCHEMA,
        },
    ])
    .unwrap();
    accounts::register_currency(&mut db, &id(1), "USD", 2, 1).unwrap();
    accounts::set_currency_enabled(&mut db, &id(1), "USD", 1, true, 2).unwrap();
    accounts::register_currency(&mut db, &id(1), "EUR", 2, 2).unwrap();
    accounts::set_currency_enabled(&mut db, &id(1), "EUR", 1, true, 3).unwrap();
    accounts::open_account(&mut db, &id(1), &id(2), "USD", 3).unwrap();
    accounts::set_account_state(&mut db, &id(1), &id(2), 1, AccountState::Active, 4).unwrap();
    securities::create_catalog(
        &mut db,
        LocalCatalog {
            id: id(3),
            label: "local".into(),
        },
    )
    .unwrap();
    securities::save_evidence(
        &mut db,
        IdentityEvidence {
            catalog: id(3),
            id: id(4),
            source: "synthetic".into(),
            record_key: "trade pairing".into(),
            source_version: "1".into(),
            raw: vec![1],
            recorded_ms: 1,
        },
    )
    .unwrap();
    securities::save_instrument(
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
    securities::save_listing(
        &mut db,
        ListingVersion {
            catalog: id(3),
            id: id(6),
            instrument: id(5),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: "Etc/UTC".into(),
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
    securities::save_listing(
        &mut db,
        ListingVersion {
            catalog: id(3),
            id: id(7),
            instrument: id(5),
            venue: "XEUR".into(),
            currency: "EUR".into(),
            timezone: "Etc/UTC".into(),
            revision: 1,
            periods: vec![SymbolPeriod {
                symbol: "SYNE".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(4),
            reason: "foreign-currency fixture".into(),
            recorded_ms: 2,
        },
    )
    .unwrap();
    (dir, db)
}

#[test]
fn encrypted_cross_currency_pair_replays_confirmed_fx_without_writing_cash() {
    let (dir, mut db) = database();
    let mut buy = trade(9, TradeSide::Buy, "2", "10", "1", "1", 100);
    buy.listing = id(7);
    buy.currency = "EUR".into();
    trade_executions::save(&mut db, &buy).unwrap();
    events::append(
        &mut db,
        &Command {
            context: context(),
            id: id(490),
            events: vec![NewEvent {
                id: id(290),
                evidence: evidence(290),
                action: Action::Record {
                    fact: CashFact {
                        amount: "-24.2".parse().unwrap(),
                        currency: "USD".into(),
                        effective_ms: 100,
                        order: 1,
                        order_domain: "cash-sequence".into(),
                    },
                },
            }],
        },
        || Ok(500),
    )
    .unwrap();
    let rate = FxRateObservation {
        id: id(501),
        base_currency: "EUR".into(),
        quote_currency: "USD".into(),
        rate: Some("1.1".parse().unwrap()),
        effective_ms: 100,
        recorded_ms: 100,
        source: "confirmed synthetic fx".into(),
        semantic_version: "1".into(),
        status: FxStatus::Official,
    };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(
        &mut db,
        &FxContext {
            id: id(502),
            owner: id(1),
            observation_id: rate.id.clone(),
            timezone: "Etc/UTC".into(),
            utc_offset_minutes: 0,
            market_date: "1970-01-01".into(),
            session: MarketSessionStatus::Trading,
            source: rate.source.clone(),
            evidence: "confirmed direct EUR/USD settlement rate".into(),
            confirmed_by: id(1),
            recorded_ms: 101,
        },
        &ProjectionActor::Human { user_id: id(1) },
    )
    .unwrap();
    let pair = BindingEvent {
        id: id(390),
        context: context(),
        evidence: evidence(390),
        action: BindingAction::PairFx {
            trade_event: buy.id,
            cash_root: id(290),
            max_age_ms: 100,
            currency_path: vec!["EUR".into(), "USD".into()],
        },
        recorded_ms: 1_001,
    };
    assert!(bindings::save(&mut db, &pair).unwrap());
    let report = bindings::report(&db, &context(), 2_000).unwrap();
    let item = &report.items[0];
    assert_eq!(item.status, Status::Exact);
    assert_eq!(item.expected_trade_cash.to_string(), "-22");
    assert_eq!(item.expected_cash.unwrap().to_string(), "-24.2");
    assert_eq!(item.fx.as_ref().unwrap().observation_ids, vec![id(501)]);
    assert_eq!(
        events::read_journal(&db, &context())
            .unwrap()
            .records()
            .len(),
        1
    );

    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("trade-cash.db"),
        Some(&DatabaseKey::from_bytes([45; 32])),
    )
    .unwrap();
    assert_eq!(bindings::report(&db, &context(), 2_000).unwrap(), report);
    assert_eq!(
        events::read_journal(&db, &context())
            .unwrap()
            .records()
            .len(),
        1
    );
}

#[test]
fn encrypted_trade_pairing_is_append_only_and_never_writes_an_extra_cash_fact() {
    let (dir, mut db) = database();
    let buy = trade(1, TradeSide::Buy, "2", "10", "1", "1", 100);
    let sell = trade(2, TradeSide::Sell, "1", "15", "0.5", "0.5", 200);
    trade_executions::save(&mut db, &buy).unwrap();
    trade_executions::save(&mut db, &sell).unwrap();
    for (value, amount, ms) in [(1, "-22", 100), (2, "14", 200)] {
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
    let first = binding(1, &buy.id, &id(201));
    let second = binding(2, &sell.id, &id(202));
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
    let journal_before = events::read_journal(&db, &context()).unwrap();
    assert_eq!(journal_before.records().len(), 2);
    for sql in [
        "UPDATE trade_cash_binding_events SET recorded_ms=0",
        "DELETE FROM trade_cash_binding_events",
        "INSERT OR REPLACE INTO trade_cash_binding_events SELECT * FROM trade_cash_binding_events",
    ] {
        assert!(
            db.write(|connection| connection.execute_batch(sql))
                .is_err()
        );
    }
    let frozen = bindings::list(&db, &context()).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("trade-cash.db"),
        Some(&DatabaseKey::from_bytes([45; 32])),
    )
    .unwrap();
    assert_eq!(bindings::list(&db, &context()).unwrap(), frozen);
    assert_eq!(bindings::report(&db, &context(), 2_000).unwrap(), after);
    let journal_after = events::read_journal(&db, &context()).unwrap();
    assert_eq!(journal_after.records().len(), 2);
}
