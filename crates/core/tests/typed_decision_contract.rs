use nanfeng_core::{
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    research::{DecisionStage, decisions::*},
    trade_executions::{TradeExecution, TradeSide},
};
#[test]
fn planned_units_and_listing_are_binding() {
    let b = body();
    let t = trade(1);
    let mut other = t.clone();
    other.currency = "EUR".into();
    assert!(
        validate_execution(
            &b,
            &t.owner,
            &t.account,
            &t.catalog,
            &t.instrument,
            200,
            &[other.clone()],
            true
        )
        .is_err()
    );
    assert!(summarize(&[t.clone(), other], "USD").is_err());
    let mut other = t.clone();
    other.listing_revision = 2;
    assert!(
        validate_execution(
            &b,
            &t.owner,
            &t.account,
            &t.catalog,
            &t.instrument,
            200,
            &[other],
            true
        )
        .is_err()
    );
    assert_eq!(summarize(&[], "USD").unwrap().currency, "USD");
}
#[test]
fn multi_fill_totals_do_not_replace_plan_and_wrong_identity_is_rejected() {
    let b = body();
    let a = trade(1);
    let c = trade(2);
    let trades = vec![a.clone(), c.clone()];
    validate_execution(
        &b,
        &a.owner,
        &a.account,
        &a.catalog,
        &a.instrument,
        200,
        &trades,
        true,
    )
    .unwrap();
    let sum = summarize(&trades, "USD").unwrap();
    assert_eq!(sum.quantity.to_string(), "4");
    assert_eq!(sum.gross.to_string(), "40");
    assert_eq!(sum.fee.to_string(), "2");
    assert_eq!(b.planned_quantity.unwrap().to_string(), "10");
    assert!(
        validate_execution(
            &b,
            "foreign",
            &a.account,
            &a.catalog,
            &a.instrument,
            200,
            &trades,
            true
        )
        .is_err()
    );
    assert!(
        validate_execution(
            &b,
            &a.owner,
            &a.account,
            &a.catalog,
            &a.instrument,
            200,
            &[a.clone(), a.clone()],
            true
        )
        .is_err()
    );
    let mut hold = b.clone();
    hold.action = Action::Hold;
    assert!(
        validate_execution(
            &hold,
            &a.owner,
            &a.account,
            &a.catalog,
            &a.instrument,
            200,
            &[c],
            true
        )
        .is_err()
    );
}
fn body() -> Body {
    Body {
        currency: "USD".into(),
        listing: "55555555555555555555555555555555".into(),
        listing_revision: 1,
        title: "Buy thesis".into(),
        stage: DecisionStage::Decision,
        action: Action::Buy,
        planned_price: Some("10".parse().unwrap()),
        staged_purchase: None,
        planned_quantity: Some("10".parse().unwrap()),
        planned_amount: Some("100".parse().unwrap()),
        target_weight: Some("0.1".parse().unwrap()),
        missing_values: String::new(),
        reason: "explicit rationale".into(),
        assumptions: "growth assumption".into(),
        risks: "cost risk".into(),
        invalidation: "growth declines".into(),
        alternatives: "wait for evidence".into(),
        opportunity_cost: "cash alternative".into(),
        validation_ms: 500,
        validation_metric: "next original report".into(),
        confidence: 60,
        revision_reason: "initial human decision".into(),
    }
}
fn trade(n: u8) -> TradeExecution {
    TradeExecution {
        id: format!("{n:032x}"),
        owner: "11111111111111111111111111111111".into(),
        account: "22222222222222222222222222222222".into(),
        catalog: "33333333333333333333333333333333".into(),
        instrument: "44444444444444444444444444444444".into(),
        listing: "55555555555555555555555555555555".into(),
        listing_revision: 1,
        side: TradeSide::Buy,
        quantity: "2".parse().unwrap(),
        execution_price: "10".parse().unwrap(),
        fee: "1".parse().unwrap(),
        tax: "0".parse().unwrap(),
        currency: "USD".into(),
        trade_ms: 100,
        settlement_ms: 101,
        recorded_ms: 102,
        source: "synthetic canonical".into(),
        dedup_id: format!("fill-{n}"),
        source_version: "v1".into(),
        reverses: None,
    }
}
#[test]
fn partial_prior_execution_requires_explicit_retrospective_and_preserves_plan() {
    let b = body();
    assert!(validate_body(&b, 200).is_ok());
    let t = trade(1);
    let check = |b: &Body, ts: &[TradeExecution], retro| {
        validate_execution(
            b,
            &t.owner,
            &t.account,
            &t.catalog,
            &t.instrument,
            200,
            ts,
            retro,
        )
    };
    assert!(check(&b, &[t.clone()], false).is_err());
    assert!(check(&b, &[t.clone()], true).is_ok());
    assert_eq!(b.planned_quantity.unwrap().to_string(), "10");
    let mut wrong = b.clone();
    wrong.action = Action::Sell;
    assert!(check(&wrong, &[t.clone()], true).is_err());
    wrong = b.clone();
    wrong.stage = DecisionStage::Plan;
    assert!(check(&wrong, &[t.clone()], true).is_err());
}

