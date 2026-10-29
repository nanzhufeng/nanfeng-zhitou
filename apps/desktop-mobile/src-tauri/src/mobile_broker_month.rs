//! Foreground monthly journal: authority is rechecked inside each short callback.
use super::*;
use crate::broker_flex_http::{Failure,MonthJournal};
use nanfeng_storage::{broker_months as months,broker_credentials::BrokerCredentialRef};
pub(crate) struct Lease {key:String,access:String,source:String,reference:BrokerCredentialRef,id:String,generation:String,epoch:u64}
pub(crate) enum Operation<'a>{Load,Start,Reference(&'a str),Archive(&'a [u8]),Unknown,Failed(months::KnownFailure),Cancel}
impl Lease{pub(crate) fn reference(&self)->&BrokerCredentialRef{&self.reference}pub(crate) fn id(&self)->&str{&self.id}}
#[derive(serde::Serialize)]
pub(crate) struct View{pub source:String,pub jobs:Vec<months::Job>,pub raw:Vec<months::RawMetadata>,pub has_more:bool}
pub(crate) enum ResultValue {Job(months::Job),Done}
pub(crate) struct LockedJournal<F>{pub callback:F}
impl<F> LockedJournal<F> where F:for<'a> FnMut(Operation<'a>)->Result<ResultValue,Failure>{pub(crate) fn new(callback:F)->Self{Self{callback}}}
impl<F> MonthJournal for LockedJournal<F> where F:for<'a> FnMut(Operation<'a>)->Result<ResultValue,Failure>{
 fn load(&mut self)->Result<months::Job,Failure>{match (self.callback)(Operation::Load)?{ResultValue::Job(job)=>Ok(job),_=>Err(Failure::JournalUnknown)}}
 fn start_send(&mut self)->Result<(),Failure>{(self.callback)(Operation::Start).map(|_|())}
 fn save_reference(&mut self,r:&str)->Result<(),Failure>{(self.callback)(Operation::Reference(r)).map(|_|())}
 fn archive(&mut self,raw:&[u8])->Result<(),Failure>{(self.callback)(Operation::Archive(raw)).map(|_|())}
 fn unknown(&mut self)->Result<(),Failure>{(self.callback)(Operation::Unknown).map(|_|())}
 fn failed(&mut self,f:months::KnownFailure)->Result<(),Failure>{(self.callback)(Operation::Failed(f)).map(|_|())}
}
impl<K:KeyRepository> Runtime<K>{
 pub(crate) fn broker_auto_settings(&mut self,key:&str,access:&str,save:Option<(u64,nanfeng_storage::broker_auto::Config)>)->Result<nanfeng_storage::broker_auto::Settings,Failure>{
  let view=self.broker_month_view(key,access)?;
  if let Some((revision,config))=save{
   if config.enabled{
    self.broker_month_authority(key,access,&config.credential)?;
    // Enabling requires a previously downloaded, parseable statement using this
    // exact account/query/credential. The UI separately asks for reconciliation.
    let raw=view.raw.iter().find(|raw|raw.account==config.account&&raw.query_id==config.query_id&&raw.envelope_accepted&&view.jobs.iter().any(|job|job.raw_id.as_deref()==Some(raw.id.as_str())&&job.request.credential==config.credential)).ok_or(Failure::Configuration)?;
    self.finance.as_mut().ok_or(Failure::JournalUnknown)?.broker_month_statement_read(&raw.id).map_err(|_|Failure::Configuration)?;
   }
   let result=self.finance.as_mut().ok_or(Failure::JournalUnknown)?.broker_auto_save(revision,config).map_err(|_|Failure::Configuration)?;
   // Disable/reconfigure invalidates an in-flight download before archive writes.
   self.broker_epoch=self.broker_epoch.wrapping_add(1);Ok(result)
  }else{self.finance.as_mut().ok_or(Failure::JournalUnknown)?.broker_auto_read().map_err(|_|Failure::JournalUnknown)}
 }
 pub(crate) fn broker_auto_plan(&mut self,now:i64)->Result<Option<(String,String,String,nanfeng_storage::broker_auto::Plan)>,Failure>{
  let key=self.key.clone().ok_or(Failure::CancelledOrStale)?;let access=self.access_id.clone();
  let settings=self.broker_auto_settings(&key,&access,None)?;
  let Some(config)=settings.config.filter(|c|c.enabled)else{return Ok(None)};
  self.broker_month_authority(&key,&access,&config.credential)?;
  let source=self.broker_month_stamp()?;
  Ok(self.finance.as_mut().ok_or(Failure::JournalUnknown)?.broker_auto_plan(now).map_err(|_|Failure::JournalUnknown)?.map(|plan|(key,access,source,plan)))
 }
 fn broker_month_stamp(&self)->Result<String,Failure>{use sha2::{Digest,Sha256};let source=self.finance.as_ref().ok_or(Failure::JournalUnknown)?.broker_month_source_identity().map_err(|_|Failure::CancelledOrStale)?;Ok(format!("{:x}",Sha256::digest(format!("broker-month-source-v1\0{source}\0{}\0{}",self.broker_generation,self.broker_epoch).as_bytes())))}
 pub(crate) fn broker_month_view(&mut self,key:&str,access:&str)->Result<View,Failure>{
  self.broker_month_page(key,access,None,None)
 }
 pub(crate) fn broker_month_history(&mut self,key:&str,access:&str,cursor:&str,source:&str)->Result<View,Failure>{
  self.broker_month_page(key,access,Some(cursor),Some(source))
 }
 fn broker_month_page(&mut self,key:&str,access:&str,cursor:Option<&str>,expected:Option<&str>)->Result<View,Failure>{
  self.require_local_grant(key).map_err(|_|Failure::CancelledOrStale)?;
  if self.key.as_deref()!=Some(key)||access.is_empty()||self.access_id!=access||self.finance_workspace.is_some()||!matches!(self.mode.as_str(),"online"|"offline"){return Err(Failure::CancelledOrStale)}
  let grant=self.cache.offline(key).map_err(|_|Failure::CancelledOrStale)?;
  if self.finance.is_none(){self.finance=Some(Ledger::open_identity(&self.finance_root,self.keys.clone(),&grant).map_err(|_|Failure::JournalUnknown)?);}
  let source=self.broker_month_stamp()?;
  if expected.is_some_and(|value|value!=source){return Err(Failure::CancelledOrStale)}
  let ledger=self.finance.as_mut().ok_or(Failure::JournalUnknown)?;ledger.broker_month_source_identity().map_err(|_|Failure::CancelledOrStale)?;
  let mut jobs=ledger.broker_month_jobs_page(cursor).map_err(|error|if error=="BROKER_MONTH_CURSOR_INVALID"{Failure::InvalidCursor}else{Failure::JournalUnknown})?;let has_more=jobs.len()>100;jobs.truncate(100);
  let mut raw=Vec::new();for job in &jobs{if let Some(id)=&job.raw_id{if !raw.iter().any(|r:&months::RawMetadata|r.id==*id){raw.push(ledger.broker_month_metadata(id).map_err(|_|Failure::JournalUnknown)?.ok_or(Failure::JournalUnknown)?);}}}
  if self.broker_month_stamp()?!=source{return Err(Failure::CancelledOrStale)}
  Ok(View{source,jobs,raw,has_more})
 }
 fn broker_month_authority(&mut self,key:&str,access:&str,reference:&BrokerCredentialRef)->Result<(),Failure>{
  self.require_local_grant(key).map_err(|_|Failure::CancelledOrStale)?;
  if self.key.as_deref()!=Some(key)||self.access_id.is_empty()||self.access_id!=access||!matches!(self.mode.as_str(),"online"|"offline")||self.finance_workspace.is_some(){return Err(Failure::CancelledOrStale)}
  let grant=self.cache.offline(key).map_err(|_|Failure::CancelledOrStale)?;
  let workspace=self.workspace.as_mut().ok_or(Failure::CancelledOrStale)?;
  if workspace.profile().key()!=key||workspace.profile().user_id!=reference.owner{return Err(Failure::CancelledOrStale)}
  let bindings=workspace.read_broker_bindings().map_err(|_|Failure::Credential)?;
  if !bindings.references.iter().any(|b|b.reference==*reference&&b.state==nanfeng_storage::broker_secret_bindings::State::Stored){return Err(Failure::Credential)}
  if self.finance.is_none(){self.finance=Some(Ledger::open_identity(&self.finance_root,self.keys.clone(),&grant).map_err(|_|Failure::JournalUnknown)?);}
  self.finance.as_ref().ok_or(Failure::JournalUnknown)?.broker_month_source_identity().map_err(|_|Failure::CancelledOrStale)?;
  Ok(())
 }
 pub(crate) fn broker_month_begin(&mut self,key:&str,access:&str,request:months::Request)->Result<Lease,Failure>{
  self.broker_month_authority(key,access,&request.credential)?;
  let ledger=self.finance.as_mut().ok_or(Failure::JournalUnknown)?;let source=ledger.broker_month_source_identity().map_err(|_|Failure::CancelledOrStale)?;
  let job=ledger.broker_month_prepare(request).map_err(|_|Failure::JournalUnknown)?;
  Ok(Lease{key:key.into(),access:access.into(),source,reference:job.request.credential,id:job.request.id,generation:self.broker_generation.clone(),epoch:self.broker_epoch})
 }
 pub(crate) fn broker_month_begin_bound(&mut self,key:&str,access:&str,request:months::Request,source:&str,create:bool)->Result<Lease,Failure>{
  self.broker_month_authority(key,access,&request.credential)?;
  if self.broker_month_stamp()?!=source{return Err(Failure::CancelledOrStale)}
  if !create{let job=self.finance.as_mut().ok_or(Failure::JournalUnknown)?.broker_month_load(&request.id).map_err(|_|Failure::JournalUnknown)?.ok_or(Failure::CancelledOrStale)?;if job.request!=request{return Err(Failure::CancelledOrStale)}}
  self.broker_month_begin(key,access,request)
 }
 pub(crate) fn broker_month_callback(&mut self,lease:&Lease,operation:Operation<'_>)->Result<ResultValue,Failure>{
  if self.broker_generation!=lease.generation||self.broker_epoch!=lease.epoch{return Err(Failure::CancelledOrStale)}
  self.broker_month_authority(&lease.key,&lease.access,&lease.reference)?;
  let ledger=self.finance.as_mut().ok_or(Failure::JournalUnknown)?;
  if ledger.broker_month_source_identity().map_err(|_|Failure::CancelledOrStale)?!=lease.source{return Err(Failure::CancelledOrStale)}
  let job=ledger.broker_month_load(&lease.id).map_err(|_|Failure::JournalUnknown)?.ok_or(Failure::JournalUnknown)?;
  if job.request.credential!=lease.reference||matches!(job.state,months::State::Cancelled|months::State::Failed){return Err(Failure::CancelledOrStale)}
  let written=match operation{
   Operation::Load=>return Ok(ResultValue::Job(job)),
   Operation::Start=>ledger.broker_month_start_send(&lease.id).map(|_|()),
   Operation::Reference(r)=>ledger.broker_month_save_reference(&lease.id,r).map(|_|()),
   Operation::Archive(raw)=>ledger.broker_month_archive(&lease.id,raw,chrono::Utc::now().timestamp_millis()).map(|_|()),
   Operation::Unknown=>if matches!(job.state,months::State::Requesting|months::State::Generating){ledger.broker_month_unknown(&lease.id).map(|_|())}else{Ok(())},
   Operation::Failed(f)=>ledger.broker_month_fail_known(&lease.id,f).map(|_|()),
   Operation::Cancel=>ledger.broker_month_cancel(&lease.id).map(|_|()),
  };written.map_err(|_|Failure::JournalUnknown)?;Ok(ResultValue::Done)
 }
}
