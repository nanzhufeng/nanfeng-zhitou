//! Explicit, account-bound source notices. No weekday or QDII inference.
use serde::{Serialize,Deserialize};
use sha2::{Digest,Sha256};
use rusqlite::{params,OptionalExtension};
pub use nanfeng_core::account_analysis::calendar::{DayEvidence as Observation,DayStatus as Status};
pub const SCHEMA:&str="CREATE TABLE fund_calendar_evidence(id TEXT PRIMARY KEY,owner TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);CREATE TRIGGER calendar_no_update BEFORE UPDATE ON fund_calendar_evidence BEGIN SELECT RAISE(ABORT,'immutable calendar');END;CREATE TRIGGER calendar_no_delete BEFORE DELETE ON fund_calendar_evidence BEGIN SELECT RAISE(ABORT,'immutable calendar');END;CREATE TRIGGER calendar_no_replace BEFORE INSERT ON fund_calendar_evidence WHEN EXISTS(SELECT 1 FROM fund_calendar_evidence WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable calendar');END;";
#[derive(Serialize,Deserialize)]
struct Record{owner:String,observation:Observation,recorded_ms:i64}
#[derive(Serialize,Deserialize)]
pub struct Receipt{pub id:String,pub account:String,pub group_id:String,pub observation:Option<Observation>}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn valid(v:&Observation)->bool{
 [v.id.as_str(),v.account.as_str(),v.group_id.as_str()].iter().all(|s|nanfeng_core::identity::valid_id(s)) && v.date_ms>=0 && v.date_ms<=253402300799999 && v.collected_ms<=253402300799999 && v.date_ms%86400000==0 && v.published_ms>=0 && v.collected_ms>=v.published_ms && !v.source.trim().is_empty() && v.source.len()<=2000 && v.evidence_fingerprint.len()==64 && v.evidence_fingerprint.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))
}
fn decode(id:String,owner:String,body:Vec<u8>,digest:String)->Result<Record,rusqlite::Error>{
 let r:Record=serde_json::from_slice(&body).map_err(|_|rusqlite::Error::InvalidQuery)?;
 if hash(&body)!=digest || r.owner!=owner || r.observation.id!=id || !valid(&r.observation) || r.recorded_ms<r.observation.collected_ms || serde_json::to_vec(&r).ok().as_ref()!=Some(&body){return Err(rusqlite::Error::InvalidQuery)}Ok(r)
}
fn records(cn:&rusqlite::Connection)->Result<Vec<Record>,rusqlite::Error>{
 let rows=cn.prepare("SELECT id,owner,body,sha256 FROM fund_calendar_evidence ORDER BY id LIMIT 10001")?.query_map([],|r|decode(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))?.collect::<Result<Vec<_>,_>>()?;if rows.len()>10000{return Err(rusqlite::Error::InvalidQuery)}Ok(rows)
}
pub(crate) fn audit_facts(cn:&rusqlite::Connection)->Result<(u64,Vec<u8>),rusqlite::Error>{let r=records(cn)?;Ok((r.len() as u64,serde_json::to_vec(&r).map_err(|_|rusqlite::Error::InvalidQuery)?))}
pub(super) fn read(db:&crate::vault::EncryptedDatabase,owner:&str,groups:&std::collections::BTreeSet<String>,from:Option<i64>,end:i64,known:i64)->Result<Vec<Observation>,String>{
 let r=db.read(records).map_err(|_|"基金日期证据完整性校验失败")?;
 Ok(r.into_iter().filter(|r|r.owner==owner&&groups.contains(&r.observation.group_id)&&r.recorded_ms<=known&&r.observation.collected_ms<=known&&r.observation.published_ms<=known&&r.observation.date_ms<=end&&from.is_none_or(|s|r.observation.date_ms>=s)).map(|r|r.observation).collect())
}
impl<K:crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K>{
 pub fn fund_calendar_observation_receipt(&mut self,id:&str,account:&str,group_id:&str)->Result<Receipt,String>{
  self.broker_month_read_identity()?;
  if ![id,account,group_id].iter().all(|s|nanfeng_core::identity::valid_id(s)){return Err("日期证据编号或范围无效".into())}
  if !self.fund_portfolio_inventory()?.groups.iter().any(|g|g.group.id==group_id&&g.group.account==account){return Err("日期证据与基金账户身份不一致".into())}
  let old=self.vault.database().read(|cn|cn.query_row("SELECT id,owner,body,sha256 FROM fund_calendar_evidence WHERE id=?1",[id],|r|decode(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)).optional()).map_err(|_|"日期证据回执损坏")?;
  if old.as_ref().is_some_and(|r|r.owner!=self.owner||r.observation.account!=account||r.observation.group_id!=group_id){return Err("日期证据回执范围不一致".into())}
  Ok(Receipt{id:id.into(),account:account.into(),group_id:group_id.into(),observation:old.map(|r|r.observation)})
 }
 pub fn record_fund_calendar_observation(&mut self,value:Observation,confirmed:bool,now:i64)->Result<(),String>{
  self.financial_writable()?;self.broker_month_read_identity()?;
  if !confirmed||!valid(&value)||now<value.collected_ms{return Err("请核对基金日期、公告来源与采集时间后确认".into())}
  if !self.fund_portfolio_inventory()?.groups.iter().any(|g|g.group.id==value.group_id&&g.group.account==value.account){return Err("日期证据与基金账户身份不一致".into())}
  let old=self.vault.database().read(|cn|cn.query_row("SELECT id,owner,body,sha256 FROM fund_calendar_evidence WHERE id=?1",[&value.id],|r|decode(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)).optional()).map_err(|_|"日期证据回执损坏")?;
  if let Some(old)=old {return if old.owner==self.owner&&old.observation==value{Ok(())}else{Err("日期证据编号已存在，请保留原记录".into())}}
  let r=Record{owner:self.owner.clone(),observation:value,recorded_ms:now};let body=serde_json::to_vec(&r).map_err(|e|e.to_string())?;
  self.vault.database().write_domain(|tx|->Result<(),crate::fund_nav::StoreError>{tx.execute("INSERT INTO fund_calendar_evidence VALUES(?1,?2,?3,?4)",params![r.observation.id,r.owner,body,hash(&body)])?;Ok(())}).map_err(|_|"基金日期证据保存失败，请保留编号核对".to_string())
 }
}