#[test]
fn confirmed_fund_subscriptions_and_redemptions_are_distinct_from_trade_execution() {
    let buy = body();
    let subscribe = fund_order(1, FundOrderKind::Subscribe);
    let confirmation = fund_confirmation(1, &subscribe, "2", "20");
    validate_fund_execution(
        &buy,
        &subscribe.owner,
        &subscribe.account,
        &subscribe.catalog,
        &subscribe.fund,
        200,
        &[(subscribe.clone(), confirmation.clone())],
        false,
    )
    .unwrap();
    let actual = summarize_fund_execution(&[(subscribe.clone(), confirmation)]).unwrap();
    assert_eq!(actual.shares.to_string(), "2");
    assert_eq!(actual.value.to_string(), "20");

    let reinvest = fund_order(2, FundOrderKind::ReinvestDividend);
    let reinvest_confirmation = fund_confirmation(2, &reinvest, "2", "20");
    assert!(validate_fund_execution(
        &buy,
        &reinvest.owner,
        &reinvest.account,
        &reinvest.catalog,
        &reinvest.fund,
        200,
        &[(reinvest.clone(), reinvest_confirmation)],
        false,
    )
    .is_err());

    let cash_dividend = fund_order(4, FundOrderKind::CashDividend);
    let cash_confirmation = fund_confirmation(4, &cash_dividend, "2", "20");
    assert!(validate_fund_execution(
        &buy,
        &cash_dividend.owner,
        &cash_dividend.account,
        &cash_dividend.catalog,
        &cash_dividend.fund,
        200,
        &[(cash_dividend.clone(), cash_confirmation)],
        false,
    )
    .is_err());

    let mut foreign_currency = subscribe.clone();
    foreign_currency.currency = "EUR".into();
    let foreign_confirmation = fund_confirmation(5, &foreign_currency, "2", "20");
    assert!(validate_fund_execution(
        &buy,
        &foreign_currency.owner,
        &foreign_currency.account,
        &foreign_currency.catalog,
        &foreign_currency.fund,
        200,
        &[(foreign_currency.clone(), foreign_confirmation)],
        false,
    )
    .is_err());

    let mut prior = subscribe.clone();
    prior.id = format!("{:032x}", 6);
    prior.order_date_ms = 100;
    let mut prior_confirmation = fund_confirmation(6, &prior, "2", "20");
    prior_confirmation.confirmation_date_ms = 199;
    prior_confirmation.disclosure_date_ms = 200;
    assert!(validate_fund_execution(
        &buy,
        &prior.owner,
        &prior.account,
        &prior.catalog,
        &prior.fund,
        200,
        &[(prior.clone(), prior_confirmation.clone())],
        false,
    )
    .is_err());
    assert!(validate_fund_execution(
        &buy,
        &prior.owner,
        &prior.account,
        &prior.catalog,
        &prior.fund,
        200,
        &[(prior.clone(), prior_confirmation.clone()), (prior.clone(), prior_confirmation)],
        true,
    )
    .is_err());

    let mut sell = buy.clone();
    sell.action = Action::Sell;
    let redeem = fund_order(3, FundOrderKind::Redeem);
    let redemption = fund_confirmation(3, &redeem, "2", "20");
    assert!(validate_fund_execution(
        &sell,
        &redeem.owner,
        &redeem.account,
        &redeem.catalog,
        &redeem.fund,
        200,
        &[(redeem.clone(), redemption)],
        false,
    )
    .is_ok());
}

fn fund_order(n: u8, kind: FundOrderKind) -> FundOrder {
    FundOrder {
        id: format!("{n:032x}"),
        owner: "11111111111111111111111111111111".into(),
        account: "22222222222222222222222222222222".into(),
        catalog: "33333333333333333333333333333333".into(),
        fund: "44444444444444444444444444444444".into(),
        currency: "USD".into(),
        profile_id: None,
        profile_capability: None,
        kind,
        requested_amount: Some("20".parse().unwrap()),
        requested_shares: None,
        estimated_value: None,
        estimate_as_of_ms: None,
        order_date_ms: 201,
        disclosure_date_ms: None,
        source: "synthetic fund order".into(),
        source_dedup: format!("fund-{n}"),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    }
}

fn fund_confirmation(n: u8, order: &FundOrder, shares: &str, value: &str) -> FundOrderConfirmation {
    FundOrderConfirmation {
        id: format!("{:032x}", u16::from(n) + 100),
        order_id: order.id.clone(),
        confirmed_shares: Some(shares.parse().unwrap()),
        confirmed_value: Some(value.parse().unwrap()),
        confirmed_nav: None,
        confirmation_date_ms: 210,
        nav_date_ms: None,
        disclosure_date_ms: 211,
        evidence_fingerprint: "b".repeat(64),
        official: true,
        reviewer: None,
    }
}
