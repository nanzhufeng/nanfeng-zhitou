//! Identity lock is held only for durable begin and safe finish, never during provider I/O.
use super::*;
use nanfeng_storage::{ai_provider_workflow::{AuthorizedSend,ProviderOutcome},
    provider_credentials::{ProviderKeyRepository,WindowsProviderKeyStore}};

fn now() -> Result<i64,String> {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_err(|_|"系统时间无效".into()).and_then(|t| t.as_millis().try_into().map_err(|_|"系统时间超限".into()))
}
pub(super) fn service_settings<K:KeyRepository>(state:&Mutex<Option<Runtime<K>>>,key:String,access_id:String,
    save:Option<nanfeng_storage::ai_service_settings::Settings>,
    keys:&impl ProviderKeyRepository) -> Result<nanfeng_storage::ai_service_settings::Settings,String> {
    let mut guard=state.lock().map_err(|_|"身份服务需要重启")?;
    let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
    runtime.act(Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::AiView)})?;
    if runtime.finance_workspace.is_some() {return Err("恢复审阅工作区不能读取或变更当前服务设置".into())}
    let workspace=runtime.workspace.as_mut().ok_or("NOT_SIGNED_IN")?;
    if let Some(save)=save {
        if !workspace.read_preferences()?.ai_execution_enabled {return Err("AI已关闭，未保存服务设置".into())}
        let saved = workspace.save_ai_service_settings_checked(save.revision, save.services, |service| {
            if !crate::ai_provider_http::valid_binding(&service.provider) { return Err("AI_SETTINGS_INVALID".into()); }
            keys.load(&service.credential).map(drop)
                .map_err(|_| "AI凭据不可读取，服务设置未保存".into())
        })?;
        runtime.ai_pending=None;runtime.ai_send_pending=None;
        Ok(saved)
    } else {workspace.read_ai_service_settings()}
}
pub(super) fn reveal_key<K:KeyRepository>(
    state:&Mutex<Option<Runtime<K>>>,key:String,access_id:String,revision:u64,
    reference:&nanfeng_core::ai_workflow::ProviderCredentialRef,keys:&impl ProviderKeyRepository,
)->Result<Zeroizing<String>,String>{
    let mut guard=state.lock().map_err(|_|"身份服务需要重启")?;
    let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
    runtime.act(Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::AiView)})?;
    if runtime.finance_workspace.is_some(){return Err("AI_READONLY_WORKSPACE".into())}
    runtime.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.reveal_saved_provider_key(revision,reference,keys)
}
// Dedicated secret channel: no Debug/Serialize/request preview/diagnostic payload.
pub(super) fn save_key<K:KeyRepository>(state:&Mutex<Option<Runtime<K>>>,key:String,access_id:String,
    provider:String,secret:Zeroizing<String>,
    write:impl FnOnce(&nanfeng_core::ai_workflow::ProviderCredentialRef,Zeroizing<String>)->Result<(), &'static str>)
    -> Result<nanfeng_core::ai_workflow::ProviderCredentialRef,String> {
    let mut guard=state.lock().map_err(|_|"身份服务需要重启")?;
    let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
    runtime.act(Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::AiView)})?;
    if runtime.finance_workspace.is_some() {return Err("恢复审阅工作区为只读，不能保存凭据".into())}
    if !runtime.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.ai_execution_enabled {
        return Err("AI已关闭，未保存凭据".into());
    }
    let owner=runtime.workspace.as_ref().ok_or("NOT_SIGNED_IN")?.profile().user_id.clone();
    let reference=nanfeng_core::ai_workflow::ProviderCredentialRef {owner,provider,
        id:nanfeng_storage::credentials::KeyId::generate().map_err(|_|"AI凭据标识不可用")?.to_string(),version:1};
    if !nanfeng_storage::provider_credentials::valid_reference(&reference)
        || !nanfeng_storage::provider_credentials::valid_secret(&secret) {return Err("AI凭据格式无效".into())}
    write(&reference,secret).map_err(str::to_owned)?;
    // Returned only after the repository has performed its immutable secure read-back.
    Ok(reference)
}
impl<K: KeyRepository> Runtime<K> {
    fn authorize_provider_send(&mut self, token: &str, confirmed: bool, keys: &impl ProviderKeyRepository,
        now: i64) -> Result<(AuthorizedSend,Zeroizing<String>),String> {
        if !self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.ai_execution_enabled {
            self.ai_send_pending=None;return Err("AI已关闭，未发送".into())
        }
        let pending=self.ai_send_pending.take().ok_or("请重新预览本次外发")?;
        let summary=pending.summary();
        if !confirmed || token!=summary.token {return Err("发送未明确授权，未发出请求".into())}
        if !crate::ai_provider_http::valid_binding(&summary.provider) {return Err("冻结服务配置无效，未发送".into())}
        // Missing/changed credential version fails before creating any payable attempt.
        let key=keys.load(&summary.credential).map_err(str::to_owned)?;
        let sent=self.finance.as_mut().ok_or("缺账本")?.ai_begin_send(pending,true,now)?;
        Ok((sent,key))
    }
}
pub(super) fn execute(sent: &AuthorizedSend, key: Zeroizing<String>) -> ProviderOutcome {
    let receipt=crate::ai_provider_http::execute_once(crate::ai_provider_http::Call {
        endpoint:sent.attempt.provider.endpoint.clone().unwrap_or_default(),
        model_id:sent.attempt.provider.model_id.clone().unwrap_or_default(),
        request_id:sent.attempt.request_id.clone(),schema_version:sent.schema_version.clone(),input:sent.input.clone()},key);
    use crate::ai_provider_http::Status;
    match receipt.status {
        Status::Candidate=>receipt.candidate.map(|c|ProviderOutcome::Candidate(c,receipt.usage)).unwrap_or(ProviderOutcome::InvalidOutput),
        Status::ResultUnknown|Status::TimeoutUnknown=>ProviderOutcome::ResultUnknown,
        Status::InvalidConfiguration=>ProviderOutcome::NotSent,
        Status::Authentication|Status::Balance=>ProviderOutcome::Unavailable,
        Status::RateLimited|Status::ProviderFailure|Status::RedirectRefused=>ProviderOutcome::Failed,
        _=>ProviderOutcome::InvalidOutput,
    }
}
pub(super) fn send_once<K:KeyRepository>(state:&Mutex<Option<Runtime<K>>>,key:String,access_id:String,token:String,
    confirmed:bool,keys:&impl ProviderKeyRepository,
    transport:impl FnOnce(&AuthorizedSend,Zeroizing<String>)->ProviderOutcome) -> Result<(),String> {
        let (sent,secret)={
            let mut guard=state.lock().map_err(|_|"身份服务需要重启")?;
            let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
            runtime.act(Request::Finance {key:key.clone(),access_id:access_id.clone(),operation:Box::new(crate::ledger::Request::AiView)})?;
            runtime.authorize_provider_send(&token,confirmed,keys,now()?)?
        };
        let outcome=transport(&sent,secret);
        let mut guard=state.lock().map_err(|_|"调用已结束但回执未保存；请核对原attempt，禁止盲重发")?;
        let runtime=guard.as_mut().ok_or("会话已关闭；原attempt须人工处理")?;
        // Session lease, owner, revocation and active financial workspace are rechecked.
        runtime.act(Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::AiView)})
            .map_err(|_|"调用期间会话已改变；回执未保存，原attempt须人工处理")?;
        runtime.finance.as_mut().ok_or("缺账本；原attempt须人工处理")?.ai_finish_send(&sent,outcome,now()?)
}
pub(super) async fn send(state: IdentityState,key: String,access_id: String,token: String,confirmed: bool) -> Result<(),String> {
    tauri::async_runtime::spawn_blocking(move || {
        // Match the established Native identity action stack contract.
        std::thread::scope(|scope| {
            std::thread::Builder::new().name("identity-provider-call".into()).stack_size(8*1024*1024)
                .spawn_scoped(scope,move || {
                    let keys=WindowsProviderKeyStore::new().map_err(str::to_owned)?;
                    send_once(&state.0,key,access_id,token,confirmed,&keys,execute)
                }).map_err(|_|"无法创建单次调用工作线程".to_owned())?
                .join().map_err(|_|"调用工作线程中断；原attempt须人工处理".to_owned())?
        })
    }).await.map_err(|_|"外部调用任务中断；原attempt须人工处理，禁止盲重发".to_owned())?
}
