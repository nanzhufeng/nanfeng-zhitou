use super::*;
use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
use nanfeng_storage::{financial_summary as s, identity_fund_orders::{Draft, Preview}, ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r};

#[test]
fn frozen_mixed_fund_cash_nav_fx_independent_golden_reopens_and_recovers() {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"synthetic",&session(&p)).unwrap();
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let a=l.preview_mapped(Input::Account{label:"USD cash".into(),opening:d("1000"),opening_ms:10,evidence:"independent opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&a.token,101).unwrap().result.account.id;
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"USD fund".into(),true,"explicit synthetic account".into(),true,102).unwrap();
    let statement=|nav:&str,at:i64| serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"STATIC001","currency":"USD","scope":"single_fund_position","shares":"100","nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("2",150),true,170).unwrap();
    l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind:FundOrderKind::OpeningPosition,currency:"USD".into(),amount:Some(d("200")),shares:Some(d("100")),order_ms:150,estimate:None,estimate_ms:None,reason:"independent book cost".into(),distribution_ref:None,corrects:None},172).unwrap();
    let id=match &candidate {Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};
    l.finish_fund_order_preview(&candidate,true,173).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"100","value":"200","nav":"2","confirmation_ms":150,"nav_ms":150,"disclosure_ms":150,"status":"confirmed"})).unwrap();
    let cf=l.archive_fund_confirmation(&id,"opening-confirmation.json".into(),raw,true,174).unwrap();
    let cp=l.prepare_fund_confirmation(&cf.id,175).unwrap(); l.finish_fund_order_preview(&cp,true,176).unwrap();
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"mixed cash fund".into(),cash_accounts:vec![account.clone()],groups:vec![group],reason:"complete explicit scope".into()},177).unwrap();
    let scope=l.finish_fund_portfolio_scope(&sp,true,178).unwrap().unwrap();
    let f=l.archive_fund(&fp.id,"closing.json".into(),statement("3",350),true,370).unwrap(); l.confirm_fund(&f.id,&f.raw_sha256,true,371).unwrap();
    for (at,rate,known) in [(200,"0.8",420),(400,"0.9",421)] {
        let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,"effective_ms":at,"source":"independent direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
        l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
    }
    let query=r::Query{summary:s::Query{currency:"EUR".into(),at_ms:400,known_ms:450,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:s::ValuationPolicy::FundAssetsV3,fund_scope:Some(s::FundScopeQuery{id:scope.id,nav_max_age_ms:1000})},from_ms:200};
    let draft=r::Draft{query,choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"independent NAV and FX gold".into()};
    let preview=l.prepare_portfolio_return(draft,451).unwrap();
    assert_eq!(preview.report.sources.opening.total,Some(d("960")));
    assert_eq!(preview.report.sources.closing.total,Some(d("1170")));
    assert_eq!(preview.report.result.money_pnl,Some(d("210")));
    let legacy=l.finish_portfolio_return(&preview,true,452).unwrap().unwrap();
    let legacy_bytes=serde_json::to_vec(&legacy).unwrap();
    let unknown=serde_json::to_value(l.portfolio_return_contribution(&legacy.id).unwrap()).unwrap();
    assert_eq!(unknown["mixed_fund_factors"]["issue"],"mixed_period_coverage_missing");
    assert!(unknown["mixed_fund_factors"]["total"].is_null());
    let sources=&preview.report.sources;
    let mut refs=std::collections::BTreeSet::from([sources.opening.fingerprint.clone(),sources.closing.fingerprint.clone()]);
    for side in [&sources.opening,&sources.closing] {for row in &side.fund_portfolio.as_ref().unwrap().rows {refs.extend(row.sources.clone());}}
    let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.user_id.clone(),scope_id:sources.closing.fund_portfolio.as_ref().unwrap().scope.id.clone(),source_fingerprint:sources.fingerprint.clone(),from_ms:200,to_ms:400,known_ms:450,declared_ms:453,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"Synthetic complete-period human declaration: checked all selected cash and fund records, no subscriptions/redemptions/reinvestment/transfers/costs/taxes omitted; not external verification".into()};
    let mut wrong=coverage.clone(); wrong.from_ms=199;
    assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,Some(wrong),453).is_err());
    for dimension in 0..3 {
        let mut wrong=coverage.clone();
        match dimension {0=>wrong.known_ms=449,1=>wrong.scope_id="wrong-scope".into(),_=>wrong.source_fingerprint="wrong-source".into()};
        assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,Some(wrong),453).is_err());
    }
    assert!(l.finish_portfolio_return_with_period_coverage(&preview,false,Some(coverage.clone()),453).unwrap().is_none());
    let frozen=l.finish_portfolio_return_with_period_coverage(&preview,true,Some(coverage.clone()),453).unwrap().unwrap();
    let bytes=serde_json::to_vec(&frozen).unwrap();
    let contribution=serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap();
    assert_eq!(contribution["mixed_fund_factors"]["nav_change"],"90","existing fund money subtotal cannot substitute for complete mixed factors");
    assert_eq!(contribution["mixed_fund_factors"]["fx_change"],"120");
    assert_eq!(contribution["mixed_fund_factors"]["total"],"210");
    assert_eq!(contribution["mixed_fund_factors"]["coverage_status"],"human_declared_complete_period");
    assert_eq!(contribution["mixed_fund_factors"]["items"].as_array().unwrap().len(),2);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);
    // Real same-currency FX DTO uses rate=None and no observations, not a
    // fabricated rate=1. NAV 2->3 earns USD100; identity FX contributes USD0.
    let mut native_draft=preview.report.draft.clone(); native_draft.query.summary.currency="USD".into();
    let native_preview=l.prepare_portfolio_return(native_draft,453).unwrap();
    let mut native_coverage=coverage.clone(); native_coverage.source_fingerprint=native_preview.report.sources.fingerprint.clone();
    let mut native_refs=std::collections::BTreeSet::from([native_preview.report.sources.opening.fingerprint.clone(),native_preview.report.sources.closing.fingerprint.clone()]);
    for side in [&native_preview.report.sources.opening,&native_preview.report.sources.closing] {for row in &side.fund_portfolio.as_ref().unwrap().rows {native_refs.extend(row.sources.clone());}}
    native_coverage.source_refs=native_refs.into_iter().collect();
    let native_frozen=l.finish_portfolio_return_with_period_coverage(&native_preview,true,Some(native_coverage),453).unwrap().unwrap();
    let native_report=serde_json::to_value(l.portfolio_return_contribution(&native_frozen.id).unwrap()).unwrap();
    assert_eq!(native_report["mixed_fund_factors"]["nav_change"],"100");
    assert_eq!(native_report["mixed_fund_factors"]["fx_change"],"0");
    assert_eq!(native_report["mixed_fund_factors"]["total"],"100");
    assert!(native_report["mixed_fund_factors"]["items"][0]["opening"]["conversion"]["rate"].is_null());
    // Fund endpoint shares stay 100, but a real period cash expense invalidates
    // the no-economic-flow factor contract even with a complete declaration.
    let expense=l.preview(Input::Cash{account:account.clone(),amount:d("-1"),effective_ms:300,order:1,evidence:"independent period fee".into()},454).unwrap();
    l.confirm(&expense.token,455).unwrap();
    let mut changed=preview.report.draft.clone(); changed.query.summary.known_ms=460;
    let new_sources=l.portfolio_return_sources(&changed.query).unwrap();
    assert_eq!(new_sources.opening.fund_portfolio.as_ref().unwrap().rows[0].confirmed_shares,Some(d("100")));
    assert_eq!(new_sources.closing.fund_portfolio.as_ref().unwrap().rows[0].confirmed_shares,Some(d("100")));
    changed.choices=new_sources.flows.iter().map(|flow|r::Choice{id:flow.id.clone(),kind:r::Kind::Within{category:r::IncomeExpense::Fee,source_ref:"independent period fee".into(),not_transfer_confirmed:true},reason:"explicit expense".into()}).collect();
    let changed=l.prepare_portfolio_return(changed,461).unwrap();
    let mut c=coverage; c.known_ms=460; c.declared_ms=462; c.source_fingerprint=changed.report.sources.fingerprint.clone();
    let mut refs=std::collections::BTreeSet::from([changed.report.sources.opening.fingerprint.clone(),changed.report.sources.closing.fingerprint.clone()]);
    for side in [&changed.report.sources.opening,&changed.report.sources.closing] {for row in &side.fund_portfolio.as_ref().unwrap().rows {refs.extend(row.sources.clone());}}
    c.source_refs=refs.into_iter().collect();
    let expense_freeze=l.finish_portfolio_return_with_period_coverage(&changed,true,Some(c),462).unwrap().unwrap();
    let rejected=serde_json::to_value(l.portfolio_return_contribution(&expense_freeze.id).unwrap()).unwrap();
    assert_eq!(rejected["mixed_fund_factors"]["issue"],"mixed_period_economic_flow_present");
    assert!(rejected["mixed_fund_factors"]["total"].is_null());
    assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
    let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
    let backup=l.backup_finance(&root.path().join("backup")).unwrap();
    let code=l.reveal_recovery(&backup.id).unwrap(); let package=std::fs::read(&backup.package_path).unwrap();
    drop(l);
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),bytes);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
    drop(l);
    let recovery_root=root.path().join("recovered");
    let (pending,rp)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&code,470).unwrap();
    let (mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
    assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
    assert!(l.finish_portfolio_return_with_period_coverage(&preview,true,frozen.period_coverage.clone(),472).unwrap_err().contains("恢复工作区只读"));
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
    drop(l);
    let mut l=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,keys,480).unwrap();
    assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),contribution);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
}
