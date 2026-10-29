use super::*;
use nanfeng_core::{contribution_attribution::TradeCostStatus, securities::InstrumentKind, trade_executions::TradeSide};
use nanfeng_storage::{financial_summary as s, fund_portfolio, ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r};

#[test]
fn exact_frozen_trade_fee_tax_replays_from_identity_prefix_and_survives_reopen() {
    for (report_currency, fx, expected) in [
        ("CNY", false, Some("-5")),
        ("EUR", true, Some("-4.5")),
        ("EUR", false, None),
    ] {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let person = profile("11111111111111111111111111111111");
        let grant = cache.save_verified(&person, "synthetic", &session(&person)).unwrap();
        let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        let account_preview = ledger.preview_mapped(Input::Account {
            label: "synthetic trade account".into(), opening: "1000".parse().unwrap(),
            opening_ms: 50, evidence: "synthetic opening".into(),
        }, 101, Some("CNY".into()), None).unwrap();
        let account = ledger.confirm(&account_preview.token, 102).unwrap().result.account.id;
        let listing = ledger.define_security("SYNFEE", "XSHG", "CNY", "synthetic fee security",
            "synthetic listing", InstrumentKind::Stock, "UTC", 1, 105).unwrap().listing;
        let scope_preview = ledger.prepare_fund_portfolio_scope(fund_portfolio::Draft {
            label: "exact trade scope".into(), cash_accounts: vec![account.clone()], groups: vec![],
            reason: "synthetic exact owned account".into(),
        }, 103).unwrap();
        let scope = ledger.finish_fund_portfolio_scope(&scope_preview, true, 104).unwrap().unwrap();
        let trade_preview = ledger.preview_mapped(Input::Trade {
            account: account.clone(), side: TradeSide::Buy,
            quantity: "1".parse().unwrap(), price: "10".parse().unwrap(),
            fee: "2".parse().unwrap(), tax: "3".parse().unwrap(),
            trade_ms: 150, settlement_ms: 150, evidence: "synthetic confirmed execution".into(),
        }, 160, None, Some(listing.clone())).unwrap();
        let receipt = ledger.confirm(&trade_preview.token, 161).unwrap();
        let trade_id = receipt.result.trades[0].id.clone();
        if fx {
            let raw = serde_json::to_vec(&serde_json::json!({
                "base":"CNY","quote":"EUR","rate":"0.9","effective_ms":150,
                "source":"synthetic declared file","status":"official","timezone":"UTC",
                "offset":0,"market_date":"1970-01-01","session":"trading"
            })).unwrap();
            ledger.archive_fx_file(&raw, "synthetic local FX".into(), true, 180).unwrap();
        }
        let query = r::Query { summary: s::Query {
            currency: report_currency.into(), at_ms: 200, known_ms: 220,
            market_offset: 0, market_max_age: 86400000, fx_max_age: 86400000,
            valuation_policy: s::ValuationPolicy::FundAssetsV3,
            fund_scope: Some(s::FundScopeQuery { id: scope.id, nav_max_age_ms: 86400000 }),
        }, from_ms: 100 };
        let preview = ledger.prepare_portfolio_return(r::Draft {
            query, choices: vec![], points: vec![], reviewed: true,
            approximate_requested: true, reason: "synthetic fee and tax cost review".into(),
        }, 230).unwrap();
        let frozen = ledger.finish_portfolio_return(&preview, true, 231).unwrap().unwrap();
        let cost = ledger.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap();
        assert_eq!(cost.total.map(|v| v.to_string()).as_deref(), expected);
        assert_eq!(cost.status, if expected.is_some() { TradeCostStatus::ProvenTrades } else { TradeCostStatus::Unknown });
        if expected.is_some() { assert_eq!(cost.items[0].trade_id, trade_id); }
        assert!(ledger.portfolio_return_trade_fee_tax_cost("00000000000000000000000000000000").is_err());
        let later = ledger.preview_mapped(Input::Trade {
            account: account.clone(), side: TradeSide::Buy,
            quantity: "1".parse().unwrap(), price: "10".parse().unwrap(),
            fee: "1".parse().unwrap(), tax: "1".parse().unwrap(),
            trade_ms: 170, settlement_ms: 170, evidence: "synthetic later recorded execution".into(),
        }, 250, None, Some(listing)).unwrap();
        ledger.confirm(&later.token, 251).unwrap();
        assert_eq!(ledger.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap(), cost);
        drop(ledger);
        let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
        assert_eq!(reopened.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap(), cost);
    }
}
