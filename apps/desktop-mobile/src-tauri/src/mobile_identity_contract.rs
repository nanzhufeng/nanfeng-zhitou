use super::*;
use nanfeng_storage::{credentials::CredentialError, vault::DatabaseKey};
use std::{collections::HashMap, sync::Mutex};
#[path = "mobile_google_contract.rs"]
mod google_contract;

#[path = "mobile_research_contract.rs"]
mod research_contract;
#[path = "mobile_m1_contract.rs"]
mod m1_contract;
#[path = "mobile_private_task_draft_contract.rs"]
mod private_task_draft_contract;
#[path="mobile_broker_credentials_contract.rs"]
mod broker_credentials_contract;
#[path="mobile_broker_month_contract.rs"]
mod broker_month_contract;
#[path = "mobile_terminal_contract.rs"]
mod terminal_contract;
#[path = "mobile_market_intake_contract.rs"]
mod market_intake_contract;
#[path="mobile_ai_contract.rs"]
mod ai_contract;
#[derive(Default)]
struct NotificationOs {
    calls:Mutex<Vec<Value>>,unknown:Mutex<bool>,malformed:Mutex<bool>,
    activated:Mutex<Vec<String>>,
}
impl automation::NotificationPlatform for NotificationOs {
    fn command(&self,request:Value)->Result<Value,String>{
        self.calls.lock().unwrap().push(request.clone());
        match request["action"].as_str().unwrap(){
            "status"=>if *self.malformed.lock().unwrap(){Ok(json!({"permission":"allowed"}))}
                else{Ok(json!({"permission":"allowed","active":[],"activated":self.activated.lock().unwrap().iter().filter(|id|request["ids"].as_array().is_some_and(|ids|ids.contains(&json!(id)))).cloned().collect::<Vec<_>>()}))},
            "submit"=>if *self.unknown.lock().unwrap(){Err("TRANSPORT_RESULT_UNKNOWN".into())}else{Ok(json!({"submitted":true}))},
            "stop"=>Ok(json!({"stopped":true})),
            "cancel"=>Ok(json!({"cancelled":true})),
            other=>panic!("unexpected platform command {other}"),
        }
    }
}

#[test]
fn mobile_automation_authorized_stop_lock_reopen_and_unknown_probe_no_replay(){
    std::thread::Builder::new().name("mobile-automation-authorized".into()).stack_size(8*1024*1024).spawn(||{
        use crate::ledger::Request as F;
        let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
        let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
        let access=runtime.dispatch(login(),&mut service).unwrap().access_id;let os=Arc::new(NotificationOs::default());runtime.attach_notifications(os.clone());
        let send=|r:&mut Runtime<Keys>,access:&str,operation:F,s:&mut Service|r.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},s).unwrap();
        let enable=||F::WatchNotificationControl{enabled:true,confirmed:true,meeting_due:true,decision_due:true,review_due:true,sell_due:true};
        let enabled=send(&mut runtime,&access,enable(),&mut service);assert!(enabled.error.is_none());
        assert_eq!(enabled.finance.unwrap().watch_scheduler.unwrap()["notifications"]["enabled"],true);
        runtime.automation_tick(2000,|_|true);
        let stopped=send(&mut runtime,&access,F::WatchSchedulerStopAll,&mut service);
        assert_eq!(stopped.finance.unwrap().watch_scheduler.unwrap()["notifications"]["enabled"],false);
        let count=||os.calls.lock().unwrap().iter().filter(|c|c["action"]=="submit").count();assert_eq!(count(),1);
        runtime.automation_tick(3000,|_|true);assert_eq!(count(),1);
        assert!(send(&mut runtime,&access,enable(),&mut service).error.is_none());assert_eq!(count(),2);
        send(&mut runtime,&access,F::Close,&mut service);runtime.automation_tick(4000,|_|true);assert_eq!(count(),2);
        runtime.lock();runtime.automation_tick(5000,|_|false);assert_eq!(count(),2);drop(runtime);
        let mut runtime=Runtime::open(base,keys).unwrap();let access=runtime.dispatch(login(),&mut service).unwrap().access_id;runtime.attach_notifications(os.clone());
        let cold=send(&mut runtime,&access,F::WatchSchedulerState,&mut service);
        assert_eq!(cold.finance.unwrap().watch_scheduler.unwrap()["notifications"]["enabled"],false);
        runtime.automation_tick(6000,|_|true);assert_eq!(count(),2);
        *os.unknown.lock().unwrap()=true;
        let unknown=send(&mut runtime,&access,enable(),&mut service);assert!(unknown.error.unwrap().contains("结果未知"));assert_eq!(count(),3);
        assert!(send(&mut runtime,&access,enable(),&mut service).error.unwrap().contains("先读取回执"));assert_eq!(count(),3);
        let state=send(&mut runtime,&access,F::WatchSchedulerState,&mut service).finance.unwrap().watch_scheduler.unwrap();
        assert_eq!(state["notifications"]["registration_probe"]["status"],"attempted");
        *os.malformed.lock().unwrap()=true;
        let state=send(&mut runtime,&access,F::WatchSchedulerState,&mut service).finance.unwrap().watch_scheduler.unwrap();
        assert_eq!(state["notifications"]["permission"],"unknown");assert!(state["notifications"]["error"].as_str().unwrap().contains("无法核对"));assert_eq!(count(),3);
    }).unwrap().join().unwrap();
}

#[test]
fn mobile_automation_same_owner_resume_keeps_click_receipt_without_restoring_authorization(){
    std::thread::Builder::new().name("mobile-click-receipt".into()).stack_size(8*1024*1024).spawn(||{
        use crate::ledger::Request as F;
        let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
        let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
        let access=runtime.dispatch(login(),&mut service).unwrap().access_id;let os=Arc::new(NotificationOs::default());runtime.attach_notifications(os.clone());
        let send=|r:&mut Runtime<Keys>,access:&str,operation:F,s:&mut Service|r.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},s).unwrap();
        let enabled=send(&mut runtime,&access,F::WatchNotificationControl{enabled:true,confirmed:true,meeting_due:true,decision_due:true,review_due:true,sell_due:true},&mut service).finance.unwrap().watch_scheduler.unwrap();
        let id=enabled["notifications"]["registration_probe"]["id"].as_str().unwrap().to_owned();
        let identity=runtime.resume_identity().unwrap();let receipt=runtime.suspend_automation();drop(runtime);
        *os.activated.lock().unwrap()=vec![id.clone()];
        let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();runtime.restore_native_identity(identity,&mut service).unwrap();runtime.restore_automation(&profile().key(),receipt).unwrap();runtime.attach_notifications(os.clone());
        let resumed=send(&mut runtime,&access,F::WatchSchedulerState,&mut service).finance.unwrap().watch_scheduler.unwrap();
        let n=&resumed["notifications"];assert_eq!(n["enabled"],false);assert_eq!(n["meeting_due"],false);
        assert_eq!(n["registration_probe"]["id"],id);assert_eq!(n["registration_probe"]["activated"],true);
        let mut forwarded=0;runtime.automation_forward(|_|true,|_|{forwarded+=1;Ok(())});assert_eq!(forwarded,0);
        runtime.automation_tick(2000,|_|true);assert_eq!(os.calls.lock().unwrap().iter().filter(|c|c["action"]=="submit").count(),1);
        let receipt=runtime.suspend_automation();assert!(runtime.restore_automation("foreign",receipt).is_err());
        struct OtherService;
        impl Transport for OtherService{
            fn post(&mut self,path:&str,_body:Value,_token:Option<&str>)->Result<Value,String>{
                let mut other=profile();other.user_id="4".repeat(32);other.device_id="5".repeat(32);other.username="otherisolated".into();
                let mut value=serde_json::to_value(other).unwrap();if path=="/login"{value["token"]=json!("isolated-secret");}Ok(value)
            }
        }
        drop(runtime);let mut other=Runtime::open(base,keys).unwrap();let mut other_service=OtherService;
        let identity=other.dispatch(login(),&mut other_service).unwrap();assert!(identity.error.is_none(),"{:?}",identity.error);let other_key=identity.profile.as_ref().unwrap().key();let other_access=identity.access_id;
        other.attach_notifications(os.clone());
        // More than one session's opaque callback history exists inside the fake
        // platform. A fresh owner supplies no previous-owner receipt tokens.
        os.activated.lock().unwrap().extend((0..40).map(|i|format!("{i:032x}")));
        let response=other.dispatch(Request::Finance{key:other_key,access_id:other_access,operation:Box::new(F::WatchSchedulerState)},&mut other_service).unwrap();
        assert!(response.error.is_none());let n=response.finance.unwrap().watch_scheduler.unwrap();
        assert_eq!(n["owner"],"4".repeat(32));assert_eq!(n["notifications"]["registration_probe"],Value::Null);assert_eq!(n["notifications"]["deliveries"],json!([]));
        let calls=os.calls.lock().unwrap();assert_eq!(calls.iter().rev().find(|c|c["action"]=="status").unwrap()["ids"],json!([]));
    }).unwrap().join().unwrap();
}

