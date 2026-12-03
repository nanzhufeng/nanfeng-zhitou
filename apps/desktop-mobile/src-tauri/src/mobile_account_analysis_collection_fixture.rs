//! Positive collection-date selection, independent of negative-IANA fixtures.
use super::*;
use nanfeng_storage::financial_summary::{Query, FundScopeQuery, ValuationPolicy};
const DAY:i64=86_400_000;
fn day(s:&str)->i64{chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis()}
pub(super) fn run()->Value {
 let mut open=public_source_fixture::open();drop(open.runtime);
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut l=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let mut clock=day("2026-02-01")+12*3_600_000;
 let platform=l.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"independent collection range".into(),true,"synthetic only".into(),true,clock).unwrap();clock+=1;
 let first=fund_series_fixture::statement(&mut l,&platform.id,day("2026-01-02"),"10","10","100",&mut clock);
 let order=fund_series_fixture::order(&mut l,&first,nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,day("2026-01-02"),"10","100","10",&mut clock);
 fund_series_fixture::statement(&mut l,&platform.id,day("2026-01-05"),"10","10","100",&mut clock);
 let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.sources.contains(&first)).unwrap().group;
 clock+=1;let scope=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"independent fund date source".into(),cash_accounts:vec![],groups:vec![group.id],reason:"exact source".into()},clock).unwrap();clock+=1;
 let scope=l.finish_fund_portfolio_scope(&scope,true,clock).unwrap().unwrap();
 let mut sources=vec![];let mut expected=vec![];
 for offset in [-480,-300,480] {
  let q=Query{currency:"CNY".into(),at_ms:day("2026-02-02")+DAY-1-i64::from(offset)*60000,known_ms:day("2026-02-04"),market_offset:offset,market_max_age:DAY,fx_max_age:DAY,valuation_policy:ValuationPolicy::FundSessionInstantV5,fund_scope:Some(FundScopeQuery{id:scope.id.clone(),nav_max_age_ms:31*DAY})};
  let source=l.reporting_summary(&q).unwrap();assert_eq!(source.total.unwrap().to_string(),"100");
  let mut ranges=vec![];
  for date in ["2026-01-02","2026-02-01","2026-02-02"] {ranges.push(l.fund_ledger_account_analysis(&source,&[group.account.clone()],Some(date),Some(date)).unwrap());}
  sources.push(source);expected.push(ranges);
 }
 drop(l);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let read=|open:&mut public_source_fixture::Opened|{
  let mut result=vec![];
  for (i,source) in sources.iter().enumerate() {
   let mut ranges=vec![];
   for (j,date) in ["2026-01-02","2026-02-01","2026-02-02"].iter().enumerate(){
    let r=send(open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(source.clone()),accounts:vec![group.account.clone()],from_date:Some((*date).into()),to_date:Some((*date).into())})["fund_account_analysis"].clone();
    assert_eq!(r,serde_json::to_value(&expected[i][j]).unwrap());
    let events=r["calendar"]["events"].as_array().unwrap();
    match j {
     0=>{for role in ["order","confirmation","nav"] {assert!(events.iter().any(|e|e["date_role"]==role));}assert!(!events.iter().any(|e|e["date_role"]=="collection"));},
     1=>{assert_eq!(events.len(),1,"Only the actual collection role is in this day");let e=&events[0];assert_eq!(e["date_role"],"collection");assert_eq!(e["order_id"],order.0);assert_eq!(e["at_ms"],e["collected_ms"]);assert!(e["at_ms"].as_i64().unwrap()>=day(date)+12*3_600_000);assert_eq!(e["order_date_ms"],day("2026-01-02"));},
     _=>assert!(events.is_empty()),
    }
    ranges.push(r);
   }
   result.push(ranges);
  }
  json!(result)
 };
 let reports=read(&mut open);drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;assert_eq!(read(&mut open),reports);
 json!({"synthetic_only":true,"offsets":[-480,-300,480],"sources":sources,"reports":reports,"runtime_reopen_equal":true})
}
