//! Native-only HTTP bridge. Only a credential slot crosses to Kotlin, never its plaintext.
use super::*;
use crate::ai_provider_http as http;
use nanfeng_storage::{ai_provider_workflow::ProviderOutcome,ai_service_settings::session_hash};
use base64::Engine;
use sha2::{Digest,Sha256};
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct HttpReply {status:u16,content_type:String,body_base64:String}
async fn http_once(app:tauri::AppHandle,state:IdentityState,epoch:u64,identity:(String,String,u64),call:http::Call,reference:nanfeng_core::ai_workflow::ProviderCredentialRef,secret:zeroize::Zeroizing<String>,connection:bool)->http::Receipt {
 let Some(body)=http::request_body(&call,&secret,connection)else{return http::empty(http::Status::InvalidConfiguration)};
 drop(secret);
 let handle=app.state::<TransportHandle>().0.clone();
 tauri::async_runtime::spawn_blocking(move||{
  let Ok(keys)=AndroidKeyStore::new(&app)else{return http::empty(http::Status::InvalidConfiguration)};
  if state.invalidated.load(Ordering::SeqCst)!=epoch||keys.verify_asset_lease().is_err(){return http::empty(http::Status::InvalidConfiguration)}
  {let Ok(mut session)=state.session.lock()else{return http::empty(http::Status::InvalidConfiguration)};
   if !session.runtime.as_mut().is_some_and(|runtime|runtime.ai_network_current(&identity.0,&identity.1,identity.2)){return http::empty(http::Status::InvalidConfiguration)}}
  let Ok(bytes)=serde_json::to_vec(&reference)else{return http::empty(http::Status::InvalidConfiguration)};
  let slot=format!("{:x}",Sha256::digest(bytes));
  let response:Result<HttpReply,_>=handle.run_mobile_plugin("aiProviderPost",json!({"endpoint":call.endpoint,"requestId":call.request_id,"body":body.as_str(),"slot":slot,"generation":keys.asset_generation()}));
  let response=match response {Ok(value)=>value,Err(error)=>{let code=error.to_string();return http::empty(if code.contains("AI_HTTP_TIMEOUT"){http::Status::TimeoutUnknown}else if code.contains("AI_HTTP_TOO_LARGE"){http::Status::ResponseTooLarge}else if code.contains("AI_HTTP_NOT_SENT"){http::Status::InvalidConfiguration}else{http::Status::ResultUnknown})}};
  if keys.verify_asset_lease().is_err()||state.invalidated.load(Ordering::SeqCst)!=epoch{return http::empty(http::Status::ResultUnknown)}
  let status=response.status;
  let failure=match status {300..=399=>Some(http::Status::RedirectRefused),401|403=>Some(http::Status::Authentication),402=>Some(http::Status::Balance),429=>Some(http::Status::RateLimited),200..=299=>None,_=>Some(http::Status::ProviderFailure)};
  if let Some(status)=failure{return http::empty(status)}
  if !response.content_type.split(';').next().is_some_and(|mime|mime.trim().eq_ignore_ascii_case("application/json")){return http::empty(http::Status::InvalidOutput)}
  if response.body_base64.len()>1_398_104{return http::empty(http::Status::ResponseTooLarge)}
  let Ok(bytes)=base64::engine::general_purpose::STANDARD.decode(&response.body_base64).map(zeroize::Zeroizing::new)else{return http::empty(http::Status::InvalidOutput)};
  if bytes.len()>1_048_576{return http::empty(http::Status::ResponseTooLarge)}
  if connection{http::parse_connection_response(&bytes,&call.model_id)}else{http::parse_response(&bytes,&call.model_id,&call.schema_version)}
 }).await.unwrap_or_else(|_|http::empty(http::Status::ResultUnknown))
}
pub(super) async fn connection(app:tauri::AppHandle,state:IdentityState,key:String,access:String,test:Option<Value>)->Result<Vec<ConnectionView>,String>{
 let Some(test)=test else{return local_ai(app,state,move|runtime,_,transport|{
  let hash=session_hash(&access);Ok(runtime.ai_connection_receipts(&key,&access,transport)?.into_iter().map(|receipt|ConnectionView{current_session:receipt.session_hash==hash,receipt}).collect())
 }).await};
 let test=serde_json::from_value::<crate::mobile_identity::ai::TestRequest>(test).map_err(|_|"AI_CONNECTION_INVALID")?;
 let epoch=state.invalidated.load(Ordering::SeqCst);let k=key.clone();let a=access.clone();
 let (attempt,secret)=local_ai(app.clone(),state.clone(),move|runtime,keys,transport|runtime.ai_begin_connection(&k,&a,test,keys,transport)).await?;
 let started=std::time::Instant::now();let receipt=&attempt.receipt;
 let call=http::Call{endpoint:receipt.service.provider.endpoint.clone().unwrap_or_default(),model_id:receipt.service.provider.model_id.clone().unwrap_or_default(),request_id:receipt.attempt_id.clone(),schema_version:"connection-test-v1".into(),input:http::CONNECTION_INPUT.into()};
 let response=http_once(app.clone(),state.clone(),epoch,(key.clone(),access.clone(),attempt.preferences_revision),call,receipt.service.credential.clone(),secret,true).await;
 let elapsed=started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
 local_ai(app,state,move|runtime,keys,transport|{
  let hash=session_hash(&access);Ok(runtime.ai_finish_connection(&key,&access,&attempt,response,elapsed,keys,transport)?.into_iter().map(|receipt|ConnectionView{current_session:receipt.session_hash==hash,receipt}).collect())
 }).await
}
pub(super) async fn send(app:tauri::AppHandle,state:IdentityState,key:String,access:String,token:String,confirmed:bool)->Result<(),String>{
 let epoch=state.invalidated.load(Ordering::SeqCst);let k=key.clone();let a=access.clone();
 let (sent,secret,revision)=local_ai(app.clone(),state.clone(),move|runtime,keys,transport|runtime.ai_begin_send(&k,&a,&token,confirmed,keys,transport)).await?;
 let call=http::Call{endpoint:sent.attempt.provider.endpoint.clone().unwrap_or_default(),model_id:sent.attempt.provider.model_id.clone().unwrap_or_default(),request_id:sent.attempt.request_id.clone(),schema_version:sent.schema_version.clone(),input:sent.input.clone()};
 let response=http_once(app.clone(),state.clone(),epoch,(key.clone(),access.clone(),revision),call,sent.credential.clone(),secret,false).await;
 let outcome=match response.status {http::Status::Candidate=>response.candidate.map(|c|ProviderOutcome::Candidate(c,response.usage)).unwrap_or(ProviderOutcome::InvalidOutput),http::Status::ResultUnknown|http::Status::TimeoutUnknown=>ProviderOutcome::ResultUnknown,http::Status::InvalidConfiguration=>ProviderOutcome::NotSent,http::Status::Authentication|http::Status::Balance=>ProviderOutcome::Unavailable,http::Status::RateLimited|http::Status::ProviderFailure|http::Status::RedirectRefused=>ProviderOutcome::Failed,_=>ProviderOutcome::InvalidOutput};
 local_ai(app,state,move|runtime,_,transport|runtime.ai_finish_send(&key,&access,&sent,outcome,revision,transport)).await
}
