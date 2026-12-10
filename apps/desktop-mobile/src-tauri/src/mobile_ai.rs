//! Android uses the same Ledger task writer and immutable provider references as Windows.
//! These methods run under the native session lock; callers perform HTTP between begin/finish.
use super::*;
use nanfeng_storage::{ai_provider_workflow::{AuthorizedSend,PreparedSend,ProviderOutcome},ai_service_settings::{ConnectionReceipt,ConnectionStatus,Service,session_hash},provider_credentials::ProviderKeyRepository};
#[derive(Default)]
pub(crate) struct Session {preview:Option<Box<nanfeng_storage::identity_ai::Preview>>,send:Option<PreparedSend>,connection:Option<String>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TestRequest {pub revision:u64,pub service:Service,pub confirmed:bool,#[serde(default)]pub retry_ack:bool}
pub(crate) struct ConnectionAttempt {pub receipt:ConnectionReceipt,pub preferences_revision:u64}
fn clock()->Result<i64,String>{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"AI_CLOCK".to_owned())?.as_millis().try_into().map_err(|_|"AI_CLOCK".into())}
impl Session {pub(crate) fn clear_previews(&mut self){self.preview=None;self.send=None}}
impl<K:KeyRepository> Runtime<K> {
 pub(crate) fn ai_network_current(&mut self,key:&str,access:&str,revision:u64)->bool{
  if self.key.as_deref()!=Some(key)||self.access_id!=access||self.finance_workspace.is_some()||self.require_local_grant(key).is_err(){return false}
  self.workspace.as_mut().and_then(|w|w.read_preferences().ok()).is_some_and(|p|p.ai_execution_enabled&&p.revision==revision)
 }
 fn ai_authorize(&mut self,key:&str,access:&str,write:bool,transport:&mut impl Transport)->Result<(),String>{
  self.require_local_grant(key)?;self.authorize(key,Some(access),transport)?;
  if self.finance_workspace.is_some(){return Err("AI_READONLY_WORKSPACE".into())}
  if write&&!self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.ai_execution_enabled {self.ai.clear_previews();return Err("AI_CONNECTION_DISABLED".into())}Ok(())
 }
 pub(crate) fn ai_reveal_provider_key(
  &mut self,key:&str,access:&str,revision:u64,
  reference:&nanfeng_core::ai_workflow::ProviderCredentialRef,
  keys:&impl ProviderKeyRepository,transport:&mut impl Transport,
 )->Result<Zeroizing<String>,String>{
  self.ai_authorize(key,access,false,transport)?;
  self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.reveal_saved_provider_key(revision,reference,keys)
 }
 pub(crate) fn handle_ai(&mut self,operation:&crate::ledger::Request,now:i64)->Result<Option<crate::ledger::Response>,String>{
  use crate::ledger::Request as F;
  if !matches!(operation,F::AiPrepare{..}|F::AiConfirm{..}|F::AiSendPrepare{..}|F::AiSendConfirm{..}|F::AiSendCancel{..}){return Ok(None)}
  if self.finance_workspace.is_some(){return Err("AI_READONLY_WORKSPACE".into())}
  if !matches!(operation,F::AiSendCancel{..}|F::AiConfirm{publish:false,..})&&!self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.ai_execution_enabled {self.ai.clear_previews();return Err("AI_CONNECTION_DISABLED".into())}
  let ledger=self.finance.as_mut().ok_or("NOT_SIGNED_IN")?;
  let mut preview=None;let mut send_preview=None;
  match operation {
   F::AiPrepare{command}=>{
    self.ai.clear_previews();
    if let nanfeng_storage::identity_ai::Command::Create{external:Some(config),..}=command.as_ref(){if config.stages.iter().any(|s|!crate::ai_provider_http::valid_binding(&s.provider)){return Err("AI_SETTINGS_INVALID".into())}}
    let value=ledger.ai_prepare((**command).clone(),now)?;self.ai.preview=Some(value.clone());preview=Some(value);
   }
   F::AiConfirm{token,publish,confirmed}=>{
    let value=self.ai.preview.take().ok_or("AI_PREVIEW_EXPIRED")?;
    if &value.token!=token{return Err("AI_PREVIEW_EXPIRED".into())}
    if *publish{ledger.ai_confirm(&value,*confirmed,now)?;}
   }
   F::AiSendPrepare{task_id}=>{
    self.ai.send=None;let value=ledger.ai_prepare_send(task_id,now)?;let summary=value.summary();
    if !crate::ai_provider_http::valid_binding(&summary.provider){return Err("AI_SETTINGS_INVALID".into())}
    send_preview=Some(summary);self.ai.send=Some(value);
   }
   F::AiSendCancel{token}=>{
    if token.as_ref().is_none_or(|t|self.ai.send.as_ref().is_some_and(|p|p.summary().token==*t)){self.ai.send=None}
    if token.as_ref().is_none_or(|t|self.ai.preview.as_ref().is_some_and(|p|p.token==*t)){self.ai.preview=None}
   }
   F::AiSendConfirm{..}=>return Err("AI_SEND_REQUIRES_NATIVE_WORKER".into()),_=>unreachable!(),
  }
  let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;response.ai_preview=preview;response.ai_send_preview=send_preview;response.ai_view=Some(Box::new(ledger.ai_view()?));Ok(Some(response))
 }
 pub(crate) fn ai_begin_send(&mut self,key:&str,access:&str,token:&str,confirmed:bool,keys:&impl ProviderKeyRepository,transport:&mut impl Transport)->Result<(AuthorizedSend,Zeroizing<String>,u64),String>{
  self.ai_authorize(key,access,true,transport)?;
  let pending=self.ai.send.take().ok_or("AI_PREVIEW_EXPIRED")?;let summary=pending.summary();
  if !confirmed||summary.token!=token{return Err("AI_SEND_NOT_AUTHORIZED".into())}
  if !crate::ai_provider_http::valid_binding(&summary.provider){return Err("AI_SETTINGS_INVALID".into())}
  let secret=keys.load(&summary.credential).map_err(str::to_owned)?;
  let revision=self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.revision;
  let sent=self.finance.as_mut().ok_or("NOT_SIGNED_IN")?.ai_begin_send(pending,true,clock()?)?;
  Ok((sent,secret,revision))
 }
 pub(crate) fn ai_finish_send(&mut self,key:&str,access:&str,sent:&AuthorizedSend,outcome:ProviderOutcome,revision:u64,transport:&mut impl Transport)->Result<(),String>{
  self.ai_authorize(key,access,true,transport)?;
  if self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.revision!=revision{return Err("AI_PREFERENCES_CHANGED".into())}
  self.finance.as_mut().ok_or("NOT_SIGNED_IN")?.ai_finish_send(sent,outcome,clock()?)
 }
 pub(crate) fn ai_begin_connection(&mut self,key:&str,access:&str,test:TestRequest,keys:&impl ProviderKeyRepository,transport:&mut impl Transport)->Result<(ConnectionAttempt,Zeroizing<String>),String>{
  self.ai_authorize(key,access,true,transport)?;
  if !test.confirmed{return Err("AI_CONNECTION_NOT_AUTHORIZED".into())}
  if self.ai.connection.is_some(){return Err("AI_CONNECTION_BUSY".into())}
  let workspace=self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?;let settings=workspace.read_ai_service_settings()?;
  if settings.revision!=test.revision||!settings.services.contains(&test.service)||!crate::ai_provider_http::valid_binding(&test.service.provider){return Err("AI_CONNECTION_STALE".into())}
  if workspace.latest_ai_connection(&test.service)?.is_some_and(|r|r.service==test.service&&matches!(r.status,ConnectionStatus::ResultUnknown|ConnectionStatus::TimeoutUnknown))&&!test.retry_ack{return Err("AI_CONNECTION_RETRY_ACK_REQUIRED".into())}
  let secret=keys.load(&test.service.credential).map_err(|_|"AI_CONNECTION_CREDENTIAL_UNREADABLE")?;
  let preferences_revision=workspace.read_preferences()?.revision;
  let receipt=ConnectionReceipt{version:1,settings_revision:test.revision,service:test.service,session_hash:session_hash(access),attempt_id:KeyId::generate().map_err(|_|"AI_CONNECTION_UNAVAILABLE")?.to_string(),started_ms:clock()?,elapsed_ms:0,status:ConnectionStatus::ResultUnknown,actual_model:None,usage:nanfeng_core::ai_workflow::Usage{input_tokens:None,output_tokens:None,cache_tokens:None,kind:nanfeng_core::ai_workflow::UsageKind::Unknown},cost:nanfeng_core::ai_workflow::CostStatus::Unknown};
  workspace.begin_ai_connection(&receipt)?;self.ai.connection=Some(receipt.attempt_id.clone());Ok((ConnectionAttempt{receipt,preferences_revision},secret))
 }
 pub(crate) fn ai_finish_connection(&mut self,key:&str,access:&str,attempt:&ConnectionAttempt,response:crate::ai_provider_http::Receipt,elapsed_ms:u64,keys:&impl ProviderKeyRepository,transport:&mut impl Transport)->Result<Vec<ConnectionReceipt>,String>{
  if self.ai.connection.as_ref()==Some(&attempt.receipt.attempt_id){self.ai.connection=None}
  self.ai_authorize(key,access,true,transport)?;let workspace=self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?;
  if workspace.read_preferences()?.revision!=attempt.preferences_revision{return Err("AI_CONNECTION_PREFERENCES_CHANGED".into())}
  drop(keys.load(&attempt.receipt.service.credential).map_err(|_|"AI_CONNECTION_CREDENTIAL_UNREADABLE")?);
  let mut finished=attempt.receipt.clone();finished.elapsed_ms=elapsed_ms;
  use crate::ai_provider_http::Status as S;
  finished.status=match response.status {S::Candidate=>ConnectionStatus::ResponseVerified,S::InvalidConfiguration=>ConnectionStatus::NotSent,S::Authentication=>ConnectionStatus::Authentication,S::Balance=>ConnectionStatus::Balance,S::RateLimited=>ConnectionStatus::RateLimited,S::ProviderFailure=>ConnectionStatus::ProviderFailure,S::RedirectRefused=>ConnectionStatus::RedirectRefused,S::ResultUnknown=>ConnectionStatus::ResultUnknown,S::TimeoutUnknown=>ConnectionStatus::TimeoutUnknown,S::InvalidOutput=>ConnectionStatus::InvalidOutput,S::ModelMismatch=>ConnectionStatus::ModelMismatch,S::ModelIdMissing=>ConnectionStatus::ModelIdMissing,S::ResponseTooLarge=>ConnectionStatus::ResponseTooLarge};
  if finished.status==ConnectionStatus::ResponseVerified{finished.actual_model=finished.service.provider.model_id.clone()}
  finished.usage=response.usage;workspace.finish_ai_connection(&attempt.receipt,&finished)?;workspace.read_ai_connection_receipts()
 }
}
