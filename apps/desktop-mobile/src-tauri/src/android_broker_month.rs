//! Native monthly foreground command. No Runtime borrow crosses provider I/O.
use super::*;
use crate::{broker_flex_http as http,mobile_identity::broker_month::{Lease,LockedJournal,Operation,ResultValue,View}};
use nanfeng_storage::{broker_months as months,broker_credentials::ScopedSecrets};
use std::{collections::HashSet,time::{Duration,Instant}};
use base64::Engine;

#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Command {AutoStatus,AutoSave{revision:u64,config:nanfeng_storage::broker_auto::Config,confirmed:bool},Status,History{cursor:String,source:String},Download{request:months::Request,source:String,confirmed:bool},Resume{request:months::Request,source:String,confirmed:bool},Cancel{request:months::Request,source:String,confirmed:bool}}
#[derive(Serialize)]
pub struct Reply{view:View,status:String,#[serde(skip_serializing_if="Option::is_none")]auto:Option<nanfeng_storage::broker_auto::Settings>}
fn failure(value:http::Failure)->String{format!("BROKER_MONTH_{value:?}")}
fn callback(state:&IdentityState,keys:&AndroidKeyStore,epoch:u64,lease:&Lease,operation:Operation<'_>)->Result<ResultValue,http::Failure>{
 if state.invalidated.load(Ordering::SeqCst)!=epoch||keys.verify_asset_lease().is_err(){return Err(http::Failure::CancelledOrStale)}
 let result={let mut guard=state.session.lock().map_err(|_|http::Failure::CancelledOrStale)?;
  if guard.generation!=keys.asset_generation(){return Err(http::Failure::CancelledOrStale)}
  guard.runtime.as_mut().ok_or(http::Failure::CancelledOrStale)?.broker_month_callback(lease,operation)};
 if state.invalidated.load(Ordering::SeqCst)!=epoch||keys.verify_asset_lease().is_err(){return Err(http::Failure::CancelledOrStale)}result
}
struct Official{handle:PluginHandle<tauri::Wry>,generation:String,run_id:String}
#[derive(Deserialize)]#[serde(rename_all="camelCase")]struct HttpReply{status:u16,body_base64:String}
impl http::Transport for Official{
 fn get(&mut self,request:http::Request<'_>,credential:&http::Credentials,remaining:Duration)->Result<http::Response,http::Failure>{
  if remaining.is_zero(){return Err(http::Failure::TimeoutUnknown)}
  static PACING:OnceLock<Mutex<http::Pacer>>=OnceLock::new();PACING.get_or_init(Default::default).lock().map_err(|_|http::Failure::Unavailable)?.allow(&credential.secret,Instant::now())?;
  let mut args=json!({"token":credential.secret.as_str(),"generation":self.generation,"runId":self.run_id,"remainingMs":remaining.as_millis().min(30000) as u64});
  match request{http::Request::Send{query,from,to}=>{args["kind"]=json!("send");args["query"]=json!(query);args["from"]=json!(from);args["to"]=json!(to);},http::Request::Get{reference}=>{args["kind"]=json!("get");args["reference"]=json!(reference);}}
  let reply:HttpReply=self.handle.run_mobile_plugin("brokerMonthGet",args).map_err(|error|{let name=error.to_string();if name.contains("BROKER_TOO_LARGE"){http::Failure::TooLarge}else if name.contains("BROKER_CANCELLED"){http::Failure::CancelledOrStale}else{http::Failure::NetworkUnknown}})?;
  if reply.body_base64.len()>2_796_208{return Err(http::Failure::TooLarge)}
  let raw=base64::engine::general_purpose::STANDARD.decode(&reply.body_base64).map_err(|_|http::Failure::InvalidResponse)?;if raw.len()>2*1024*1024{return Err(http::Failure::TooLarge)}
  Ok(http::Response{status:reply.status,body:zeroize::Zeroizing::new(raw)})
 }
}
static RUNS:OnceLock<Mutex<HashSet<String>>>=OnceLock::new();
struct Run(String);
impl Run{fn acquire(id:String)->Result<Self,String>{let mut runs=RUNS.get_or_init(Default::default).lock().map_err(|_|"BROKER_BUSY")?;if runs.len()>=8||!runs.insert(id.clone()){return Err("BROKER_BUSY".into())}Ok(Self(id))}}
impl Drop for Run{fn drop(&mut self){if let Ok(mut runs)=RUNS.get_or_init(Default::default).lock(){runs.remove(&self.0);}}}
#[tauri::command]
pub async fn identity_broker_month(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,key:String,access_id:String,command:Command)->Result<Reply,String>{
 run_month(app,state.inner().clone(),key,access_id,command).await
}
async fn run_month(app:tauri::AppHandle,state:IdentityState,key:String,access_id:String,command:Command)->Result<Reply,String>{
 if matches!(&command,Command::AutoStatus|Command::AutoSave{..}){
  return local_ai(app,state,move|runtime,_,_|{
   let save=match command{Command::AutoSave{revision,config,confirmed}=>{if !confirmed{return Err("BROKER_AUTO_CONFIRMATION_REQUIRED".into())}Some((revision,config))},_=>None};
   let auto=runtime.broker_auto_settings(&key,&access_id,save).map_err(failure)?;
   let view=runtime.broker_month_view(&key,&access_id).map_err(failure)?;
   Ok(Reply{view,status:"auto_settings".into(),auto:Some(auto)})
  }).await;
 }
 if matches!(&command,Command::Status){return local_ai(app,state.clone(),move|runtime,_,_|runtime.broker_month_view(&key,&access_id).map_err(failure)).await.map(|view|Reply{view,status:"read".into(),auto:None});}
 if let Command::History{cursor,source}=command{return local_ai(app,state.clone(),move|runtime,_,_|runtime.broker_month_history(&key,&access_id,&cursor,&source).map_err(failure)).await.map(|view|Reply{view,status:"read".into(),auto:None});}
 let (request,source,confirmed,cancel,resume)=match command{Command::Download{request,source,confirmed}=>(request,source,confirmed,false,false),Command::Resume{request,source,confirmed}=>(request,source,confirmed,false,true),Command::Cancel{request,source,confirmed}=>(request,source,confirmed,true,false),Command::Status|Command::History{..}|Command::AutoStatus|Command::AutoSave{..}=>unreachable!()};
 if !confirmed{return Err("BROKER_MONTH_CONFIRMATION_REQUIRED".into())}
 let shared=state.clone();let epoch=shared.invalidated.load(Ordering::SeqCst);let request_copy=request.clone();let key_copy=key.clone();let access_copy=access_id.clone();
 let lease=local_ai(app.clone(),shared.clone(),move|runtime,_,_|runtime.broker_month_begin_bound(&key_copy,&access_copy,request_copy,&source,!cancel&&!resume).map_err(failure)).await?;
 let handle=app.state::<TransportHandle>().0.clone();let run_id=format!("{key}:{}",lease.id());
 let reply=tauri::async_runtime::spawn_blocking(move||std::thread::scope(|scope|{
  std::thread::Builder::new().name("mobile-broker-month".into()).stack_size(8*1024*1024).spawn_scoped(scope,move||->Result<Reply,String>{
   let keys=AndroidKeyStore::new(&app).map_err(|_|"ASSET_ACCESS_CHANGED".to_owned())?;
   if cancel{callback(&shared,&keys,epoch,&lease,Operation::Cancel).map_err(failure)?;let _=handle.run_mobile_plugin::<Value>("brokerMonthCancel",json!({"runId":run_id}));}
   else {
    let _run=Run::acquire(run_id.clone())?;
    let job=match callback(&shared,&keys,epoch,&lease,Operation::Load).map_err(failure)?{ResultValue::Job(job)=>job,_=>return Err("BROKER_MONTH_UNAVAILABLE".into())};
    if resume&&!matches!(job.state,months::State::Generating|months::State::GetUnknown){return Err("BROKER_MONTH_KNOWN_REFERENCE_REQUIRED".into())}
    let secrets=ScopedSecrets::new(lease.reference().owner.clone(),&keys).map_err(|_|"BROKER_CREDENTIAL".to_owned())?;
    let credential=http::Credentials::from_broker_store(&secrets,lease.reference().clone()).map_err(failure)?;
    callback(&shared,&keys,epoch,&lease,Operation::Load).map_err(failure)?;
    let mut journal=LockedJournal::new(|operation:Operation<'_>|callback(&shared,&keys,epoch,&lease,operation));
    let mut transport=Official{handle:handle.clone(),generation:keys.asset_generation(),run_id:run_id.clone()};
    let outcome=http::single_month_journal(&mut transport,&mut http::SystemClock::new(),credential,&request.query_id,&request.period,&request.account,||callback(&shared,&keys,epoch,&lease,Operation::Load).is_ok(),&mut journal);
    let _=handle.run_mobile_plugin::<Value>("brokerMonthRelease",json!({"runId":run_id}));
    let status=match outcome{Ok(_)=>"downloaded_or_quarantined".into(),Err(error)=>failure(error)};
    let view={let mut guard=shared.session.lock().map_err(|_|"IDENTITY_UNAVAILABLE")?;guard.runtime.as_mut().ok_or("NOT_SIGNED_IN")?.broker_month_view(&key,&access_id).map_err(failure)?};
    if shared.invalidated.load(Ordering::SeqCst)!=epoch||keys.verify_asset_lease().is_err(){return Err("ASSET_ACCESS_CHANGED".into())}return Ok(Reply{view,status,auto:None});
   }
   let view={let mut guard=shared.session.lock().map_err(|_|"IDENTITY_UNAVAILABLE")?;guard.runtime.as_mut().ok_or("NOT_SIGNED_IN")?.broker_month_view(&key,&access_id).map_err(failure)?};
   if shared.invalidated.load(Ordering::SeqCst)!=epoch||keys.verify_asset_lease().is_err(){return Err("ASSET_ACCESS_CHANGED".into())}
   Ok(Reply{view,status:"cancelled".into(),auto:None})
  }).map_err(|_|"BROKER_MONTH_WORKER_UNAVAILABLE".to_owned())?.join().map_err(|_|"BROKER_MONTH_RESULT_UNKNOWN".to_owned())?
 })).await.map_err(|_|"BROKER_MONTH_RESULT_UNKNOWN")??;
 Ok(reply)
}

/// Runs only while the original authenticated vault and asset lease remain usable.
/// Locked/process-stopped apps defer to the next unlock; no lock bypass or precise
/// Android background execution claim. The durable slot is checked once a minute.
pub(super) fn start_auto(state:&IdentityState,app:tauri::AppHandle)->Result<(),String>{
 let shared=state.clone();
 std::thread::Builder::new().name("mobile-broker-auto".into()).stack_size(8*1024*1024).spawn(move||loop{
  std::thread::sleep(Duration::from_secs(60));
  let Ok(keys)=AndroidKeyStore::new(&app)else{continue};
  if keys.verify_asset_lease().is_err(){continue}
  let epoch=shared.invalidated.load(Ordering::SeqCst);
  let plan={let Ok(mut guard)=shared.session.try_lock()else{continue};
   if guard.generation!=keys.asset_generation()||shared.invalidated.load(Ordering::SeqCst)!=epoch{continue}
   guard.runtime.as_mut().and_then(|runtime|runtime.broker_auto_plan(chrono::Utc::now().timestamp_millis()).ok().flatten())};
  let Some((key,access,source,plan))=plan else{continue};
  if shared.invalidated.load(Ordering::SeqCst)!=epoch||keys.verify_asset_lease().is_err(){continue}
  let command=if plan.resume{Command::Resume{request:plan.request,source,confirmed:true}}else{Command::Download{request:plan.request,source,confirmed:true}};
  let _=tauri::async_runtime::block_on(run_month(app.clone(),shared.clone(),key,access,command));
 }).map(|_|()).map_err(|_|"BROKER_AUTO_SCHEDULER_UNAVAILABLE".into())
}