#[test]
fn mobile_automation_reads_real_owner_and_revokes_session_on_close_and_reopen() {
    std::thread::Builder::new().name("mobile-automation-contract".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|r:&mut Runtime<Keys>,access:&str,operation:F,s:&mut Service|r.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},s).unwrap();
            let original=send(&mut runtime,&access,F::WatchView,&mut service).finance.unwrap().watch_view.unwrap();
            let response=send(&mut runtime,&access,F::WatchSchedulerState,&mut service);
            assert!(response.error.is_none(),"normal Android scheduler read: {:?}",response.error);
            let receipt=response.finance.unwrap().watch_scheduler.unwrap();
            assert_eq!(receipt["owner"],profile().user_id);assert_eq!(receipt["platform"],"android");
            assert_eq!(receipt["jobs"],json!({}));assert_eq!(receipt["session_only"],true);
            assert_eq!(receipt["notifications"]["enabled"],false);
            assert!(send(&mut runtime,&access,F::WatchNotificationControl{enabled:true,confirmed:false,meeting_due:false,decision_due:false,review_due:false,sell_due:false},&mut service).error.is_some());
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let stopped=send(&mut runtime,&access,F::WatchSchedulerStopAll,&mut service);
            assert_eq!(stopped.finance.unwrap().watch_scheduler.unwrap()["notifications"]["enabled"],false);
            let after=send(&mut runtime,&access,F::WatchView,&mut service).finance.unwrap().watch_view.unwrap();
            assert_eq!(serde_json::to_value(original).unwrap(),serde_json::to_value(after).unwrap());
            assert!(send(&mut runtime,"stale",F::WatchSchedulerState,&mut service).finance.is_none());
            send(&mut runtime,&access,F::Close,&mut service);runtime.lock();drop(runtime);
            let mut reopened=Runtime::open(base,keys).unwrap();
            assert!(send(&mut reopened,&access,F::WatchSchedulerState,&mut service).finance.is_none());
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_ai_settings_use_original_owner_revision_permission_and_reopen() {
    std::thread::Builder::new().name("mobile-ai-settings".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use nanfeng_storage::{ai_service_settings::{Settings,Service as Setting},provider_credentials::ProviderKeyRepository};
            use nanfeng_core::{ai_routing::{Role,DisplayModel},ai_workflow::{ProviderBinding,BindingVerification,ProviderCredentialRef}};
            struct ProviderKeys(bool);
            impl ProviderKeyRepository for ProviderKeys {
                fn load(&self,_:&ProviderCredentialRef)->Result<Zeroizing<String>, &'static str> {
                    if self.0 {Ok(Zeroizing::new("isolated-only-secret".into()))} else {Err("missing")}
                }
            }
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut transport=Service{mismatch:false,offline:false};
            let identity=runtime.dispatch(login(),&mut transport).unwrap();let access=identity.access_id;let owner=profile().key();
            let empty=Settings{revision:0,services:vec![],provider_keys:vec![]};
            assert_eq!(runtime.ai_service_settings(&owner,&access,None,&ProviderKeys(false),&mut transport).unwrap(),empty);
            assert!(runtime.ai_service_settings(&owner,"wrong-lease",None,&ProviderKeys(true),&mut transport).is_err());
            assert!(runtime.ai_service_settings(&owner,&access,Some(empty.clone()),&ProviderKeys(true),&mut transport).is_err());
            assert!(runtime.save_provider_key(&owner,&access,"isolated".into(),Zeroizing::new("isolated-only-secret".into()),&mut transport,|_,_|panic!("disabled must not reach secret writer")).is_err());
            let p=runtime.workspace.as_mut().unwrap().read_preferences().unwrap();
            runtime.dispatch(Request::SavePreferences{key:owner.clone(),expected_revision:p.revision,
                feature_review:p.feature_review,hide_financial_data:p.hide_financial_data,report_currency:p.report_currency,ai_execution_enabled:true},&mut transport).unwrap();
            let reference=runtime.save_provider_key(&owner,&access,"isolated".into(),Zeroizing::new("isolated-only-secret".into()),&mut transport,|reference,secret| {
                assert_eq!(reference.owner,"2".repeat(32));assert_eq!(reference.version,1);assert_eq!(secret.as_str(),"isolated-only-secret");Ok(())
            }).unwrap();
            let setting=Setting{role:Role::CoreJudgment,display_model:DisplayModel::Gpt56Sol,
                provider:ProviderBinding{provider:"isolated".into(),endpoint:Some("https://isolated.example.test/v1/chat/completions".into()),model_id:Some("isolated-sol".into()),verification:BindingVerification::Configured},credential:reference};
            let request=Settings{revision:0,services:vec![setting.clone()],provider_keys:vec![]};
            assert!(runtime.ai_service_settings(&owner,&access,Some(request.clone()),&ProviderKeys(false),&mut transport).is_err());
            assert_eq!(runtime.ai_service_settings(&owner,&access,None,&ProviderKeys(false),&mut transport).unwrap(),empty);
            let receipt=runtime.ai_service_settings(&owner,&access,Some(request.clone()),&ProviderKeys(true),&mut transport).unwrap();
            assert_eq!(receipt,Settings{revision:1,services:vec![setting],provider_keys:vec![]});
            assert!(runtime.ai_service_settings(&owner,&access,Some(request),&ProviderKeys(true),&mut transport).is_err());
            assert_eq!(runtime.ai_service_settings(&owner,&access,None,&ProviderKeys(false),&mut transport).unwrap(),receipt);
            assert!(runtime.ai_connection_receipts(&owner,&access,&mut transport).unwrap().is_empty());
            runtime.lock();assert!(runtime.ai_service_settings(&owner,&access,None,&ProviderKeys(true),&mut transport).is_err());
            drop(runtime);transport.offline=true;
            let mut runtime=Runtime::open(base,keys).unwrap();let access=runtime.dispatch(Request::Offline{key:owner.clone()},&mut transport).unwrap().access_id;
            assert_eq!(runtime.ai_service_settings(&owner,&access,None,&ProviderKeys(false),&mut transport).unwrap(),receipt);
        }).unwrap().join().unwrap();
}

