use super::{profile, session, Arc, IdentityCache, TestKeys};
use nanfeng_storage::{
    financial_summary::{Query, ValuationPolicy},
    identity_valuation::Selection,
    ledger_workflow::{Input, Ledger},
};

#[test]
fn cash_only_frozen_portfolio_proves_unheld_security_zero_without_quote() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "synthetic", &session(&owner)).unwrap();
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let draft = ledger.preview(Input::Account {
        label: "cash-only independent unheld source".into(),
        opening: "1234.56".parse().unwrap(), opening_ms: 1,
        evidence: "independent synthetic opening, no trades or quotes".into(),
    }, 10).unwrap();
    let account = ledger.confirm(&draft.token, 11).unwrap().result.account.id;
    let q = Query {
        currency: "USD".into(), at_ms: 20, known_ms: 21, market_offset: 0,
        market_max_age: 1000, fx_max_age: 1000,
        valuation_policy: ValuationPolicy::TradeDateV2, fund_scope: None,
    };
    let report = ledger.reporting_summary(&q).unwrap();
    assert_eq!(report.total.unwrap().to_string(), "1234.56");
    let frozen = ledger.freeze_summary(&q, &report.fingerprint, 22).unwrap();
    let selection = Selection { catalog: security.catalog, entity: security.instrument };
    let source = ledger.valuation_portfolio_source(&frozen.id, &selection)
        .expect("complete cash-only prefix proves the selected registered security is unheld");
    assert_eq!(source.summary_id, frozen.id);
    assert_eq!(source.summary_fingerprint, frozen.report.fingerprint);
    assert_eq!(source.investable_cash.to_string(), "1234.56");
    assert_eq!(source.portfolio_value.to_string(), "1234.56");
    assert_eq!(source.position_value.to_string(), "0");
    assert_eq!(source.position_projection_fingerprint, nanfeng_core::research::bytes_hash(b"[]"));
    assert_eq!(source.market_input_fingerprint, nanfeng_core::research::bytes_hash(b"[]"));
    assert!(source.concentration_source.is_none());
    let inventory = ledger.valuation_concentration_inventory(&frozen.id, &selection).unwrap();
    assert!(inventory.positions.is_empty());
    assert!(ledger.valuation_portfolio_source(&frozen.id, &Selection {
        catalog: selection.catalog.clone(), entity: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee".into(),
    }).is_err(), "unknown security must not become a synthetic zero position");
    assert!(ledger.valuation_portfolio_source(&frozen.id, &Selection {
        catalog: "ffffffffffffffffffffffffffffffff".into(), entity: selection.entity.clone(),
    }).is_err(), "foreign catalog must not become a synthetic zero position");
    let baseline = ledger.read(&account, 23).unwrap();
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let again = reopened.valuation_portfolio_source(&frozen.id, &selection).unwrap();
    assert_eq!(serde_json::to_value(again).unwrap(), serde_json::to_value(source).unwrap());
    let after = reopened.read(&account, 23).unwrap();
    assert_eq!(serde_json::to_value(after).unwrap(), serde_json::to_value(baseline).unwrap());
}
