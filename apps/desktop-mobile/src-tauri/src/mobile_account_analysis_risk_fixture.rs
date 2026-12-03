//! Isolated full risk read through the private Native boundary; never user data.
use super::*;
use nanfeng_storage::financial_summary::{Query,FundScopeQuery,ValuationPolicy};
use nanfeng_core::account_analysis::{benchmarks::RawHistory,risk::Reference};
const DAY:i64=86_400_000;
const START:i64=1767312000000; // 2026-01-02 UTC
pub(super) fn run()->Value {
 let mut open=public_source_fixture::open();drop(open.runtime);
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut l=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let mut clock=START+32*DAY;
 let platform=l.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"隔离风险账户".into(),true,"SYNTHETIC ONLY".into(),true,clock).unwrap();
 let first=fund_series_fixture::statement(&mut l,&platform.id,START,"10","10","100",&mut clock);
 fund_series_fixture::order(&mut l,&first,nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,START,"10","100","10",&mut clock);
 let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.sources.contains(&first)).unwrap().group;
 for i in 1..=20 {l.record_fund_nav_observation(&group.account,&nanfeng_core::fund_nav::FundNavObservation{id:format!("{:032x}",2000+i),catalog:group.catalog.clone(),fund:group.fund.clone(),currency:"CNY".into(),kind:nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,nav:if i%2==0{"10"}else{"12"}.parse().unwrap(),nav_date_ms:Some(START+i*DAY),disclosure_date_ms:Some(START+(i+1)*DAY),collected_ms:START+(i+1)*DAY+1,qdii:true,source:"ISOLATED synthetic disclosed NAV".into(),raw_fingerprint:"d".repeat(64),confidence:"synthetic contract".into()}).unwrap();}
 clock+=1;let scope=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"隔离完整风险范围".into(),cash_accounts:vec![],groups:vec![group.id],reason:"synthetic declared scope".into()},clock).unwrap();clock+=1;let scope=l.finish_fund_portfolio_scope(&scope,true,clock).unwrap().unwrap();
 let summary=l.reporting_summary(&Query{currency:"CNY".into(),at_ms:START+21*DAY-1,known_ms:clock+1,market_offset:480,market_max_age:300000,fx_max_age:300000,valuation_policy:ValuationPolicy::FundEntitlementsV4,fund_scope:Some(FundScopeQuery{id:scope.id,nav_max_age_ms:7*DAY})}).unwrap();drop(l);
 let histories=|missing:bool|->Vec<RawHistory>{["csi300","sse","sp500","ndx","fx_usdcny"].into_iter().map(|id|{
  let days=(0..=20).filter(|i|!missing||id!="csi300"||*i!=10).collect::<Vec<_>>();
  let body=if matches!(id,"csi300"|"sse") {let symbol=if id=="csi300"{"sh000300"}else{"sh000001"};json!({"code":0,"data":{symbol:{"day":days.iter().map(|i|json!([chrono::DateTime::from_timestamp_millis(START+i*DAY).unwrap().format("%Y-%m-%d").to_string(),if i%2==0{"100"}else{"120"},if i%2==0{"100"}else{"120"}])).collect::<Vec<_>>()}}})}else{let fx=id=="fx_usdcny";json!({"chart":{"result":[{"meta":{"symbol":if fx{"CNY=X"}else if id=="ndx"{"^NDX"}else{"^GSPC"},"currency":if fx{"CNY"}else{"USD"},"exchangeTimezoneName":if fx{"Europe/London"}else{"America/New_York"},"dataGranularity":"1d"},"timestamp":days.iter().map(|i|(START+i*DAY+20*3_600_000)/1000).collect::<Vec<_>>(),"indicators":{"quote":[{"close":days.iter().map(|i|if fx{7}else if i%2==0{100}else{120}).collect::<Vec<_>>()}]}}]}})};
  RawHistory{id:id.into(),body:body.to_string(),fetched_ms:clock}
 }).collect()};
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let read=|open:&mut public_source_fixture::Opened,missing:bool,reference:Option<Reference>|send(open,F::FundLedgerAccountAnalysis{summary:Box::new(summary.clone()),accounts:vec![group.account.clone()],from_date:None,to_date:None,nav_source:None,benchmark_histories:histories(missing),risk_reference:reference})["fund_account_analysis"].clone();
 let baseline=read(&mut open,false,None);assert_eq!(baseline["risk"]["samples"],20);assert!(!baseline["risk"]["volatility"].is_null());assert!(baseline["risk"]["sharpe"].is_null());assert_eq!(baseline["risk"]["beta"].as_array().unwrap().len(),4);for b in baseline["risk"]["beta"].as_array().unwrap(){assert!(!b["value"].is_null(),"{b}");}
 let missing=read(&mut open,true,None);assert!(missing["risk"]["beta"][0]["value"].is_null());assert_eq!(missing["risk"]["volatility"],baseline["risk"]["volatility"]);assert_eq!(missing["performance"],baseline["performance"]);for b in &missing["risk"]["beta"].as_array().unwrap()[1..]{assert!(!b["value"].is_null());}
 let reference=Reference{sampling:None,interval_ms:Some(DAY),per_interval:"0".parse().unwrap(),source:"ISOLATED explicit zero reference assumption".into()};let referenced=read(&mut open,false,Some(reference.clone()));assert!(!referenced["risk"]["sharpe"].is_null());
 let invalid=read(&mut open,false,Some(Reference{interval_ms:Some(2*DAY),..reference.clone()}));assert!(invalid["risk"]["sharpe"].is_null());
 drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 assert_eq!(read(&mut open,false,None),baseline);assert_eq!(read(&mut open,true,None),missing);assert_eq!(read(&mut open,false,Some(reference)),referenced);
 let public_source = std::env::var("NANFENG_BENCHMARK_RECEIPTS").ok().map(|path| {
  let bytes=std::fs::read(path).unwrap();assert!(bytes.len()<6_000_000);
  let receipts:Vec<Value>=serde_json::from_slice(&bytes).unwrap();assert_eq!(receipts.len(),5);
  let histories=receipts.iter().map(|r|RawHistory{id:r["id"].as_str().unwrap().into(),body:r["body"].as_str().unwrap().into(),fetched_ms:r["fetchedMs"].as_i64().unwrap()}).collect::<Vec<_>>();
  for raw in &histories {nanfeng_core::account_analysis::benchmarks::parse(raw).unwrap();}
  let request=|open:&mut public_source_fixture::Opened,raw:Vec<RawHistory>|send(open,F::FundLedgerAccountAnalysis{summary:Box::new(summary.clone()),accounts:vec![group.account.clone()],from_date:None,to_date:None,nav_source:None,benchmark_histories:raw,risk_reference:None})["fund_account_analysis"].clone();
  let empty=request(&mut open,vec![]);
  let complete=request(&mut open,histories.clone());
  assert_eq!(complete["performance"],baseline["performance"]);assert_eq!(complete["allocation"],baseline["allocation"]);assert_eq!(complete["risk"]["volatility"],baseline["risk"]["volatility"]);
  assert_eq!(complete["benchmarks"].as_array().unwrap().len(),4);
  for b in complete["risk"]["beta"].as_array().unwrap(){assert!(b["value"].is_null(),"synthetic daily NAV has weekend observations; real trading dates cannot certify these pairs");}
  let partial=request(&mut open,histories.iter().filter(|r|r.id!="sp500"&&r.id!="fx_usdcny").cloned().collect());
  assert_eq!(partial["performance"],complete["performance"]);assert_eq!(partial["risk"]["volatility"],complete["risk"]["volatility"]);
  assert!(!partial["risk"]["beta"].as_array().unwrap().iter().any(|b|b["id"]=="sp500"));
  drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  assert_eq!(request(&mut open,histories.clone()),complete);
  json!({"empty":empty,"complete":complete,"partial":partial,"histories":histories,"runtime_reopen_equal":true,"actual_public_sources":true,"account_is_synthetic":true})
 });
 json!({"public_source":public_source,"synthetic_only":true,"summary":summary,"accounts":[{"id":group.account,"label":"隔离风险账户（合成）"}],"baseline":baseline,"missing_index_day":missing,"referenced":referenced,"invalid_reference":invalid,"histories":histories(false),"runtime_reopen_equal":true})
}
