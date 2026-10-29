use nanfeng_core::{
    events::{AccountContext, Action, CashFact, Evidence, Journal, NewEvent},
    fx_rates::{FxRateObservation, FxStatus},
    fx_reporting::{FxContext, FxInputs},
    market_sessions::MarketSessionStatus,
    trade_cash_reconciliation::{
        BindingAction, BindingEvent, ReconciliationError, Status, reconcile, reconcile_with_fx,
    },
    trade_executions::{TradeExecution, TradeSide},
};

fn id(value: u32) -> String {
    format!("{value:032x}")
}

fn fx_leg(
    rate_id: u32,
    context_id: u32,
    base: &str,
    quote: &str,
    rate: &str,
) -> (FxRateObservation, FxContext) {
    let source = format!("confirmed synthetic {base}/{quote} fx");
    (
        FxRateObservation {
            id: id(rate_id),
            base_currency: base.into(),
            quote_currency: quote.into(),
            rate: Some(rate.parse().unwrap()),
            effective_ms: 100,
            recorded_ms: 100,
            source: source.clone(),
            semantic_version: "1".into(),
            status: FxStatus::Official,
        },
        FxContext {
            id: id(context_id),
            owner: id(1),
            observation_id: id(rate_id),
            timezone: "Etc/UTC".into(),
            utc_offset_minutes: 0,
            market_date: "1970-01-01".into(),
            session: MarketSessionStatus::Trading,
            source,
            evidence: format!("independent direct {base}/{quote} settlement rate"),
            confirmed_by: id(1),
            recorded_ms: 101,
        },
    )
}

fn fx_inputs() -> FxInputs {
    let (rate, context) = fx_leg(501, 502, "EUR", "USD", "1.1");
    FxInputs {
        rates: vec![rate],
        contexts: vec![context],
    }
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
        source: "independent trade cash pairing".into(),
        natural_key: format!("trade-cash-{value}"),
        version: "1".into(),
        raw: format!("synthetic trade cash evidence {value}").into_bytes(),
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
        instrument: id(4),
        listing: id(5),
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
        source: "independent confirmed execution".into(),
        dedup_id: format!("execution-{value}"),
        source_version: "1".into(),
        reverses: None,
    }
}
fn cash(value: u32, amount: &str, ms: i64) -> NewEvent {
    NewEvent {
        id: id(200 + value),
        evidence: evidence(100 + value),
        action: Action::Record {
            fact: CashFact {
                amount: amount.parse().unwrap(),
                currency: "USD".into(),
                effective_ms: ms,
                order: value,
                order_domain: "confirmed-cash-sequence".into(),
            },
        },
    }
}
fn binding(value: u32, trade_event: &str, cash_root: &str) -> BindingEvent {
    BindingEvent {
        id: id(300 + value),
        context: context(),
        evidence: evidence(200 + value),
        action: BindingAction::Pair {
            trade_event: trade_event.into(),
            cash_root: cash_root.into(),
        },
        recorded_ms: 1_000 + i64::from(value),
    }
}

#[test]
fn settled_trade_cash_includes_fees_and_taxes_but_pending_trade_does_not_require_pairing() {
    let buy = trade(1, TradeSide::Buy, "2", "10", "1", "1", 100);
    let sell = trade(2, TradeSide::Sell, "1", "15", "0.5", "0.5", 200);
    let pending = trade(3, TradeSide::Buy, "1", "5", "0", "0", 400);
    let mut journal = Journal::new(context()).unwrap();
    let buy_cash = journal.push(cash(1, "-22", 100), 1, 500).unwrap();
    let sell_cash = journal.push(cash(2, "14", 200), 2, 600).unwrap();
    let bindings = vec![
        binding(1, &buy.id, &buy_cash.root),
        binding(2, &sell.id, &sell_cash.root),
    ];
    let report = reconcile(
        &[buy.clone(), sell.clone(), pending],
        &journal,
        &bindings,
        i64::MAX,
        300,
        2_000,
    )
    .unwrap();
    assert_eq!(
        (
            report.items.len(),
            report.exact,
            report.unpaired,
            report.review_required
        ),
        (2, 2, 0, 0)
    );
    assert_eq!(report.items[0].expected_cash.unwrap().to_string(), "-22");
    assert_eq!(report.items[1].expected_cash.unwrap().to_string(), "14");
    assert!(report.items.iter().all(|item| item.status == Status::Exact));

    let duplicate = binding(3, &sell.id, &buy_cash.root);
    assert_eq!(
        reconcile(
            &[buy, sell],
            &journal,
            &[bindings[0].clone(), duplicate],
            i64::MAX,
            300,
            2_000
        )
        .unwrap_err(),
        ReconciliationError::DuplicatePair
    );
}

