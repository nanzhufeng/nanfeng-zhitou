//! Explicit, immutable account bindings for source-only monthly PDF evidence.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger,broker_pdf_archives::Archive};
use nanfeng_core::broker_activity_pdf::Report;
use serde::{Serialize,Deserialize};
use rusqlite::{params,OptionalExtension};
pub const SCHEMA:&str="CREATE TABLE broker_activity_bindings(owner TEXT NOT NULL,archive_id TEXT NOT NULL,sha256 TEXT NOT NULL,metadata TEXT NOT NULL,PRIMARY KEY(owner,archive_id),UNIQUE(owner,sha256));";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Binding {pub archive_id:String,pub sha256:String,pub account:String,pub broker_account:String,pub period:String,pub account_as_printed:String,pub parser_version:String,pub confirmed_ms:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct BoundReport {pub binding:Binding,pub archive:Archive,pub report:Report}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Sources {pub source:String,pub reports:Vec<BoundReport>,pub daily_source:String,pub daily_sources:Vec<crate::broker_daily_sources::Archive>}
impl<K:KeyRepository> Ledger<K>{
 pub fn broker_activity_bind(&mut self,source:&str,id:&str,sha:&str,confirmed:bool,now:i64)->Result<Binding,String>{
  self.broker_month_source_identity()?;
  if !confirmed||now<=0{return Err("BROKER_ACTIVITY_CONFIRMATION_REQUIRED".into())}
  if source!=self.pdf_stamp(){return Err("BROKER_PDF_SOURCE_CHANGED".into())}
  let archive=self.broker_pdf_record(id)?;
  if archive.sha256!=sha{return Err("BROKER_PDF_SOURCE_CHANGED".into())}
  if !self.broker_archive_account_available(&archive.account,&archive.broker_account)?{return Err("BROKER_PDF_ACCOUNT_UNAVAILABLE".into())}
  let report=nanfeng_core::broker_activity_pdf::inspect(&self.broker_pdf_raw(id)?,&archive.period)?;
  if !account_compatible(&report.account_as_printed,&archive.broker_account){return Err("BROKER_ACTIVITY_ACCOUNT_MISMATCH".into())}
  let binding=Binding{archive_id:id.into(),sha256:sha.into(),account:archive.account,broker_account:archive.broker_account,period:archive.period,account_as_printed:report.account_as_printed,parser_version:report.parser_version,confirmed_ms:now};
  if let Some(old)=self.activity_binding(id)?{self.bound_activity(&old)?;return Ok(old)}
  let encoded=serde_json::to_string(&binding).map_err(|_|"BROKER_ACTIVITY_BINDING_INVALID")?;
  self.vault.database().write(|tx|tx.execute("INSERT INTO broker_activity_bindings VALUES(?1,?2,?3,?4)",params![self.owner,id,sha,encoded])).map_err(|_|"BROKER_ACTIVITY_BINDING_SAVE_UNKNOWN")?;
  let saved=self.activity_binding(id)?.ok_or("BROKER_ACTIVITY_BINDING_SAVE_UNKNOWN")?;
  if saved!=binding{return Err("BROKER_ACTIVITY_BINDING_SAVE_UNKNOWN".into())}Ok(saved)
 }
 fn activity_binding(&mut self,id:&str)->Result<Option<Binding>,String>{
  let row:Option<(String,String)>=self.vault.database().read(|db|db.query_row("SELECT sha256,metadata FROM broker_activity_bindings WHERE owner=?1 AND archive_id=?2",params![self.owner,id],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"BROKER_ACTIVITY_BINDING_READ_UNAVAILABLE")?;
  row.map(|(sha,raw)|{let b:Binding=serde_json::from_str(&raw).map_err(|_|"BROKER_ACTIVITY_BINDING_INTEGRITY")?;if b.archive_id!=id||b.sha256!=sha||b.confirmed_ms<=0{return Err("BROKER_ACTIVITY_BINDING_INTEGRITY".into())}Ok(b)}).transpose()
 }
 fn bound_activity(&mut self,b:&Binding)->Result<BoundReport,String>{
  let archive=self.broker_pdf_record(&b.archive_id)?;let report=nanfeng_core::broker_activity_pdf::inspect(&self.broker_pdf_raw(&b.archive_id)?,&archive.period)?;
  if b.sha256!=archive.sha256||b.account!=archive.account||b.broker_account!=archive.broker_account||b.period!=archive.period||b.account_as_printed!=report.account_as_printed||b.parser_version!=report.parser_version||!account_compatible(&report.account_as_printed,&b.broker_account){return Err("BROKER_ACTIVITY_BINDING_INTEGRITY".into())}
  Ok(BoundReport{binding:b.clone(),archive,report})
 }
 pub fn broker_activity_sources(&mut self)->Result<Sources,String>{
  let reports=self.broker_activity_reports()?;
  Ok(Sources{source:self.pdf_stamp(),reports,daily_source:self.daily_stamp(),daily_sources:self.broker_daily_sources()?.records})
 }
 pub(crate) fn broker_activity_reports(&mut self)->Result<Vec<BoundReport>,String>{
  self.broker_month_read_identity()?;
  let ids:Vec<String>=self.vault.database().read(|db|{let mut q=db.prepare("SELECT archive_id FROM broker_activity_bindings WHERE owner=?1 ORDER BY archive_id LIMIT 1201")?;q.query_map(params![self.owner],|r|r.get(0))?.collect()}).map_err(|_|"BROKER_ACTIVITY_BINDING_READ_UNAVAILABLE")?;
  if ids.len()>1200{return Err("BROKER_ACTIVITY_SOURCE_LIMIT".into())}
  let accounts=self.accounts()?;let mut reports=vec![];
  for id in ids{let b=self.activity_binding(&id)?.ok_or("BROKER_ACTIVITY_BINDING_INTEGRITY")?;if !self.broker_archive_account_matches(&b.account,&b.broker_account)&&!accounts.iter().any(|a|a.id==b.account){return Err("BROKER_PDF_ACCOUNT_UNAVAILABLE".into())}reports.push(self.bound_activity(&b)?)}
  reports.sort_by(|a,b|(&b.binding.period,b.archive.version,&b.archive.id).cmp(&(&a.binding.period,a.archive.version,&a.archive.id)));
  Ok(reports)
 }
}
fn account_compatible(printed:&str,account:&str)->bool{
 if !printed.contains('*'){return printed==account}
 let prefix=printed.split('*').next().unwrap_or("");let suffix=printed.rsplit('*').next().unwrap_or("");
 !prefix.is_empty()&&!suffix.is_empty()&&suffix.len()>=3&&account.len()>prefix.len()+suffix.len()&&account.starts_with(prefix)&&account.ends_with(suffix)&&printed[prefix.len()..printed.len()-suffix.len()].bytes().all(|b|b==b'*')
}
