//! Immutable source records inside the original financial SQLCipher vault.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use nanfeng_core::broker_pdf::{self,Classification,Inspection};
use serde::{Serialize,Deserialize};
use rusqlite::{params,OptionalExtension};
use zeroize::Zeroizing;
pub const SCHEMA:&str="CREATE TABLE broker_pdf_raw(owner TEXT NOT NULL,sha256 TEXT NOT NULL,bytes BLOB NOT NULL,PRIMARY KEY(owner,sha256)); CREATE TABLE broker_pdf_archives(owner TEXT NOT NULL,id TEXT NOT NULL,account TEXT NOT NULL,broker_account TEXT NOT NULL,period TEXT NOT NULL,version INTEGER NOT NULL,sha256 TEXT NOT NULL,metadata TEXT NOT NULL,PRIMARY KEY(owner,id),UNIQUE(owner,account,broker_account,period,sha256),UNIQUE(owner,account,broker_account,period,version));";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Archive{pub id:String,pub account:String,pub broker_account:String,pub period:String,pub version:u32,pub name:String,pub sha256:String,pub archived_ms:i64,pub source_changed:bool,pub matched:bool,pub authenticity_verified:bool,pub inspection:Inspection}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Preview{pub source:String,pub sha256:String,pub matched:bool,pub authenticity_verified:bool,pub inspection:Inspection}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct View{pub source:String,pub archives:Vec<Archive>,pub completeness:String,pub flex_archived:bool,pub pdf_matched_archived:bool,pub archive_only:bool,pub financially_submitted:Option<bool>,pub has_more:bool}
fn bad()->String{"BROKER_PDF_ARCHIVE_INVALID".into()}
impl<K:KeyRepository> Ledger<K>{
 fn pdf_scope(&mut self,account:&str,broker:&str,period:&str,name:&str)->Result<(),String>{
  self.broker_month_source_identity()?;
  if !nanfeng_core::identity::valid_id(account)||!broker_pdf::valid_account(broker)||nanfeng_core::broker_flex_month::month_dates(period).is_err()||name.len()>200||name.contains(['\0','/','\\'])||!name.to_lowercase().ends_with(".pdf"){return Err(bad())}
  if !self.broker_archive_account_available(account,broker)?{return Err("BROKER_PDF_ACCOUNT_UNAVAILABLE".into())}Ok(())
 }
 pub(crate) fn pdf_stamp(&self)->String{nanfeng_core::research::bytes_hash(format!("broker-pdf-archive-v1:{}:{}",self.owner,self.vault.source_identity()).as_bytes())}
 pub fn broker_pdf_preview(&mut self,account:&str,broker:&str,period:&str,name:&str,raw:&[u8])->Result<Preview,String>{
  self.pdf_scope(account,broker,period,name)?;let inspection=broker_pdf::inspect(raw,broker,period)?;
  Ok(Preview{source:self.pdf_stamp(),sha256:inspection.sha256.clone(),matched:inspection.classification==Classification::Matched,authenticity_verified:false,inspection})
 }
 pub fn broker_pdf_archive(&mut self,source:&str,sha:&str,account:&str,broker:&str,period:&str,name:&str,raw:&[u8],confirmed:bool,now:i64)->Result<Archive,String>{
  if !confirmed||now<=0{return Err("BROKER_PDF_CONFIRMATION_REQUIRED".into())}
  let preview=self.broker_pdf_preview(account,broker,period,name,raw)?;if preview.source!=source||preview.sha256!=sha{return Err("BROKER_PDF_SOURCE_CHANGED".into())}
  let id=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&self.owner,account,broker,period,sha)).map_err(|_|bad())?);
  if let Some(old)=self.pdf_metadata(&id)?{self.broker_pdf_raw(&old.id)?;return Ok(old)}
  let owner=self.owner.clone();let inspection=preview.inspection;
  let archived=self.vault.database().write(|tx|{
   let original:Option<Vec<u8>>=tx.query_row("SELECT bytes FROM broker_pdf_raw WHERE owner=?1 AND sha256=?2",params![owner,sha],|r|r.get(0)).optional()?;
   if let Some(bytes)=original{if bytes.as_slice()!=raw{return Err(rusqlite::Error::InvalidQuery)}}else{tx.execute("INSERT INTO broker_pdf_raw VALUES(?1,?2,?3)",params![owner,sha,raw])?;}
   let version:u32=tx.query_row("SELECT COALESCE(MAX(version),0)+1 FROM broker_pdf_archives WHERE owner=?1 AND account=?2 AND broker_account=?3 AND period=?4",params![owner,account,broker,period],|r|r.get(0))?;
   let value=Archive{id:id.clone(),account:account.into(),broker_account:broker.into(),period:period.into(),version,name:name.into(),sha256:sha.into(),archived_ms:now,source_changed:version>1,matched:inspection.classification==Classification::Matched,authenticity_verified:false,inspection};
   let encoded=serde_json::to_string(&value).map_err(|_|rusqlite::Error::InvalidQuery)?;tx.execute("INSERT INTO broker_pdf_archives VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![owner,id,account,broker,period,version,sha,encoded])?;Ok(value)
  }).map_err(|_|"BROKER_PDF_SAVE_UNKNOWN")?;
  if self.pdf_metadata(&id)?.as_ref()!=Some(&archived){return Err("BROKER_PDF_SAVE_UNKNOWN".into())}Ok(archived)
 }
 fn pdf_metadata(&mut self,id:&str)->Result<Option<Archive>,String>{
  let row:Option<(String,String,String,String,u32,String)>=self.vault.database().read(|db|db.query_row("SELECT metadata,account,broker_account,period,version,sha256 FROM broker_pdf_archives WHERE owner=?1 AND id=?2",params![self.owner,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).optional()).map_err(|_|"BROKER_PDF_READ_UNAVAILABLE")?;
  row.map(|(raw,account,broker,period,version,sha)|{
   let value:Archive=serde_json::from_str(&raw).map_err(|_|bad())?;let expected=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&self.owner,&account,&broker,&period,&sha)).map_err(|_|bad())?);
   if value.id!=id||id!=expected||value.account!=account||value.broker_account!=broker||value.period!=period||value.version!=version||version==0||value.sha256!=sha||value.inspection.sha256!=sha||value.authenticity_verified||value.inspection.authenticity_verified||value.matched!=(value.inspection.classification==Classification::Matched){return Err("BROKER_PDF_METADATA_INTEGRITY".into())}Ok(value)
  }).transpose()
 }
 pub fn broker_pdf_raw(&mut self,id:&str)->Result<Zeroizing<Vec<u8>>,String>{
  let metadata=self.pdf_metadata(id)?.ok_or("BROKER_PDF_UNAVAILABLE")?;let raw:Vec<u8>=self.vault.database().read(|db|db.query_row("SELECT bytes FROM broker_pdf_raw WHERE owner=?1 AND sha256=?2",params![self.owner,metadata.sha256],|r|r.get(0))).map_err(|_|"BROKER_PDF_UNAVAILABLE")?;
  let raw=Zeroizing::new(raw);if raw.len()>broker_pdf::MAX_BYTES||nanfeng_core::research::bytes_hash(&raw)!=metadata.sha256{return Err("BROKER_PDF_RAW_INTEGRITY".into())}Ok(raw)
 }
 pub fn broker_pdf_record(&mut self,id:&str)->Result<Archive,String>{self.pdf_metadata(id)?.ok_or_else(||"BROKER_PDF_UNAVAILABLE".into())}
 pub fn broker_pdf_archives(&mut self,account:&str,broker:&str,period:&str)->Result<View,String>{
  if !nanfeng_core::identity::valid_id(account)||!broker_pdf::valid_account(broker)||nanfeng_core::broker_flex_month::month_dates(period).is_err(){return Err(bad())}
  if !self.broker_archive_account_available(account,broker)?{return Err("BROKER_PDF_ACCOUNT_UNAVAILABLE".into())}
  let ids:Vec<String>=self.vault.database().read(|db|{let mut q=db.prepare("SELECT id FROM broker_pdf_archives WHERE owner=?1 AND account=?2 AND broker_account=?3 AND period=?4 ORDER BY version DESC LIMIT 101")?;q.query_map(params![self.owner,account,broker,period],|r|r.get(0))?.collect()}).map_err(|_|"BROKER_PDF_READ_UNAVAILABLE")?;
  let has_more=ids.len()>100;let mut archives=Vec::new();for id in ids.into_iter().take(100){archives.push(self.pdf_metadata(&id)?.ok_or_else(bad)?)}
  let pdf=archives.iter().any(|a|a.matched);
  let flex:bool=self.vault.database().read(|db|db.query_row("SELECT EXISTS(SELECT 1 FROM broker_month_raw WHERE owner=?1 AND account=?2 AND period=?3 AND json_extract(metadata,'$.envelope_accepted')=1)",params![self.owner,broker,period],|r|r.get(0))).map_err(|_|"BROKER_PDF_COMPLETENESS_UNAVAILABLE")?;
  let completeness=match(flex,pdf){(true,true)=>"both",(true,false)=>"flex_only",(false,true)=>"pdf_only",(false,false)=>"neither"};
  Ok(View{source:self.pdf_stamp(),archives,completeness:completeness.into(),flex_archived:flex,pdf_matched_archived:pdf,archive_only:true,financially_submitted:None,has_more})
 }
}