#[test]
fn cash_change_or_wrong_settlement_is_never_reported_as_an_exact_trade_pair() {
    let buy = trade(1, TradeSide::Buy, "2", "10", "1", "1", 100);
    let mut journal = Journal::new(context()).unwrap();
    let recorded = journal.push(cash(1, "-22", 101), 1, 500).unwrap();
    let bindings = vec![binding(1, &buy.id, &recorded.root)];
    let wrong_time = reconcile(
        std::slice::from_ref(&buy),
        &journal,
        &bindings,
        i64::MAX,
        300,
        2_000,
    )
    .unwrap();
    assert_eq!(wrong_time.items[0].status, Status::SettlementTimeMismatch);
    journal
        .push(
            NewEvent {
                id: id(202),
                evidence: evidence(302),
                action: Action::Revise {
                    target: recorded.event.id,
                    fact: CashFact {
                        amount: "-21".parse().unwrap(),
                        currency: "USD".into(),
                        effective_ms: 100,
                        order: 1,
                        order_domain: "confirmed-cash-sequence".into(),
                    },
                    reason: "corrected statement".into(),
                },
            },
            2,
            700,
        )
        .unwrap();
    let changed = reconcile(&[buy], &journal, &bindings, i64::MAX, 300, 2_000).unwrap();
    assert_eq!(changed.items[0].status, Status::AmountMismatch);
    assert_eq!(changed.review_required, 1);
}

#[test]
fn cross_currency_pair_requires_confirmed_fx_and_freezes_its_known_time() {
    let mut buy = trade(1, TradeSide::Buy, "2", "10", "1", "1", 100);
    buy.currency = "EUR".into();
    let mut journal = Journal::new(context()).unwrap();
    let recorded = journal.push(cash(1, "-24.2", 100), 1, 500).unwrap();

    let plain = binding(1, &buy.id, &recorded.root);
    let before = reconcile_with_fx(
        std::slice::from_ref(&buy),
        &journal,
        &[plain],
        &fx_inputs(),
        i64::MAX,
        300,
        2_000,
    )
    .unwrap();
    assert_eq!(before.items[0].status, Status::FxSelectionRequired);
    assert_eq!(before.exact, 0);

    let paired = BindingEvent {
        id: id(303),
        context: context(),
        evidence: evidence(303),
        action: BindingAction::PairFx {
            trade_event: buy.id.clone(),
            cash_root: recorded.root.clone(),
            max_age_ms: 100,
            currency_path: vec!["EUR".into(), "USD".into()],
        },
        recorded_ms: 1_001,
    };
    let report = reconcile_with_fx(
        std::slice::from_ref(&buy),
        &journal,
        std::slice::from_ref(&paired),
        &fx_inputs(),
        i64::MAX,
        300,
        2_000,
    )
    .unwrap();
    let item = &report.items[0];
    assert_eq!(item.status, Status::Exact);
    assert_eq!(item.trade_currency, "EUR");
    assert_eq!(item.cash_currency, "USD");
    assert_eq!(item.expected_trade_cash.to_string(), "-22");
    assert_eq!(item.expected_cash.unwrap().to_string(), "-24.2");
    assert_eq!(item.fx.as_ref().unwrap().observation_ids, vec![id(501)]);
    assert_eq!(item.fx.as_ref().unwrap().context_ids, vec![id(502)]);
    assert_eq!(
        (report.exact, report.unpaired, report.review_required),
        (1, 0, 0)
    );

    let mut late = fx_inputs();
    late.rates.push(FxRateObservation {
        id: id(503),
        base_currency: "EUR".into(),
        quote_currency: "USD".into(),
        rate: Some("2".parse().unwrap()),
        effective_ms: 100,
        recorded_ms: 1_500,
        source: "late correction".into(),
        semantic_version: "2".into(),
        status: FxStatus::Official,
    });
    let replayed =
        reconcile_with_fx(&[buy], &journal, &[paired], &late, i64::MAX, 300, 2_000).unwrap();
    assert_eq!(
        replayed.items[0].expected_cash.unwrap().to_string(),
        "-24.2"
    );
    assert_eq!(replayed.items[0].status, Status::Exact);
}

#[test]
fn cross_currency_pair_accepts_only_an_explicit_confirmed_multihop_path() {
    let mut buy = trade(1, TradeSide::Buy, "2", "10", "1", "1", 100);
    buy.currency = "EUR".into();
    let mut journal = Journal::new(context()).unwrap();
    let recorded = journal.push(cash(1, "-24.2", 100), 1, 500).unwrap();
    let (eur_gbp, eur_gbp_context) = fx_leg(511, 512, "EUR", "GBP", "0.8");
    let (gbp_usd, gbp_usd_context) = fx_leg(513, 514, "GBP", "USD", "1.375");
    let fx = FxInputs {
        rates: vec![eur_gbp, gbp_usd],
        contexts: vec![eur_gbp_context, gbp_usd_context],
    };
    let pair = BindingEvent {
        id: id(315),
        context: context(),
        evidence: evidence(315),
        action: BindingAction::PairFx {
            trade_event: buy.id.clone(),
            cash_root: recorded.root,
            max_age_ms: 100,
            currency_path: vec!["EUR".into(), "GBP".into(), "USD".into()],
        },
        recorded_ms: 1_001,
    };
    let report = reconcile_with_fx(&[buy], &journal, &[pair], &fx, i64::MAX, 300, 2_000).unwrap();
    let item = &report.items[0];
    assert_eq!(item.status, Status::Exact);
    assert_eq!(item.expected_cash.unwrap().to_string(), "-24.2");
    assert_eq!(
        item.fx.as_ref().unwrap().currency_path,
        ["EUR", "GBP", "USD"]
    );
    assert_eq!(item.fx.as_ref().unwrap().legs.len(), 2);
}
