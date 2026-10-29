#[path = "support/portfolio_projection_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    portfolio_projection::*, position_projection, trade_cash_effects, trade_executions::TradeSide,
};
#[test]
fn independent_golden_cost_cash_and_market_value_keep_separate_currencies_and_scopes() {
    let q = request();
    let i = inputs();
    let r = replay(&q, &i).unwrap();
    assert_eq!(r.cost_status, CostStatus::Ready);
    let p = r.position.as_ref().unwrap();
    assert_eq!(p.book_cost.to_string(), "16515");
    assert_eq!(p.average_cost.unwrap().to_string(), "110.1");
    assert_eq!(p.realized_pnl.to_string(), "985");
    assert_eq!(r.quantity.unwrap().to_string(), "150");
    assert_eq!(r.net_trade_cash.unwrap().to_string(), "-15530");
    assert_eq!(r.market_value.unwrap().to_string(), "1875");
    assert_eq!(r.unrealized_pnl.unwrap().to_string(), "-14640");
    assert_eq!(r.translated_market_value.unwrap().to_string(), "3750");
    assert!(!r.total_return_available && !r.financial_write_allowed);
    let cash = trade_cash_effects::derive(&i.trades, q.business_ms, Some("50000".parse().unwrap()))
        .unwrap();
    assert_eq!(
        cash.iter().map(|v| v.amount).collect::<Vec<_>>(),
        r.cash_effects.iter().map(|v| v.amount).collect::<Vec<_>>()
    );
    let saved = confirm(&i, &command(&r), &human()).unwrap();
    assert_eq!(saved.report, r);
    assert!(confirm(&i, &command(&r), &ProjectionActor::Automated).is_err());
}
#[test]
fn zero_negative_oversell_currency_unit_and_dates_are_rejected_but_flat_is_valid() {
    for case in [
        "zero", "negative", "oversell", "currency", "unit", "date", "listing",
    ] {
        let mut q = request();
        let mut i = inputs();
        match case {
            "zero" => i.trades[0].quantity = "0".parse().unwrap(),
            "negative" => i.trades[0].quantity = "-1".parse().unwrap(),
            "oversell" => i.trades[2].quantity = "201".parse().unwrap(),
            "currency" => i.trades[0].currency = "EUR".into(),
            "unit" => q.unit = "ADR_underlying_share".into(),
            "date" => i.trades[0].settlement_ms = i.trades[0].trade_ms - 1,
            _ => i.trades[0].listing = id(15999),
        }
        let r = replay(&q, &i).unwrap();
        assert_eq!(r.cost_status, CostStatus::Blocked, "{case}");
        assert!(r.position.is_none() && r.market_value.is_none());
    }
    let mut i = inputs();
    i.trades.clear();
    let r = replay(&request(), &i).unwrap();
    assert_eq!(r.valuation_status, ValuationStatus::Flat);
    assert_eq!(r.market_value.unwrap().to_string(), "0");
}
#[test]
fn duplicate_reversal_chain_and_simultaneous_opposite_sides_do_not_guess_order() {
    let buy = trade(1, TradeSide::Buy, "1", "10", 10);
    let mut reversed = buy.clone();
    reversed.id = id(16999);
    reversed.dedup_id = "reversal".into();
    reversed.recorded_ms = 20;
    reversed.reverses = Some(buy.id.clone());
    let mut second = reversed.clone();
    second.id = id(16998);
    second.dedup_id = "second-reversal".into();
    second.recorded_ms = 21;
    for rows in [
        vec![buy.clone(), buy.clone()],
        vec![buy.clone(), reversed.clone(), second.clone()],
        vec![buy.clone(), trade(2, TradeSide::Sell, "1", "11", 10)],
    ] {
        assert!(position_projection::project_at(&rows, 30, 40).is_err())
    }
    second.reverses = Some(reversed.id.clone());
    assert!(position_projection::project_at(&[buy, reversed, second], 30, 40).is_err());
}
#[test]
fn strict_decimal_products_reject_unrepresentable_fraction_and_overflow() {
    use nanfeng_core::decimal::DecimalValue as D;
    let a: D = "0.0000000000000000000000000001".parse().unwrap();
    let half: D = "0.5".parse().unwrap();
    assert!(a.checked_mul_lossless(half).is_err());
    let max: D = "79228162514264337593543950335".parse().unwrap();
    assert!(max.checked_mul_lossless("2".parse().unwrap()).is_err());
    assert_eq!(
        "1.25"
            .parse::<D>()
            .unwrap()
            .checked_mul_lossless("2.4".parse().unwrap())
            .unwrap()
            .to_string(),
        "3"
    );
    assert!(
        position_projection::project_at(
            &[trade(
                1,
                TradeSide::Buy,
                "0.0000000000000000000000000001",
                "0.5",
                10
            )],
            20,
            30
        )
        .is_err()
    );
}
#[test]
fn missing_market_fx_or_stale_fx_do_not_invent_unrealized_or_reporting_values() {
    let q = request();
    let mut i = inputs();
    i.market = None;
    let r = replay(&q, &i).unwrap();
    assert!(r.market_value.is_none() && r.unrealized_pnl.is_none());
    assert_eq!(r.position.unwrap().realized_pnl.to_string(), "985");
    let mut i = inputs();
    i.fx.clear();
    let r = replay(&q, &i).unwrap();
    assert!(r.market_value.is_some() && r.translated_market_value.is_none());
    let mut q = request();
    q.max_fx_age_ms = 1;
    assert!(
        replay(&q, &inputs())
            .unwrap()
            .translated_market_value
            .is_none()
    );
    let mut i = inputs();
    i.fx[0].base_currency = "EUR".into();
    i.fx[0].quote_currency = "USD".into();
    assert_eq!(
        replay(&request(), &i)
            .unwrap()
            .translated_market_value
            .unwrap()
            .to_string(),
        "937.5"
    );
    let mut missing = inputs();
    let mut f = missing.fx[0].clone();
    f.id = id(16500);
    f.effective_ms = DAY + 220;
    f.recorded_ms = DAY + 230;
    f.rate = None;
    f.status = nanfeng_core::fx_rates::FxStatus::Missing;
    missing.fx.push(f);
    assert!(
        replay(&request(), &missing)
            .unwrap()
            .translated_market_value
            .is_none()
    );
    let mut estimate = inputs();
    let m = estimate.market.as_mut().unwrap();
    let r = m
        .view
        .records
        .iter_mut()
        .find(|r| r.request.source.kind == nanfeng_core::market_intake::DataKind::Quote)
        .unwrap();
    let mut wire: nanfeng_core::market_intake::WireObservation =
        serde_json::from_slice(&r.raw).unwrap();
    if let nanfeng_core::market_intake::WireObservation::Quote { ref mut status, .. } = wire {
        *status = nanfeng_core::market_prices::PriceStatus::DerivedEstimate;
    };
    *r = nanfeng_core::market_intake::ingest(&r.request, &serde_json::to_vec(&wire).unwrap())
        .unwrap();
    let v =
        nanfeng_core::market_intake::preview(&m.view.records, &book(), &m.command.query).unwrap();
    m.command.expected_fingerprint = v.input_fingerprint;
    *m = nanfeng_core::market_intake::confirm(
        &m.view.records,
        &book(),
        &m.command,
        &nanfeng_core::market_intake::MarketActor::Human { user_id: id(15000) },
    )
    .unwrap();
    let report = replay(&request(), &estimate).unwrap();
    assert_eq!(report.valuation_status, ValuationStatus::Estimate);
    assert!(!report.financial_write_allowed);
    i.market.as_mut().unwrap().view.value = Some("999".parse().unwrap());
    assert!(replay(&request(), &i).is_err());
}
#[test]
fn incomplete_history_corporate_actions_and_new_corrections_preserve_review_boundaries() {
    let mut q = request();
    q.history = None;
    assert_eq!(
        replay(&q, &inputs()).unwrap().cost_status,
        CostStatus::Unknown
    );
    let mut i = inputs();
    use nanfeng_core::corporate_actions::*;
    i.actions.push(CorporateActionObservation {
        id: id(16400),
        catalog: q.catalog.clone(),
        instrument: q.instrument.clone(),
        listing: q.listing.clone(),
        listing_revision: 1,
        kind: CorporateActionKind::Split,
        terms: CorporateActionTerms {
            ratio_numerator: Some("2".parse().unwrap()),
            ratio_denominator: Some("1".parse().unwrap()),
            cash_per_unit: None,
            cash_in_lieu_per_fractional_successor_unit: None,
            successor_instrument: None,
            successors: vec![],
        },
        state: CorporateActionState::Pending,
        effective_ms: DAY + 50,
        recorded_ms: DAY + 60,
        source: "synthetic".into(),
        semantic_version: "v1".into(),
        raw: b"synthetic split".to_vec(),
    });
    assert_eq!(
        replay(&request(), &i).unwrap().cost_status,
        CostStatus::Blocked
    );
    let mut i = inputs();
    let old = replay(&request(), &i).unwrap();
    let saved = confirm(&i, &command(&old), &human()).unwrap();
    let mut r = i.trades[2].clone();
    r.id = id(16180);
    r.dedup_id = "reverse-sell".into();
    r.recorded_ms = DAY + 450;
    r.reverses = Some(i.trades[2].id.clone());
    i.trades.push(r);
    let new = replay(&request(), &i).unwrap();
    assert_eq!(new.position.unwrap().realized_pnl.to_string(), "0");
    assert_eq!(
        confirm(&i, &command(&old), &human()),
        Err(ProjectionError::Stale)
    );
    assert_eq!(saved.report, old);
}
