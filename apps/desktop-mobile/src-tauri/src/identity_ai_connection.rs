//! A separate diagnostic boundary. It never creates financial tasks or candidates.
use super::*;
use nanfeng_storage::{ai_service_settings::{ConnectionReceipt,ConnectionStatus,Service,session_hash},provider_credentials::{ProviderKeyRepository,WindowsProviderKeyStore}};
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestRequest { pub revision:u64, pub service:Service, pub confirmed:bool, #[serde(default)] pub retry_ack:bool }
#[derive(serde::Serialize)]
pub struct View { pub receipt:ConnectionReceipt, pub current_session:bool }
fn clock()->Result<i64,String> {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"AI_CONNECTION_CLOCK".to_owned())?
        .as_millis().try_into().map_err(|_|"AI_CONNECTION_CLOCK".into())
}
fn authorized<'a,K:KeyRepository>(runtime:&'a mut Runtime<K>,key:String,access_id:String,write:bool) -> Result<&'a mut PrivateWorkspace<K>,String> {
    runtime.act(Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::AiView)})?;
    if runtime.finance_workspace.is_some() {return Err("AI_CONNECTION_READONLY".into())}
    let workspace=runtime.workspace.as_mut().ok_or("NOT_SIGNED_IN")?;
    if write && !workspace.read_preferences()?.ai_execution_enabled {return Err("AI_CONNECTION_DISABLED".into())}
    Ok(workspace)
}
pub(super) fn run<K:KeyRepository>(state:&Mutex<Option<Runtime<K>>>,key:String,lease:String,test:Option<TestRequest>,
    keys:&impl ProviderKeyRepository,transport:impl FnOnce(&ConnectionReceipt,Zeroizing<String>)->crate::ai_provider_http::Receipt) -> Result<Vec<View>,String> {
    let Some(test)=test else {
        let mut guard=state.lock().map_err(|_|"AI_CONNECTION_UNAVAILABLE")?;
        let workspace=authorized(guard.as_mut().ok_or("NOT_SIGNED_IN")?,key,lease.clone(),false)?;
        return Ok(workspace.read_ai_connection_receipts()?.into_iter().map(|receipt|View {current_session:receipt.session_hash==session_hash(&lease),receipt}).collect())
    };
    if !test.confirmed {return Err("AI_CONNECTION_NOT_AUTHORIZED".into())}
    let (pending,secret,preferences_revision)={
        let mut guard=state.lock().map_err(|_|"AI_CONNECTION_UNAVAILABLE")?;
        let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
        if runtime.ai_connection_pending.as_ref().is_some_and(|(session,_)|session==&lease) {return Err("AI_CONNECTION_BUSY".into())}
        let workspace=authorized(runtime,key.clone(),lease.clone(),true)?;
        let settings=workspace.read_ai_service_settings()?;
        let preferences_revision=workspace.read_preferences()?.revision;
        if settings.revision!=test.revision || !settings.services.contains(&test.service)
            || !crate::ai_provider_http::valid_binding(&test.service.provider) {return Err("AI_CONNECTION_STALE".into())}
        if workspace.latest_ai_connection(&test.service)?.is_some_and(|old|old.service==test.service&&matches!(old.status,ConnectionStatus::ResultUnknown|ConnectionStatus::TimeoutUnknown))
            && !test.retry_ack {return Err("AI_CONNECTION_RETRY_ACK_REQUIRED".into())}
        let secret=keys.load(&test.service.credential).map_err(|_|"AI_CONNECTION_CREDENTIAL_UNREADABLE")?;
        let pending=ConnectionReceipt {version:1,settings_revision:test.revision,service:test.service,
            session_hash:session_hash(&lease),attempt_id:uuid::Uuid::new_v4().simple().to_string(),started_ms:clock()?,elapsed_ms:0,
            status:ConnectionStatus::ResultUnknown,actual_model:None,
            usage:nanfeng_core::ai_workflow::Usage {input_tokens:None,output_tokens:None,cache_tokens:None,kind:nanfeng_core::ai_workflow::UsageKind::Unknown},cost:nanfeng_core::ai_workflow::CostStatus::Unknown};
        workspace.begin_ai_connection(&pending)?; // Durable before any possibly chargeable I/O.
        runtime.ai_connection_pending=Some((lease.clone(),pending.attempt_id.clone()));
        (pending,secret,preferences_revision)
    };
    let started=std::time::Instant::now();let response=transport(&pending,secret);
    let mut guard=state.lock().map_err(|_|"AI_CONNECTION_RESULT_UNRECORDED")?;
    let runtime=guard.as_mut().ok_or("AI_CONNECTION_RESULT_UNRECORDED")?;
    if runtime.ai_connection_pending.as_ref()==Some(&(lease.clone(),pending.attempt_id.clone())) {runtime.ai_connection_pending=None;}
    let workspace=authorized(runtime,key,lease.clone(),true).map_err(|_|"AI_CONNECTION_SESSION_CHANGED")?;
    if workspace.read_preferences()?.revision!=preferences_revision {return Err("AI_CONNECTION_PREFERENCES_CHANGED".into())}
    drop(keys.load(&pending.service.credential).map_err(|_|"AI_CONNECTION_CREDENTIAL_UNREADABLE")?);
    let mut finished=pending.clone();finished.elapsed_ms=started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
    use crate::ai_provider_http::Status;
    finished.status=match response.status {
        Status::Candidate=>ConnectionStatus::ResponseVerified,Status::InvalidConfiguration=>ConnectionStatus::NotSent,
        Status::Authentication=>ConnectionStatus::Authentication,Status::RateLimited=>ConnectionStatus::RateLimited,
        Status::Balance=>ConnectionStatus::Balance,Status::TimeoutUnknown=>ConnectionStatus::TimeoutUnknown,
        Status::ProviderFailure=>ConnectionStatus::ProviderFailure,Status::RedirectRefused=>ConnectionStatus::RedirectRefused,
        Status::ResultUnknown=>ConnectionStatus::ResultUnknown,Status::InvalidOutput=>ConnectionStatus::InvalidOutput,
        Status::ModelMismatch=>ConnectionStatus::ModelMismatch,Status::ModelIdMissing=>ConnectionStatus::ModelIdMissing,
        Status::ResponseTooLarge=>ConnectionStatus::ResponseTooLarge,
    };
    if finished.status==ConnectionStatus::ResponseVerified {finished.actual_model=finished.service.provider.model_id.clone();}
    finished.usage=response.usage;
    workspace.finish_ai_connection(&pending,&finished)?;
    Ok(workspace.read_ai_connection_receipts()?.into_iter().map(|receipt|View {current_session:receipt.session_hash==session_hash(&lease),receipt}).collect())
}
pub(super) fn execute(receipt:&ConnectionReceipt,key:Zeroizing<String>)->crate::ai_provider_http::Receipt {
    crate::ai_provider_http::execute_connection_once(receipt.service.provider.endpoint.clone().unwrap_or_default(),
        receipt.service.provider.model_id.clone().unwrap_or_default(),receipt.attempt_id.clone(),key)
}
pub(super) async fn command(state:IdentityState,key:String,access_id:String,test:Option<TestRequest>)->Result<Vec<View>,String> {
    tauri::async_runtime::spawn_blocking(move || std::thread::scope(|scope| {
        std::thread::Builder::new().name("identity-ai-connection".into()).stack_size(8*1024*1024)
            .spawn_scoped(scope,move || run(&state.0,key,access_id,test,&WindowsProviderKeyStore::new()?,execute))
            .map_err(|_|"AI_CONNECTION_WORKER".to_owned())?.join().map_err(|_|"AI_CONNECTION_RESULT_UNRECORDED".to_owned())?
    })).await.map_err(|_|"AI_CONNECTION_RESULT_UNRECORDED".to_owned())?
}