#[derive(Default)]
struct Keys(Mutex<HashMap<String, [u8;32]>>);
impl KeyRepository for Keys {
    fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError> {
        let mut keys=self.0.lock().unwrap();
        if keys.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}
        let secret=[(keys.len()+1) as u8;32];keys.insert(id.to_string(),secret);
        DatabaseKey::from_secret(&secret).map_err(|_|CredentialError::Unavailable)
    }
    fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError> {
        let keys=self.0.lock().unwrap();
        DatabaseKey::from_secret(keys.get(&id.to_string()).ok_or(CredentialError::Missing)?)
            .map_err(|_|CredentialError::Unavailable)
    }
}
struct Service { mismatch:bool, offline:bool }
#[test]
fn mobile_configuration_backup_current_authorization_lock_generation_and_actual_cold_reopen(){
 std::thread::Builder::new().name("configuration-native-auth".into()).stack_size(8*1024*1024).spawn(||{
  use crate::configuration_backup::Request as C;
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");let mut service=Service{mismatch:false,offline:false};let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
  let send=|runtime:&mut Runtime<Keys>,key:String,access:String,operation:C,service:&mut Service|runtime.dispatch(Request::ConfigurationBackup{key,access_id:access,operation:Box::new(operation)},service).unwrap();
  let locked=send(&mut runtime,profile().key(),"missing".into(),C::Status,&mut service);assert!(locked.error.is_some() && locked.configuration.is_none());
  let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let mismatch=send(&mut runtime,"4".repeat(65),access.clone(),C::Status,&mut service);assert!(mismatch.error.is_some() && mismatch.configuration.is_none());
  // The existing adapter locks private state on an invalid request; reauthorize normally.
  let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let status=send(&mut runtime,profile().key(),access.clone(),C::Status,&mut service);assert!(status.error.is_none());assert_eq!(status.configuration.unwrap()["current"]["preferences"]["revision"],0);
  let created=send(&mut runtime,profile().key(),access.clone(),C::Export{id:"a".repeat(32)},&mut service);assert!(created.error.is_none());let exported=created.configuration.unwrap();let material=exported["material"].as_str().unwrap().to_owned();
  let source=crate::configuration_backup::export_path(&runtime.root,&profile().key(),&"a".repeat(32)).unwrap();let raw=std::fs::read(&source).unwrap();let prepared=send(&mut runtime,profile().key(),access.clone(),C::Prepare{raw:raw.clone(),material:material.clone()},&mut service).configuration.unwrap();let token=prepared["preview"]["token"].as_str().unwrap().to_owned();runtime.lock();
  let denied=send(&mut runtime,profile().key(),access.clone(),C::Confirm{token:token.clone(),confirmed:true},&mut service);assert!(denied.error.is_some() && denied.configuration.is_none());drop(runtime);
  service.offline=true;let mut runtime=Runtime::open(base,keys).unwrap();let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;assert_ne!(fresh,access);
  let stale=send(&mut runtime,profile().key(),access,C::Status,&mut service);assert!(stale.error.is_some() && stale.configuration.is_none());
  let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
  let lost=send(&mut runtime,profile().key(),fresh.clone(),C::Confirm{token,confirmed:true},&mut service);assert!(lost.error.is_some() && lost.configuration.is_none());
  let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
  let prepared=send(&mut runtime,profile().key(),fresh.clone(),C::Prepare{raw,material},&mut service).configuration.unwrap();let token=prepared["preview"]["token"].as_str().unwrap().to_owned();let confirmed=send(&mut runtime,profile().key(),fresh,C::Confirm{token,confirmed:true},&mut service);assert!(confirmed.error.is_none());assert_eq!(confirmed.configuration.unwrap()["active"]["readonly"],true);assert_eq!(std::fs::read(source).unwrap().len(),exported["export"]["bytes"].as_u64().unwrap() as usize);
 }).unwrap().join().unwrap();
}
fn profile()->Profile {
    Profile {authority:"1".repeat(32),user_id:"2".repeat(32),username:"isolated".into(),
        email:"isolated@example.test".into(),device_id:"3".repeat(32),device_label:"contract".into(),
        verified_ms:1000,expires_ms:9000000000000}
}
impl Transport for Service {
    fn post(&mut self,path:&str,_body:Value,token:Option<&str>)->Result<Value,String> {
        if self.offline{return Err("NETWORK_UNAVAILABLE".into())}
        if path=="/logout"{return Ok(json!({}))}
        let mut p=profile();
        if path=="/session" {
            assert_eq!(token,Some("isolated-secret"));
            if self.mismatch{p.user_id="4".repeat(32)}
        }
        let mut value=serde_json::to_value(p).unwrap();
        if path=="/login"{value["token"]=json!("isolated-secret")}
        Ok(value)
    }
}
fn login()->Request {Request::Login{identifier:"isolated".into(),password:"test-only".into(),device_label:"contract".into()}}
fn accounts(access_id:String)->Request {Request::Finance{key:profile().key(),access_id,operation:Box::new(crate::ledger::Request::Accounts)}}

