//! Monthly Flex scheduling in the same encrypted owner vault. No financial commits.
use crate::{broker_months::{Request,State,KnownFailure},broker_credentials::BrokerCredentialRef,ledger_workflow::Ledger};
use serde::{Serialize,Deserialize};
use rusqlite::{params,OptionalExtension};
use chrono::{Datelike,Timelike,TimeZone,Utc,Duration};
pub const SCHEMA:&str="CREATE TABLE broker_auto(owner TEXT PRIMARY KEY,value TEXT NOT NULL);";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config{pub enabled:bool,pub account:String,pub query_id:String,pub credential:BrokerCredentialRef}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize,Default)]
pub struct Settings{pub revision:u64,pub config:Option<Config>,pub last_slot:Option<i64>,pub request:Option<Request>}
#[derive(Clone,Debug)]pub struct Plan{pub request:Request,pub resume:bool}
/// Fixed, displayed Asia/Shanghai schedule. After the window, one overdue slot
/// remains due so opening an unlocked app catches up without an uncontrolled loop.
pub fn due_slot(now:i64)->Option<(String,i64)>{
 let local=Utc.timestamp_millis_opt(now).single()?+Duration::hours(8);
 if local.day()<6||local.day()==6&&local.hour()<10{return None}
 let day=local.day().min(10);let (day,hour)=if local.day()>10||(local.day()==10&&local.hour()>=22){(10,22)}else if local.hour()>=22{(day,22)}else if local.hour()>=10{(day,10)}else{(day-1,22)};
 let slot=Utc.with_ymd_and_hms(local.year(),local.month(),day,hour,0,0).single()?.timestamp_millis()-8*3600*1000;
 let first=Utc.with_ymd_and_hms(local.year(),local.month(),1,0,0,0).single()?;
 Some(((first-Duration::days(1)).format("%Y-%m").to_string(),slot))
}
impl<K:crate::credentials::KeyRepository> Ledger<K>{
 pub fn broker_auto_read(&mut self)->Result<Settings,String>{
  self.broker_month_source_identity()?;
  let raw:Option<String>=self.vault.database().read(|cn|cn.query_row("SELECT value FROM broker_auto WHERE owner=?1",params![self.owner],|row|row.get(0)).optional()).map_err(|_|"BROKER_AUTO_UNAVAILABLE")?;
  raw.map(|s|serde_json::from_str(&s).map_err(|_|"BROKER_AUTO_INVALID".into())).unwrap_or(Ok(Settings::default()))
 }
 fn broker_auto_write(&mut self,value:&Settings)->Result<(),String>{
  let json=serde_json::to_string(value).map_err(|_|"BROKER_AUTO_INVALID")?;
  self.vault.database().write(|tx|tx.execute("INSERT INTO broker_auto(owner,value) VALUES(?1,?2) ON CONFLICT(owner) DO UPDATE SET value=excluded.value",params![self.owner,json])).map_err(|_|"BROKER_AUTO_SAVE_UNKNOWN")?;Ok(())
 }
 pub fn broker_auto_save(&mut self,expected:u64,config:Config)->Result<Settings,String>{
  let old=self.broker_auto_read()?;if old.revision!=expected{return Err("BROKER_AUTO_CHANGED".into())}
  if config.credential.owner!=self.owner||!nanfeng_core::identity::valid_id(&config.credential.id)||config.credential.version==0||config.query_id.is_empty()||config.query_id.len()>64||!config.query_id.bytes().all(|b|b.is_ascii_digit())||config.account.is_empty()||config.account.len()>128||!config.account.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'){return Err("BROKER_AUTO_INVALID".into())}
  let same=old.config.as_ref().is_some_and(|c|c.account==config.account&&c.query_id==config.query_id);
  let next=Settings{revision:old.revision.checked_add(1).ok_or("BROKER_AUTO_INVALID")?,config:Some(config),last_slot:if same{old.last_slot}else{None},request:if same{old.request}else{None}};self.broker_auto_write(&next)?;Ok(next)
 }
 pub fn broker_auto_plan(&mut self,now:i64)->Result<Option<Plan>,String>{
  let mut state=self.broker_auto_read()?;let Some(config)=state.config.clone().filter(|c|c.enabled)else{return Ok(None)};
  let Some((period,slot))=due_slot(now)else{return Ok(None)};
  // A valid original from a manual or automatic run already satisfies download.
  let raw:Vec<String>=self.vault.database().read(|cn|{let mut s=cn.prepare("SELECT metadata FROM broker_month_raw WHERE owner=?1 AND account=?2 AND period=?3")?;s.query_map(params![self.owner,config.account,period],|r|r.get(0))?.collect()}).map_err(|_|"BROKER_AUTO_UNAVAILABLE")?;
  if raw.iter().any(|s|serde_json::from_str::<crate::broker_months::RawMetadata>(s).is_ok_and(|m|m.envelope_accepted&&m.query_id==config.query_id)){return Ok(None)}
  // Consult the durable jobs too: changing settings away and back must never
  // erase an unknown Send, or duplicate a manual in-flight request.
  let mut old=None;let mut cursor=None;
  loop{
   let jobs=self.broker_month_jobs_page(cursor.as_deref())?;
   for job in &jobs{
    if job.request.account!=config.account||job.request.query_id!=config.query_id||job.request.period!=period{continue}
    if matches!(job.state,State::Requesting|State::RequestUnknown|State::Quarantined|State::Cancelled){return Ok(None)}
    if old.is_none(){old=Some(job.clone())}
   }
   if jobs.len()<101{break}cursor=jobs.last().map(|job|job.request.id.clone());
  }
  if let Some(job)=&old{
   // A Reference belongs to its original credential; rotation does not silently
   // send a fresh request or use a retired secret.
   if job.request.credential!=config.credential&&matches!(job.state,State::Prepared|State::Generating|State::GetUnknown){return Ok(None)}
   if matches!(job.state,State::Requesting|State::RequestUnknown|State::Quarantined)||matches!(job.failure,Some(KnownFailure::Authentication|KnownFailure::IpRestricted|KnownFailure::InvalidQuery|KnownFailure::InvalidReference|KnownFailure::CredentialEcho|KnownFailure::InvalidResponse|KnownFailure::TooLarge|KnownFailure::RedirectRefused)){return Ok(None)}
  }
  if state.last_slot.is_some_and(|last|last>=slot)&&!old.as_ref().is_some_and(|j|j.state==State::Prepared){return Ok(None)}
  let resume=old.as_ref().is_some_and(|j|matches!(j.state,State::Generating|State::GetUnknown));
  let request=if let Some(job)=old.filter(|j|matches!(j.state,State::Prepared|State::Generating|State::GetUnknown)){job.request}else{Request{id:crate::credentials::KeyId::generate().map_err(|_|"BROKER_AUTO_UNAVAILABLE")?.to_string(),account:config.account,query_id:config.query_id,credential:config.credential,period,requested_ms:now}};
  // Persist prepared job and attempt slot before any network request.
  self.broker_month_prepare(request.clone())?;state.last_slot=Some(slot);state.request=Some(request.clone());self.broker_auto_write(&state)?;
  Ok(Some(Plan{request,resume}))
 }
}

#[cfg(test)]mod tests{
 use super::*;
 fn ms(s:&str)->i64{chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp_millis()}
 #[test]fn china_schedule_window_boundaries_and_overdue(){
  assert!(due_slot(ms("2026-10-06T09:59:59+08:00")).is_none());
  assert_eq!(due_slot(ms("2026-10-06T10:00:00+08:00")),Some(("2026-09".into(),ms("2026-10-06T10:00:00+08:00"))));
  assert_eq!(due_slot(ms("2026-10-07T09:00:00+08:00")).unwrap().1,ms("2026-10-06T22:00:00+08:00"));
  assert_eq!(due_slot(ms("2026-10-23T12:00:00+08:00")).unwrap().1,ms("2026-10-10T22:00:00+08:00"));
  assert_eq!(due_slot(ms("2027-01-06T22:00:00+08:00")).unwrap().0,"2026-12");
 }
}
