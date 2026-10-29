use super::*;
use super::super::broker_month::{LockedJournal,Operation};
use crate::broker_flex_http::{self as http,Clock,Credentials,Failure,MonthJournal,Request as HttpRequest,Response as HttpResponse};
use nanfeng_storage::{broker_credentials::{Backend,BrokerCredentialRef,Error,ScopedSecrets},broker_secret_bindings::{Command,SecretInput},broker_months as months};
use std::time::Duration;

#[path="mobile_broker_source_assertions.rs"]
mod source_assertions;
#[path="mobile_broker_system_clock_assertions.rs"]
mod system_clock_assertions;
#[test]
fn production_system_clock_month_original_ledger_contract() {
 system_clock_assertions::production_system_clock_month_original_ledger_contract();
}
#[test]
fn mobile_finance_month_trade_archive_requires_current_source_and_human_interpretation() {
 source_assertions::mobile_finance_month_trade_archive_requires_current_source_and_human_interpretation();
}
#[derive(Default)]struct Platform(Mutex<HashMap<String,Vec<u8>>>);
impl Backend for Platform{
 fn read(&self,k:&str)->Result<Zeroizing<Vec<u8>>,Error>{self.0.lock().unwrap().get(k).cloned().map(Zeroizing::new).ok_or(Error::Missing)}
 fn create(&self,k:&str,s:&[u8])->Result<(),Error>{let mut rows=self.0.lock().unwrap();if rows.contains_key(k){return Err(Error::AlreadyExists)}rows.insert(k.into(),s.into());Ok(())}
 fn delete(&self,k:&str)->Result<bool,Error>{Ok(self.0.lock().unwrap().remove(k).is_some())}
}
struct TestClock{state:Arc<Mutex<Runtime<Keys>>>}
impl Clock for TestClock{fn elapsed(&self)->Duration{Duration::ZERO}fn wait(&mut self,_:Duration){assert!(self.state.try_lock().is_ok(),"identity lock retained during backoff")}fn utc_month(&self)->String{"2026-10".into()}}
struct Wire{state:Arc<Mutex<Runtime<Keys>>>,calls:Vec<String>,interrupt_get:bool}
impl http::Transport for Wire{
 fn get(&mut self,request:HttpRequest<'_>,_:&Credentials,_:Duration)->Result<HttpResponse,Failure>{
  assert!(self.state.try_lock().is_ok(),"identity lock retained during HTTP");
  let bytes=match request{HttpRequest::Send{..}=>{self.calls.push("send".into());br#"<FlexStatementResponse><Status>Success</Status><ReferenceCode>123456789</ReferenceCode></FlexStatementResponse>"#.as_slice()},HttpRequest::Get{reference}=>{assert_eq!(reference,"123456789");self.calls.push("get".into());br#"<FlexQueryResponse queryName="SYNTHETIC M3 ONLY" type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades/><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#.as_slice()}};
  if self.interrupt_get&&matches!(self.calls.last().map(String::as_str),Some("get")){self.state.lock().unwrap().lock();}
  Ok(HttpResponse{status:200,body:Zeroizing::new(bytes.to_vec())})
 }
}
#[test]fn mobile_month_real_ledger_callbacks_release_lock_for_http_and_backoff(){
 std::thread::Builder::new().name("mobile-month-short-lock".into()).stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let mut runtime=Runtime::open(root.path().join("identity"),keys).unwrap();let mut service=Service{mismatch:false,offline:false};let access=runtime.dispatch(login(),&mut service).unwrap().access_id;let key=profile().key();let platform=Platform::default();let reference=BrokerCredentialRef{owner:profile().user_id,id:"a".repeat(32),version:1};
  runtime.broker_credentials(&key,&access,Command::Set{reference:reference.clone(),secret:SecretInput::new(Zeroizing::new("SYNTHETIC_M3_SHORT_LOCK_NOT_REAL".into())),confirmed:true},&platform,&mut service).unwrap();
  let request=months::Request{id:"b".repeat(32),account:"U_SYN_M3".into(),period:"2026-09".into(),query_id:"900001".into(),credential:reference.clone(),requested_ms:1};
  assert!(runtime.broker_month_begin(&key,"wrong-access",request.clone()).is_err());
  let source=runtime.broker_month_view(&key,&access).unwrap().source;
  assert!(matches!(runtime.broker_month_begin_bound(&key,&access,request.clone(),&"0".repeat(64),true),Err(Failure::CancelledOrStale)));
  assert!(matches!(runtime.broker_month_begin_bound(&key,&access,request.clone(),&source,false),Err(Failure::CancelledOrStale)),"resume/cancel must not prepare an absent job");
  assert!(runtime.broker_month_view(&key,&access).unwrap().jobs.is_empty(),"rejected source or absent resume must leave original journal empty");
  let lease=runtime.broker_month_begin_bound(&key,&access,request.clone(),&source,true).unwrap_or_else(|_|panic!("authorized native monthly request must use original Ledger journal"));
  let state=Arc::new(Mutex::new(runtime));let callback_state=state.clone();let mut journal=LockedJournal::new(|op:Operation<'_>|callback_state.lock().unwrap().broker_month_callback(&lease,op));
  let live_state=state.clone();let mut wire=Wire{state:state.clone(),calls:vec![],interrupt_get:false};let secrets=ScopedSecrets::new(reference.owner.clone(),&platform).unwrap();
  let raw=http::single_month_journal(&mut wire,&mut TestClock{state:state.clone()},Credentials::from_broker_store(&secrets,reference.clone()).unwrap(),"900001","2026-09","U_SYN_M3",||live_state.lock().unwrap().broker_month_callback(&lease,Operation::Load).is_ok(),&mut journal).unwrap_or_else(|_|panic!("authorized monthly download did not complete journal"));
  assert!(raw.inspection.is_ok());assert_eq!(wire.calls,vec!["send","get"]);let job=journal.load().unwrap();assert_eq!(job.state,months::State::Downloaded);assert_eq!(job.reference.as_deref(),Some("123456789"));
  let next=months::Request{id:"c".repeat(32),..request};let interrupted=state.lock().unwrap().broker_month_begin_bound(&key,&access,next.clone(),&source,true).unwrap();
  let mut journal2=LockedJournal::new(|op:Operation<'_>|state.lock().unwrap().broker_month_callback(&interrupted,op));let mut cancelled_wire=Wire{state:state.clone(),calls:vec![],interrupt_get:true};
  assert!(matches!(http::single_month_journal(&mut cancelled_wire,&mut TestClock{state:state.clone()},Credentials::from_broker_store(&secrets,reference.clone()).unwrap(),"900001","2026-09","U_SYN_M3",||state.lock().unwrap().broker_month_callback(&interrupted,Operation::Load).is_ok(),&mut journal2),Err(Failure::CancelledOrStale)));
  let reopened_access=state.lock().unwrap().dispatch(Request::Offline{key:key.clone()},&mut service).unwrap().access_id;
  let reopened_source=state.lock().unwrap().broker_month_view(&key,&reopened_access).unwrap().source;assert_ne!(reopened_source,source,"lock/reopen must invalidate old status source stamp");
  {
   let mut runtime=state.lock().unwrap();let before=runtime.broker_month_view(&key,&reopened_access).unwrap().jobs;
   assert!(matches!(runtime.broker_month_begin_bound(&key,&reopened_access,next.clone(),&source,false),Err(Failure::CancelledOrStale)));
   let changed=months::Request{account:"U_OTHER_SYNTHETIC".into(),..next.clone()};
   assert!(matches!(runtime.broker_month_begin_bound(&key,&reopened_access,changed,&reopened_source,false),Err(Failure::CancelledOrStale)),"same id cannot resume a different original request");
   assert_eq!(runtime.broker_month_view(&key,&reopened_access).unwrap().jobs,before,"rejected resume must not rewrite original jobs");
  }
  let resumed=state.lock().unwrap().broker_month_begin_bound(&key,&reopened_access,next,&reopened_source,false).unwrap();let mut journal3=LockedJournal::new(|op:Operation<'_>|state.lock().unwrap().broker_month_callback(&resumed,op));
  let persisted=journal3.load().unwrap();assert_eq!(persisted.state,months::State::Generating);assert_eq!(persisted.reference.as_deref(),Some("123456789"));assert!(persisted.raw_id.is_none());
  let mut resume_wire=Wire{state:state.clone(),calls:vec![],interrupt_get:false};let resumed_raw=http::single_month_journal(&mut resume_wire,&mut TestClock{state:state.clone()},Credentials::from_broker_store(&secrets,reference.clone()).unwrap(),"900001","2026-09","U_SYN_M3",||state.lock().unwrap().broker_month_callback(&resumed,Operation::Load).is_ok(),&mut journal3).unwrap_or_else(|_|panic!("known Reference should resume without Send"));assert!(resumed_raw.inspection.is_ok());assert_eq!(resume_wire.calls,vec!["get"]);
  state.lock().unwrap().broker_credentials(&key,&reopened_access,Command::Delete{reference,confirmed:true},&platform,&mut service).unwrap();assert!(journal3.load().is_err());
  let mut locked=state.lock().unwrap();locked.lock();assert!(locked.broker_month_callback(&lease,Operation::Archive(&raw.raw)).is_err());
 }).unwrap().join().unwrap();
}
