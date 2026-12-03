//! Fourteen synthetic positions across the five supported institutions; not the user's fourteen funds.
use super::*;
use nanfeng_storage::{credentials::KeyRepository,ledger_workflow::{Ledger,Input},financial_summary::{Report,Query,FundScopeQuery,ValuationPolicy}};
use nanfeng_core::{fund_platforms::FundPlatform,fund_orders::FundOrderKind};
const DAY:i64=86400000;
fn day(s:&str)->i64{chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis()}
pub(super) fn arrange<K:KeyRepository>(l:&mut Ledger<K>)->(Report,Report,Vec<String>){arrange_scope(l,false)}
fn arrange_scope<K:KeyRepository>(l:&mut Ledger<K>,same_identity:bool)->(Report,Report,Vec<String>){
 let mut clock=day("2026-02-03");let p=l.preview_mapped(Input::Account{label:"synthetic shared cash1000".into(),opening:"1000".parse().unwrap(),opening_ms:day("2026-01-01"),evidence:"independent actual cash owner".into()},clock,Some("CNY".into()),None).unwrap();clock+=1;let cash=l.confirm(&p.token,clock).unwrap().result.account.id;
 let mut profiles=vec![];let mut anchors=vec![];let mut positions=vec![];
 for (n,platform) in [FundPlatform::Southern,FundPlatform::Ccb,FundPlatform::Huaan,FundPlatform::InvescoGreatWall,FundPlatform::Gf].into_iter().enumerate(){clock+=1;let platform=if same_identity{FundPlatform::Southern}else{platform};let p=l.configure_fund_account(platform,None,format!("independent channel {}",n+1),true,"isolated exact institution".into(),true,clock).unwrap();
  for i in 0..if n==4{2}else{3}{let code=format!("SYN_CHANNEL_{i}");let a=fund_series_fixture::statement_for_code(l,&p.id,day("2026-01-02"),"10","10","100",&code,&mut clock);fund_series_fixture::order(l,&a,FundOrderKind::OpeningPosition,day("2026-01-02"),"10","100","10",&mut clock);anchors.push(a);positions.push((p.id.clone(),code));}
  profiles.push(p.id);
 }
 let inventory=l.fund_portfolio_inventory().unwrap();let groups=inventory.groups.iter().filter(|g|g.sources.iter().any(|s|anchors.contains(s))).map(|g|g.group.clone()).collect::<Vec<_>>();assert_eq!(groups.len(),14);
 let accounts=groups.iter().map(|g|g.account.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();assert_eq!(accounts.len(),5);
 clock+=1;let p=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"14 synthetic positions, one actual cash account".into(),cash_accounts:vec![cash],groups:groups.iter().map(|g|g.id.clone()).collect(),reason:"independent five institution boundary".into()},clock).unwrap();clock+=1;let scope=l.finish_fund_portfolio_scope(&p,true,clock).unwrap().unwrap();clock+=1;
 l.record_account_principal(&"b1".repeat(16),&scope.id,"CNY",nanfeng_core::account_analysis::principal::SourceHistory{start_date:"2026-01-02".into(),through_date:Some("2026-01-05".into()),opening:"2400".parse().unwrap(),flows:vec![]},"independent initial positions1400 plus actual cash1000; not position cost alone",true,clock).unwrap();
 let mut query=Query{currency:"CNY".into(),at_ms:day("2026-01-05")+DAY-1,known_ms:clock+1,market_offset:0,market_max_age:43200000,fx_max_age:43200000,valuation_policy:ValuationPolicy::FundEntitlementsV4,fund_scope:Some(FundScopeQuery{id:scope.id,nav_max_age_ms:7*DAY})};let old=l.reporting_summary(&query).unwrap();
 for (profile,code) in positions{fund_series_fixture::statement_for_code(l,&profile,day("2026-01-05"),"11","10","100",&code,&mut clock);}
 query.known_ms=clock+1;let current=l.reporting_summary(&query).unwrap();(old,current,accounts)
}
pub(super) fn verify(open:&mut public_source_fixture::Opened,old:&Report,current:&Report,accounts:&[String])->Value{
 let request=|summary:&Report,accounts:Vec<String>|F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(summary.clone()),accounts,from_date:None,to_date:None};
 let before=send(open,request(old,accounts.to_vec()))["fund_account_analysis"].clone();let report=send(open,request(current,accounts.to_vec()))["fund_account_analysis"].clone();
 assert_eq!(report["rows"].as_array().unwrap().len(),14);assert!(report["rows"].as_array().unwrap().iter().all(|r|r["profit"]=="10"));assert_eq!(report["allocation"]["net_assets"],"2540");assert_eq!(report["allocation"]["cash"],"1000");assert_eq!(report["principal_return"]["principal"],"2400");assert_eq!(report["principal_return"]["net_profit"],"140");
 let mut children=vec![];for account in accounts{let r=send(open,request(current,vec![account.clone()]))["fund_account_analysis"].clone();assert!(r["rows"].as_array().unwrap().iter().all(|row|row["account"]==*account));children.push(r);}
 assert_eq!(children.iter().map(|r|r["rows"].as_array().unwrap().len()).sum::<usize>(),14);
 assert_eq!(send(open,request(old,accounts.to_vec()))["fund_account_analysis"],before,"late multi-channel NAV must not rewrite the old scope");
 json!({"before":before,"current":report,"children":children,"synthetic_only":true})
}

pub(super) fn run()->Value{
 let mut open=public_source_fixture::open();drop(open.runtime);let started=std::time::Instant::now();
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut ledger=Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let concentration=std::env::var_os("NANFENG_ACCOUNT_CONCENTRATION_ONLY").is_some();
 let(old,current,accounts)=arrange_scope(&mut ledger,concentration);let arrange_ms=started.elapsed().as_millis();drop(ledger);eprintln!("isolated five-channel setup completed in {arrange_ms}ms");
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let result=verify(&mut open,&old,&current,&accounts);let total_ms=started.elapsed().as_millis();
 if concentration {assert_eq!(result["current"]["allocation"]["top_five"]["lower"],"1","three confirmed funds across five accounts must concentrate to 100%, not five of fourteen rows");}
 drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let reopened=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(current.clone()),accounts:accounts.clone(),from_date:None,to_date:None})["fund_account_analysis"].clone();assert_eq!(reopened,result["current"],"reopened runtime must preserve exact allocation and source identities");

 json!({"native_five_channels":result,"summary":current,"accounts":accounts,"reopened":reopened,"arrange_ms":arrange_ms,"total_ms":total_ms,"concentration_same_identity":concentration,"scope":"independent isolated five-channel public Finance scenario; no other fixture histories"})
}
