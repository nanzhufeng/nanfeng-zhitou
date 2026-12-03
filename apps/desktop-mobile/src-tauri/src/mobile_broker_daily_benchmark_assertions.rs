//! Current Runtime, original PA/Flex archives, frozen public receipts; no remote identity.
use super::*;
fn send(runtime:&mut Runtime<Keys>,access:&str,service:&mut Service,operation:F)->Box<ledger::Response>{
 let r=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();assert!(r.error.is_none(),"{:?}",r.error);r.finance.unwrap()
}
fn stamp(date:&str)->i64{chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis()}
pub(super) fn verify(runtime:&mut Runtime<Keys>,access:&str,service:&mut Service,originals:&[Value],analyses:&[Value])->Vec<Value>{
 let raw:Value=serde_json::from_slice(&std::fs::read(std::env::var("NANFENG_DAILY_BENCHMARK_RECEIPT").unwrap()).unwrap()).unwrap();
 assert_eq!(raw["public_source"]["actual_public_sources"],true);
 let histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>=serde_json::from_value(raw["public_source"]["histories"].clone()).unwrap();assert_eq!(histories.len(),5);
 let parsed=histories.iter().map(|h|nanfeng_core::account_analysis::benchmarks::parse(h).unwrap()).collect::<Vec<_>>();
 let source=send(runtime,access,service,F::BrokerDailySources).broker_daily_sources.unwrap().source;
 let flex=send(runtime,access,service,F::BrokerFlexDailySources).broker_flex_daily_sources.unwrap();let mut cases=vec![];
 for (original,base) in originals.iter().zip(analyses){
  let report=nanfeng_core::broker_daily::inspect(&std::fs::read(original["twr"].as_str().unwrap()).unwrap()).unwrap();let local=base["local_account"].as_str().unwrap();
  let mut before=serde_json::to_value(send(runtime,access,service,F::Read{account:local.into()}).snapshot).unwrap();before.as_object_mut().unwrap().remove("as_of_ms");
  let archive=flex.records.iter().find(|r|r.account==local&&r.sha256==base["allocation"]["flex_source"]["sha256"].as_str().unwrap()).unwrap();
  let common=|date:&str|{let at=stamp(date);parsed.iter().all(|h|h.quotes.iter().any(|q|q.day_ms==at))};
  let from=report.points.windows(2).find(|p|p[1].date>=archive.from_date&&p[1].date<=archive.to_date&&common(&p[0].date)&&common(&p[1].date)).expect("explicit actual shared source endpoints")[1].date.clone();
  let to=report.points.iter().rev().find(|p|p.date>=from&&p.date<=archive.to_date&&common(&p.date)).unwrap().date.clone();
  let read=|runtime:&mut Runtime<Keys>,service:&mut Service,from_date:Option<String>,to_date:Option<String>|send(runtime,access,service,F::BrokerFlexDailyAnalysis{id:archive.id.clone(),source:flex.source.clone(),pa_id:base["selected_raw_id"].as_str().unwrap().into(),pa_source:source.clone(),from_date,to_date,benchmark_histories:histories.clone(),risk_reference:None}).broker_activity_analysis.unwrap();
  let full=read(runtime,service,None,None);let mut unchanged=serde_json::to_value(&full).unwrap();unchanged["benchmarks"]=json!([]);assert_eq!(&unchanged,base,"only source index consumers change; original PA/Flex/risk stays identical");assert_eq!(full.benchmarks.len(),4);
  for b in &full.benchmarks{let r=b.reported_daily.as_ref().unwrap();assert!(r.origin_ms.is_none()&&!r.software_certified);assert!(r.points.iter().all(|p|p.rate.is_none()&&p.issue.is_some()));}
  let selected=read(runtime,service,Some(from.clone()),Some(to.clone()));assert_eq!(selected.benchmarks.len(),4);
  for b in &selected.benchmarks{let r=b.reported_daily.as_ref().unwrap();assert!(r.origin_ms.is_some()&&!r.software_certified);assert!(r.points.last().unwrap().rate.is_some());assert!(b.points.is_empty()&&b.daily_points.is_empty()&&b.principal_points.is_empty());}
  let risk=selected.risk.as_ref().unwrap();assert!(risk.volatility.is_none()&&risk.sharpe.is_none()&&risk.beta.is_empty());
  let mut after=serde_json::to_value(send(runtime,access,service,F::Read{account:local.into()}).snapshot).unwrap();after.as_object_mut().unwrap().remove("as_of_ms");assert_eq!(after,before);
  cases.push(json!({"full":full,"selected":selected,"explicit_from":from,"explicit_to":to,"same_PA_Flex_risk":true,"ledger_unchanged":true}));
 }cases
}
