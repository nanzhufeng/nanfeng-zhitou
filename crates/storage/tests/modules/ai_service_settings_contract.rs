use super::*;
use nanfeng_storage::{ai_service_settings::{Service, Settings}, managed::ManagedVault};
use nanfeng_core::{ai_routing::{Role,DisplayModel},ai_workflow::{ProviderBinding,ProviderCredentialRef,BindingVerification}};
fn service(owner:&str)->Service {
    Service {role:Role::Preliminary,display_model:DisplayModel::DeepSeekV4Pro,
        provider:ProviderBinding {provider:"synthetic-provider".into(),endpoint:Some("https://synthetic.example.invalid/v1/chat/completions".into()),
            model_id:Some("synthetic-model".into()),verification:BindingVerification::Configured},
        credential:ProviderCredentialRef {owner:owner.into(),provider:"synthetic-provider".into(),id:"33333333333333333333333333333333".into(),version:1}}
}
#[test]
fn connection_receipts_reopen_keep_all_attempts_and_reject_changed_config_or_unsafe_fields() {
    use nanfeng_storage::ai_service_settings::{ConnectionReceipt,ConnectionStatus,session_hash};
    use nanfeng_core::ai_workflow::{Usage,UsageKind,CostStatus};
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();cache.save_verified(&p,"fixture",&session(&p)).unwrap();
    let private=root.path().join("private");std::fs::create_dir(&private).unwrap();
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();
    let settings=a.save_ai_service_settings(0,vec![service(&p.user_id)]).unwrap();
    let pending=ConnectionReceipt {version:1,settings_revision:settings.revision,service:settings.services[0].clone(),session_hash:session_hash("synthetic-session"),attempt_id:"44444444444444444444444444444444".into(),started_ms:1,elapsed_ms:0,status:ConnectionStatus::ResultUnknown,actual_model:None,usage:Usage {input_tokens:None,output_tokens:None,cache_tokens:None,kind:UsageKind::Unknown},cost:CostStatus::Unknown};
    a.begin_ai_connection(&pending).unwrap();drop(a);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(a.read_ai_connection_receipts().unwrap(),vec![pending.clone()]);
    let mut success=pending.clone();success.status=ConnectionStatus::ResponseVerified;success.actual_model=success.service.provider.model_id.clone();a.finish_ai_connection(&pending,&success).unwrap();
    let mut retry=pending.clone();retry.attempt_id="55555555555555555555555555555555".into();retry.started_ms=2;a.begin_ai_connection(&retry).unwrap();
    a.save_ai_service_settings(settings.revision,settings.services.clone()).unwrap();assert!(a.finish_ai_connection(&retry,&success).is_err());
    let mut safe=retry.clone();safe.status=ConnectionStatus::ResponseVerified;safe.actual_model=safe.service.provider.model_id.clone();assert!(a.finish_ai_connection(&retry,&safe).is_err());
    assert_eq!(a.read_ai_connection_receipts().unwrap(),vec![retry.clone(),success.clone()]);drop(a);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(a.read_ai_connection_receipts().unwrap(),vec![retry,success.clone()]);
    for field in ["secret","raw_response","request","owner"] {let mut value=serde_json::to_value(&success).unwrap();value[field]="unsafe".into();assert!(serde_json::from_value::<ConnectionReceipt>(value).is_err());}
    drop(a);
    let path=private.join(p.key());let mut db=ManagedVault::open(&path,keys.clone()).unwrap();
    let mut unknown=serde_json::to_value(&pending).unwrap();unknown["version"]=99.into();let raw=unknown.to_string();
    db.database().write(|tx|tx.execute("UPDATE ai_connection_receipts SET value=?1 WHERE attempt_id=?2",rusqlite::params![raw,pending.attempt_id])).unwrap();drop(db);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();
    assert!(a.read_ai_connection_receipts().is_err());assert!(a.begin_ai_connection(&pending).is_err());drop(a);
    let mut db=ManagedVault::open(&path,keys.clone()).unwrap();let stored:String=db.database().read(|cn|cn.query_row("SELECT value FROM ai_connection_receipts WHERE attempt_id=?1",[pending.attempt_id.clone()],|r|r.get(0))).unwrap();assert_eq!(stored,raw);drop(db);
    let bob=profile("22222222222222222222222222222222");let grant=cache.save_verified(&bob,"fixture",&session(&bob)).unwrap();let mut b=PrivateWorkspace::open(&private,keys,grant).unwrap();assert!(b.read_ai_connection_receipts().unwrap().is_empty());assert!(b.begin_ai_connection(&pending).is_err());
}
#[test]
fn ai_settings_reopen_owner_isolation_conflict_and_old_preferences_do_not_replace_services() {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let alice=profile("11111111111111111111111111111111");let bob=profile("22222222222222222222222222222222");
    cache.save_verified(&alice,"fixture",&session(&alice)).unwrap();
    let private=root.path().join("private");std::fs::create_dir(&private).unwrap();
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&alice.key()).unwrap()).unwrap();
    assert_eq!(a.read_ai_service_settings().unwrap(),Settings {revision:0,services:vec![]});
    assert!(!a.read_preferences().unwrap().ai_execution_enabled);
    let saved=a.save_ai_service_settings(0,vec![service(&alice.user_id)]).unwrap();
    a.save_preferences(0,&Default::default(),true,None,false).unwrap();
    assert_eq!(a.read_ai_service_settings().unwrap(),saved);
    assert_eq!(a.save_ai_service_settings(0,vec![]).unwrap_err(),"AI_SETTINGS_CONFLICT");
    assert_eq!(a.read_ai_service_settings().unwrap(),saved);drop(a);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&alice.key()).unwrap()).unwrap();
    assert_eq!(a.read_ai_service_settings().unwrap(),saved);
    let grant_b=cache.save_verified(&bob,"fixture",&session(&bob)).unwrap();
    assert!(cache.offline(&alice.key()).is_err(),"switch-out continues to deny old offline access");
    let mut b=PrivateWorkspace::open(&private,keys.clone(),grant_b).unwrap();
    assert!(b.read_ai_service_settings().unwrap().services.is_empty());
    assert_eq!(b.save_ai_service_settings(0,saved.services.clone()).unwrap_err(),"AI_SETTINGS_INVALID");
    let mut wrong=service(&alice.user_id);wrong.credential.provider="another".into();
    assert!(a.save_ai_service_settings(1,vec![wrong]).is_err());
    for endpoint in ["https://:443/v1/chat/completions","https://example.invalid:not-a-port/v1/chat/completions","https:///v1/chat/completions","http://example.invalid/v1/chat/completions","https://user:secret@example.invalid/v1/chat/completions","https://example.invalid/v1/chat/completions?secret=x"] {
        let mut bad=service(&alice.user_id);bad.provider.endpoint=Some(endpoint.into());
        assert!(a.save_ai_service_settings(1,vec![bad]).is_err(),"{endpoint}");
    }
    for endpoint in ["https://example.invalid:443/v1/chat/completions","https://[::1]:8443/v1/chat/completions"] {
        let mut good=service(&alice.user_id);good.provider.endpoint=Some(endpoint.into());
        nanfeng_storage::ai_service_settings::validate(&alice.user_id,&[good]).unwrap();
    }
    assert_eq!(a.read_ai_service_settings().unwrap(),saved);
    let raw=serde_json::to_value(&saved).unwrap();for field in ["secret","raw","request"] {
        let mut bad=raw.clone();bad.as_object_mut().unwrap().insert(field.into(),"must not persist".into());
        assert!(serde_json::from_value::<Settings>(bad).is_err());
        let mut bad=raw.clone();bad["services"][0][field]="must not persist".into();assert!(serde_json::from_value::<Settings>(bad).is_err());
    }
}
#[test]
fn ai_settings_old_workspace_migrates_empty_and_unknown_version_is_not_overwritten() {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();cache.save_verified(&p,"fixture",&session(&p)).unwrap();
    let private=root.path().join("private");std::fs::create_dir(&private).unwrap();
    let a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();drop(a);
    let path=private.join(p.key());
    // Reconstruct the prior v3 schema only inside this disposable encrypted fixture.
    let mut db=ManagedVault::open(&path,keys.clone()).unwrap();db.database().write(|tx|tx.execute_batch(
        "DROP TABLE configuration_apply_receipts; DROP TABLE ai_service_pending_bindings; DROP TABLE ai_connection_receipts; DROP TABLE ai_service_settings; DELETE FROM __nf_schema_migrations WHERE version>=4;")).unwrap();drop(db);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();
    assert_eq!(a.read_ai_service_settings().unwrap(),Settings {revision:0,services:vec![]});assert!(!a.read_preferences().unwrap().ai_execution_enabled);drop(a);
    let mut db=ManagedVault::open(&path,keys.clone()).unwrap();db.database().write(|tx|tx.execute(
        "UPDATE ai_service_settings SET value='{\"version\":99,\"services\":[]}'",[])).unwrap();drop(db);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();
    assert_eq!(a.read_ai_service_settings().unwrap_err(),"AI_SETTINGS_VERSION_UNSUPPORTED");
    assert_eq!(a.save_ai_service_settings(0,vec![]).unwrap_err(),"AI_SETTINGS_VERSION_UNSUPPORTED");
}

#[test]
fn current_and_historical_service_bindings_preserve_provider_model_ids_on_reopen() {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();cache.save_verified(&p,"fixture",&session(&p)).unwrap();
    let private=root.path().join("private");std::fs::create_dir(&private).unwrap();
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();
    let mut old=service(&p.user_id);old.provider.model_id=Some("my-preserved-custom-model".into());
    let before=a.save_ai_service_settings(0,vec![old.clone()]).unwrap();drop(a);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(a.read_ai_service_settings().unwrap(),before);
    let mut current=old.clone();current.display_model=DisplayModel::DeepSeekV4Pro0813;current.provider.model_id=Some("deepseek/deepseek-v4-pro-0813".into());
    let saved=a.save_ai_service_settings(before.revision,vec![current.clone()]).unwrap();assert_eq!(current.credential,old.credential);drop(a);
    let mut a=PrivateWorkspace::open(&private,keys,cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(a.read_ai_service_settings().unwrap(),saved);
}
