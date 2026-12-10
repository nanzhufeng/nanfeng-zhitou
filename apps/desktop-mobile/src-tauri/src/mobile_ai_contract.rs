use super::*;
use nanfeng_core::{ai_routing::{DisplayModel,Role,Mode},ai_workflow::{ProviderCredentialRef,ProviderBinding,BindingVerification,Usage,UsageKind}};
use nanfeng_storage::{provider_credentials::ProviderKeyRepository,ai_service_settings::{Settings,Service as AiService,ConnectionStatus},ai_provider_workflow::ProviderOutcome};
struct ProviderKey(ProviderCredentialRef);
impl ProviderKeyRepository for ProviderKey{
 fn load(&self,reference:&ProviderCredentialRef)->Result<Zeroizing<String>,&'static str>{if reference!=&self.0{return Err("AI_CREDENTIAL_MISSING")}Ok(Zeroizing::new("SYNTHETIC_NO_REAL_KEY".into()))}
}
fn enable(runtime:&mut Runtime<Keys>,transport:&mut impl Transport){
 let prefs=runtime.workspace.as_mut().unwrap().read_preferences().unwrap();let key=runtime.key.clone().unwrap();
 let reply=runtime.dispatch(Request::SavePreferences{key,expected_revision:prefs.revision,feature_review:prefs.feature_review,hide_financial_data:prefs.hide_financial_data,report_currency:prefs.report_currency,ai_execution_enabled:true},transport).unwrap();assert!(reply.error.is_none(),"{:?}",reply.error);
}
fn bound(owner:String)->(ProviderKey,AiService){
 let key=ProviderKey(ProviderCredentialRef{owner,provider:"synthetic-only".into(),id:"a".repeat(32),version:1});
 let service=AiService{role:Role::Preliminary,display_model:DisplayModel::DeepSeekV4Pro,provider:ProviderBinding{provider:key.0.provider.clone(),endpoint:Some("https://fixture.invalid/v1/chat/completions".into()),model_id:Some("synthetic-exact-model".into()),verification:BindingVerification::Configured},credential:key.0.clone()};(key,service)
}
#[test]
fn mobile_ai_reads_saved_configuration_without_transport_or_key_decryption() {
    struct LocalOnly;
    impl Transport for LocalOnly {
        fn post(&mut self, _: &str, _: serde_json::Value, _: Option<&str>) -> Result<serde_json::Value, String> {
            panic!("configuration read must not use identity transport");
        }
    }
    struct UnreadableKey;
    impl ProviderKeyRepository for UnreadableKey {
        fn load(&self, _: &ProviderCredentialRef) -> Result<Zeroizing<String>, &'static str> {
            panic!("reading settings must not decrypt the stored key");
        }
    }
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(|| {
        let root = tempfile::tempdir().unwrap();
        let mut runtime = Runtime::open(root.path().join("identity"), Arc::new(Keys::default())).unwrap();
        let mut service = Service { mismatch: false, offline: false };
        let access = runtime.dispatch(login(), &mut service).unwrap().access_id;
        assert_eq!(runtime.mode, "online");
        enable(&mut runtime, &mut service);
        let key = profile().key();
        let (repository, binding) = bound(profile().user_id);
        let saved = runtime.ai_service_settings(&key, &access, Some(Settings {
            revision: 0, services: vec![binding],
        }), &repository, &mut service).unwrap();

        let read = runtime.ai_service_settings(&key, &access, None, &UnreadableKey, &mut LocalOnly).unwrap();
        assert_eq!(read, saved);
        assert!(runtime.ai_service_settings(&key, "stale", None, &UnreadableKey, &mut LocalOnly).is_err());
        runtime.deny(&key, "revoked").unwrap();
        assert!(runtime.ai_service_settings(&key, &access, None, &UnreadableKey, &mut LocalOnly).is_err());
    }).unwrap().join().unwrap();
}

