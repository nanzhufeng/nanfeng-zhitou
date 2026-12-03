//! Independent nonzero two-market gap, consumed by the production Native dispatcher.
use super::*;
use nanfeng_storage::{credentials::KeyRepository,ledger_workflow::{Ledger,Input},financial_summary::{Report,Query,FundScopeQuery,ValuationPolicy}};
use nanfeng_core::{trade_executions::TradeSide,securities::InstrumentKind,market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation},market_prices::{PriceStatus,Interval},market_sessions::MarketSessionStatus as Status};
const DAY:i64=86400000;
fn day(s:&str)->i64{chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis()}
pub(super) fn arrange<K:KeyRepository>(l:&mut Ledger<K>)->(String,Vec<Report>){
 let mut clock=day("2026-02-01");let p=l.preview_mapped(Input::Account{label:"isolated nonzero two-market calendar".into(),opening:"1000".parse().unwrap(),opening_ms:day("2026-01-01"),evidence:"independent source".into()},clock,Some("CNY".into()),None).unwrap();clock+=1;let cash=l.confirm(&p.token,clock).unwrap().result.account.id;
 let platform=l.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"independent Native multi-market".into(),true,"isolated only".into(),true,clock+1).unwrap();clock+=2;
 let first=fund_series_fixture::statement(l,&platform.id,day("2026-01-02"),"10","10","100",&mut clock);fund_series_fixture::order(l,&first,nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,day("2026-01-02"),"10","100","10",&mut clock);
 fund_series_fixture::statement(l,&platform.id,day("2026-01-05"),"11","10","100",&mut clock);
 let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.sources.contains(&first)).unwrap().group;
 for (n,date) in [(1,"2026-01-03"),(2,"2026-01-04")] {clock+=1;l.record_fund_calendar_observation(nanfeng_storage::account_analysis::fund_calendar::Observation{id:format!("{:032x}",5500+n),account:group.account.clone(),group_id:group.id.clone(),date_ms:day(date),status:nanfeng_storage::account_analysis::fund_calendar::Status::Closed,source:"independent Native fund closure".into(),evidence_fingerprint:"a".repeat(64),published_ms:day(date),collected_ms:day(date)+1},true,clock).unwrap();}
 let mut securities=vec![];
 for (symbol,exchange) in [("NATIVE_US_GAP","XNAS"),("NATIVE_HK_GAP","XHKG")] {
  clock+=1;let sec=l.define_security(symbol,exchange,"CNY",symbol,"independent exact listing source",InstrumentKind::Stock,"UTC",day("2026-01-01"),clock).unwrap();clock+=1;let ms=day("2026-01-02")+3600000;let buy=l.preview_mapped(Input::Trade{account:cash.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:ms,settlement_ms:ms,evidence:"independent nonzero gap holding".into()},clock,None,Some(sec.listing.clone())).unwrap();clock+=1;l.confirm(&buy.token,clock).unwrap();
  for date in ["2026-01-02","2026-01-05"] {for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:day(date)+43200000,price:Some("10".parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:day(date)+43200000,status:Status::Trading})] {clock+=1;l.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:format!("independent Native {symbol} endpoint"),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31")+DAY-1,delay_ms:Some(50)},serde_json::to_vec(&wire).unwrap(),clock).unwrap();}}
  securities.push(sec);
 }
 clock+=1;let scope=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"explicit Native mixed scope".into(),cash_accounts:vec![cash],groups:vec![group.id.clone()],reason:"independent exact full scope".into()},clock).unwrap();clock+=1;let scope=l.finish_fund_portfolio_scope(&scope,true,clock).unwrap().unwrap();
 let mut query=Query{currency:"CNY".into(),at_ms:day("2026-01-05")+DAY-1,known_ms:clock+1,market_offset:0,market_max_age:43200000,fx_max_age:43200000,valuation_policy:ValuationPolicy::FundEntitlementsV4,fund_scope:Some(FundScopeQuery{id:scope.id,nav_max_age_ms:7*DAY})};
 let mut reports=vec![l.reporting_summary(&query).unwrap()];
 for (n,sec) in securities.iter().enumerate() {
  for date in ["2026-01-03","2026-01-04"] {clock+=1;l.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:format!("independent Native market {n} closure"),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day(date),to_ms:day(date)+DAY-1,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms:day(date)+43200000,status:Status::Closed}).unwrap(),clock).unwrap();}
  query.known_ms=clock+1;reports.push(l.reporting_summary(&query).unwrap());
 }
 clock+=1;l.archive_market_file(&securities[1].listing,0,"2026-01-03".into(),SourceContract{name:"independent Native conflicting trading notice".into(),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-03"),to_ms:day("2026-01-03")+DAY-1,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms:day("2026-01-03")+43200000,status:Status::Trading}).unwrap(),clock).unwrap();query.known_ms=clock+1;reports.push(l.reporting_summary(&query).unwrap());
 (group.account,reports)
}
pub(super) fn verify(open:&mut public_source_fixture::Opened,account:&str,sources:&[Report])->Value{
 let mut results=vec![];
 for (n,source) in sources.iter().enumerate(){
  let r=send(open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(source.clone()),accounts:vec![account.into()],from_date:None,to_date:None})["fund_account_analysis"].clone();
  assert_eq!(r["risk"]["sampling"],if n==2{json!("trading_sessions")}else{Value::Null},"Native missing/one-market/complete/conflicting source {n}");
  assert_eq!(r["performance"]["points"].as_array().unwrap().last().unwrap()["net_assets"],"1108");
  results.push(r);
 }
 json!(results)
}
