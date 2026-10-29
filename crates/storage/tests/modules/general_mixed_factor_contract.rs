use super::*;
use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform,
    securities::InstrumentKind, trade_executions::TradeSide};
use nanfeng_storage::{financial_summary as s, identity_fund_orders::{Draft, Preview},
    ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r};

#[test]
fn general_mixed_security_fund_and_active_deposit_independent_pnl_and_factors() {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"synthetic",&session(&p)).unwrap();
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|v:&str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let a=l.preview_mapped(Input::Account{label:"complete mixed account".into(),opening:d("1000"),opening_ms:10,evidence:"independent opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&a.token,101).unwrap().result.account.id;
    let security=l.define_security("MIXED","XNAS","USD","Mixed synthetic","fixture",InstrumentKind::Stock,"UTC",1,102).unwrap();
    let trade=l.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:110,settlement_ms:110,evidence:"independent opening trade".into()},111,None,Some(security.listing.clone())).unwrap();
    l.confirm(&trade.token,112).unwrap();
    let funding=l.preview(Input::Cash{account:account.clone(),amount:d("-100"),effective_ms:120,order:1,evidence:"actual funded principal".into()},121).unwrap();
    l.confirm(&funding.token,122).unwrap();
    let deposit=l.record_term_deposit(&account,d("100"),120,300,funding.token,"synthetic bank funding, no rate estimate".into()).unwrap();
    let fp=l.configure_fund_account(FundPlatform::Southern,None,"CNY fund".into(),true,"explicit synthetic account".into(),true,123).unwrap();
    let statement=|nav:&str,at:i64|serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"MIXED001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":nav,"as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"independent synthetic statement"})).unwrap();
    let f=l.archive_fund(&fp.id,"opening.json".into(),statement("2",150),true,170).unwrap();
    l.confirm_fund(&f.id,&f.raw_sha256,true,171).unwrap();
    let candidate=l.prepare_fund_order(Draft{statement_id:f.id.clone(),kind:FundOrderKind::OpeningPosition,currency:"CNY".into(),amount:Some(d("20")),shares:Some(d("10")),order_ms:150,estimate:None,estimate_ms:None,reason:"independent book cost".into(),distribution_ref:None,corrects:None},172).unwrap();
    let id=match &candidate{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("candidate")};
    l.finish_fund_order_preview(&candidate,true,173).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"10","value":"20","nav":"2","confirmation_ms":150,"nav_ms":150,"disclosure_ms":150,"status":"confirmed"})).unwrap();
    let cf=l.archive_fund_confirmation(&id,"opening-confirmation.json".into(),raw,true,174).unwrap();
    let cp=l.prepare_fund_confirmation(&cf.id,175).unwrap();l.finish_fund_order_preview(&cp,true,176).unwrap();
    let group=l.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
    let sp=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"cash security deposit fund".into(),cash_accounts:vec![account.clone()],groups:vec![group],reason:"all four assets explicitly selected".into()},177).unwrap();
    let scope=l.finish_fund_portfolio_scope(&sp,true,178).unwrap().unwrap();
    let receipt=l.preview(Input::Cash{account:account.clone(),amount:d("102"),effective_ms:310,order:1,evidence:"actual principal100 interest3 tax1".into()},410).unwrap();
    l.confirm(&receipt.token,411).unwrap();
    let settlement=nanfeng_core::term_deposits::Settlement{id:"22222222222222222222222222222222".into(),deposit_id:deposit.terms.id,kind:nanfeng_core::term_deposits::SettlementKind::Matured,settled_ms:310,interest:d("3"),tax:d("1"),penalty:d("0"),receipt_cash_root:receipt.token,evidence:nanfeng_core::events::Evidence{source:"synthetic-bank".into(),natural_key:"mixed-settlement".into(),version:"1".into(),raw:b"actual credited102 principal100 interest3 tax1".to_vec()}};
    l.settle_term_deposit(&account,&settlement).unwrap();
    let f=l.archive_fund(&fp.id,"closing.json".into(),statement("3",350),true,412).unwrap();l.confirm_fund(&f.id,&f.raw_sha256,true,413).unwrap();
    use nanfeng_core::market_intake::{SourceContract,DataKind,Permission,Coverage};
    let source=SourceContract{name:"synthetic endpoint quotes".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:1,to_ms:1000,delay_ms:Some(0)};
    for(at,price,known)in[(190,"110",414),(390,"120",416)]{
        let raw=serde_json::to_vec(&serde_json::json!({"kind":"quote","effective_ms":at,"price":price,"status":"derived_estimate","interval":"tick"})).unwrap();
        l.archive_market_file(&security.listing,0,"1970-01-01".into(),source.clone(),raw,known).unwrap();
        let mut session=source.clone();session.kind=DataKind::Session;session.coverage=Coverage::Complete;
        let raw=serde_json::to_vec(&serde_json::json!({"kind":"session","effective_ms":at,"status":"trading"})).unwrap();
        l.archive_market_file(&security.listing,0,"1970-01-01".into(),session,raw,known+1).unwrap();
    }
    for(at,known)in[(200,418),(400,419)]{
        let raw=serde_json::to_vec(&serde_json::json!({"base":"CNY","quote":"USD","rate":"0.2","effective_ms":at,"source":"independent direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
        l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
    }
    for(base,at,rate,known)in[("USD",200,"0.8",420),("USD",400,"0.9",421),("CNY",200,"0.16",422),("CNY",400,"0.27",423),("USD",310,"0.85",424)]{
        let raw=serde_json::to_vec(&serde_json::json!({"base":base,"quote":"EUR","rate":rate,"effective_ms":at,"source":"independent direct mixed FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
        l.archive_fx_file(&raw,"synthetic local permission".into(),true,known).unwrap();
    }
    let query=r::Query{summary:s::Query{currency:"USD".into(),at_ms:400,known_ms:450,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:s::ValuationPolicy::FundAssetsV3,fund_scope:Some(s::FundScopeQuery{id:scope.id,nav_max_age_ms:1000})},from_ms:200};
    let sources=l.portfolio_return_sources(&query).unwrap();
    assert_eq!(sources.opening.rows[0].cash,Some(d("699")));
    assert_eq!(sources.opening.rows[0].term_deposit_principal,Some(d("100")));
    assert_eq!(sources.opening.total,Some(d("1023")));
    assert_eq!(sources.closing.total,Some(d("1047")));
    let choices=sources.flows.iter().map(|flow|r::Choice{id:flow.id.clone(),kind:r::Kind::Settlement,reason:"verified deposit receipt is internal principal plus actual net interest".into()}).collect();
    let preview=l.prepare_portfolio_return(r::Draft{query,choices,points:vec![],reviewed:true,approximate_requested:false,reason:"independent four-asset PNL24=price20+NAV2+net interest2".into()},451).unwrap();
    assert_eq!(preview.report.result.money_pnl,Some(d("24")),"independent PNL established before any factor assertions");
    let legacy=l.finish_portfolio_return(&preview,true,452).unwrap().unwrap();
    let legacy_bytes=serde_json::to_vec(&legacy).unwrap();
    let mut refs=std::collections::BTreeSet::from([sources.opening.fingerprint.clone(),sources.closing.fingerprint.clone()]);
    for side in [&sources.opening,&sources.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
    let coverage=nanfeng_core::mixed_fund_factors::Coverage{owner:p.user_id.clone(),scope_id:sources.closing.fund_portfolio.as_ref().unwrap().scope.id.clone(),source_fingerprint:sources.fingerprint.clone(),from_ms:200,to_ms:400,known_ms:450,declared_ms:453,complete_period_declared:true,source_refs:refs.into_iter().collect(),evidence:"synthetic complete selected period; includes securities, actual funded deposit and credited gross interest/tax, and fund NAV; no external verification".into()};
    let frozen=l.finish_portfolio_return_with_period_coverage(&preview,true,Some(coverage),453).unwrap().unwrap();
    let contribution=serde_json::to_value(l.portfolio_return_contribution(&frozen.id).unwrap()).unwrap();
    assert_eq!(contribution["total_money_contribution"],"24");
    let interest=l.portfolio_return_settled_term_interest(&frozen.id).unwrap();
    assert_eq!(interest.total,Some(d("2")),"existing independently bound net-interest proof is not missing");
    assert!(contribution["general_mixed_factors"]["issue"].is_null(),"general factor issue: {}",contribution["general_mixed_factors"]["issue"]);
    assert_eq!(contribution["general_mixed_factors"]["total"],"24","general four-asset factor attribution must reconcile the independently established PNL");
    assert_eq!(contribution["general_mixed_factors"]["price"],"20");
    assert_eq!(contribution["general_mixed_factors"]["nav"],"2");
    assert_eq!(contribution["general_mixed_factors"]["interest"],"3");
    assert_eq!(contribution["general_mixed_factors"]["tax"],"-1");
    assert_eq!(contribution["general_mixed_factors"]["fx"],"0");
    assert_eq!(contribution["general_mixed_factors"]["accounts"]["total"],"22");
    assert_eq!(contribution["general_mixed_factors"]["funds"]["total"],"2");
    assert_eq!(contribution["general_mixed_factors"]["term_sources"].as_array().unwrap().len(),2);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);
    assert!(l.portfolio_return_contribution(&legacy.id).unwrap().general_mixed_factors.is_none(),"old freeze never silently opts into a new factor algorithm");
    let mut eur_draft=preview.report.draft.clone();eur_draft.query.summary.currency="EUR".into();
    let eur=l.prepare_portfolio_return(eur_draft,454).unwrap();
    assert_eq!(eur.report.sources.opening.total,Some(d("818.4")));
    assert_eq!(eur.report.sources.closing.total,Some(d("945")));
    assert_eq!(eur.report.result.money_pnl,Some(d("126.6")));
    let mut coverage=frozen.period_coverage.clone().unwrap();coverage.source_fingerprint=eur.report.sources.fingerprint.clone();coverage.declared_ms=455;
    let mut refs=std::collections::BTreeSet::from([eur.report.sources.opening.fingerprint.clone(),eur.report.sources.closing.fingerprint.clone()]);
    for side in [&eur.report.sources.opening,&eur.report.sources.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
    coverage.source_refs=refs.into_iter().collect();
    let eur=l.finish_portfolio_return_with_period_coverage(&eur,true,Some(coverage),455).unwrap().unwrap();
    let eur_report=serde_json::to_value(l.portfolio_return_contribution(&eur.id).unwrap()).unwrap();
    let factors=&eur_report["general_mixed_factors"];
    assert!(factors["issue"].is_null(),"EUR issue: {}",factors["issue"]);
    for(key,value)in[("price","18"),("nav","2.7"),("interest","2.7"),("tax","-0.9"),("fx","104.1"),("total","126.6")]{assert_eq!(factors[key],value,"independent EUR {key}");}
    assert_eq!(factors["accounts"]["fx"],"101.9");assert_eq!(factors["accounts"]["total"],"121.7");
    assert_eq!(factors["funds"]["fx_change"],"2.2");assert_eq!(factors["funds"]["total"],"4.9");
    // Actual-day net interest2*0.85=1.7 is a separate source receipt, not an
    // extra contribution added to closing-rate gross2.7-tax0.9 or FX104.1.
    assert_eq!(l.portfolio_return_settled_term_interest(&eur.id).unwrap().total,Some(d("1.7")));
    let frozen_bytes=serde_json::to_vec(&frozen).unwrap();let eur_bytes=serde_json::to_vec(&eur).unwrap();
    let history=serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
    let trade_bindings=l.read(&account,460).unwrap().trades.into_iter().map(|t|(t.id,t.source)).collect::<Vec<_>>();
    let backup=l.backup_finance(&root.path().join("backup")).unwrap();let code=l.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();
    drop(l);let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    for(f,expected)in[(&frozen,&contribution),(&eur,&eur_report)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);}
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),frozen_bytes);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&eur.id).unwrap()).unwrap(),eur_bytes);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&legacy.id).unwrap()).unwrap(),legacy_bytes);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
    drop(l);let recovery_root=root.path().join("recovered");
    let(pending,rp)=match nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&code,470){Ok(v)=>v,Err(error)=>{
        eprintln!("GENERAL_MIXED_RECOVERY_STAGE prepare_error={error} synthetic_trade_bindings={trade_bindings:?}");
        panic!("recovery prepare failed: {error}");
    }};
    let(mut l,workspace)=pending.confirm(&rp.token,&grant,keys.clone(),471).unwrap();
    for(f,expected)in[(&frozen,&contribution),(&eur,&eur_report)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);}
    assert!(l.finish_portfolio_return(&preview,true,472).unwrap_err().contains("恢复工作区只读"));
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
    drop(l);let mut l=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,keys,480).unwrap();
    for(f,expected)in[(&frozen,&contribution),(&eur,&eur_report)]{assert_eq!(serde_json::to_value(l.portfolio_return_contribution(&f.id).unwrap()).unwrap(),*expected);}
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(),history);
}