#[test]
fn mobile_ai_readonly_recovery_rejects_provider_key_creation_before_touching_secure_store(){
 std::thread::Builder::new().name("mobile-ai-readonly-key".into()).stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let vault=Arc::new(Keys::default());let mut runtime=Runtime::open(root.path().join("identity"),vault).unwrap();let mut transport=Service{mismatch:false,offline:false};
  let access=runtime.dispatch(login(),&mut transport).unwrap().access_id;enable(&mut runtime,&mut transport);
  runtime.finance_workspace=Some("synthetic-readonly-recovery".into());let touched=std::cell::Cell::new(false);
  let result=runtime.save_provider_key(&profile().key(),&access,"synthetic-only".into(),Zeroizing::new("SYNTHETIC_NO_REAL_KEY".into()),&mut transport,|_,_|{touched.set(true);Ok(())});
  assert_eq!(result.err().as_deref(),Some("AI_READONLY_WORKSPACE"));assert!(!touched.get());
 }).unwrap().join().unwrap();
}
#[test]
fn mobile_ai_connection_preserves_durable_unknown_consent_scope_and_reopen(){
 std::thread::Builder::new().name("mobile-ai-connection".into()).stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let vault=Arc::new(Keys::default());let mut runtime=Runtime::open(root.path().join("identity"),vault).unwrap();let mut transport=Service{mismatch:false,offline:false};
  let access=runtime.dispatch(login(),&mut transport).unwrap().access_id;let owner=profile().user_id;let key=profile().key();let (keys,service)=bound(owner);
  assert!(runtime.ai_service_settings(&key,&access,Some(Settings{revision:0,services:vec![service.clone()]}),&keys,&mut transport).is_err());
  enable(&mut runtime,&mut transport);
  let settings=runtime.ai_service_settings(&key,&access,Some(Settings{revision:0,services:vec![service.clone()]}),&keys,&mut transport).unwrap();
  let test=|confirmed,retry_ack|ai::TestRequest{revision:settings.revision,service:service.clone(),confirmed,retry_ack};
  assert!(runtime.ai_begin_connection(&key,&access,test(false,false),&keys,&mut transport).is_err());
  assert!(runtime.ai_connection_receipts(&key,&access,&mut transport).unwrap().is_empty());
  assert!(runtime.ai_begin_connection(&key,"old-session",test(true,false),&keys,&mut transport).is_err());
  let (attempt,secret)=runtime.ai_begin_connection(&key,&access,test(true,false),&keys,&mut transport).unwrap();drop(secret);
  assert_eq!(runtime.ai_connection_receipts(&key,&access,&mut transport).unwrap()[0].status,ConnectionStatus::ResultUnknown);
  assert!(runtime.ai_begin_connection(&key,&access,test(true,true),&keys,&mut transport).err().unwrap().contains("BUSY"));
  let response=crate::ai_provider_http::empty(crate::ai_provider_http::Status::ResultUnknown);
  runtime.ai_finish_connection(&key,&access,&attempt,response,50,&keys,&mut transport).unwrap();
  assert!(runtime.ai_begin_connection(&key,&access,test(true,false),&keys,&mut transport).err().unwrap().contains("RETRY_ACK"));
  let (attempt,secret)=runtime.ai_begin_connection(&key,&access,test(true,true),&keys,&mut transport).unwrap();drop(secret);
  let wire=json!({"model":"synthetic-exact-model","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"{\"ok\":true}"}}],"usage":{"prompt_tokens":8,"completion_tokens":4,"total_tokens":12}});
  let response=crate::ai_provider_http::parse_connection_response(wire.to_string().as_bytes(),"synthetic-exact-model");
  let receipts=runtime.ai_finish_connection(&key,&access,&attempt,response,80,&keys,&mut transport).unwrap();assert_eq!(receipts[0].status,ConnectionStatus::ResponseVerified);assert_eq!(receipts[0].usage.input_tokens,Some(8));
  assert!(!serde_json::to_string(&receipts).unwrap().contains("SYNTHETIC_NO_REAL_KEY"));
  runtime.lock();let new_access=runtime.dispatch(Request::Offline{key:key.clone()},&mut transport).unwrap().access_id;
  assert_eq!(runtime.ai_connection_receipts(&key,&new_access,&mut transport).unwrap()[0],receipts[0]);assert_ne!(new_access,access);
 }).unwrap().join().unwrap();
}
// Reuses the real M1 source -> thesis -> valuation setup, then exercises the original AI writer.
pub(super) fn frozen_mobile_roundtrip(runtime:&mut Runtime<Keys>,valuation_id:&str){
 let mut transport=Service{mismatch:false,offline:false};enable(runtime,&mut transport);
 let owner=runtime.workspace.as_ref().unwrap().profile().user_id.clone();let key=runtime.key.clone().unwrap();let access=runtime.access_id.clone();let (keys,service)=bound(owner);
 let operation=|runtime:&mut Runtime<Keys>,op:crate::ledger::Request,transport:&mut Service|{let response=runtime.dispatch(Request::Finance{key:key.clone(),access_id:access.clone(),operation:Box::new(op)},transport).unwrap();assert!(response.error.is_none(),"{:?}",response.error);*response.finance.unwrap()};
 let command=nanfeng_storage::identity_ai::Command::Create{valuation_id:valuation_id.into(),mode:Mode::ManualQuick,risks:vec![],include_preparation:false,purpose:"Synthetic source-bound mobile analysis".into(),budget:"3".parse().unwrap(),reservation:"1".parse().unwrap(),allow_private:true,external:Some(nanfeng_storage::identity_ai::ExternalConfiguration{stages:vec![nanfeng_storage::identity_ai::ExternalStage{provider:service.provider.clone(),credential:keys.0.clone()}]})};
 let preview=operation(runtime,crate::ledger::Request::AiPrepare{command:Box::new(command)},&mut transport).ai_preview.unwrap();let task=preview.report.task.id.clone();
 operation(runtime,crate::ledger::Request::AiConfirm{token:preview.token,publish:true,confirmed:true},&mut transport);
 let pending=operation(runtime,crate::ledger::Request::AiSendPrepare{task_id:task.clone()},&mut transport).ai_send_preview.unwrap();
 assert!(runtime.ai_begin_send(&key,&access,&pending.token,false,&keys,&mut transport).is_err());
 assert!(operation(runtime,crate::ledger::Request::AiView,&mut transport).ai_view.unwrap().tasks.iter().find(|t|t.task.id==task).unwrap().stages[0].attempts.is_empty());
 let pending=operation(runtime,crate::ledger::Request::AiSendPrepare{task_id:task.clone()},&mut transport).ai_send_preview.unwrap();
 let (sent,secret,revision)=runtime.ai_begin_send(&key,&access,&pending.token,true,&keys,&mut transport).unwrap();drop(secret);
 assert_eq!(sent.attempt.provider.model_id.as_deref(),Some("synthetic-exact-model"));
 let report=operation(runtime,crate::ledger::Request::AiView,&mut transport).ai_view.unwrap();assert_eq!(report.tasks.iter().find(|t|t.task.id==task).unwrap().stages[0].attempts.len(),1);
 assert!(runtime.ai_begin_send(&key,&access,&pending.token,true,&keys,&mut transport).is_err());
 runtime.ai_finish_send(&key,&access,&sent,ProviderOutcome::ResultUnknown,revision,&mut transport).unwrap();
 let result=operation(runtime,crate::ledger::Request::AiView,&mut transport).ai_view.unwrap();assert_eq!(result.tasks.iter().find(|t|t.task.id==task).unwrap().unknown_cost_attempts.len(),1);
 assert!(runtime.ai_begin_send(&key,"another-session",&pending.token,true,&keys,&mut transport).is_err());
}
