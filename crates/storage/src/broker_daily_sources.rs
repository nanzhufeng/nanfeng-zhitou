use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Preview{pub source:String,pub report:nanfeng_core::broker_daily::Report}
impl<K:KeyRepository> Ledger<K>{
 pub(crate) fn daily_stamp(&self)->String{nanfeng_core::research::bytes_hash(format!("broker-daily-source-v1:{}:{}",self.owner,self.vault.source_identity()).as_bytes())}
pub fn broker_daily_preview(&mut self,_account:&str,_broker:&str,_name:&str,_raw:&[u8])->Result<Preview,String>{self.broker_month_source_identity()?;if !self.broker_archive_account_available(_account,_broker)?||_name.len()>200||_name.contains(['\0','/','\\'])||!_name.to_lowercase().ends_with(".csv"){return Err("日级来源账户或文件名无效".into())}let report=nanfeng_core::broker_daily::inspect(_raw)?;if report.account!=_broker{return Err("日级原件账户不匹配".into())}Ok(Preview{source:self.daily_stamp(),report})}}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]pub struct Archive{pub id:String,pub account:String,pub broker_account:String,pub currency:String,pub measure:String,pub from_date:String,pub to_date:String,pub version:u32,pub sha256:String,pub name:String,pub archived_ms:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Sources{pub source:String,pub records:Vec<Archive>}

use rusqlite::{params,OptionalExtension};
pub const SCHEMA:&str="CREATE TABLE broker_daily_raw(owner TEXT NOT NULL,sha256 TEXT NOT NULL,bytes BLOB NOT NULL,PRIMARY KEY(owner,sha256)); CREATE TABLE broker_daily_sources(owner TEXT NOT NULL,id TEXT NOT NULL,account TEXT NOT NULL,broker_account TEXT NOT NULL,measure TEXT NOT NULL,from_date TEXT NOT NULL,to_date TEXT NOT NULL,version INTEGER NOT NULL,sha256 TEXT NOT NULL,metadata TEXT NOT NULL,PRIMARY KEY(owner,id),UNIQUE(owner,account,broker_account,measure,from_date,to_date,version));";
fn bad()->String{"日级原件档案完整性校验未通过".into()}
impl<K:KeyRepository> Ledger<K>{
 pub fn broker_daily_archive(&mut self,source:&str,sha:&str,account:&str,broker:&str,name:&str,raw:&[u8],confirmed:bool,now:i64)->Result<Archive,String>{
  if !confirmed||now<=0{return Err("日级来源须本人明确确认".into())}
  let preview=self.broker_daily_preview(account,broker,name,raw)?;if source!=preview.source||sha!=preview.report.sha256{return Err("日级来源或身份已变化".into())}
  let r=preview.report;let from=&r.points[0].date;let to=&r.points.last().unwrap().date;
  let id=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&self.owner,account,broker,&r.measure,from,to,sha)).map_err(|_|bad())?);
  if let Some(old)=self.daily_metadata(&id)?{self.broker_daily_raw(&id)?;return Ok(old)}
  let owner=self.owner.clone();let result=self.vault.database().write(|tx|{
   let existing:Option<Vec<u8>>=tx.query_row("SELECT bytes FROM broker_daily_raw WHERE owner=?1 AND sha256=?2",params![owner,sha],|row|row.get(0)).optional()?;
   if let Some(bytes)=existing{if bytes.as_slice()!=raw{return Err(rusqlite::Error::InvalidQuery)}}else{tx.execute("INSERT INTO broker_daily_raw VALUES(?1,?2,?3)",params![owner,sha,raw])?;}
   let version:u32=tx.query_row("SELECT COALESCE(MAX(version),0)+1 FROM broker_daily_sources WHERE owner=?1 AND account=?2 AND broker_account=?3 AND measure=?4 AND from_date=?5 AND to_date=?6",params![owner,account,broker,r.measure,from,to],|row|row.get(0))?;
   let a=Archive{id:id.clone(),account:account.into(),broker_account:broker.into(),currency:r.currency,measure:r.measure,from_date:from.clone(),to_date:to.clone(),version,sha256:sha.into(),name:name.into(),archived_ms:now};let encoded=serde_json::to_string(&a).map_err(|_|rusqlite::Error::InvalidQuery)?;
   tx.execute("INSERT INTO broker_daily_sources VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",params![owner,id,account,broker,a.measure,from,to,version,sha,encoded])?;Ok(a)
  }).map_err(|_|"日级原件保存结果未核实，请读取同一Hash核对")?;
  if self.daily_metadata(&id)?.as_ref()!=Some(&result){return Err(bad())}Ok(result)
 }
 fn daily_metadata(&mut self,id:&str)->Result<Option<Archive>,String>{
  let row:Option<(String,String,String,String,String,String,u32,String)>=self.vault.database().read(|db|db.query_row("SELECT metadata,account,broker_account,measure,from_date,to_date,version,sha256 FROM broker_daily_sources WHERE owner=?1 AND id=?2",params![self.owner,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?))).optional()).map_err(|_|bad())?;
  row.map(|(raw,account,broker,measure,from,to,version,sha)|{let a:Archive=serde_json::from_str(&raw).map_err(|_|bad())?;let expected=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&self.owner,&account,&broker,&measure,&from,&to,&sha)).map_err(|_|bad())?);if a.id!=id||id!=expected||a.account!=account||a.broker_account!=broker||a.measure!=measure||a.from_date!=from||a.to_date!=to||a.version!=version||version==0||a.sha256!=sha||a.archived_ms<=0{return Err(bad())}Ok(a)}).transpose()
 }
 pub fn broker_daily_sources(&mut self)->Result<Sources,String>{
  self.broker_month_read_identity()?;
  let ids:Vec<String>=self.vault.database().read(|db|{let mut q=db.prepare("SELECT id FROM broker_daily_sources WHERE owner=?1 ORDER BY to_date DESC,from_date ASC,version DESC,id DESC LIMIT 1201")?;q.query_map(params![self.owner],|row|row.get(0))?.collect()}).map_err(|_|bad())?;
  if ids.len()>1200{return Err("日级来源超过读取范围".into())}let accounts=self.accounts()?;let mut records=vec![];for id in ids{let a=self.daily_metadata(&id)?.ok_or_else(bad)?;if !self.broker_archive_account_matches(&a.account,&a.broker_account)&&!accounts.iter().any(|v|v.id==a.account){return Err(bad())}records.push(a)}Ok(Sources{source:self.daily_stamp(),records})
 }
 pub fn broker_daily_raw(&mut self,id:&str)->Result<zeroize::Zeroizing<Vec<u8>>,String>{
  self.broker_month_read_identity()?;let a=self.daily_metadata(id)?.ok_or_else(bad)?;if !self.broker_archive_account_matches(&a.account,&a.broker_account)&&!self.accounts()?.iter().any(|v|v.id==a.account){return Err(bad())}
  let raw:Vec<u8>=self.vault.database().read(|db|db.query_row("SELECT bytes FROM broker_daily_raw WHERE owner=?1 AND sha256=?2",params![self.owner,a.sha256],|row|row.get(0))).map_err(|_|bad())?;let raw=zeroize::Zeroizing::new(raw);
  if raw.len()>2*1024*1024||nanfeng_core::research::bytes_hash(&raw)!=a.sha256{return Err(bad())}Ok(raw)
 }
 pub fn broker_daily_report(&mut self,id:&str)->Result<nanfeng_core::broker_daily::Report,String>{
  let raw=self.broker_daily_raw(id)?;let report=nanfeng_core::broker_daily::inspect(&raw)?;let a=self.daily_metadata(id)?.ok_or_else(bad)?;
  if report.sha256!=a.sha256||report.account!=a.broker_account||report.currency!=a.currency||report.measure!=a.measure||report.points.first().map(|p|&p.date)!=Some(&a.from_date)||report.points.last().map(|p|&p.date)!=Some(&a.to_date){return Err(bad())}Ok(report)
 }
}