#[test]
fn mobile_backup_uses_original_encrypted_snapshot_and_cancel_discards_recovery() {
    std::thread::Builder::new().name("mobile-backup-contract".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
            let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
            let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service|
                runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();
            let before=send(&mut runtime,&access,F::Accounts,&mut service).finance.unwrap();
            let response=send(&mut runtime,&access,F::Backup,&mut service);
            assert!(response.error.is_none(),"normal Android backup must reach original owner: {:?}",response.error);
            let backup=response.finance.unwrap().backup.unwrap();
            let raw=std::fs::read(&backup.package_path).unwrap();
            assert!(!raw.starts_with(b"SQLite format 3"));
            let code=send(&mut runtime,&access,F::RevealRecovery{backup_id:backup.id.clone()},&mut service)
                .finance.unwrap().recovery_code.unwrap();
            let prepared=send(&mut runtime,&access,F::RecoveryPrepare{raw:raw.clone(),recovery_code:code.clone()},&mut service);
            assert!(prepared.error.is_none(),"recovery preview must use signed-in grant: {:?}",prepared.error);
            let preview=prepared.finance.unwrap().recovery_preview.unwrap();
            assert_eq!(preview.principal,profile().user_id);
            assert!(!std::path::Path::new(&preview.target).exists());
            let cancelled=send(&mut runtime,&access,F::RecoveryCancel,&mut service);
            assert!(cancelled.error.is_none());
            let listed=send(&mut runtime,&access,F::RecoveryList,&mut service).finance.unwrap();
            assert!(listed.recovery_workspaces.is_empty());
            assert_eq!(serde_json::to_value(&listed.accounts).unwrap(),serde_json::to_value(&before.accounts).unwrap());
            assert!(!std::path::Path::new(&preview.target).exists());
            assert_eq!(std::fs::read(&backup.package_path).unwrap(),raw);
            runtime.lock();
            let rejected=send(&mut runtime,&access,F::RecoveryConfirm{token:preview.token},&mut service);
            assert!(rejected.error.is_some()&&rejected.finance.is_none());
            drop(runtime);
            let mut reopened=Runtime::open(base,keys).unwrap();
            let boot=reopened.dispatch(Request::Boot,&mut service).unwrap();
            assert!(boot.profile.is_none()&&boot.finance.is_none());
            let offline=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap();
            let access=offline.access_id;
            let materials=send(&mut reopened,&access,F::BackupMaterials,&mut service).finance.unwrap();
            assert!(materials.backup_materials.unwrap().is_empty());
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_backup_recovery_opens_only_a_new_readonly_workspace_and_returns_to_original() {
    std::thread::Builder::new().name("mobile-backup-restore".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service|
                runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();
            let before=send(&mut runtime,&access,F::Accounts,&mut service).finance.unwrap();
            let backup=send(&mut runtime,&access,F::Backup,&mut service).finance.unwrap().backup.unwrap();
            let raw=std::fs::read(&backup.package_path).unwrap();
            let code=send(&mut runtime,&access,F::RevealRecovery{backup_id:backup.id.clone()},&mut service).finance.unwrap().recovery_code.unwrap();
            let preview=send(&mut runtime,&access,F::RecoveryPrepare{raw:raw.clone(),recovery_code:code.clone()},&mut service).finance.unwrap().recovery_preview.unwrap();
            let restored=send(&mut runtime,&access,F::RecoveryConfirm{token:preview.token.clone()},&mut service);
            assert!(restored.error.is_none(),"{:?}",restored.error);
            let restored=restored.finance.unwrap();
            assert!(restored.unlocked&&restored.readonly);assert_eq!(restored.location,preview.target);
            assert_eq!(serde_json::to_value(&restored.accounts).unwrap(),serde_json::to_value(&before.accounts).unwrap());
            assert_eq!(restored.recovery_workspaces.len(),1);
            let original=send(&mut runtime,&access,F::RecoveryOpen{workspace:None},&mut service).finance.unwrap();
            assert!(original.unlocked&&!original.readonly);assert_eq!(original.location,before.location);
            assert_eq!(std::fs::read(&backup.package_path).unwrap(),raw);
            runtime.lock();drop(runtime);
            let mut runtime=Runtime::open(base,keys).unwrap();
            let access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
            let listed=send(&mut runtime,&access,F::RecoveryList,&mut service).finance.unwrap();
            assert!(!listed.unlocked&&listed.recovery_workspaces.len()==1);
            let reopened=send(&mut runtime,&access,F::RecoveryOpen{workspace:Some(preview.token)},&mut service).finance.unwrap();
            assert!(reopened.readonly&&reopened.unlocked);assert_eq!(reopened.location,preview.target);
            let rejected=send(&mut runtime,&access,F::Backup,&mut service);
            assert!(rejected.error.is_some()&&rejected.finance.is_none());
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_backup_existing_package_can_be_found_after_material_memory_is_cleared() {
    std::thread::Builder::new().name("mobile-backup-catalog".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service|
                runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();
            let backup=send(&mut runtime,&access,F::Backup,&mut service).finance.unwrap().backup.unwrap();
            let raw=std::fs::read(&backup.package_path).unwrap();runtime.lock();drop(runtime);
            let mut runtime=Runtime::open(base,keys).unwrap();let access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
            let operation=serde_json::from_value::<F>(json!({"action":"backup_packages"}));
            assert!(operation.is_ok(),"existing backup packages need a normal native request after restart");
            let response=send(&mut runtime,&access,operation.unwrap(),&mut service);
            assert!(response.error.is_none(),"{:?}",response.error);
            let value=serde_json::to_value(response.finance.unwrap()).unwrap();
            let packages=value["backup_packages"].as_array().unwrap();assert_eq!(packages.len(),1);
            assert_eq!(packages[0]["id"],backup.id);assert_eq!(packages[0]["bytes"],raw.len());
            assert_eq!(std::fs::read(&backup.package_path).unwrap(),raw);
            assert!(send(&mut runtime,&access,F::BackupMaterials,&mut service).finance.unwrap().backup_materials.unwrap().is_empty());
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_home_reads_original_ai_and_market_owners_without_writes() {
    std::thread::Builder::new().name("mobile-home-sources".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service|runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();
            let before=send(&mut runtime,&access,F::Accounts,&mut service).finance.unwrap();
            let ai=send(&mut runtime,&access,F::AiView,&mut service);
            assert!(ai.error.is_none(),"home must read original AI owner: {:?}",ai.error);
            let ai=ai.finance.unwrap().ai_view.unwrap();assert!(ai.tasks.is_empty()&&ai.facts.is_empty());
            let market=send(&mut runtime,&access,F::MarketInsightList,&mut service);
            assert!(market.error.is_none(),"home must read original market owner: {:?}",market.error);
            let market=market.finance.unwrap();assert_eq!(market.market_insights,Some(vec![]));
            assert!(market.market_insight_reviews.unwrap().is_empty());assert!(market.market_insight_original_links.unwrap().is_empty());
            let after=send(&mut runtime,&access,F::Accounts,&mut service).finance.unwrap();
            assert_eq!(serde_json::to_value(before.accounts).unwrap(),serde_json::to_value(after.accounts).unwrap());
            assert_eq!(serde_json::to_value(before.files).unwrap(),serde_json::to_value(after.files).unwrap());
            assert!(!runtime.workspace.as_mut().unwrap().read_preferences().unwrap().ai_execution_enabled);
            runtime.lock();assert!(send(&mut runtime,&access,F::AiView,&mut service).error.is_some());
            drop(runtime);service.offline=true;
            let mut runtime=Runtime::open(base,keys).unwrap();let access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
            assert!(send(&mut runtime,&access,F::AiView,&mut service).finance.unwrap().ai_view.unwrap().tasks.is_empty());
            assert_eq!(send(&mut runtime,&access,F::MarketInsightList,&mut service).finance.unwrap().market_insights,Some(vec![]));
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_home_due_reads_original_group_without_changing_cash_or_history() {
    std::thread::Builder::new().name("mobile-home-due".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service|runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();
            let opening=send(&mut runtime,&access,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{label:"home-due cash sentinel".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"isolated contract opening".into()},currency:Some("CNY".into()),listing:None},&mut service).finance.unwrap().preview.take().unwrap();
            let before=send(&mut runtime,&access,F::Confirm{token:opening.token},&mut service).finance.unwrap().snapshot.take().unwrap();let account=before.account.id.clone();
            for (operation,field) in [(F::InvestmentReviewView,"investment_review_view"),(F::ReviewAlertView,"review_alert_handling"),
                (F::TypedDecisionView,"typed_decision_view"),(F::DecisionAlertView,"decision_alert_handling"),
                (F::SellFollowupView,"sell_followup_view"),(F::SellAlertView,"sell_alert_handling"),
                (F::MeetingView{plan_id:None,start:None},"meeting_view"),(F::MeetingAlertView,"meeting_alert_handling"),
                (F::WatchView,"watch_view"),(F::FundSettlementAlertView,"fund_settlement_alert_handling")] {
                let result=send(&mut runtime,&access,operation,&mut service);
                assert!(result.error.is_none(),"home due original {field} failed: {:?}",result.error);
                let value=serde_json::to_value(result.finance.unwrap()).unwrap();assert!(value.get(field).is_some_and(|v|!v.is_null()),"missing {field}");
            }
            let term=send(&mut runtime,&access,F::TermDepositRead{account:account.clone()},&mut service).finance.unwrap();
            assert!(term.term_deposits.unwrap().is_empty());let after=term.snapshot.unwrap();assert_eq!(serde_json::to_value(before.account).unwrap(),serde_json::to_value(after.account).unwrap());
            assert_eq!(serde_json::to_value(before.cash_events).unwrap(),serde_json::to_value(after.cash_events).unwrap());assert_eq!(serde_json::to_value(before.trades).unwrap(),serde_json::to_value(after.trades).unwrap());assert_eq!(after.view.cash.to_string(),"1000.25");
            runtime.lock();assert!(send(&mut runtime,&access,F::WatchView,&mut service).error.is_some());
            drop(runtime);service.offline=true;let mut runtime=Runtime::open(base,keys).unwrap();let access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
            let term=send(&mut runtime,&access,F::TermDepositRead{account},&mut service).finance.unwrap();assert!(term.term_deposits.unwrap().is_empty());assert_eq!(term.snapshot.unwrap().view.cash.to_string(),"1000.25");
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_source_settings_cash_history_uses_original_readonly_owner() {
    std::thread::Builder::new().name("mobile-source-settings".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use crate::ledger::Request as F;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
            let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
            let mut service=Service{mismatch:false,offline:false};
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let send=|runtime:&mut Runtime<Keys>,operation:F,service:&mut Service| {
                runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(operation)},service).unwrap()
            };
            let before=send(&mut runtime,F::Accounts,&mut service).finance.unwrap();
            let result=send(&mut runtime,F::CashReports,&mut service);
            assert!(result.error.is_none(),"settings must read existing cash history: {:?}",result.error);
            assert!(result.finance.unwrap().cash_reports.is_empty(),"new isolated owner has no historical checks");
            let after=send(&mut runtime,F::Accounts,&mut service).finance.unwrap();
            assert_eq!(serde_json::to_value(&before.accounts).unwrap(),serde_json::to_value(&after.accounts).unwrap());
            assert_eq!(serde_json::to_value(&before.files).unwrap(),serde_json::to_value(&after.files).unwrap());
            runtime.lock();
            assert!(send(&mut runtime,F::CashReports,&mut service).error.is_some());
            drop(runtime);service.offline=true;
            let mut reopened=Runtime::open(base,keys).unwrap();
            let id=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
            let restored=reopened.dispatch(Request::Finance{key:profile().key(),access_id:id,operation:Box::new(F::CashReports)},&mut service).unwrap();
            assert!(restored.error.is_none());assert!(restored.finance.unwrap().cash_reports.is_empty());
        }).unwrap().join().unwrap();
}

#[test]
fn mobile_preferences_save_receipt_reopen_and_owner_boundaries() {
    std::thread::Builder::new().name("mobile-preferences-contract".into()).stack_size(8*1024*1024)
        .spawn(|| {
            use nanfeng_storage::workspace_preferences::FeatureReviewChoice;
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
            let base=root.path().join("identity");
            let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
            let mut service=Service{mismatch:false,offline:false};
            assert!(runtime.dispatch(login(),&mut service).unwrap().error.is_none());
            service.offline=true;
            assert!(runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().error.is_none());
            let choices=std::collections::BTreeMap::from([
                ("android_local_diagnostics".into(),FeatureReviewChoice::Keep),
                ("mobile_ordinary_decision".into(),FeatureReviewChoice::AdjustEntry),
                ("settings_draft_guard".into(),FeatureReviewChoice::Defer),
            ]);
            let request=|key:String,revision:u64|Request::SavePreferences{key,expected_revision:revision,
                feature_review:choices.clone(),hide_financial_data:true,report_currency:Some("HKD".into()),ai_execution_enabled:true};
            let saved=runtime.dispatch(request(profile().key(),0),&mut service).unwrap();
            assert!(saved.error.is_none(),"{:?}",saved.error);
            let preferences=saved.preferences.unwrap();
            assert_eq!(preferences.revision,1);assert_eq!(preferences.feature_review,choices);
            assert!(preferences.hide_financial_data&&preferences.ai_execution_enabled);
            assert_eq!(preferences.report_currency.as_deref(),Some("HKD"));
            let rejected=runtime.dispatch(request("4".repeat(65),1),&mut service).unwrap();
            assert!(rejected.error.is_some());assert!(rejected.preferences.is_none());
            let restored=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap();
            assert_eq!(restored.preferences.as_ref(),Some(&preferences));
            let stale=runtime.dispatch(request(profile().key(),0),&mut service).unwrap();
            assert!(stale.error.is_some());
            drop(runtime);
            let mut reopened=Runtime::open(base,keys).unwrap();
            let result=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap();
            assert!(result.error.is_none());assert_eq!(result.preferences,Some(preferences));
        }).unwrap().join().unwrap();
}

#[test]
fn fund_platform_statement_requires_original_preview_and_explicit_confirmation() {
    // Match android_identity's existing bounded native worker stack, not the host harness default.
    std::thread::Builder::new().name("mobile-fund-contract".into()).stack_size(8*1024*1024)
        .spawn(fund_platform_statement_body).unwrap().join().unwrap();
}
fn fund_platform_statement_body() {
    use crate::ledger::Request as F;
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let base=root.path().join("identity");
    let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
    let send=|runtime:&mut Runtime<Keys>,operation:F,service:&mut Service| {
        let response=runtime.dispatch(Request::Finance{key:profile().key(),access_id:runtime.access_id.clone(),operation:Box::new(operation)},service).unwrap();
        assert!(response.error.is_none(),"{:?}",response.error);response.finance.unwrap()
    };
    let mut configured=send(&mut runtime,F::FundAccountConfigure{
        platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,
        label:"synthetic fund account".into(),enabled:true,reason:"synthetic reviewed source".into(),confirmed:true},&mut service);
    let profile_id=configured.fund_profile.take().unwrap().id;
    let raw=serde_json::to_vec(&json!({"version":4,"source_method":"manual_transcription",
        "fund_code":"SYN001","currency":"CNY","scope":"single_fund_position","shares":"10",
        "nav":"2","book_cost":"17.5","cost_basis":"remaining_book_cost","as_of_ms":150,
        "nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"})).unwrap();
    let file=send(&mut runtime,F::FundArchive{profile_id,name:"synthetic.json".into(),raw,authorized:true},&mut service).fund_file.take().unwrap();
    assert!(file.issues.is_empty(),"{:?}",file.issues);
    let candidate=send(&mut runtime,F::FundPrepare{file_id:file.id.clone()},&mut service).fund_preview.take().unwrap();
    let before=send(&mut runtime,F::FundView,&mut service).fund_view.take().unwrap();
    assert!(before.files.iter().all(|f|f.receipt.is_none()));
    send(&mut runtime,F::FundCancel,&mut service);
    let candidate2=send(&mut runtime,F::FundPrepare{file_id:file.id.clone()},&mut service).fund_preview.take().unwrap();
    assert_ne!(candidate.token,candidate2.token);
    let confirmed=send(&mut runtime,F::FundConfirm{token:candidate2.token,confirmed:true},&mut service);
    assert!(confirmed.fund_receipt.is_some());
    assert!(send(&mut runtime,F::FundOrdersView,&mut service).fund_orders_view.take().unwrap().rows.is_empty());
    let opening=send(&mut runtime,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{
        label:"fund cash sentinel".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,
        evidence:"synthetic independent opening".into()},currency:Some("CNY".into()),listing:None},&mut service).preview.take().unwrap();
    let cash_account=send(&mut runtime,F::Confirm{token:opening.token},&mut service).snapshot.take().unwrap().account.id;
    for (kind,amount,order_ms) in [(nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,"17.5",150),
        (nanfeng_core::fund_orders::FundOrderKind::Subscribe,"20",151)] {
        let draft=nanfeng_storage::identity_fund_orders::Draft{statement_id:file.id.clone(),kind,currency:"CNY".into(),
            amount:Some(amount.parse().unwrap()),shares:if kind==nanfeng_core::fund_orders::FundOrderKind::OpeningPosition {Some("10".parse().unwrap())}else{None},order_ms,
            estimate:None,estimate_ms:None,reason:"synthetic independent review".into(),distribution_ref:None,corrects:None};
        let prepared=send(&mut runtime,F::FundOrderPrepare{draft},&mut service).fund_order_preview.take().unwrap();
        let (token,order)=match prepared {nanfeng_storage::identity_fund_orders::Preview::Candidate(c)=>(c.id,c.order),_=>panic!("candidate")};
        assert_eq!(send(&mut runtime,F::Read{account:cash_account.clone()},&mut service).snapshot.take().unwrap().view.cash.to_string(),"1000.25");
        send(&mut runtime,F::FundOrderFinish{token,publish:true,confirmed:true},&mut service);
        let confirmation_raw=serde_json::to_vec(&json!({"order_id":order.id,"shares":"10","value":amount,"nav":"2",
            "confirmation_ms":if order_ms==150 {150}else{155},"nav_ms":if order_ms==150 {140}else{154},"disclosure_ms":160,"status":"confirmed"})).unwrap();
        let confirmation_file=send(&mut runtime,F::FundConfirmationArchive{order_id:order.id.clone(),name:"independent-confirm.json".into(),raw:confirmation_raw,authorized:true},&mut service).fund_confirmation_file.take().unwrap();
        assert!(confirmation_file.issues.is_empty(),"{:?}",confirmation_file.issues);
        let preview=send(&mut runtime,F::FundConfirmationPrepare{file_id:confirmation_file.id.clone()},&mut service).fund_order_preview.take().unwrap();
        send(&mut runtime,F::FundOrderFinish{token:preview.id().to_owned(),publish:true,confirmed:true},&mut service);
        assert_eq!(send(&mut runtime,F::Read{account:cash_account.clone()},&mut service).snapshot.take().unwrap().view.cash.to_string(),"1000.25");
        if kind==nanfeng_core::fund_orders::FundOrderKind::Subscribe {
            let raw=serde_json::to_vec(&json!({"order_id":order.id,"confirmation_id":confirmation_file.id,
                "order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":confirmation_file.raw_sha256,
                "currency":"CNY","source":"synthetic bank debit","source_ref":"synthetic-unique-debit","status":"settled",
                "settlement_ms":156,"actual_amount":"22","fee_amount":"2"})).unwrap();
            let source=send(&mut runtime,F::FundSettlementArchive{order_id:order.id,name:"independent-debit.json".into(),raw,authorized:true},&mut service).fund_settlement_view.take().unwrap().files.remove(0);
            assert!(source.issues.is_empty(),"{:?}",source.issues);
            let draft=nanfeng_storage::fund_settlements::Draft{file_id:source.id,cash_account:cash_account.clone(),
                choice:nanfeng_storage::fund_settlements::Choice::Create{business_order:1,order_domain:"synthetic-fund-settlement".into()},reason:"synthetic independent bank debit review".into()};
            let cancelled=send(&mut runtime,F::FundSettlementPrepare{draft:draft.clone()},&mut service).fund_settlement_preview.take().unwrap();
            send(&mut runtime,F::FundSettlementFinish{token:cancelled.id,publish:false,confirmed:false},&mut service);
            assert_eq!(send(&mut runtime,F::Read{account:cash_account.clone()},&mut service).snapshot.take().unwrap().view.cash.to_string(),"1000.25");
            let prepared=send(&mut runtime,F::FundSettlementPrepare{draft},&mut service).fund_settlement_preview.take().unwrap();
            let result=send(&mut runtime,F::FundSettlementFinish{token:prepared.id,publish:true,confirmed:true},&mut service);
            assert_eq!(result.snapshot.as_ref().unwrap().view.cash.to_string(),"978.25");
            assert_eq!(result.fund_settlement_view.as_ref().unwrap().receipts.len(),1);
        }
    }
    let orders=send(&mut runtime,F::FundOrdersView,&mut service).fund_orders_view.take().unwrap();
    assert_eq!(orders.rows.len(),2);
    assert_eq!(orders.holdings.len(),1);
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready{projection}=&orders.holdings[0].projection else {panic!("confirmed holding")};
    assert_eq!(projection.confirmed_shares.to_string(),"20");
    assert_eq!(projection.book_cost.to_string(),"37.5");
    runtime.lock();
    let rejected=runtime.dispatch(accounts(access),&mut service).unwrap();
    assert!(rejected.error.is_some());assert!(rejected.finance.is_none());
    drop(runtime);
    let mut reopened=Runtime::open(base,keys).unwrap();
    reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap();
    let orders=send(&mut reopened,F::FundOrdersView,&mut service).fund_orders_view.take().unwrap();
    assert_eq!(orders.rows.len(),2);
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready{projection}=&orders.holdings[0].projection else {panic!("restored confirmed holding")};
    assert_eq!(projection.confirmed_shares.to_string(),"20");assert_eq!(projection.book_cost.to_string(),"37.5");
    let result=send(&mut reopened,F::FundSettlementView,&mut service);
    assert_eq!(result.fund_settlement_view.as_ref().unwrap().receipts.len(),1);
    let read=send(&mut reopened,F::Read{account:cash_account},&mut service);
    assert_eq!(read.snapshot.as_ref().unwrap().view.cash.to_string(),"978.25");
}

#[test]
fn activity_cash_uses_original_confirm_receipt_cancel_and_readonly_comparison() {
    use crate::ledger::Request as F;
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let base=root.path().join("identity");let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
    let send=|runtime:&mut Runtime<Keys>,operation:F,service:&mut Service| {
        let action=match &operation {F::ActivityCashImportConfirm{..}=>"cash confirm",F::ActivityCashImportPreview{..}=>"cash preview",F::ActivityCashCompare{..}=>"cash compare",F::Read{..}=>"read",F::ActivityCashImportCancel{..}=>"cash cancel",_=>"other"};
        let response=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(operation)},service).unwrap();
        assert!(response.error.is_none(),"{action:?}: {:?}",response.error);response.finance.unwrap()
    };
    let candidate=send(&mut runtime,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{
        label:"隔离活动USD".into(),opening:"100".parse().unwrap(),opening_ms:1000,
        evidence:"synthetic reviewed opening".into()},currency:Some("USD".into()),listing:None},&mut service);
    let account=send(&mut runtime,F::Confirm{token:candidate.preview.unwrap().token},&mut service).snapshot.unwrap().account;
    let raw="Statement,Header,Field,Value\nStatement,Data,Period,\"九月 1, 2026 - 九月 27, 2026\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-09-27,Synthetic deposit,10\n存款和取款,Data,总计,,,10\n现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,USD,110,110,0,\n".as_bytes().to_vec();
    let file=send(&mut runtime,F::FileArchiveActivity{name:"synthetic-activity.csv".into(),raw},&mut service).file.unwrap();
    assert!(file.groups.is_empty(),"Order aggregation cannot create execution trades");
    assert_eq!(file.document.activity_cash_flows.len(),1);
    let missing=send(&mut runtime,F::ActivityCashImportReceipt{file_id:file.id.clone(),source_line:8},&mut service);
    assert_eq!(serde_json::to_value(&missing).unwrap()["activity_cash_import_receipt"],Value::Null);
    let prepare=||F::ActivityCashImportPreview{file_id:file.id.clone(),source_line:8,account:account.id.clone(),effective_ms:1790503200000,offset_minutes:0,mapping_evidence:"synthetic reviewed ownership".into()};
    let pending=send(&mut runtime,prepare(),&mut service).activity_cash_import_preview.unwrap();
    assert_eq!(pending.before_cash.to_string(),"100");assert_eq!(pending.projected_cash.to_string(),"110");
    let read=||F::Read{account:account.id.clone()};
    let unchanged=send(&mut runtime,read(),&mut service).snapshot.unwrap();
    assert_eq!(unchanged.view.cash.to_string(),"100");assert!(unchanged.trades.is_empty());
    let cancelled=send(&mut runtime,F::ActivityCashImportCancel{token:pending.token.clone()},&mut service);
    assert_eq!(cancelled.activity_cash_import_cancelled.as_deref(),Some(pending.token.as_str()));
    assert!(send(&mut runtime,F::ActivityCashImportReceipt{file_id:file.id.clone(),source_line:8},&mut service).activity_cash_import_receipt.is_none());
    let pending=send(&mut runtime,prepare(),&mut service).activity_cash_import_preview.unwrap();
    let confirm=||F::ActivityCashImportConfirm{token:pending.token.clone(),distinct_reason:String::new()};
    let committed=send(&mut runtime,confirm(),&mut service);
    let receipt=committed.activity_cash_import_receipt.unwrap();
    assert_eq!(receipt.event_id,pending.token);assert_eq!(receipt.file_id,file.id);assert_eq!(receipt.source_line,8);
    assert_eq!(committed.snapshot.unwrap().view.cash.to_string(),"110");
    assert_eq!(send(&mut runtime,confirm(),&mut service).activity_cash_import_receipt.unwrap().event_id,receipt.event_id);
    let compared=send(&mut runtime,F::ActivityCashCompare{file_id:file.id.clone(),source_line:11,account:account.id.clone(),cutoff_ms:1790503201000,offset_minutes:0,mapping_evidence:"synthetic same-day source cutoff after the cash event".into()},&mut service).activity_cash_comparison.unwrap();
    assert_eq!(compared.source_total.to_string(),"110");
    let after=send(&mut runtime,read(),&mut service).snapshot.unwrap();
    assert_eq!(after.view.cash.to_string(),"110");assert_eq!(after.view.cash_fact_balance.to_string(),"110");assert!(after.trades.is_empty());
    drop(runtime);service.offline=true;
    let mut reopened=Runtime::open(base,keys).unwrap();
    let restored_access=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
    let restored=reopened.dispatch(Request::Finance{key:profile().key(),access_id:restored_access,operation:Box::new(F::ActivityCashImportReceipt{file_id:file.id,source_line:8})},&mut service).unwrap();
    assert!(restored.error.is_none());assert_eq!(restored.finance.unwrap().activity_cash_import_receipt.unwrap().event_id,receipt.event_id);
}

#[test]
fn reviewed_file_builds_positions_once_and_holding_source_only_compares() {
    use crate::ledger::Request as F;
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let base=root.path().join("identity");
    let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
    let send=|runtime:&mut Runtime<Keys>,operation:F,service:&mut Service| {
        let response=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(operation)},service).unwrap();
        assert!(response.error.is_none(),"{:?}",response.error);response.finance.unwrap()
    };
    let candidate=send(&mut runtime,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{
        label:"隔离文件USD".into(),opening:"1000".parse().unwrap(),opening_ms:1000,
        evidence:"synthetic reviewed opening".into()},currency:Some("USD".into()),listing:None},&mut service);
    let account=send(&mut runtime,F::Confirm{token:candidate.preview.unwrap().token},&mut service).snapshot.unwrap().account;
    let security=send(&mut runtime,F::DefineSecurity{symbol:"ABC".into(),venue:"XNAS".into(),currency:"USD".into(),
        name:"合成ABC".into(),evidence:"synthetic independently reviewed mapping".into(),
        kind:nanfeng_core::securities::InstrumentKind::Stock,timezone:"America/New_York".into(),from_ms:1000},&mut service)
        .securities.into_iter().find(|s|s.symbol=="ABC").unwrap();
    let raw=format!("Trades,Header,{}\nTrades,Data,U_SYN,ABC,XNAS,USD,buy,2,100,1,0,2026-01-01T10:00:00Z,2026-01-02T10:00:00Z,synthetic original\n",nanfeng_core::broker_csv::HEADER.join(",")).into_bytes();
    let hash=nanfeng_core::research::bytes_hash(&raw);
    let archive=||F::FileArchive{name:"synthetic-trades.csv".into(),raw:raw.clone(),policy:crate::broker_adapter::Policy{
        date_format:"rfc3339".into(),offset_minutes:0,negative_commission:false,settlement_clock:"00:00:00".into()}};
    let file=send(&mut runtime,archive(),&mut service).file.unwrap();
    assert_eq!(file.raw_sha256,hash);
    assert_eq!(send(&mut runtime,archive(),&mut service).file.unwrap().id,file.id);
    let prepare=||F::FilePrepare{file_id:file.id.clone(),mappings:vec![nanfeng_storage::financial_files::Mapping{
        group:file.groups[0].id.clone(),account:account.id.clone(),listing:security.listing.clone()}]};
    let cancelled=send(&mut runtime,prepare(),&mut service).file_review.unwrap();
    send(&mut runtime,F::FileCancel{review_id:cancelled.id},&mut service);
    let uncommitted=send(&mut runtime,F::Read{account:account.id.clone()},&mut service).snapshot.unwrap();
    assert!(uncommitted.trades.is_empty());assert_eq!(uncommitted.view.cash.to_string(),"1000");
    let review=send(&mut runtime,prepare(),&mut service).file_review.unwrap();
    let confirm=serde_json::json!({"action":"file_confirm","review_id":review.id,"decisions":review.groups.iter().map(|g|
        serde_json::json!({"batch_id":g.batch_id,"decisions":g.preview.rows.iter().map(|row|
            serde_json::json!({"candidate_id":row.row.id,"choice":"import","reason":"explicit synthetic review"})).collect::<Vec<_>>()})
    ).collect::<Vec<_>>()});
    let receipt=send(&mut runtime,serde_json::from_value(confirm.clone()).unwrap(),&mut service).file_receipt.unwrap();
    assert_eq!(receipt.file_id,file.id);
    send(&mut runtime,serde_json::from_value(confirm).unwrap(),&mut service);
    let snapshot=send(&mut runtime,F::Read{account:account.id.clone()},&mut service).snapshot.unwrap();
    assert_eq!(snapshot.trades.len(),1);assert_eq!(snapshot.view.cash.to_string(),"799");
    assert_eq!(snapshot.view.positions[0].settled_quantity.to_string(),"2");
    assert_eq!(snapshot.view.positions[0].book_cost.to_string(),"201");
    assert_eq!(snapshot.trade_source_locations[&snapshot.trades[0].id].file_id,file.id);
    let source=send(&mut runtime,F::HoldingArchive{name:"synthetic-holdings.csv".into(),
        raw:b"ClientAccountID,CurrencyPrimary,AssetClass,Symbol,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nU_SYN,USD,STK,ABC,123,20260106,3,301,SUMMARY\n".to_vec(),
        cutoff_ms:1767657600000,offset_minutes:0},&mut service).holding_source.unwrap();
    let report=send(&mut runtime,serde_json::from_value(serde_json::json!({"action":"holding_compare","request":{
        "file_id":source.id,"scopes":[{"source_account":"U_SYN","account":account.id,"complete":true}],
        "mappings":[{"line":source.document.rows[0].line,"listing":security.listing}],"basis":"trade_date",
        "cost_compatible":false,"evidence":"explicit synthetic range and mapping review"}})).unwrap(),&mut service).holding_report.unwrap();
    assert_eq!(report.rows[0].quantity.difference.unwrap().to_string(),"-1");
    let unchanged=send(&mut runtime,F::Read{account:account.id.clone()},&mut service).snapshot.unwrap();
    assert_eq!(unchanged.trades.len(),1);assert_eq!(unchanged.view.cash.to_string(),"799");
    assert_eq!(unchanged.view.positions[0].settled_quantity.to_string(),"2");
    runtime.lock();
    let locked=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access,
        operation:Box::new(F::HoldingReportsPage{offset:0})},&mut service).unwrap();
    assert!(locked.error.is_some());assert!(locked.finance.is_none());
    drop(runtime);service.offline=true;
    let mut reopened=Runtime::open(base,keys).unwrap();
    let access=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
    let restored=reopened.dispatch(Request::Finance{key:profile().key(),access_id:access,
        operation:Box::new(F::Read{account:account.id})},&mut service).unwrap().finance.unwrap().snapshot.unwrap();
    assert_eq!(restored.trades.len(),1);assert_eq!(restored.view.positions[0].book_cost.to_string(),"201");
}

