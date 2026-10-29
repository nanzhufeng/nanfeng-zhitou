//! User supplied broker screenshots: display records, never trades or cash postings.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use rusqlite::{params,OptionalExtension};
use serde::{Serialize,Deserialize};
use std::collections::BTreeSet;
pub const SCHEMA:&str="CREATE TABLE broker_asset_snapshots(owner TEXT NOT NULL,id TEXT NOT NULL,captured_ms INTEGER NOT NULL,payload TEXT NOT NULL,PRIMARY KEY(owner,id));";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Position {
 pub symbol:String,pub name:String,pub currency:String,pub quantity:String,pub market_value:String,pub buy_price:String,
 pub profit:String,pub profit_rate:String,pub daily:String,pub daily_rate:String,pub weight:String,
 pub performance_ms:i64,
 #[serde(default,skip_serializing_if="Option::is_none")] pub price:Option<String>,
}
#[cfg(test)]
#[path="../test-support/identity_fixture.rs"] mod fixture;
#[cfg(test)]
mod tests {
 use super::*;use std::sync::Arc;use crate::identity_workspace::IdentityCache;
 fn sample()->Snapshot{serde_json::from_value(serde_json::json!({"version":1,"broker":"eastmoney","captured_ms":1000,"source_hashes":["a".repeat(64)],"total_wan":"1.00","securities_wan":"0.20","available_cny":"8000.00","profit_cny":"10.00","daily_cny":"2.00","positions":[{"symbol":"000001.SZ","name":"合成证券","currency":"CNY","quantity":"100","market_value":"2000.00","buy_price":"19.90","profit":"10.00","profit_rate":"0.50","daily":"2.00","daily_rate":"0.10","weight":"20.00","performance_ms":900}]})).unwrap()}
 #[test] fn private_source_survives_reopen_and_never_crosses_owner(){
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(fixture::TestKeys::default());let mut identity=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=fixture::profile(&"1".repeat(32));let grant=identity.save_verified(&p,"SYNTHETIC",&fixture::session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
  let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert!(ledger.broker_asset_snapshot_read().unwrap().is_none());let value=sample();assert!(ledger.broker_asset_snapshot_save(value.clone(),false,1001).is_err());let first=ledger.broker_asset_snapshot_save(value.clone(),true,1001).unwrap();assert_eq!(first,ledger.broker_asset_snapshot_save(value,true,1001).unwrap());assert!(ledger.accounts().unwrap().is_empty(),"source display never creates ledger accounts");drop(ledger);
  let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(ledger.broker_asset_snapshot_read().unwrap(),Some(first));drop(ledger);
  let other=fixture::profile(&"2".repeat(32));let other_grant=identity.save_verified(&other,"SYNTHETIC OTHER",&fixture::session(&other)).unwrap();let mut ledger=Ledger::open_identity(&parent,keys,&other_grant).unwrap();assert!(ledger.broker_asset_snapshot_read().unwrap().is_none());
 }
 #[test] fn cleared_positions_and_empty_account_are_valid_without_inventing_trades(){
  let mut s=sample();s.securities_wan="0.00".into();s.positions[0].quantity="0".into();s.positions[0].market_value="0.00".into();s.positions[0].buy_price="0.000".into();s.positions[0].price=Some("18.20".into());s.withdrawal_cny=Some("500.00".into());validate(&s).unwrap();
  let restored:Snapshot=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert_eq!(s,restored);s.positions.clear();validate(&s).unwrap();s.securities_wan="1.00".into();assert!(validate(&s).is_err());
 }
 #[test] fn rejects_duplicate_unknown_currency_future_and_malformed_numbers(){let s=sample();validate(&s).unwrap();let mut bad=s.clone();bad.positions.push(bad.positions[0].clone());assert!(validate(&bad).is_err());let mut bad=s.clone();bad.positions[0].symbol="中文中文.SZ".into();assert!(validate(&bad).is_err());let mut bad=s.clone();bad.positions[0].currency="USD".into();assert!(validate(&bad).is_err());let mut bad=s.clone();bad.positions[0].performance_ms=1001;assert!(validate(&bad).is_err());let mut bad=s;bad.available_cny="NaN".into();assert!(validate(&bad).is_err());}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
 pub version:u8,pub broker:String,pub captured_ms:i64,pub source_hashes:Vec<String>,
 pub total_wan:String,pub securities_wan:String,pub available_cny:String,pub profit_cny:String,pub daily_cny:String,
 #[serde(default,skip_serializing_if="Option::is_none")] pub withdrawal_cny:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")] pub withdrawal_reported:Option<bool>,
 pub positions:Vec<Position>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Record {pub id:String,pub snapshot:Snapshot}
