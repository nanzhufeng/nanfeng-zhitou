use nanfeng_core::{
    position_projection::project_at,
    trade_executions::{TradeExecution, TradeSide},
};
fn t(n: u32, side: TradeSide, q: &str, p: &str, at: i64) -> TradeExecution {
    TradeExecution {
        id: format!("{n:032x}"),
        owner: format!("{:032x}", 16000),
        account: format!("{:032x}", 16001),
        catalog: format!("{:032x}", 16002),
        instrument: format!("{:032x}", 16003),
        listing: format!("{:032x}", 16004),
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
#[test]
fn full_liquidation_allocates_every_last_cost_decimal() {
    let mut b = t(1, TradeSide::Buy, "3", "1", 10);
    b.fee = "1".parse().unwrap();
    let s = t(2, TradeSide::Sell, "3", "2", 20);
    let v = project_at(&[b, s], 30, 40).unwrap();
    assert_eq!(v.book_cost.to_string(), "0");
    assert_eq!(v.realized_pnl.to_string(), "2");
    assert_eq!(v.average_cost, None);
    assert_eq!(v.settled_quantity.to_string(), "0");
}
#[test]
fn future_knowledge_does_not_erase_original_cost_and_corrections_replay() {
    let b = t(1, TradeSide::Buy, "3", "10", 10);
    let mut r = b.clone();
    r.id = format!("{:032x}", 2);
    r.dedup_id = "reversal".into();
    r.recorded_ms = 100;
    r.reverses = Some(b.id.clone());
    let mut fixed = t(3, TradeSide::Buy, "2", "11", 10);
    fixed.recorded_ms = 101;
    let rows = [b, r, fixed];
    let before = project_at(&rows, 50, 50).unwrap();
    assert_eq!(before.book_cost.to_string(), "30");
    let after = project_at(&rows, 50, 101).unwrap();
    assert_eq!(after.book_cost.to_string(), "22");
    assert_ne!(before.input_fingerprint, after.input_fingerprint);
}