#[test]
fn file_and_holding_routes_reject_wrong_identity_and_stale_access_before_writes() {
    let root=tempfile::tempdir().unwrap();
    let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let operations=[
        json!({"action":"file_archive_activity","name":"blocked.csv","raw":[]}),
        json!({"action":"file_prepare","file_id":"absent","mappings":[]}),
        json!({"action":"file_confirm","review_id":"absent","decisions":[]}),
        json!({"action":"holding_archive","name":"blocked.csv","raw":[],"cutoff_ms":1000,"offset_minutes":0}),
        json!({"action":"holding_reports_page","offset":0}),
        json!({"action":"activity_cash_import_preview","file_id":"absent","source_line":8,"account":"absent","effective_ms":1000,"offset_minutes":0,"mapping_evidence":"synthetic"}),
        json!({"action":"activity_cash_import_confirm","token":"absent","distinct_reason":""}),
        json!({"action":"activity_cash_import_receipt","file_id":"absent","source_line":8}),
        json!({"action":"activity_cash_import_cancel","token":"absent"}),
        json!({"action":"activity_cash_compare","file_id":"absent","source_line":11,"account":"absent","cutoff_ms":1000,"offset_minutes":0,"mapping_evidence":"synthetic"}),
    ];
    for operation in operations {
        for stale in [false,true] {
            let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
            let result=runtime.dispatch(Request::Finance{
                key:if stale {profile().key()}else {"another-owner".into()},
                access_id:if stale {"stale-lease".into()}else {access},
                operation:Box::new(serde_json::from_value(operation.clone()).unwrap()),
            },&mut service).unwrap();
            assert_eq!(result.error.as_deref(),Some("IDENTITY_MISMATCH"));
            assert!(result.finance.is_none());assert!(result.profile.is_none());
        }
    }
    let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
    for operation in [crate::ledger::Request::FileSources{offset:0},crate::ledger::Request::HoldingSources{offset:0}] {
        let result=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(operation)},&mut service).unwrap();
        assert!(result.error.is_none());
        let finance=result.finance.unwrap();
        assert!(finance.accounts.is_empty());
        assert!(finance.holding_sources.is_none() || finance.holding_sources.as_ref().unwrap().is_empty());
    }
}

