#[path = "../test-support/identity_fixture.rs"]
mod identity_fixture;

use identity_fixture::{profile, session, TestKeys};
use nanfeng_storage::{
    broker_holding_days::CloseQuote, identity_workspace::IdentityCache, ledger_workflow::Ledger,
};
use std::sync::Arc;

fn ms(value: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(value)
        .unwrap()
        .timestamp_millis()
}

#[test]
fn records_current_confirmed_holdings_immutably_and_keeps_other_accounts_and_owners_isolated() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("identity"), keys.clone()).unwrap();
    let identity = profile(&"1".repeat(32));
    let grant = cache
        .save_verified(&identity, "SYNTHETIC", &session(&identity))
        .unwrap();
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();

    let close = ms("2026-12-04T16:00:00-05:00");
    let now = close + 45_000;
    let account = "U1000001";
    let snapshot = serde_json::from_value(serde_json::json!({
        "version": 1, "broker": "ibkr", "account": account, "currency": "USD",
        "captured_ms": close - 3600000, "source_date": "2026-12-04", "source_time": "08:00",
        "source_hashes": ["a".repeat(64)], "securities_value": "200", "holding_profit": "20",
        "principal": {"opening": "100", "net_inflows": "80", "amount": "180"},
        "positions": [{"symbol":"MSFT", "name":"Fixture", "quantity":"2", "market_value":"200",
            "price":"100", "average_cost":"90", "profit":"20", "profit_percent":"11.11"}],
    }))
    .unwrap();
    let basis = ledger.ibkr_screenshot_save(snapshot, true, now).unwrap();
    assert!(
        ledger
            .broker_local_analysis_summary(account, "USD", now)
            .unwrap()
            .is_none(),
        "a holdings observation must never establish a formal ledger account binding"
    );
    let quote = CloseQuote {
        symbol: "MSFT".into(),
        price: "105.50".parse().unwrap(),
        previous_close: "103.25".parse().unwrap(),
        at_ms: close,
        fetched_ms: now - 1000,
    };

    assert!(ledger.broker_holding_days(account).unwrap().is_empty());
    assert!(ledger
        .broker_holding_close_sources(close - 1)
        .unwrap()
        .is_empty());
    let sources = ledger.broker_holding_close_sources(now).unwrap();
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].account, account);
    assert_eq!(sources[0].basis_id, basis.id);
    assert_eq!(sources[0].symbols, ["MSFT"]);

    // Thanksgiving is closed. Black Friday accepts the exchange's 13:00
    // close only, including the receipt's sub-minute quote timestamp.
    let holiday = ms("2026-11-26T16:00:01-05:00");
    let early = ms("2026-11-27T13:00:01-05:00");
    let holiday_quote = CloseQuote {
        at_ms: holiday,
        fetched_ms: holiday + 1000,
        ..quote.clone()
    };
    let late = ms("2026-11-27T16:00:01-05:00");
    let late_quote = CloseQuote {
        at_ms: late,
        fetched_ms: late + 1000,
        ..quote.clone()
    };
    for invalid in [holiday_quote, late_quote] {
        assert!(ledger
            .broker_holding_day_record(account, &basis.id, &[invalid.clone()], invalid.fetched_ms)
            .is_err());
    }
    let mut earlier_snapshot = basis.snapshot.clone();
    earlier_snapshot.account = "U1000003".into();
    earlier_snapshot.source_date = Some("2026-11-25".into());
    earlier_snapshot.captured_ms = early - 60_000;
    let earlier_basis = ledger
        .ibkr_screenshot_save(earlier_snapshot, true, early + 1000)
        .unwrap();
    let early_sources = ledger.broker_holding_close_sources(early + 1000).unwrap();
    assert_eq!(
        early_sources
            .iter()
            .map(|source| source.account.as_str())
            .collect::<Vec<_>>(),
        ["U1000003"]
    );
    let early_quote = CloseQuote {
        at_ms: early,
        fetched_ms: early + 1000,
        ..quote.clone()
    };
    let early_day = ledger
        .broker_holding_day_record("U1000003", &earlier_basis.id, &[early_quote], early + 1000)
        .unwrap();
    assert_eq!(early_day.date, "2026-11-27");
    assert!(ledger
        .broker_holding_close_sources(early + 2000)
        .unwrap()
        .is_empty());

    let mut intraday = quote.clone();
    intraday.at_ms -= 60000;
    assert!(ledger
        .broker_holding_day_record(account, &basis.id, &[intraday], now)
        .is_err());
    assert!(ledger
        .broker_holding_day_record(account, &basis.id, &[quote.clone()], now + 121000)
        .is_err());
    assert!(ledger
        .broker_holding_day_record("U1000002", &basis.id, &[quote.clone()], now)
        .is_err());
    let mut wrong = quote.clone();
    wrong.symbol = "AAPL".into();
    assert!(ledger
        .broker_holding_day_record(account, &basis.id, &[wrong], now)
        .is_err());
    let day = ledger
        .broker_holding_day_record(account, &basis.id, &[quote.clone()], now)
        .unwrap();
    assert_eq!(day.date, "2026-12-04");
    assert_eq!(day.market_movement.to_string(), "4.5");
    assert_eq!(day.holdings_value.to_string(), "211");
    assert_eq!(day.holdings_source, basis.id);
    let mut revised_quote = quote;
    revised_quote.price = "110".parse().unwrap();
    assert_eq!(
        ledger
            .broker_holding_day_record(account, &basis.id, &[revised_quote], now + 1)
            .unwrap(),
        day
    );
    assert!(
        ledger.accounts().unwrap().is_empty(),
        "collection inserts no accounting facts"
    );

    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(ledger.broker_holding_days(account).unwrap(), vec![day]);
    assert!(ledger.broker_holding_days("U1000002").unwrap().is_empty());
    let other = profile(&"2".repeat(32));
    let other_grant = cache
        .save_verified(&other, "SECOND SYNTHETIC", &session(&other))
        .unwrap();
    let mut isolated = Ledger::open_identity(&parent, keys, &other_grant).unwrap();
    assert!(isolated.broker_holding_days(account).unwrap().is_empty());
}
