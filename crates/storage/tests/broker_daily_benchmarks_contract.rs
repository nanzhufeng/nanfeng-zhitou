#[path="../test-support/identity_fixture.rs"] mod identity_fixture;
use identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input}};
use nanfeng_core::account_analysis::benchmarks::RawHistory;
use std::sync::Arc;
fn raw()->Vec<u8>{
 let mut text=String::from("Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\nIntroduction,Data,Synthetic,U1234567,,USD,Individual,October 2026 (Daily),TWR\nAllocation by Asset Class,Header,Date,Equities,Cash,NAV\nTime Period Performance Statistics,Header,Date,Account,Long,Short,Total\nCumulative Performance Statistics,Header,Date,Account,Long,Short,Total\n");
 for(day,total) in [(1,"10"),(2,"21"),(3,"33.1")]{text+=&format!("Allocation by Asset Class,Data,202610{day:02},80,20,100\nTime Period Performance Statistics,Data,10/{day:02}/26,U1234567,10,-,10\nCumulative Performance Statistics,Data,10/{day:02}/26,U1234567,{total},-,{total}\n")}
 text.into_bytes()
}
fn histories()->Vec<RawHistory>{
 ["csi300","sse","sp500","ndx","fx_usdcny"].into_iter().map(|id|{
  let body=if matches!(id,"csi300"|"sse") {let symbol=if id=="csi300"{"sh000300"}else{"sh000001"};serde_json::json!({"code":0,"data":{symbol:{"day":[["2026-10-01","0","100"],["2026-10-02","0","110"],["2026-10-03","0","121"]]}}})}
  else{let fx=id=="fx_usdcny";serde_json::json!({"chart":{"result":[{"meta":{"symbol":if fx{"CNY=X"}else if id=="sp500"{"^GSPC"}else{"^NDX"},"currency":if fx{"CNY"}else{"USD"},"exchangeTimezoneName":if fx{"Europe/London"}else{"America/New_York"},"dataGranularity":"1d"},"timestamp":[1790856000_i64,1790942400_i64,1791028800_i64],"indicators":{"quote":[{"close":if fx{vec![7.0,7.7,7.7]}else{vec![100.0,110.0,121.0]}}]}}]}})};
  RawHistory{id:id.into(),body:body.to_string(),fetched_ms:1791158400000}
 }).collect()
}
#[test]fn pa_indices_keep_each_requested_result_and_only_compare_with_source_and_fx_endpoints(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC IDENTITY ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();let pv=ledger.preview(Input::Account{label:"Synthetic benchmark mapping".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC only".into()},100).unwrap();let account=ledger.confirm(&pv.token,101).unwrap().result.account.id;
 let before=serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap();let bytes=raw();let pv=ledger.broker_daily_preview(&account,"U1234567","synthetic.csv",&bytes).unwrap();let saved=ledger.broker_daily_archive(&pv.source,&pv.report.sha256,&account,"U1234567","synthetic.csv",&bytes,true,150).unwrap();let source=ledger.broker_daily_sources().unwrap().source;let histories=histories();
 let full=ledger.broker_daily_account_analysis(&saved.id,&source,None,None,&histories).unwrap();assert_eq!(full.benchmarks.len(),4,"no requested index may silently disappear");assert!(full.benchmarks.iter().all(|b|b.issue.is_some()&&b.reported_daily.as_ref().unwrap().points.iter().all(|p|p.rate.is_none())));
 let sp=full.benchmarks.iter().find(|v|v.id=="sp500").unwrap().reported_daily.as_ref().unwrap();
 let reference=sp.price_reference.as_ref().unwrap();assert_eq!(reference.lead_pp.as_ref().unwrap().lower.to_string(),"0");
 assert_eq!(reference.to_ms,full.performance.points.last().unwrap().at_ms);
 let sub=ledger.broker_daily_account_analysis(&saved.id,&source,Some("2026-10-02"),Some("2026-10-03"),&histories).unwrap();for b in &sub.benchmarks{let r=b.reported_daily.as_ref().unwrap();assert!(!r.software_certified);assert!(b.points.is_empty()&&b.daily_points.is_empty()&&b.principal_points.is_empty());assert_eq!(r.points[1].rate.as_ref().unwrap().lower.to_string(),if matches!(b.id.as_str(),"csi300"|"sse"){"0.1"}else{"0.21"});}
 let risk=sub.risk.as_ref().unwrap();assert!(risk.volatility.is_none()&&risk.sharpe.is_none()&&risk.beta.is_empty());
 let mut damaged=histories.clone();damaged[0].body="invalid".into();let partial=ledger.broker_daily_account_analysis(&saved.id,&source,Some("2026-10-02"),None,&damaged).unwrap();assert_eq!(partial.benchmarks.len(),4);assert!(partial.benchmarks[0].issue.is_some());assert!(partial.benchmarks[2].reported_daily.as_ref().unwrap().points[1].rate.is_some());
 let nofx=ledger.broker_daily_account_analysis(&saved.id,&source,Some("2026-10-02"),None,&histories[..4]).unwrap();assert!(nofx.benchmarks[0].reported_daily.as_ref().unwrap().points[1].rate.is_none());assert!(nofx.benchmarks[2].reported_daily.as_ref().unwrap().points[1].rate.is_some());assert!(ledger.broker_daily_account_analysis(&saved.id,"stale",None,None,&histories).is_err());
 let mut invalid_fx=histories.clone();let mut body:serde_json::Value=serde_json::from_str(&invalid_fx[4].body).unwrap();body["chart"]["result"][0]["indicators"]["quote"][0]["close"][0]=serde_json::json!(0);invalid_fx[4].body=body.to_string();let independent=ledger.broker_daily_account_analysis(&saved.id,&source,Some("2026-10-02"),None,&invalid_fx).unwrap();assert_eq!(independent.benchmarks.len(),4);assert!(independent.benchmarks[0].issue.is_some());assert!(independent.benchmarks[2].reported_daily.as_ref().is_some_and(|r|r.points[1].rate.is_some()),"invalid unused FX must not block same-currency index results");
 drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();let source=ledger.broker_daily_sources().unwrap().source;let reopened=ledger.broker_daily_account_analysis(&saved.id,&source,Some("2026-10-02"),Some("2026-10-03"),&histories).unwrap();assert_eq!(serde_json::to_value(reopened.benchmarks).unwrap(),serde_json::to_value(sub.benchmarks).unwrap());assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);
}