#[test]
fn frozen_analysis_reads_existing_owner_without_writes_and_rejects_old_access() {
    let root=tempfile::tempdir().unwrap();
    let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
    for operation in [crate::ledger::Request::SummaryHistory,
        crate::ledger::Request::PortfolioReturnHistoryPage{offset:0}] {
        let response=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),
            operation:Box::new(operation)},&mut service).unwrap();
        assert!(response.error.is_none(),"{:?}",response.error);
        let finance=response.finance.unwrap();
        assert!(finance.summary_history.as_ref().is_some_and(Vec::is_empty) ||
            finance.portfolio_return_history.as_ref().is_some_and(Vec::is_empty));
    }
    assert!(runtime.dispatch(accounts(access.clone()),&mut service).unwrap().finance.unwrap().accounts.is_empty());
    runtime.lock();
    let denied=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access,
        operation:Box::new(crate::ledger::Request::SummaryHistory)},&mut service).unwrap();
    assert!(denied.error.is_some());assert!(denied.finance.is_none());
}

#[test]
fn service_verified_identity_opens_existing_financial_owner_then_lock_refuses_read() {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let mut runtime=Runtime::open(root.path().join("identity"),keys.clone()).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let signed=runtime.dispatch(login(),&mut service).unwrap();
    assert!(signed.error.is_none(),"login: {:?}",signed.error);
    assert_eq!(signed.profile.as_ref().unwrap().user_id,profile().user_id);
    assert!(!serde_json::to_string(&signed).unwrap().contains("isolated-secret"));
    let access=signed.access_id;
    let response=runtime.dispatch(accounts(access.clone()),&mut service).unwrap();
    assert!(response.error.is_none(),"{:?}",response.error);
    assert!(response.finance.unwrap().unlocked);
    assert!(root.path().join("identity/finance").join(profile().key()).exists());
    runtime.lock();
    let denied=runtime.dispatch(accounts(access),&mut service).unwrap();
    assert!(denied.error.is_some());assert!(denied.finance.is_none());assert!(denied.profile.is_none());
    // A new runtime can only use the persisted, verified grant, never a renderer identity.
    drop(runtime);
    let mut reopened=Runtime::open(root.path().join("identity"),keys).unwrap();
    service.offline=true;
    let offline=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap();
    assert_eq!(offline.mode,"offline");
    assert!(reopened.dispatch(accounts(offline.access_id),&mut service).unwrap().finance.unwrap().unlocked);
}
#[test]
fn mismatched_provider_session_never_grants_a_financial_identity() {
    let root=tempfile::tempdir().unwrap();
    let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
    let result=runtime.dispatch(login(),&mut Service{mismatch:true,offline:false}).unwrap();
    assert_eq!(result.error.as_deref(),Some("IDENTITY_MISMATCH"));
    assert!(result.profile.is_none());assert!(result.access_id.is_empty());
    assert!(!root.path().join("identity/finance").join(profile().key()).exists());
}
#[test]
fn stale_access_and_logout_cannot_reenter_offline() {
    let root=tempfile::tempdir().unwrap();
    let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    runtime.dispatch(login(),&mut service).unwrap();
    let denied=runtime.dispatch(accounts("old-access".into()),&mut service).unwrap();
    assert_eq!(denied.error.as_deref(),Some("IDENTITY_MISMATCH"));
    let login=runtime.dispatch(login(),&mut service).unwrap();assert!(login.error.is_none(),"{:?}",login.error);service.offline=true;
    let logout=runtime.dispatch(Request::Logout,&mut service).unwrap();assert!(logout.error.is_none());
    assert!(runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().error.is_some());
}

