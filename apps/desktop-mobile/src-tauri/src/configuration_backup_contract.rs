use super::*;
use nanfeng_storage::{credentials::{CredentialError,KeyId},vault::DatabaseKey,identity_workspace::{IdentityCache,Profile,ADAPTER}};
use nanfeng_core::auth::AuthenticatedSession;
use std::{sync::Mutex,collections::{HashMap,BTreeMap}};
#[derive(Default)]struct Keys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for Keys{
 fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{let mut all=self.0.lock().unwrap();if all.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}let bytes=[(all.len()+1) as u8;32];all.insert(id.to_string(),bytes);Ok(DatabaseKey::from_bytes(bytes))}
 fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)}
}
fn fixture(root:&Path,keys:Arc<Keys>)->PrivateWorkspace<Keys>{
 let p=Profile{authority:"a".repeat(32),user_id:"1".repeat(32),username:"config_fixture".into(),email:"configuration@example.test".into(),device_id:"d".repeat(32),device_label:"native".into(),verified_ms:100,expires_ms:200};
 let mut cache=IdentityCache::open(&root.join("cache"),keys.clone()).unwrap();let session=AuthenticatedSession::new(p.user_id.clone(),ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();let grant=cache.save_verified(&p,"native-fixture-only",&session).unwrap();std::fs::create_dir_all(root.join("private")).unwrap();
 PrivateWorkspace::open(&root.join("private"),keys,grant).unwrap()
}
#[test]
fn configuration_native_status_reports_original_owner_safe_nonempty_preferences(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let mut workspace=fixture(root.path(),keys.clone());workspace.save_preferences(0,&BTreeMap::new(),true,Some("CNY"),false).unwrap();let mut runtime=Runtime::default();
 let result=runtime.action(&mut workspace,root.path(),keys,Request::Status).unwrap();assert_eq!(result["current"]["preferences"]["revision"],1);assert_eq!(result["current"]["preferences"]["report_currency"],"CNY");assert_eq!(result["pending"],false);assert_eq!(result["workspaces"].as_array().unwrap().len(),0);
}
#[test]
fn configuration_native_nonempty_export_cancel_confirm_readonly_return_cold_apply_and_receipt(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let mut workspace=fixture(root.path(),keys.clone());workspace.save_preferences(0,&BTreeMap::new(),true,Some("CNY"),false).unwrap();let before=workspace.configuration_snapshot().unwrap();let mut runtime=Runtime::default();let selected="a".repeat(32);
 let output=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Export{id:selected.clone()}).unwrap();let material=output["material"].as_str().unwrap().to_owned();let info=output["export"].clone();let raw=std::fs::read(export_path(root.path(),&workspace.profile().key(),&selected).unwrap()).unwrap();assert_eq!(info["bytes"],raw.len());
 let prepare=|runtime:&mut Runtime,workspace:&mut PrivateWorkspace<Keys>|runtime.action(workspace,root.path(),keys.clone(),Request::Prepare{raw:raw.clone(),material:material.clone()}).unwrap();
 let first=prepare(&mut runtime,&mut workspace);let token=first["preview"]["token"].as_str().unwrap().to_owned();
 assert!(runtime.action(&mut workspace,root.path(),keys.clone(),Request::Confirm{token:"b".repeat(32),confirmed:true}).is_err());assert!(runtime.action(&mut workspace,root.path(),keys.clone(),Request::Status).unwrap()["pending"].as_bool().unwrap());
 let cancelled=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Cancel{token:Some(token)}).unwrap();assert_eq!(cancelled["workspaces"].as_array().unwrap().len(),0);assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 let second=prepare(&mut runtime,&mut workspace);let token=second["preview"]["token"].as_str().unwrap().to_owned();let opened=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Confirm{token:token.clone(),confirmed:true}).unwrap();assert_eq!(opened["active"]["readonly"],true);assert_eq!(opened["active"]["ai_execution_enabled"],false);assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 assert!(runtime.action(&mut workspace,root.path(),keys.clone(),Request::Export{id:"c".repeat(32)}).is_err());runtime.clear();let profile=workspace.profile().clone();drop(workspace);
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),cache.offline(&profile.key()).unwrap()).unwrap();drop(cache);
 let cold=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Open{workspace:Some(token.clone())}).unwrap();assert_eq!(cold["active"]["origin"]["id"],token);
 let preview=runtime.action(&mut workspace,root.path(),keys.clone(),Request::ApplyPrepare{workspace:token}).unwrap();let apply=preview["apply_preview"]["token"].as_str().unwrap().to_owned();let applied=runtime.action(&mut workspace,root.path(),keys.clone(),Request::ApplyConfirm{token:apply.clone(),confirmed:true}).unwrap();assert_eq!(applied["apply_receipt"]["result"]["changed"],false);runtime.clear();
 let history=runtime.action(&mut workspace,root.path(),keys.clone(),Request::ApplyReceipt{id:apply}).unwrap();assert_eq!(history["historical_receipt_not_current_state"],true);assert_eq!(history["apply_receipt"]["status"],"completed");assert_eq!(workspace.configuration_snapshot().unwrap(),before);assert_eq!(std::fs::read(export_path(root.path(),&workspace.profile().key(),&selected).unwrap()).unwrap(),raw);
}
#[test]
fn configuration_native_lost_material_is_not_recoverable_success_and_explicit_fresh_id_preserves_old(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let mut workspace=fixture(root.path(),keys.clone());let mut runtime=Runtime::default();let first="a".repeat(32);let second="b".repeat(32);
 let output=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Export{id:first.clone()}).unwrap();assert_eq!(output["user_material_custody_confirmed"],false);let original=std::fs::read(export_path(root.path(),&workspace.profile().key(),&first).unwrap()).unwrap();drop(output);
 let status=runtime.action(&mut workspace,root.path(),keys.clone(),Request::ExportStatus{id:first.clone()}).unwrap();assert_eq!(status["status"],"completed");assert_eq!(status["material_available"],false);assert!(status.get("material").is_none());
 assert!(runtime.action(&mut workspace,root.path(),keys.clone(),Request::Reexport{previous:first.clone(),id:second.clone(),confirmed:false}).is_err());assert!(runtime.action(&mut workspace,root.path(),keys.clone(),Request::Reexport{previous:first.clone(),id:first.clone(),confirmed:true}).is_err());
 let fresh=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Reexport{previous:first.clone(),id:second,confirmed:true}).unwrap();assert_eq!(fresh["prior_material_recovered"],false);assert_eq!(fresh["fresh_package_from_current_source"],true);assert!(fresh["material"].as_str().unwrap().starts_with("NFZR1-"));assert_eq!(std::fs::read(export_path(root.path(),&workspace.profile().key(),&first).unwrap()).unwrap(),original);
}

