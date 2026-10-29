use super::*;
use nanfeng_storage::{financial_summary as s, fund_portfolio,
    ledger_workflow::{Input,Ledger}, portfolio_returns::scoped as r};
use nanfeng_core::strict_xirr::{StrictXirrStatus,SINGLE_SIGN_VERSION};

#[test]
fn identity_single_sign_return_new_freeze_survives_close_reopen_without_cash_writes() {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let owner=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&owner,"synthetic",&session(&owner)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let day=86_400_000i64;
    let opening=ledger.preview_mapped(Input::Account {label:"v3 synthetic cash".into(),
        opening:d("100"),opening_ms:50,evidence:"independent synthetic opening".into()},101,Some("CNY".into()),None).unwrap();
    let account=ledger.confirm(&opening.token,102).unwrap().result.account.id;
    let scope=ledger.prepare_fund_portfolio_scope(fund_portfolio::Draft {
        label:"v3 cash only".into(),cash_accounts:vec![account.clone()],groups:vec![],
        reason:"explicit cash scope".into()},103).unwrap();
    let scope=ledger.finish_fund_portfolio_scope(&scope,true,104).unwrap().unwrap();
    for (at,source) in [(day,"external addition"),(365*day,"interest evidence")] {
        let p=ledger.preview(Input::Cash {account:account.clone(),amount:d("10"),
            effective_ms:at,order:1,evidence:source.into()},at+10).unwrap();
        ledger.confirm(&p.token,at+11).unwrap();
    }
    let query=r::Query {from_ms:100,summary:s::Query {currency:"CNY".into(),
        at_ms:365*day+100,known_ms:365*day+200,market_offset:480,
        market_max_age:day,fx_max_age:day,valuation_policy:s::ValuationPolicy::FundAssetsV3,
        fund_scope:Some(s::FundScopeQuery {id:scope.id,nav_max_age_ms:day})}};
    let sources=ledger.portfolio_return_sources(&query).unwrap();
    assert_eq!(sources.opening.total,Some(d("100")));
    assert_eq!(sources.closing.total,Some(d("120"))); assert_eq!(sources.flows.len(),2);
    let draft=r::Draft {query,choices:sources.flows.iter().map(|f|r::Choice {
        id:f.id.clone(),kind:if f.at_ms==day {r::Kind::External} else {r::Kind::Within {
            category:r::IncomeExpense::Interest,source_ref:"synthetic original interest".into(),not_transfer_confirmed:true}},
        reason:"independent cash classification".into()}).collect(),points:vec![],reviewed:true,
        approximate_requested:false,reason:"v3 preview reviewed".into()};
    let cash=ledger.read(&account,365*day+200).unwrap().view.cash;
    let preview=ledger.prepare_portfolio_return(draft,365*day+300).unwrap();
    assert_eq!(preview.report.result.xirr.algorithm,SINGLE_SIGN_VERSION);
    assert!(matches!(preview.report.result.xirr.status,StrictXirrStatus::Unique {..}));
    assert_eq!(preview.report.result.money_pnl,Some(d("10")));
    assert!(preview.report.result.approximate.is_none());
    let frozen=ledger.finish_portfolio_return(&preview,true,365*day+301).unwrap().unwrap();
    let bytes=serde_json::to_vec(&frozen).unwrap();
    assert_eq!(ledger.read(&account,365*day+302).unwrap().view.cash,cash);
    drop(ledger);
    let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);
    assert!(ledger.portfolio_return_history().unwrap().iter().any(|f|serde_json::to_vec(f).unwrap()==bytes));
    assert_eq!(ledger.read(&account,365*day+303).unwrap().view.cash,d("120"));
}
