#![allow(dead_code)]
#[path = "market_intake_fixture.rs"]
mod market;
pub use market::{DAY, book, id};
use nanfeng_core::{
    events::AccountContext,
    fx_rates::{FxRateObservation, FxStatus},
    market_intake,
    portfolio_projection::*,
    trade_executions::{TradeExecution, TradeSide},
};
pub fn trade(n: u32, side: TradeSide, q: &str, p: &str, at: i64) -> TradeExecution {
    TradeExecution {
        id: id(16100 + n),
        owner: id(15000),
        account: id(16001),
        catalog: id(15001),
        instrument: id(15002),
        listing: id(15003),
        listing_revision: 1,
        side,
        quantity: q.parse().unwrap(),
        execution_price: p.parse().unwrap(),
        fee: "0".parse().unwrap(),
        tax: "0".parse().unwrap(),
        currency: "USD".into(),
        trade_ms: at,
        settlement_ms: at + 1,
        recorded_ms: at + 2,
        source: "synthetic-cost".into(),
        dedup_id: n.to_string(),
        source_version: "v1".into(),
        reverses: None,
    }
}
pub fn trades() -> Vec<TradeExecution> {
    let mut a = trade(1, TradeSide::Buy, "100", "100", DAY + 10);
    a.fee = "10".parse().unwrap();
    let mut b = trade(2, TradeSide::Buy, "100", "120", DAY + 20);
    b.fee = "10".parse().unwrap();
    let mut c = trade(3, TradeSide::Sell, "50", "130", DAY + 30);
    c.fee = "5".parse().unwrap();
    c.tax = "5".parse().unwrap();
    vec![a, b, c]
}
pub fn request() -> ProjectionRequest {
    ProjectionRequest {
        context: AccountContext {
            owner: id(15000),
            account: id(16001),
            currency: "USD".into(),
        },
        catalog: id(15001),
        instrument: id(15002),
        listing: id(15003),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 500,
        unit: "listing_unit".into(),
        history: Some(HistoryDeclaration {
            flat_at_ms: DAY,
            no_actions_through_ms: DAY + 250,
            recorded_ms: DAY + 400,
            evidence: "synthetic complete history from flat; no corporate actions declared".into(),
        }),
        market_snapshot_id: Some(id(15200)),
        report_currency: "EUR".into(),
        max_fx_age_ms: 1000,
    }
}
pub fn inputs() -> ProjectionInputs {
    let b = book();
    let v = market_intake::preview(&market::records(), &b, &market::query()).unwrap();
    let m = market_intake::confirm(
        &market::records(),
        &b,
        &market::command(&v),
        &market::human(),
    )
    .unwrap();
    ProjectionInputs {
        trades: trades(),
        instrument: b.instruments[0].clone(),
        listing: b.listing_versions[0].clone(),
        actions: vec![],
        market: Some(m),
        fx: vec![FxRateObservation {
            id: id(16190),
            base_currency: "USD".into(),
            quote_currency: "EUR".into(),
            rate: Some("2".parse().unwrap()),
            effective_ms: DAY + 100,
            recorded_ms: DAY + 200,
            source: "synthetic-fx".into(),
            semantic_version: "v1".into(),
            status: FxStatus::Official,
        }],
    }
}
pub fn human() -> ProjectionActor {
    ProjectionActor::Human { user_id: id(15000) }
}
pub fn command(r: &ProjectionReport) -> SaveProjection {
    SaveProjection {
        id: id(16200),
        request: r.request.clone(),
        expected_fingerprint: r.input_fingerprint.clone(),
        confirmed_by: id(15000),
        confirmed_ms: DAY + 600,
        reason: "reviewed synthetic cost and valuation scope".into(),
    }
}
