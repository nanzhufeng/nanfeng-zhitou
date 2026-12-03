//! Single-month request journal and immutable bytes in the existing financial vault.
//! No Token, automatic ledger confirmation, synthetic import or connection claim.
use crate::{broker_credentials::BrokerCredentialRef,vault::EncryptedDatabase};
use serde::{Serialize,Deserialize};
use rusqlite::{params,OptionalExtension};
use zeroize::Zeroizing;
pub const SCHEMA:&str="CREATE TABLE broker_month_jobs(owner TEXT NOT NULL,id TEXT NOT NULL,revision INTEGER NOT NULL,value TEXT NOT NULL,PRIMARY KEY(owner,id)); CREATE TABLE broker_month_raw(owner TEXT NOT NULL,id TEXT NOT NULL,account TEXT NOT NULL,period TEXT NOT NULL,version INTEGER NOT NULL,sha256 TEXT NOT NULL,bytes BLOB NOT NULL,metadata TEXT NOT NULL,PRIMARY KEY(owner,id),UNIQUE(owner,account,period,sha256),UNIQUE(owner,account,period,version));";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {pub id:String,pub account:String,pub period:String,pub query_id:String,pub credential:BrokerCredentialRef,pub requested_ms:i64}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum State {Prepared,Requesting,RequestUnknown,Generating,GetUnknown,Downloaded,Quarantined,Cancelled,Failed}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum KnownFailure {Authentication,IpRestricted,InvalidQuery,InvalidReference,RateLimited,Unavailable,InvalidResponse,RedirectRefused,TooLarge,CredentialEcho}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {pub request:Request,pub revision:u64,pub state:State,pub reference:Option<String>,pub raw_id:Option<String>,pub failure:Option<KnownFailure>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawMetadata {pub id:String,pub account:String,pub period:String,pub version:u32,pub sha256:String,pub downloaded_ms:i64,pub query_id:String,pub format:String,pub envelope_accepted:bool,pub complete_numeric_schema_verified:bool,pub parser_version:Option<String>,#[serde(default)]pub source_changed:bool}
// The immutable archive's version owns this marker. Old metadata remains readable;
// deriving the marker never updates its stored JSON, Raw bytes or financial history.
fn decode_metadata(raw:&str)->Result<RawMetadata,String>{let mut value:RawMetadata=serde_json::from_str(raw).map_err(|_|invalid())?;value.source_changed=value.version>1;Ok(value)}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParsedMonth {pub raw_id:String,pub raw_sha256:String,pub parser_version:String,pub parsed_sha256:String,pub source:nanfeng_core::broker_flex_statement::StandardMonth}
pub const DISPLAY_SCHEMA:&str="CREATE TABLE broker_month_display_cache(owner TEXT NOT NULL,raw_id TEXT NOT NULL,version TEXT NOT NULL,raw_sha256 TEXT NOT NULL,display_sha256 TEXT NOT NULL,payload TEXT NOT NULL,PRIMARY KEY(owner,raw_id,version));";
pub const PARSED_SCHEMA:&str="CREATE TABLE broker_month_parsed(owner TEXT NOT NULL,raw_id TEXT NOT NULL,parser_version TEXT NOT NULL,raw_sha256 TEXT NOT NULL,parsed_sha256 TEXT NOT NULL,value TEXT NOT NULL,PRIMARY KEY(owner,raw_id,parser_version));";
fn parser_pipeline_version()->String{format!("{}|{}|{}|{}",nanfeng_core::broker_flex_statement::VERSION,nanfeng_core::broker_flex_normalize::PARTIAL_VERSION,nanfeng_core::broker_flex_positions::PARTIAL_VERSION,nanfeng_core::broker_flex_cash::VERSION)}
fn parsed_hash(source:&nanfeng_core::broker_flex_statement::StandardMonth)->Result<String,String>{Ok(nanfeng_core::research::bytes_hash(&serde_json::to_vec(source).map_err(|_|"BROKER_MONTH_PARSED_INVALID")?))}
pub(crate) fn load_parsed(db:&EncryptedDatabase,owner:&str,id:&str,version:&str)->Result<Option<ParsedMonth>,String>{
 if version.is_empty()||version.len()>512||!version.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.|".contains(&b)){return Err("BROKER_MONTH_PARSER_VERSION_INVALID".into())}
 let stored:Option<(String,String,String)>=db.read(|cn|cn.query_row("SELECT raw_sha256,parsed_sha256,value FROM broker_month_parsed WHERE owner=?1 AND raw_id=?2 AND parser_version=?3",params![owner,id,version],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()).map_err(|_|"BROKER_MONTH_PARSED_UNAVAILABLE")?;
 stored.map(|(raw_hash,hash,value)|{
  let parsed:ParsedMonth=serde_json::from_str(&value).map_err(|_|"BROKER_MONTH_PARSED_INVALID")?;let raw=metadata(db,owner,id)?.ok_or("BROKER_MONTH_RAW_UNAVAILABLE")?;
  if parsed.raw_id!=id||parsed.parser_version!=version||parsed.raw_sha256!=raw.sha256||parsed.raw_sha256!=raw_hash||parsed.source.raw_sha256!=raw_hash||parsed.parsed_sha256!=hash||parsed_hash(&parsed.source)?!=hash||parsed.source.account!=raw.account||parsed.source.period!=raw.period||parsed.source.broker!="ibkr"||version.split('|').next()!=Some(parsed.source.parser_version.as_str()){return Err("BROKER_MONTH_PARSED_INTEGRITY".into())}
  Ok(parsed)
 }).transpose()
}
fn invalid()->String {"BROKER_MONTH_INVALID".into()}
fn valid(owner:&str,r:&Request)->bool {
 nanfeng_core::identity::valid_id(owner)&&nanfeng_core::identity::valid_id(&r.id)&&r.credential.owner==owner&&nanfeng_core::identity::valid_id(&r.credential.id)&&r.credential.version>0&&r.requested_ms>0&&
 nanfeng_core::broker_flex_month::month_dates(&r.period).is_ok()&&!r.account.is_empty()&&r.account.len()<=128&&r.account.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-')&&
 !r.query_id.is_empty()&&r.query_id.len()<=64&&r.query_id.bytes().all(|b|b.is_ascii_digit())
}
pub fn load(db:&EncryptedDatabase,owner:&str,id:&str)->Result<Option<Job>,String>{
 let raw:Option<(i64,String)>=db.read(|cn|cn.query_row("SELECT revision,value FROM broker_month_jobs WHERE owner=?1 AND id=?2",params![owner,id],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"BROKER_MONTH_UNAVAILABLE")?;
 raw.map(|(revision,raw)|{let value:Job=serde_json::from_str(&raw).map_err(|_|invalid())?;if !valid(owner,&value.request)||value.request.id!=id||revision<0||value.revision!=revision as u64||value.revision>9_007_199_254_740_990{return Err(invalid())}Ok(value)}).transpose()
}
pub fn prepare(db:&mut EncryptedDatabase,owner:&str,request:Request)->Result<Job,String>{
 if !valid(owner,&request){return Err(invalid())}
 if let Some(old)=load(db,owner,&request.id)?{return if old.request==request{Ok(old)}else{Err("BROKER_MONTH_ID_CONFLICT".into())}}
 let job=Job{request,revision:0,state:State::Prepared,reference:None,raw_id:None,failure:None};let raw=serde_json::to_string(&job).map_err(|_|invalid())?;
 db.write(|tx|tx.execute("INSERT INTO broker_month_jobs VALUES(?1,?2,0,?3)",params![owner,job.request.id,raw])).map_err(|_|"BROKER_MONTH_PREPARE_UNKNOWN")?;Ok(job)
}
fn transition(db:&mut EncryptedDatabase,owner:&str,old:&Job,mut next:Job)->Result<Job,String>{
 next.revision=old.revision.checked_add(1).ok_or_else(invalid)?;let raw=serde_json::to_string(&next).map_err(|_|invalid())?;
 let changed=db.write(|tx|tx.execute("UPDATE broker_month_jobs SET revision=?1,value=?2 WHERE owner=?3 AND id=?4 AND revision=?5",params![next.revision as i64,raw,owner,old.request.id,old.revision as i64])).map_err(|_|"BROKER_MONTH_WRITE_UNKNOWN")?;
 if changed!=1{return Err("BROKER_MONTH_REVISION_CONFLICT".into())}Ok(next)
}
pub fn start_send(db:&mut EncryptedDatabase,owner:&str,id:&str)->Result<Job,String>{
 let old=load(db,owner,id)?.ok_or_else(invalid)?;if old.state!=State::Prepared{return Err("BROKER_MONTH_SEND_REQUIRES_NEW_EXPLICIT_ATTEMPT".into())}let mut next=old.clone();next.state=State::Requesting;transition(db,owner,&old,next)
}
pub fn save_reference(db:&mut EncryptedDatabase,owner:&str,id:&str,reference:&str)->Result<Job,String>{
 if reference.is_empty()||reference.len()>128||!reference.bytes().all(|b|b.is_ascii_digit()){return Err(invalid())}
 let old=load(db,owner,id)?.ok_or_else(invalid)?;
 if old.reference.as_deref()==Some(reference)&&matches!(old.state,State::Generating|State::GetUnknown){return Ok(old)}
 if old.state!=State::Requesting||old.reference.is_some(){return Err("BROKER_MONTH_REFERENCE_CONFLICT".into())}
 let mut next=old.clone();next.state=State::Generating;next.reference=Some(reference.into());transition(db,owner,&old,next)
}
pub fn mark_unknown(db:&mut EncryptedDatabase,owner:&str,id:&str)->Result<Job,String>{
 let old=load(db,owner,id)?.ok_or_else(invalid)?;let mut next=old.clone();next.state=match old.state{State::Requesting=>State::RequestUnknown,State::Generating=>State::GetUnknown,State::RequestUnknown|State::GetUnknown=>return Ok(old),_=>return Err("BROKER_MONTH_STATE_CONFLICT".into())};transition(db,owner,&old,next)
}
pub fn cancel(db:&mut EncryptedDatabase,owner:&str,id:&str)->Result<Job,String>{
 let old=load(db,owner,id)?.ok_or_else(invalid)?;if matches!(old.state,State::Downloaded|State::Quarantined|State::Cancelled){return Err("BROKER_MONTH_STATE_CONFLICT".into())}let mut next=old.clone();next.state=State::Cancelled;transition(db,owner,&old,next)
}
pub fn fail_known(db:&mut EncryptedDatabase,owner:&str,id:&str,failure:KnownFailure)->Result<Job,String>{
 let old=load(db,owner,id)?.ok_or_else(invalid)?;if !matches!(old.state,State::Requesting|State::Generating|State::GetUnknown){return Err("BROKER_MONTH_STATE_CONFLICT".into())}let mut next=old.clone();next.state=State::Failed;next.failure=Some(failure);transition(db,owner,&old,next)
}
pub fn archive_download(db:&mut EncryptedDatabase,owner:&str,id:&str,bytes:&[u8],downloaded_ms:i64)->Result<RawMetadata,String>{
 if bytes.is_empty()||bytes.len()>2*1024*1024||downloaded_ms<=0{return Err(invalid())}
 let old=load(db,owner,id)?.ok_or_else(invalid)?;
 let sha256=nanfeng_core::research::bytes_hash(bytes);
 let raw_id=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(owner,&old.request.account,&old.request.period,&sha256)).map_err(|_|invalid())?);
 if matches!(old.state,State::Downloaded|State::Quarantined){if old.raw_id.as_deref()!=Some(&raw_id){return Err("BROKER_MONTH_RESULT_CONFLICT".into())}return metadata(db,owner,&raw_id)?.ok_or_else(invalid)}
 if !matches!(old.state,State::Generating|State::GetUnknown)||old.reference.is_none(){return Err("BROKER_MONTH_STATE_CONFLICT".into())}
 let inspection=nanfeng_core::broker_flex_month::inspect(bytes,&old.request.period,&old.request.account);
 let mut next=old.clone();next.revision+=1;next.state=if inspection.is_ok(){State::Downloaded}else{State::Quarantined};next.raw_id=Some(raw_id.clone());
 let result=db.write(|tx|{
  let existing:Option<String>=tx.query_row("SELECT metadata FROM broker_month_raw WHERE owner=?1 AND id=?2",params![owner,raw_id],|r|r.get(0)).optional()?;
  let meta=if let Some(raw)=existing{decode_metadata(&raw).map_err(|_|rusqlite::Error::InvalidQuery)?}else{
   let version:u32=tx.query_row("SELECT COALESCE(MAX(version),0)+1 FROM broker_month_raw WHERE owner=?1 AND account=?2 AND period=?3",params![owner,old.request.account,old.request.period],|r|r.get(0))?;
   let meta=RawMetadata{id:raw_id.clone(),account:old.request.account.clone(),period:old.request.period.clone(),version,sha256:sha256.clone(),downloaded_ms,query_id:old.request.query_id.clone(),format:if inspection.is_ok(){"flex_xml"}else{"unclassified"}.into(),envelope_accepted:inspection.is_ok(),complete_numeric_schema_verified:false,parser_version:None,source_changed:version>1};
   tx.execute("INSERT INTO broker_month_raw VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![owner,raw_id,meta.account,meta.period,version,sha256,bytes,serde_json::to_string(&meta).map_err(|_|rusqlite::Error::InvalidQuery)?])?;meta
  };
  let changed=tx.execute("UPDATE broker_month_jobs SET revision=?1,value=?2 WHERE owner=?3 AND id=?4 AND revision=?5",params![next.revision as i64,serde_json::to_string(&next).map_err(|_|rusqlite::Error::InvalidQuery)?,owner,id,old.revision as i64])?;
  if changed!=1{return Err(rusqlite::Error::InvalidQuery)}Ok(meta)
 }).map_err(|_|"BROKER_MONTH_ARCHIVE_UNKNOWN")?;Ok(result)
}
pub fn metadata(db:&EncryptedDatabase,owner:&str,id:&str)->Result<Option<RawMetadata>,String>{
 let raw:Option<String>=db.read(|cn|cn.query_row("SELECT metadata FROM broker_month_raw WHERE owner=?1 AND id=?2",params![owner,id],|r|r.get(0)).optional()).map_err(|_|"BROKER_MONTH_UNAVAILABLE")?;raw.map(|raw|decode_metadata(&raw)).transpose()
}
pub fn read_raw(db:&EncryptedDatabase,owner:&str,id:&str)->Result<Zeroizing<Vec<u8>>,String>{
 let row:(Vec<u8>,String)=db.read(|cn|cn.query_row("SELECT bytes,sha256 FROM broker_month_raw WHERE owner=?1 AND id=?2",params![owner,id],|r|Ok((r.get(0)?,r.get(1)?)))).map_err(|_|"BROKER_MONTH_RAW_UNAVAILABLE")?;
 let bytes=Zeroizing::new(row.0);if nanfeng_core::research::bytes_hash(&bytes)!=row.1{return Err("BROKER_MONTH_RAW_INTEGRITY".into())}Ok(bytes)
}
/// The original Ledger supplies owner and encrypted database; UI never supplies either.
impl<K:crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K>{
 pub fn broker_month_source_identity(&self)->Result<String,String>{self.broker_month_writable()?;Ok(format!("{}#{}",self.owner,self.vault.source_identity()))}
 pub(crate) fn broker_month_read_identity(&self)->Result<(),String>{if self.source_tag!="human-identity-finance-v1"{return Err("BROKER_ORIGINAL_PRIVATE_SOURCE_REQUIRED".into())}Ok(())}
 fn broker_month_writable(&self)->Result<(),String>{self.broker_month_read_identity()?;if self.recovery_readonly{return Err("BROKER_READONLY_WORKSPACE".into())}Ok(())}
 pub fn broker_month_prepare(&mut self,request:Request)->Result<Job,String>{
  self.broker_month_writable()?;prepare(self.vault.database(),&self.owner,request)
 }
 pub fn broker_month_load(&mut self,id:&str)->Result<Option<Job>,String>{load(self.vault.database(),&self.owner,id)}
 pub fn broker_month_jobs(&mut self)->Result<Vec<Job>,String>{
  self.broker_month_jobs_page(None)
 }
 /// A stable task ID resolves only inside this owner. No timestamps, offsets or
 /// internal row IDs cross the public boundary. The extra row is lookahead only.
 pub fn broker_month_jobs_page(&mut self,cursor:Option<&str>)->Result<Vec<Job>,String>{
  self.broker_month_read_identity()?;
  let before=match cursor{None=>None,Some(id)=>{
   if !nanfeng_core::identity::valid_id(id){return Err("BROKER_MONTH_CURSOR_INVALID".into())}
   let row:Option<i64>=self.vault.database().read(|cn|cn.query_row("SELECT rowid FROM broker_month_jobs WHERE owner=?1 AND id=?2",params![&self.owner,id],|r|r.get(0)).optional()).map_err(|_|"BROKER_MONTH_UNAVAILABLE")?;
   Some(row.ok_or("BROKER_MONTH_CURSOR_INVALID")?)
  }};
  let ids:Vec<String>=self.vault.database().read(|cn|{let mut statement=cn.prepare("SELECT id FROM broker_month_jobs WHERE owner=?1 AND (?2 IS NULL OR rowid<?2) ORDER BY rowid DESC LIMIT 101")?;let rows=statement.query_map(params![&self.owner,before],|row|row.get(0))?;rows.collect()}).map_err(|_|"BROKER_MONTH_UNAVAILABLE")?;
  ids.into_iter().map(|id|self.broker_month_load(&id)?.ok_or_else(invalid)).collect()
 }
 pub fn broker_month_metadata(&mut self,id:&str)->Result<Option<RawMetadata>,String>{metadata(self.vault.database(),&self.owner,id)}
 pub fn broker_month_start_send(&mut self,id:&str)->Result<Job,String>{
  self.broker_month_writable()?;start_send(self.vault.database(),&self.owner,id)
 }
 pub fn broker_month_save_reference(&mut self,id:&str,reference:&str)->Result<Job,String>{
  self.broker_month_writable()?;save_reference(self.vault.database(),&self.owner,id,reference)
 }
 pub fn broker_month_unknown(&mut self,id:&str)->Result<Job,String>{
  self.broker_month_writable()?;mark_unknown(self.vault.database(),&self.owner,id)
 }
 pub fn broker_month_cancel(&mut self,id:&str)->Result<Job,String>{
  self.broker_month_writable()?;cancel(self.vault.database(),&self.owner,id)
 }
 pub fn broker_month_archive(&mut self,id:&str,bytes:&[u8],downloaded_ms:i64)->Result<RawMetadata,String>{
  self.broker_month_writable()?;archive_download(self.vault.database(),&self.owner,id,bytes,downloaded_ms)
 }
 pub fn broker_month_raw(&mut self,id:&str)->Result<Zeroizing<Vec<u8>>,String>{read_raw(self.vault.database(),&self.owner,id)}
 /// Read-only projection of the immutable report. Does not create a saved parser
 /// receipt or a financial candidate; it is safe to use for the asset display.
 pub fn broker_month_statement_read(&mut self,id:&str)->Result<ParsedMonth,String>{
  let meta=self.broker_month_metadata(id)?.ok_or("BROKER_MONTH_RAW_UNAVAILABLE")?;
  if !meta.envelope_accepted||meta.format!="flex_xml"{return Err("BROKER_MONTH_RAW_QUARANTINED".into())}
  let raw=self.broker_month_raw(id)?;let source=nanfeng_core::broker_flex_statement::preview_statement(&raw,&meta.period,&meta.account).map_err(|e|format!("BROKER_MONTH_STANDARD_SCHEMA:{e:?}"))?;
  if source.raw_sha256!=meta.sha256{return Err("BROKER_MONTH_RAW_INTEGRITY".into())}
  Ok(ParsedMonth{raw_id:id.into(),raw_sha256:meta.sha256,parser_version:parser_pipeline_version(),parsed_sha256:parsed_hash(&source)?,source})
 }
 pub fn broker_month_rebuild_parsed(&mut self,id:&str)->Result<ParsedMonth,String>{
  self.broker_month_writable()?;let parsed=self.broker_month_statement_read(id)?;
  if let Some(old)=self.broker_month_parsed(id,&parsed.parser_version)?{return if old==parsed{Ok(old)}else{Err("BROKER_MONTH_PARSER_VERSION_CONFLICT".into())}}
  let encoded=serde_json::to_string(&parsed).map_err(|_|"BROKER_MONTH_PARSED_INVALID")?;
  self.vault.database().write(|tx|tx.execute("INSERT INTO broker_month_parsed VALUES(?1,?2,?3,?4,?5,?6)",params![self.owner,id,parsed.parser_version,parsed.raw_sha256,parsed.parsed_sha256,encoded])).map_err(|_|"BROKER_MONTH_PARSED_SAVE_UNKNOWN")?;
  let actual=self.broker_month_parsed(id,&parsed.parser_version)?.ok_or("BROKER_MONTH_PARSED_SAVE_UNKNOWN")?;if actual!=parsed{return Err("BROKER_MONTH_PARSED_SAVE_UNKNOWN".into())}Ok(actual)
 }
 pub fn broker_month_parsed(&mut self,id:&str,version:&str)->Result<Option<ParsedMonth>,String>{load_parsed(self.vault.database(),&self.owner,id,version)}
 /// Restore an already successful display from the same encrypted owner vault.
 /// Multiple broker accounts require explicit selection; never choose across accounts.
 pub fn broker_month_display_bootstrap(&mut self)->Result<Option<DisplayBootstrap>,String>{
  self.broker_month_read_identity()?;
  let count:i64=self.vault.database().read(|db|db.query_row("SELECT COUNT(DISTINCT account) FROM broker_month_raw WHERE owner=?1",[&self.owner],|r|r.get(0))).map_err(|_|"BROKER_DISPLAY_CACHE_READ")?;
  if count!=1{return Ok(None)}
  let id:Option<String>=self.vault.database().read(|db|db.query_row("SELECT r.id FROM broker_month_raw r JOIN broker_month_display_cache c ON c.owner=r.owner AND c.raw_id=r.id WHERE r.owner=?1 ORDER BY r.period DESC,r.version DESC LIMIT 1",[&self.owner],|r|r.get(0)).optional()).map_err(|_|"BROKER_DISPLAY_CACHE_READ")?;
  let Some(id)=id else{return Ok(None)};
  let raw=self.broker_month_metadata(&id)?.ok_or("BROKER_MONTH_RAW_UNAVAILABLE")?;
  let data=self.broker_month_display_read(&id)?;
  let archive_account=self.broker_archive_account_id(&raw.account);
  Ok(Some(DisplayBootstrap{raw,data,archive_account}))
 }
 /// A source grouping scoped to the verified broker account, without a journal or opening balance.
 fn broker_archive_account_id(&self,broker:&str)->String{
  nanfeng_core::research::bytes_hash(format!("broker-analysis-account-v1:{}:{broker}",self.owner).as_bytes())[..32].to_owned()
 }
 pub(crate) fn broker_archive_account_matches(&self,account:&str,broker:&str)->bool{
  nanfeng_core::broker_pdf::valid_account(broker)&&account==self.broker_archive_account_id(broker)
 }
 /// Reload the verified report account without reopening the vault or reading positions.
 pub fn broker_archive_account(&mut self)->Result<Option<ArchiveAccount>,String>{
  self.broker_month_read_identity()?;
  let broker:Option<String>=self.vault.database().read(|db|db.query_row(
   "WITH accounts AS (SELECT DISTINCT account FROM broker_month_raw WHERE owner=?1 LIMIT 2)
    SELECT account FROM accounts WHERE (SELECT COUNT(*) FROM accounts)=1",
   [&self.owner],|r|r.get(0)).optional()
  ).map_err(|_|"BROKER_DISPLAY_CACHE_READ")?;
  let Some(broker)=broker.filter(|broker|nanfeng_core::broker_pdf::valid_account(broker)) else{return Ok(None)};
  let id=self.broker_archive_account_id(&broker);
  Ok(self.broker_archive_account_available(&id,&broker)?.then_some(ArchiveAccount{id,broker}))
 }
 pub(crate) fn broker_archive_account_available(&mut self,account:&str,broker:&str)->Result<bool,String>{
  if !self.broker_archive_account_matches(account,broker){
   return Ok(self.accounts()?.iter().any(|a|a.id==account))
  }
  self.broker_month_read_identity()?;
  self.vault.database().read(|db|db.query_row(
   "SELECT EXISTS(SELECT 1 FROM broker_month_raw r JOIN broker_month_display_cache c ON c.owner=r.owner AND c.raw_id=r.id AND c.raw_sha256=r.sha256 WHERE r.owner=?1 AND r.account=?2 AND json_extract(r.metadata,'$.envelope_accepted')=1)",
   params![self.owner,broker],|r|r.get(0)
  )).map_err(|_|"BROKER_DISPLAY_CACHE_READ".into())
 }
 pub fn broker_month_display_read(&mut self,id:&str)->Result<StatementRead,String>{
  let meta=self.broker_month_metadata(id)?.ok_or("BROKER_MONTH_RAW_UNAVAILABLE")?;
  if !meta.envelope_accepted||meta.format!="flex_xml"{return Err("BROKER_MONTH_RAW_QUARANTINED".into())}
  let version=format!("display-v1|{}",parser_pipeline_version());
  let cached:Option<(String,String,String)>=self.vault.database().read(|db|db.query_row("SELECT raw_sha256,display_sha256,payload FROM broker_month_display_cache WHERE owner=?1 AND raw_id=?2 AND version=?3",rusqlite::params![self.owner,id,version],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()).map_err(|_|"BROKER_DISPLAY_CACHE_READ")?;
  if let Some((raw_hash,display_hash,payload))=cached {
   if raw_hash==meta.sha256&&nanfeng_core::research::bytes_hash(payload.as_bytes())==display_hash {
    if let Ok(value)=serde_json::from_str::<StatementRead>(&payload){
     let p=&value.parsed;
     if p.raw_id==id&&p.raw_sha256==meta.sha256&&p.parser_version==parser_pipeline_version()&&p.source.raw_sha256==meta.sha256&&p.source.account==meta.account&&p.source.period==meta.period&&parsed_hash(&p.source)?==p.parsed_sha256{return Ok(value)}
    }
   }
  }
  let parsed=self.broker_month_statement_read(id)?;
  let raw=self.broker_month_raw(id)?;
  let cash=nanfeng_core::broker_flex_statement::cash_balances(&raw,&parsed.source.period,&parsed.source.account);
  let cash_available=cash.as_ref().is_ok_and(|rows|!rows.is_empty());
  let value=StatementRead{parsed,cash_balances:cash.unwrap_or_default(),cash_available};
  // Derived display material only, inside the same owner SQLCipher vault.
  // Failed cache writes never discard a valid immutable source projection.
  if self.broker_month_writable().is_ok(){
   let payload=serde_json::to_string(&value).map_err(|_|"BROKER_DISPLAY_ENCODE")?;let hash=nanfeng_core::research::bytes_hash(payload.as_bytes());
   let _=self.vault.database().write(|tx|tx.execute("INSERT OR REPLACE INTO broker_month_display_cache VALUES(?1,?2,?3,?4,?5,?6)",rusqlite::params![self.owner,id,version,meta.sha256,hash,payload]));
  }
  Ok(value)
 }
 pub fn broker_month_current_parsed(&mut self,id:&str)->Result<Option<ParsedMonth>,String>{self.broker_month_parsed(id,&parser_pipeline_version())}
 pub fn broker_month_archive_trades(&mut self,id:&str,policy:nanfeng_core::broker_flex_normalize::TradeTimePolicy)->Result<crate::financial_files::FileSummary,String>{
  self.broker_month_writable()?;let meta=self.broker_month_metadata(id)?.ok_or("BROKER_MONTH_RAW_UNAVAILABLE")?;
  if !meta.envelope_accepted||meta.format!="flex_xml"{return Err("BROKER_MONTH_RAW_QUARANTINED".into())}
  let raw=self.broker_month_raw(id)?;let projection=nanfeng_core::broker_flex_normalize::project_trades(&raw,&meta.period,&meta.account,&policy).map_err(|e|format!("BROKER_MONTH_TRADE_PROJECTION:{e:?}"))?;
  let normalized=crate::financial_files::NormalizedFile{document:projection.document,trade_times:projection.trade_times,balance_times:vec![],values:projection.values.into_iter().map(|v|crate::financial_files::NormalizedValues{quantity:v.quantity,fee:v.fee,tax:v.tax}).collect(),policy:serde_json::json!({"broker_flex_month":{"raw_id":meta.id,"account":meta.account,"period":meta.period,"parser_version":nanfeng_core::broker_flex_normalize::VERSION},"time_policy":policy})};
  self.archive_file(format!("IBKR-{}-v{}-trades.xml",meta.period,meta.version),raw.to_vec(),normalized)
 }
 pub fn broker_month_fail_known(&mut self,id:&str,failure:KnownFailure)->Result<Job,String>{self.broker_month_writable()?;fail_known(self.vault.database(),&self.owner,id,failure)}
}

#[derive(Clone,Debug,serde::Serialize,serde::Deserialize)]
pub struct DisplayBootstrap {pub raw:RawMetadata,pub data:StatementRead,#[serde(default)]pub archive_account:String}

#[derive(Clone,Debug,Serialize)]
pub struct ArchiveAccount {pub id:String,pub broker:String}

#[derive(Clone,Debug,serde::Serialize,serde::Deserialize)]
pub struct StatementRead {
 #[serde(flatten)] pub parsed:ParsedMonth,
 pub cash_balances:Vec<nanfeng_core::broker_flex_statement::CashBalance>,
 pub cash_available:bool,
}

#[cfg(test)]
#[path="broker_display_cache_tests.rs"] mod display_cache_tests;
