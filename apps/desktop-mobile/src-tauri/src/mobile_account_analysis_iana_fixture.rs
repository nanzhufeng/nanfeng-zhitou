//! Named-IANA source-boundary contract: New York and London, no network or real accounts.
use super::*;
use nanfeng_storage::{credentials::KeyRepository,ledger_workflow::{Ledger,Input},financial_summary::{Report,Query,FundScopeQuery,ValuationPolicy}};
use nanfeng_core::{trade_executions::TradeSide,securities::InstrumentKind,market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation},market_prices::{PriceStatus,Interval},market_sessions::MarketSessionStatus as Status};
const DAY:i64=86400000;
fn day(s:&str)->i64{chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis()}
pub(super) fn arrange<K:KeyRepository>(l:&mut Ledger<K>)->(String,Vec<Report>,Vec<Report>,Vec<nanfeng_storage::financial_summary::Frozen>){
 let hong_kong=std::env::var_os("NANFENG_ACCOUNT_IANA_HK").is_some();let analysis_offset=if hong_kong{480}else{0};
 let mut clock=day("2026-02-01");let p=l.preview_mapped(Input::Account{label:"isolated nonzero two-market calendar".into(),opening:"1000".parse().unwrap(),opening_ms:day("2026-01-01"),evidence:"independent source".into()},clock,Some("CNY".into()),None).unwrap();clock+=1;let cash=l.confirm(&p.token,clock).unwrap().result.account.id;
 let platform=l.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"independent Native multi-market".into(),true,"isolated only".into(),true,clock+1).unwrap();clock+=2;
 let first=fund_series_fixture::statement(l,&platform.id,day("2026-01-02"),"10","10","100",&mut clock);fund_series_fixture::order(l,&first,nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,day("2026-01-02"),"10","100","10",&mut clock);
 fund_series_fixture::statement(l,&platform.id,day("2026-01-05"),"11","10","100",&mut clock);
 let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.sources.contains(&first)).unwrap().group;
 for (n,date) in [(1,"2026-01-03"),(2,"2026-01-04")] {clock+=1;l.record_fund_calendar_observation(nanfeng_storage::account_analysis::fund_calendar::Observation{id:format!("{:032x}",5500+n),account:group.account.clone(),group_id:group.id.clone(),date_ms:day(date),status:nanfeng_storage::account_analysis::fund_calendar::Status::Closed,source:"independent Native fund closure".into(),evidence_fingerprint:"a".repeat(64),published_ms:day(date),collected_ms:day(date)+1},true,clock).unwrap();}
 let mut securities=vec![];
 let markets=if hong_kong{[("IANA_US_GAP","XNAS","America/New_York",-300),("IANA_HK_GAP","XHKG","Asia/Hong_Kong",480)]}else{[("IANA_US_GAP","XNAS","America/New_York",-300),("IANA_UK_GAP","XLON","Europe/London",0)]};
 for (symbol,exchange,zone,offset) in markets {
  clock+=1;let sec=l.define_security(symbol,exchange,"CNY",symbol,"independent exact listing source",InstrumentKind::Stock,zone,day("2026-01-01"),clock).unwrap();clock+=1;let ms=day("2026-01-02")+3_600_000;let buy=l.preview_mapped(Input::Trade{account:cash.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:ms,settlement_ms:ms,evidence:"independent nonzero gap holding".into()},clock,None,Some(sec.listing.clone())).unwrap();clock+=1;l.confirm(&buy.token,clock).unwrap();
  for date in ["2026-01-02","2026-01-05"] {for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:day(date)+(if offset<0{34_500_000}else{43_200_000})-i64::from(offset)*60_000,price:Some("10".parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:day(date)+(if offset<0{34_500_000}else{43_200_000})-i64::from(offset)*60_000,status:Status::Trading})] {clock+=1;l.archive_market_file(&sec.listing,offset,date.into(),SourceContract{name:format!("independent Native {symbol} endpoint"),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31")+DAY-1,delay_ms:Some(50)},serde_json::to_vec(&wire).unwrap(),clock).unwrap();}}
  if offset<0 {clock+=1;let effective_ms=day("2026-01-05")+14_400_000;l.archive_market_file(&sec.listing,offset,"2026-01-04".into(),SourceContract{name:format!("independent Native {symbol} endpoint"),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:effective_ms,to_ms:day("2026-01-31")+DAY-1,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms,status:Status::Trading}).unwrap(),clock).unwrap();}
  securities.push((sec,zone,offset));
 }
 clock+=1;let scope=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"explicit Native mixed scope".into(),cash_accounts:vec![cash],groups:vec![group.id.clone()],reason:"independent exact full scope".into()},clock).unwrap();clock+=1;let scope=l.finish_fund_portfolio_scope(&scope,true,clock).unwrap().unwrap();
 let mut query=Query{currency:"CNY".into(),at_ms:day("2026-01-05")+DAY-1-i64::from(analysis_offset)*60000,known_ms:clock+1,market_offset:analysis_offset,market_max_age:DAY,fx_max_age:43200000,valuation_policy:ValuationPolicy::FundSessionInstantV5,fund_scope:Some(FundScopeQuery{id:scope.id,nav_max_age_ms:7*DAY})};
 let mut reports=vec![l.reporting_summary(&query).unwrap()];
 let mut legacy_query=query.clone();legacy_query.valuation_policy=ValuationPolicy::FundEntitlementsV4;
 let mut legacy=vec![l.reporting_summary(&legacy_query).unwrap()];
 let mut frozen=vec![];
 for q in [&legacy_query,&query] {
  let(assets,net)=l.net_worth_preview(q).unwrap();
  frozen.push(l.freeze_net_worth(q,&assets.fingerprint,&net.fingerprint,clock+2).unwrap());
 }
 for (n,(sec,zone,offset)) in securities.iter().enumerate() {
  // Supply each local date touched by the UTC weekend; the later New York
  // Trading observation is outside that UTC interval and cannot certify it.
  let notices=if n==0{vec![("2026-01-02",if hong_kong{day("2026-01-02")+57_600_000}else{day("2026-01-03")}), ("2026-01-03",day("2026-01-03")+43_200_000),("2026-01-04",day("2026-01-04")+43_200_000)]}else{vec![("2026-01-03",day("2026-01-03")-i64::from(analysis_offset)*60000),("2026-01-04",day("2026-01-04")-i64::from(analysis_offset)*60000)]};
  for (date,effective_ms) in notices {
   assert_eq!(nanfeng_core::market_sessions::iana_market_date_at(effective_ms,zone).unwrap(),(date.into(),*offset));
   clock+=1;l.archive_market_file(&sec.listing,*offset,date.into(),SourceContract{name:format!("independent Native {} endpoint",if n==0{"IANA_US_GAP"}else{"IANA_UK_GAP"}),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:effective_ms,to_ms:day("2026-01-31")+DAY-1,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms,status:Status::Closed}).unwrap(),clock).unwrap();
  }
  query.known_ms=clock+1;reports.push(l.reporting_summary(&query).unwrap());
  legacy_query.known_ms=query.known_ms;legacy.push(l.reporting_summary(&legacy_query).unwrap());
 }
 // A competing observation inside the sampled UTC interval must remove certification.
 let(sec,_,offset)=&securities[1];let conflicting_at=day("2026-01-04")-i64::from(analysis_offset)*60000;clock+=1;l.archive_market_file(&sec.listing,*offset,"2026-01-04".into(),SourceContract{name:"independent IANA conflicting trading notice".into(),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:conflicting_at,to_ms:conflicting_at+DAY-1,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms:conflicting_at,status:Status::Trading}).unwrap(),clock).unwrap();query.known_ms=clock+1;reports.push(l.reporting_summary(&query).unwrap());
 let mut conflict_query=query.clone();conflict_query.at_ms=day("2026-01-04")+DAY-1-i64::from(analysis_offset)*60000;
 let conflict=l.reporting_summary(&conflict_query).unwrap();assert!(conflict.rows.iter().flat_map(|r|&r.markets).any(|m|m.query.listing==sec.listing&&m.session_conflict),"Same-effective opposite observations are an actual market-session conflict");
 let conflict_out=std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap()).with_file_name("native-mid-interval-conflict.json");std::fs::write(conflict_out,serde_json::to_vec_pretty(&conflict).unwrap()).unwrap();
 legacy_query.known_ms=query.known_ms;legacy.push(l.reporting_summary(&legacy_query).unwrap());
 for snapshot in &frozen {assert_eq!(serde_json::to_vec(&l.summary_by_id(&snapshot.id).unwrap()).unwrap(),serde_json::to_vec(snapshot).unwrap(),"Frozen old/new source bytes after later sessions");}
 (group.account,reports,legacy,frozen)
}
pub(super) fn verify_frozen(open:&mut public_source_fixture::Opened,frozen:&[nanfeng_storage::financial_summary::Frozen]) {
 let response=send(open,F::SummaryHistory);
 let history=response["summary_history"].as_array().unwrap();
 for snapshot in frozen {let found=history.iter().find(|s|s["id"]==snapshot.id).unwrap();assert_eq!(found,&serde_json::to_value(snapshot).unwrap(),"Native frozen old/new replay");}
}
pub(super) fn verify_range(open:&mut public_source_fixture::Opened,account:&str,source:&Report)->Value {
 let r=send(open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(source.clone()),accounts:vec![account.into()],from_date:None,to_date:Some("2026-01-02".into())})["fund_account_analysis"].clone();
 let out=std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap()).with_file_name("native-iana-range-observed.json");std::fs::write(out,serde_json::to_vec_pretty(&r).unwrap()).unwrap();
 assert_eq!(r["allocation"]["net_assets"],"1098","Selected local end date shares the same valuation-day boundary");
 r
}
pub(super) fn verify_legacy(open:&mut public_source_fixture::Opened,account:&str,sources:&[Report])->Value {
 let mut results=vec![];
 for(n,source)in sources.iter().enumerate(){
  assert_eq!(source.query.valuation_policy,ValuationPolicy::FundEntitlementsV4);
  let r=send(open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(source.clone()),accounts:vec![account.into()],from_date:None,to_date:None})["fund_account_analysis"].clone();
  assert_eq!(r["performance"]["points"].as_array().and_then(|p|p.last()).map(|p|p["net_assets"].clone()).unwrap_or(Value::Null),if n==0&&source.query.market_offset==0{json!("1108")}else{Value::Null},"Old V4 semantics retained {n}");
  assert_eq!(r["risk"]["sampling"],Value::Null);
  results.push(r);
 }
 json!(results)
}
pub(super) fn verify(open:&mut public_source_fixture::Opened,account:&str,sources:&[Report])->Value{
 let mut results=vec![];
 for (n,source) in sources.iter().enumerate(){
  let source_out=std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap()).with_file_name(format!("native-iana-financial-source-{n}.json"));std::fs::write(source_out,serde_json::to_vec_pretty(source).unwrap()).unwrap();
  assert_eq!(source.total.map(|v|v.to_string()),Some("1108".into()),"Current financial valuation is valid before historical check {n}");
  let r=send(open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(source.clone()),accounts:vec![account.into()],from_date:None,to_date:None})["fund_account_analysis"].clone();
  {let out=std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap()).with_file_name(format!("native-iana-source-{n}-observed.json"));std::fs::write(out,serde_json::to_vec_pretty(&r).unwrap()).unwrap();}
  assert_eq!(r["risk"]["sampling"],if n==2{json!("trading_sessions")}else{Value::Null},"Named IANA missing/one-market/complete/conflicting source {n}");
  assert_eq!(r["performance"]["points"].as_array().and_then(|v|v.last()).map(|v|v["net_assets"].clone()).unwrap_or(Value::Null),"1108");
  results.push(r);
 }
 json!(results)
}
