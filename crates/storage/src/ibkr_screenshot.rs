//! Explicit user supplied position observations; never replaces IBKR monthly evidence.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use rusqlite::{params,OptionalExtension};use serde::{Serialize,Deserialize};use std::collections::BTreeSet;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Position {pub symbol:String,pub name:String,pub quantity:String,pub market_value:String,pub price:String,pub average_cost:String,pub profit:String,pub profit_percent:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Principal {pub amount:String,pub opening:String,pub net_inflows:String,#[serde(default,skip_serializing_if="Option::is_none")]pub history:Option<nanfeng_core::account_analysis::principal::SourceHistory>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct PerformancePosition {pub symbol:String,pub profit:String,pub profit_percent:String,pub day_profit:String,pub day_percent:String,pub reported_weight_percent:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Performance {pub source_hash:String,pub source_time:String,pub securities_value:String,pub holding_profit:String,pub positions:Vec<PerformancePosition>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct AccountSummary {pub source_hash:String,pub source_date:Option<String>,pub source_time:String,pub net_asset:String,#[serde(default,skip_serializing_if="Option::is_none")]pub cash_balance:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub day_profit:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub day_percent:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub floating_profit:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub securities_value:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub available_funds:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub liquidation_risk_value:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub financing:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub buying_power:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub leverage:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub risk_status:Option<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub remaining_t0:Option<String>,}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {pub version:u8,pub broker:String,pub account:String,pub currency:String,pub captured_ms:i64,pub source_date:Option<String>,pub source_time:String,pub source_hashes:Vec<String>,pub securities_value:String,pub holding_profit:String,pub principal:Principal,pub positions:Vec<Position>,#[serde(default,skip_serializing_if="Option::is_none")]pub performance:Option<Performance>,#[serde(default,skip_serializing_if="Option::is_none")]pub account_summary:Option<AccountSummary>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Record {pub id:String,pub snapshot:Snapshot}
fn invalid()->String{"盈透截图资料格式不正确，未保存。".into()}
fn number(s:&str,signed:bool)->bool{let t=if signed{s.strip_prefix('-').unwrap_or(s)}else{s};!t.is_empty()&&t.len()<=28&&t.bytes().all(|c|c.is_ascii_digit()||c==b'.')&&t.parse::<nanfeng_core::decimal::DecimalValue>().is_ok()}
pub fn validate(s:&Snapshot)->Result<(),String>{
 if s.version!=1||s.broker!="ibkr"||s.currency!="USD"||s.account.is_empty()||s.account.len()>128||!s.account.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-')||s.captured_ms<=0||s.source_time.len()!=5||s.source_time.as_bytes()[2]!=b':'||s.positions.len()>100||s.source_hashes.is_empty()||s.source_hashes.len()>8||s.source_hashes.iter().any(|h|h.len()!=64||!h.bytes().all(|b|b.is_ascii_hexdigit())){return Err(invalid())}
 if !number(&s.securities_value,false)||!number(&s.holding_profit,true)||!number(&s.principal.amount,false)||!number(&s.principal.opening,true)||!number(&s.principal.net_inflows,true){return Err(invalid())}
 if s.positions.is_empty(){let zero="0".parse::<nanfeng_core::decimal::DecimalValue>().map_err(|_|invalid())?;if s.securities_value.parse::<nanfeng_core::decimal::DecimalValue>().ok()!=Some(zero)||s.account_summary.as_ref().and_then(|a|a.securities_value.as_ref()).and_then(|v|v.parse::<nanfeng_core::decimal::DecimalValue>().ok())!=Some(zero){return Err(invalid())}}
 let opening=s.principal.opening.parse::<nanfeng_core::decimal::DecimalValue>().map_err(|_|invalid())?;
 let flows=s.principal.net_inflows.parse::<nanfeng_core::decimal::DecimalValue>().map_err(|_|invalid())?;
 let total=s.principal.amount.parse::<nanfeng_core::decimal::DecimalValue>().map_err(|_|invalid())?;
 if opening.checked_add_exact(flows).map_err(|_|invalid())?!=total{return Err("本金与期初净资产加净流入不一致".into())}
 if let Some(history)=&s.principal.history {
  let through=s.account_summary.as_ref().and_then(|a|a.source_date.as_deref()).or(s.source_date.as_deref()).ok_or("本金历史缺少账户日期")?;
  let basis=history.bind(&s.account,&s.currency,through,"confirmed screenshot principal")?;
  let at=chrono::NaiveDate::parse_from_str(through,"%Y-%m-%d").map_err(|_|invalid())?.and_hms_opt(0,0,0).ok_or_else(invalid)?.and_utc().timestamp_millis();
  if history.opening!=opening || (at<=basis.through_ms && basis.principal_at(at)?!=total){return Err("本金起点及逐笔流入与本金合计不一致".into())}
 }
 let time=s.source_time.as_bytes();if !time[0..2].iter().all(u8::is_ascii_digit)||!time[3..5].iter().all(u8::is_ascii_digit)||&s.source_time[0..2]>"23"||&s.source_time[3..5]>"59"{return Err(invalid())}
 if let Some(date)=&s.source_date {if chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").is_err()||date.len()!=10||date.as_bytes()[4]!=b'-'||date.as_bytes()[7]!=b'-'||!date.bytes().enumerate().all(|(i,b)|i==4||i==7||b.is_ascii_digit()){return Err(invalid())}}
 let mut seen=BTreeSet::new();for p in &s.positions{if p.symbol.is_empty()||p.symbol.len()>20||!p.symbol.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'.'||b==b'-')||!seen.insert(&p.symbol)||p.name.trim().is_empty()||p.name.len()>240||[&p.quantity,&p.market_value,&p.price,&p.average_cost].iter().any(|n|!number(n,false))||[&p.profit,&p.profit_percent].iter().any(|n|!number(n,true)){return Err(invalid())}}
 if let Some(perf)=&s.performance {if !s.source_hashes.contains(&perf.source_hash)||perf.source_time!=s.source_time||!number(&perf.securities_value,false)||!number(&perf.holding_profit,true)||perf.positions.len()!=s.positions.len(){return Err(invalid())}let mut symbols=BTreeSet::new();for p in &perf.positions {if !seen.contains(&p.symbol)||!symbols.insert(&p.symbol)||[&p.profit,&p.profit_percent,&p.day_profit,&p.day_percent].iter().any(|v|!number(v,true))||!number(&p.reported_weight_percent,false){return Err(invalid())}}}
 if let Some(a)=&s.account_summary {
  if !s.source_hashes.contains(&a.source_hash)||chrono::NaiveTime::parse_from_str(&a.source_time,"%H:%M").is_err()||a.source_time.len()!=5||!number(&a.net_asset,true)||[&a.cash_balance,&a.day_profit,&a.day_percent,&a.floating_profit,&a.available_funds,&a.liquidation_risk_value].iter().any(|v|v.as_ref().is_some_and(|v|!number(v,true)))||[&a.securities_value,&a.financing,&a.buying_power,&a.leverage].iter().any(|v|v.as_ref().is_some_and(|v|!number(v,false)))||[&a.risk_status,&a.remaining_t0].iter().any(|v|v.as_ref().is_some_and(|v|v.trim().is_empty()||v.chars().count()>40)){return Err(invalid())}
  if let Some(date)=&a.source_date {if chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").is_err()||date.len()!=10{return Err(invalid())}}
 }
 Ok(())
}
impl<K:KeyRepository> Ledger<K>{
 pub fn ibkr_screenshot_read(&mut self,account:&str)->Result<Option<Record>,String>{
  self.broker_month_source_identity()?;
  let row:Option<(String,String)>=self.vault.database().read(|db|db.query_row("SELECT id,payload FROM broker_asset_snapshots WHERE owner=?1 AND json_extract(payload,'$.broker')='ibkr' AND json_extract(payload,'$.account')=?2 ORDER BY captured_ms DESC,id DESC LIMIT 1",params![self.owner,account],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"盈透截图读取失败")?;
  row.map(|(id,payload)|{let snapshot:Snapshot=serde_json::from_str(&payload).map_err(|_|invalid())?;validate(&snapshot)?;if nanfeng_core::research::bytes_hash(payload.as_bytes())!=id{return Err(invalid())}Ok(Record{id,snapshot})}).transpose()
 }
 pub fn ibkr_screenshot_save(&mut self,snapshot:Snapshot,confirmed:bool,now:i64)->Result<Record,String>{
  self.broker_month_source_identity()?;validate(&snapshot)?;
  if !confirmed||snapshot.captured_ms>now+60000{return Err("请核对来源和账户后保存。".into())}
  let payload=serde_json::to_string(&snapshot).map_err(|_|invalid())?;let id=nanfeng_core::research::bytes_hash(payload.as_bytes());let owner=self.owner.clone();
  self.vault.database().write(|tx|{tx.execute("INSERT OR IGNORE INTO broker_asset_snapshots(owner,id,captured_ms,payload) VALUES(?1,?2,?3,?4)",params![owner,id,snapshot.captured_ms,payload])?;let actual:String=tx.query_row("SELECT payload FROM broker_asset_snapshots WHERE owner=?1 AND id=?2",params![owner,id],|r|r.get(0))?;if actual!=payload{return Err(rusqlite::Error::InvalidQuery)}Ok(())}).map_err(|_|"截图保存结果待核对，请重新读取")?;
  Ok(Record{id,snapshot})
 }
}

#[cfg(test)]
#[path="../test-support/identity_fixture.rs"] mod fixture;
#[cfg(test)] mod tests {
 use super::*;use std::sync::Arc;use crate::identity_workspace::IdentityCache;
 fn sample()->Snapshot{serde_json::from_value(serde_json::json!({"version":1,"broker":"ibkr","account":"SYNTHETIC","currency":"USD","captured_ms":140,"source_date":null,"source_time":"12:34","source_hashes":["a".repeat(64)],"securities_value":"240.00","holding_profit":"40.00","principal":{"amount":"210.00","opening":"10.0","net_inflows":"200"},"positions":[{"symbol":"SYN","name":"Synthetic holding","quantity":"2","market_value":"240.00","price":"120","average_cost":"100","profit":"40","profit_percent":"20"}]})).unwrap()}
 #[test]fn old_capital_history_does_not_block_later_asset_observations_or_extend_coverage(){let mut s=sample();s.source_date=Some("2026-02-28".into());s.principal.history=Some(serde_json::from_value(serde_json::json!({"start_date":"2026-01-02","through_date":"2026-01-31","opening":"10","flows":[{"date":"2026-01-15","amount":"200"}]})).unwrap());validate(&s).unwrap();assert_eq!(s.principal.history.as_ref().unwrap().through_date.as_deref(),Some("2026-01-31"));}
 #[test]fn exact_principal_and_source_validation(){let mut s=sample();validate(&s).unwrap();s.principal.amount="210.01".into();assert!(validate(&s).is_err());s=sample();s.source_date=Some("2026-02-30".into());assert!(validate(&s).is_err());s=sample();s.positions.push(s.positions[0].clone());assert!(validate(&s).is_err());s=sample();s.source_time="24:30".into();assert!(validate(&s).is_err());}
 fn with_summary()->Snapshot{let mut s=sample();s.account_summary=Some(serde_json::from_value(serde_json::json!({"source_hash":"a".repeat(64),"source_date":null,"source_time":"13:01","net_asset":"199.00","cash_balance":"-39.12","leverage":"1.20","floating_profit":"19.00","financing":"39.00","available_funds":"50.00","liquidation_risk_value":"80.00","buying_power":"200.00","risk_status":"中等","remaining_t0":"无限次"})).unwrap());s}
 #[test]fn cleared_positions_require_explicit_zero_securities(){let mut s=with_summary();s.positions.clear();assert!(validate(&s).is_err());s.securities_value="0.00".into();s.holding_profit="0".into();s.account_summary.as_mut().unwrap().securities_value=Some("0".into());validate(&s).unwrap();s.account_summary=None;assert!(validate(&s).is_err());}
 #[test]fn account_summary_source_and_units(){let mut s=with_summary();validate(&s).unwrap();assert_eq!(serde_json::from_str::<Snapshot>(&serde_json::to_string(&s).unwrap()).unwrap(),s);s.account_summary.as_mut().unwrap().source_hash="b".repeat(64);assert!(validate(&s).is_err());s=with_summary();s.account_summary.as_mut().unwrap().leverage=Some("-1.2".into());assert!(validate(&s).is_err());s=with_summary();s.account_summary.as_mut().unwrap().source_date=Some("2026-02-30".into());assert!(validate(&s).is_err());s=with_summary();s.account_summary.as_mut().unwrap().cash_balance=Some("0".into());validate(&s).unwrap();s.account_summary.as_mut().unwrap().cash_balance=Some("NaN".into());assert!(validate(&s).is_err());}
 #[test]fn durable_idempotent_account_and_owner_isolation_without_ledger_postings(){
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(fixture::TestKeys::default());let mut identity=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let profile=fixture::profile(&"1".repeat(32));let grant=identity.save_verified(&profile,"SYNTHETIC",&fixture::session(&profile)).unwrap();let finance=root.path().join("finance");std::fs::create_dir(&finance).unwrap();let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();
  let before=ledger.accounts().unwrap().len();assert!(ledger.ibkr_screenshot_save(sample(),false,150).is_err());let first=ledger.ibkr_screenshot_save(sample(),true,150).unwrap();assert_eq!(first,ledger.ibkr_screenshot_save(sample(),true,150).unwrap());assert!(ledger.ibkr_screenshot_read("OTHER").unwrap().is_none());assert!(ledger.broker_asset_snapshot_read().unwrap().is_none());drop(ledger);
  let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();assert_eq!(ledger.ibkr_screenshot_read("SYNTHETIC").unwrap(),Some(first));assert_eq!(ledger.accounts().unwrap().len(),before);let mut update=with_summary();update.captured_ms=141;let summary=ledger.ibkr_screenshot_save(update,true,150).unwrap();drop(ledger);
  let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();assert_eq!(ledger.ibkr_screenshot_read("SYNTHETIC").unwrap(),Some(summary));drop(ledger);
  let other=fixture::profile(&"2".repeat(32));let grant=identity.save_verified(&other,"OTHER",&fixture::session(&other)).unwrap();let mut ledger=Ledger::open_identity(&finance,keys,&grant).unwrap();assert!(ledger.ibkr_screenshot_read("SYNTHETIC").unwrap().is_none());
 }
}