#[test]
fn configuration_native_nonempty_ai_restores_pending_and_original_binding_clears_only_its_slot(){
 use nanfeng_storage::ai_service_settings::Service;
 use nanfeng_core::{ai_routing::{Role,DisplayModel},ai_workflow::{ProviderBinding,ProviderCredentialRef,BindingVerification}};
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let mut workspace=fixture(root.path(),keys.clone());
 let service=Service{role:Role::Preliminary,display_model:DisplayModel::DeepSeekV4Pro,provider:ProviderBinding{provider:"synthetic-provider".into(),endpoint:Some("https://synthetic.example.invalid/v1/chat/completions".into()),model_id:Some("synthetic-model".into()),verification:BindingVerification::Configured},credential:ProviderCredentialRef{owner:workspace.profile().user_id.clone(),provider:"synthetic-provider".into(),id:"3".repeat(32),version:1}};
 workspace.save_ai_service_settings(0,vec![service.clone()]).unwrap();let before=workspace.configuration_snapshot().unwrap();let mut runtime=Runtime::default();let selected="7".repeat(32);
 let exported=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Export{id:selected.clone()}).unwrap();let raw=std::fs::read(export_path(root.path(),&workspace.profile().key(),&selected).unwrap()).unwrap();
 let preview=runtime.action(&mut workspace,root.path(),keys.clone(),Request::Prepare{raw,material:exported["material"].as_str().unwrap().into()}).unwrap();assert_eq!(preview["preview"]["source"]["ai"]["services"].as_array().unwrap().len(),1);assert!(preview["preview"]["source"]["ai"]["services"][0].get("credential").is_none());let token=preview["preview"]["token"].as_str().unwrap().to_owned();
 runtime.action(&mut workspace,root.path(),keys.clone(),Request::Confirm{token:token.clone(),confirmed:true}).unwrap();assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 let apply=runtime.action(&mut workspace,root.path(),keys.clone(),Request::ApplyPrepare{workspace:token}).unwrap();let token=apply["apply_preview"]["token"].as_str().unwrap().to_owned();let result=runtime.action(&mut workspace,root.path(),keys.clone(),Request::ApplyConfirm{token,confirmed:true}).unwrap();assert_eq!(result["apply_receipt"]["result"]["unbound_services"],1);assert_eq!(result["apply_receipt"]["result"]["ai_execution_enabled"],false);assert!(workspace.read_ai_service_settings().unwrap().services.is_empty());assert_eq!(workspace.read_ai_pending_bindings().unwrap(),before.ai.services);
 let revision=workspace.read_ai_service_settings().unwrap().revision;workspace.save_ai_service_settings(revision,vec![service]).unwrap();assert!(workspace.read_ai_pending_bindings().unwrap().is_empty());assert!(!workspace.read_preferences().unwrap().ai_execution_enabled);
}