#[test]
fn native_session_resume_reopens_with_new_key_adapter_and_preserves_financial_owner() {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let mut service=Service{mismatch:false,offline:false};
    let mut runtime=Runtime::open(root.path().join("identity"),keys.clone()).unwrap();
    let signed=runtime.dispatch(login(),&mut service).unwrap();
    let resume=runtime.resume_identity().unwrap();drop(runtime);
    let mut next=Runtime::open(root.path().join("identity"),keys).unwrap();
    next.restore_native_identity(resume,&mut service).unwrap();
    let read=next.dispatch(accounts(signed.access_id),&mut service).unwrap();
    assert!(read.finance.unwrap().unlocked);
    assert_eq!(read.profile.unwrap().key(),profile().key());
}

#[test]
fn unsupported_control_never_uses_engineering_owner_or_revokes_verified_identity() {
    let root=tempfile::tempdir().unwrap();
    let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let signed=runtime.dispatch(login(),&mut service).unwrap();
    let denied=runtime.dispatch(Request::Finance{key:profile().key(),access_id:signed.access_id.clone(),
        // Scheduler stop is now implemented; SyncView is still deliberately unsupported.
        operation:Box::new(crate::ledger::Request::SyncView)},&mut service).unwrap();
    assert_eq!(denied.error.as_deref(),Some("ANDROID_OPERATION_UNAVAILABLE"));
    assert!(denied.profile.is_some());assert!(denied.finance.is_none());
    assert!(runtime.dispatch(accounts(signed.access_id),&mut service).unwrap().finance.unwrap().accounts.is_empty());
}

