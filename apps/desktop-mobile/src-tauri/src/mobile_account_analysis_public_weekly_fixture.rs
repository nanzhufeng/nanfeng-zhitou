//! Isolated full risk read through the private Native boundary; never user data.
use super::*;
use nanfeng_storage::financial_summary::{Query,FundScopeQuery,ValuationPolicy};
use nanfeng_core::account_analysis::benchmarks::RawHistory;
const DAY:i64=86_400_000;
const START:i64=1644451200000; // 2022-02-10 UTC, first archived common weekly endpoint
const WEEK:i64=7*DAY;
pub(super) fn run()->Value {
 let mut open=public_source_fixture::open();drop(open.runtime);
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut l=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let mut clock=START+32*WEEK;
 let platform=l.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"真实基准周频合成验收".into(),true,"SYNTHETIC ONLY".into(),true,clock).unwrap();
 let first=fund_series_fixture::statement(&mut l,&platform.id,START,"10","10","100",&mut clock);
 fund_series_fixture::order(&mut l,&first,nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,START,"10","100","10",&mut clock);
 let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.sources.contains(&first)).unwrap().group;
 for i in 1..=20 {l.record_fund_nav_observation(&group.account,&nanfeng_core::fund_nav::FundNavObservation{id:format!("{:032x}",2000+i),catalog:group.catalog.clone(),fund:group.fund.clone(),currency:"CNY".into(),kind:nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,nav:if i%2==0{"10"}else{"12"}.parse().unwrap(),nav_date_ms:Some(START+i*WEEK),disclosure_date_ms:Some(START+i*WEEK+DAY),collected_ms:START+i*WEEK+DAY+1,qdii:true,source:"ISOLATED synthetic disclosed NAV".into(),raw_fingerprint:"d".repeat(64),confidence:"synthetic contract".into()}).unwrap();}
 clock+=1;let scope=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"独立周频合成风险范围".into(),cash_accounts:vec![],groups:vec![group.id],reason:"synthetic declared scope".into()},clock).unwrap();clock+=1;let scope=l.finish_fund_portfolio_scope(&scope,true,clock).unwrap().unwrap();
 let summary=l.reporting_summary(&Query{currency:"CNY".into(),at_ms:START+20*WEEK+DAY-1,known_ms:clock+1,market_offset:480,market_max_age:300000,fx_max_age:300000,valuation_policy:ValuationPolicy::FundEntitlementsV4,fund_scope:Some(FundScopeQuery{id:scope.id,nav_max_age_ms:7*DAY})}).unwrap();drop(l);

 let path=std::env::var("NANFENG_BENCHMARK_RECEIPTS").expect("archived public receipts required; no network");
 let bytes=std::fs::read(path).unwrap();assert!(bytes.len()<6_000_000);
 let receipts:Vec<Value>=serde_json::from_slice(&bytes).unwrap();assert_eq!(receipts.len(),5);
 let histories:Vec<RawHistory>=receipts.iter().map(|r|RawHistory{id:r["id"].as_str().unwrap().into(),body:r["body"].as_str().unwrap().into(),fetched_ms:r["fetchedMs"].as_i64().unwrap()}).collect();
 let parsed=histories.iter().map(|r|nanfeng_core::account_analysis::benchmarks::parse(r).unwrap()).collect::<Vec<_>>();
 for h in &parsed {for i in 0..=20{assert!(h.quotes.iter().any(|q|q.day_ms==START+i*WEEK),"{} lacks weekly endpoint {}",h.id,i);}}
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let request=|open:&mut public_source_fixture::Opened,raw:Vec<RawHistory>|send(open,F::FundLedgerAccountAnalysis{summary:Box::new(summary.clone()),accounts:vec![group.account.clone()],from_date:None,to_date:None,nav_source:None,benchmark_histories:raw,risk_reference:None})["fund_account_analysis"].clone();
 let empty=request(&mut open,vec![]);let complete=request(&mut open,histories.clone());
 assert_eq!(complete["risk"]["samples"],20);assert_eq!(complete["risk"]["interval_ms"],WEEK);assert!(!complete["risk"]["volatility"].is_null());assert!(complete["risk"]["sharpe"].is_null());
 assert_eq!(complete["risk"]["beta"].as_array().unwrap().len(),4);for b in complete["risk"]["beta"].as_array().unwrap(){assert!(!b["value"].is_null(),"{b}");}
 assert_eq!(empty["performance"],complete["performance"]);assert_eq!(empty["allocation"],complete["allocation"]);assert_eq!(empty["risk"]["volatility"],complete["risk"]["volatility"]);
 let mut missing_histories=histories.clone();let raw=missing_histories.iter_mut().find(|r|r.id=="csi300").unwrap();let mut value:Value=serde_json::from_str(&raw.body).unwrap();let date=chrono::DateTime::from_timestamp_millis(START+10*WEEK).unwrap().format("%Y-%m-%d").to_string();let rows=value["data"]["sh000300"]["day"].as_array_mut().unwrap();let before=rows.len();rows.retain(|r|r[0]!=date);assert_eq!(rows.len()+1,before);raw.body=value.to_string();
 let missing=request(&mut open,missing_histories.clone());assert_eq!(missing["performance"],complete["performance"]);assert_eq!(missing["allocation"],complete["allocation"]);assert_eq!(missing["risk"]["volatility"],complete["risk"]["volatility"]);
 for b in missing["risk"]["beta"].as_array().unwrap(){if b["id"]=="csi300"{assert!(b["value"].is_null())}else{assert!(!b["value"].is_null())}}
 let no_fx=request(&mut open,histories.iter().filter(|r|r.id!="fx_usdcny").cloned().collect());
 for b in no_fx["risk"]["beta"].as_array().unwrap(){assert_eq!(b["value"].is_null(),b["id"]=="sp500"||b["id"]=="ndx");}
 drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 assert_eq!(request(&mut open,histories.clone()),complete);assert_eq!(request(&mut open,missing_histories),missing);
 json!({"synthetic_account_only":true,"actual_archived_public_sources":true,"summary":summary,"accounts":[{"id":group.account,"label":"周频合成验收账户"}],"complete":complete,"empty":empty,"missing_endpoint":missing,"missing_fx":no_fx,"histories":histories,"normalized_histories":parsed,"runtime_reopen_equal":true,"interval_ms":WEEK,"start_ms":START,"controlled_negative":"removed exactly one csi300 weekly endpoint from a separate in-memory copy; original receipt unchanged"})
}