fn invalid()->String{"东方财富资料格式不正确，未保存。".into()}
fn number(s:&str,negative:bool)->bool {
 let text=if negative{s.strip_prefix('-').unwrap_or(s)}else{s};
 text.len()<=28&&!text.is_empty()&&text.bytes().all(|c|c.is_ascii_digit()||c==b'.')&&text.bytes().filter(|c|*c==b'.').count()<=1&&text.parse::<nanfeng_core::decimal::DecimalValue>().is_ok()
}
pub fn validate(s:&Snapshot)->Result<(),String>{
 if s.version!=1||s.broker!="eastmoney"||s.captured_ms<=0||s.source_hashes.is_empty()||s.source_hashes.len()>8||s.source_hashes.iter().any(|h|h.len()!=64||!h.bytes().all(|c|c.is_ascii_hexdigit()))||s.positions.len()>100{return Err(invalid())}
 if [&s.total_wan,&s.securities_wan,&s.available_cny].iter().any(|v|!number(v,false))||[&s.profit_cny,&s.daily_cny].iter().any(|v|!number(v,true)){return Err(invalid())}
 if s.withdrawal_cny.as_ref().is_some_and(|v|!number(v,false)){return Err(invalid())}
 if s.positions.is_empty()&&s.securities_wan.parse::<f64>().unwrap_or(-1.0)!=0.0{return Err(invalid())}
 let mut seen=BTreeSet::new();
 for p in &s.positions {
  if !p.symbol.is_ascii()||p.price.as_ref().is_some_and(|v|!number(v,false)){return Err(invalid())}
  let valid_symbol=if p.currency=="CNY"{p.symbol.len()==9&&(p.symbol.ends_with(".SZ")||p.symbol.ends_with(".SH"))&&p.symbol[..6].bytes().all(|c|c.is_ascii_digit())}else{p.currency=="HKD"&&p.symbol.len()==8&&p.symbol.ends_with(".HK")&&p.symbol[..5].bytes().all(|c|c.is_ascii_digit())};
  if !p.symbol.is_ascii()||!valid_symbol||!seen.insert(&p.symbol)||p.name.trim().is_empty()||p.name.len()>160||p.performance_ms<=0||p.performance_ms>s.captured_ms||[&p.quantity,&p.market_value,&p.buy_price,&p.weight].iter().any(|v|!number(v,false))||[&p.profit,&p.profit_rate,&p.daily,&p.daily_rate].iter().any(|v|!number(v,true)){return Err(invalid())}
 }
 Ok(())
}
impl<K:KeyRepository> Ledger<K>{
 pub fn broker_asset_snapshot_read(&mut self)->Result<Option<Record>,String>{
  self.broker_month_source_identity()?;
  let row:Option<(String,String)>=self.vault.database().read(|db|db.query_row("SELECT id,payload FROM broker_asset_snapshots WHERE owner=?1 AND json_extract(payload,'$.broker')='eastmoney' ORDER BY captured_ms DESC,id DESC LIMIT 1",params![self.owner],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"东方财富资料读取失败")?;
  row.map(|(id,payload)|{let snapshot:Snapshot=serde_json::from_str(&payload).map_err(|_|invalid())?;validate(&snapshot)?;if nanfeng_core::research::bytes_hash(payload.as_bytes())!=id{return Err(invalid())}Ok(Record{id,snapshot})}).transpose()
 }
 pub fn broker_asset_snapshot_save(&mut self,snapshot:Snapshot,confirmed:bool,now:i64)->Result<Record,String>{
  self.broker_month_source_identity()?;validate(&snapshot)?;
  if !confirmed||snapshot.captured_ms>now+60000{return Err("请核对截图日期和持仓后保存。".into())}
  let payload=serde_json::to_string(&snapshot).map_err(|_|invalid())?;
  let id=nanfeng_core::research::bytes_hash(payload.as_bytes());let owner=self.owner.clone();
  self.vault.database().write(|tx|{tx.execute("INSERT OR IGNORE INTO broker_asset_snapshots(owner,id,captured_ms,payload) VALUES(?1,?2,?3,?4)",params![owner,id,snapshot.captured_ms,payload])?;let read:String=tx.query_row("SELECT payload FROM broker_asset_snapshots WHERE owner=?1 AND id=?2",params![owner,id],|r|r.get(0))?;if read!=payload{return Err(rusqlite::Error::InvalidQuery)}Ok(())}).map_err(|_|"东方财富保存结果待核对，请重新读取")?;
  Ok(Record{id,snapshot})
 }
}