#[test]
fn observed_online_revocation_is_persisted_before_any_offline_reentry() {
    struct Revoked;
    impl Transport for Revoked {
        fn post(&mut self,_path:&str,_body:Value,_token:Option<&str>)->Result<Value,String>{Err("DEVICE_REVOKED".into())}
    }
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let base=root.path().join("identity");
    let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
    runtime.dispatch(login(),&mut Service{mismatch:false,offline:false}).unwrap();
    let revoked=runtime.dispatch(Request::Check,&mut Revoked).unwrap();
    assert_eq!(revoked.error.as_deref(),Some("DEVICE_REVOKED"));
    assert!(revoked.profile.is_none());assert!(!revoked.profiles[0].offline_allowed);
    drop(runtime);
    let mut reopened=Runtime::open(base,keys).unwrap();
    let offline=reopened.dispatch(Request::Offline{key:profile().key()},&mut Revoked).unwrap();
    assert_eq!(offline.error.as_deref(),Some("DEVICE_REVOKED"));assert!(offline.finance.is_none());
}

#[test]
fn reviewed_account_source_confirms_once_and_rebuilds_after_offline_reopen() {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let base=root.path().join("identity");let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
    let mut service=Service{mismatch:false,offline:false};
    let signed=runtime.dispatch(login(),&mut service).unwrap();let access=signed.access_id;
    let request=|operation|Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(operation)};
    let candidate=runtime.dispatch(request(crate::ledger::Request::Preview{
        input:nanfeng_storage::ledger_workflow::Input::Account{label:"隔离来源账户".into(),opening:"123.45".parse().unwrap(),
            opening_ms:1000,evidence:"isolated manual source, explicitly reviewed".into()},currency:Some("USD".into()),listing:None}),&mut service).unwrap();
    assert!(candidate.error.is_none(),"{:?}",candidate.error);
    let preview=candidate.finance.unwrap().preview.unwrap();
    assert!(runtime.dispatch(accounts(access.clone()),&mut service).unwrap().finance.unwrap().accounts.is_empty(),"unconfirmed source cannot become a holding");
    let committed=runtime.dispatch(request(crate::ledger::Request::Confirm{token:preview.token.clone()}),&mut service).unwrap();
    let finance=committed.finance.unwrap();let snapshot=finance.snapshot.unwrap();
    assert_eq!(snapshot.account.opening.to_string(),"123.45");assert_eq!(snapshot.account.currency,"USD");
    assert_eq!(snapshot.view.cash.to_string(),"123.45");
    assert_eq!(snapshot.view.cash_fact_balance.to_string(),"123.45");
    assert_eq!(finance.accounts.len(),1);assert!(!finance.already_confirmed);
    let retry=runtime.dispatch(request(crate::ledger::Request::Confirm{token:preview.token}),&mut service).unwrap();
    assert!(retry.finance.unwrap().already_confirmed);
    drop(runtime);service.offline=true;
    let mut reopened=Runtime::open(base,keys).unwrap();
    let signed=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap();
    let read=Request::Finance{key:profile().key(),access_id:signed.access_id,operation:Box::new(crate::ledger::Request::Read{account:snapshot.account.id})};
    let restored=reopened.dispatch(read,&mut service).unwrap().finance.unwrap().snapshot.unwrap();
    assert_eq!(restored.account.opening.to_string(),"123.45");
    assert_eq!(restored.view.cash.to_string(),"123.45");
    assert_eq!(restored.account.evidence,"isolated manual source, explicitly reviewed");
}

#[test]
fn mobile_fund_screenshot_original_round_trip_and_scope() {
    std::thread::Builder::new().name("mobile-fund-original".into()).stack_size(8*1024*1024).spawn(|| {
        use crate::ledger::Request as F;
        let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
        let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
        runtime.dispatch(login(),&mut service).unwrap();
        let send=|r:&mut Runtime<Keys>,op:Value,s:&mut Service| {
            let operation:F=serde_json::from_value(op).unwrap();
            let response=r.dispatch(Request::Finance{key:profile().key(),access_id:r.access_id.clone(),operation:Box::new(operation)},s).unwrap();
            assert!(response.error.is_none(),"{:?}",response.error);serde_json::to_value(response.finance.unwrap()).unwrap()
        };
        let configured=send(&mut runtime,json!({"action":"fund_account_configure","platform":"southern","account_id":null,"label":"synthetic snapshot channel","enabled":true,"reason":"synthetic human review","confirmed":true}),&mut service);
        let id=configured["fund_profile"]["id"].as_str().unwrap().to_owned();
        let scope=send(&mut runtime,json!({"action":"fund_account_original_scope","profile_id":id}),&mut service)["fund_account_original_scope"].clone();
        let document=serde_json::to_vec(&json!({"version":"synthetic-screenshot-only","padding":"x".repeat(970000)})).unwrap();
        let hash=nanfeng_core::research::bytes_hash(&document);
        let original=json!({"id":"c".repeat(32),"scope":scope,"canonical_source":{"archive":"基金截图资产·synthetic"},"published_ms":100,"collected_ms":200,"document":document,"document_sha256":hash});
        send(&mut runtime,json!({"action":"fund_account_original_archive","profile_id":id,"original":original,"authorized":true}),&mut service);
        let rows=send(&mut runtime,json!({"action":"fund_originals","profile_id":id,"offset":0}),&mut service);
        assert_eq!(rows["fund_originals"]["rows"].as_array().unwrap().len(),1);
        let loaded=send(&mut runtime,json!({"action":"fund_original_candidate","profile_id":id,"original_id":"c".repeat(32)}),&mut service);
        assert_eq!(loaded["fund_account_original"],original);
        let mut forged=original.clone();forged["scope"]["owner"]=json!("f".repeat(32));forged["id"]=json!("d".repeat(32));
        let denied=runtime.dispatch(Request::Finance{key:profile().key(),access_id:runtime.access_id.clone(),operation:Box::new(serde_json::from_value(json!({"action":"fund_account_original_archive","profile_id":id,"original":forged,"authorized":true})).unwrap())},&mut service).unwrap();assert!(denied.error.is_some());
        drop(runtime);let mut runtime=Runtime::open(base,keys).unwrap();runtime.dispatch(login(),&mut service).unwrap();
        let reopened=send(&mut runtime,json!({"action":"fund_original_candidate","profile_id":id,"original_id":"c".repeat(32)}),&mut service);assert_eq!(reopened["fund_account_original"],original);
    }).unwrap().join().unwrap();
}
