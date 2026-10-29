use crate as nanfeng_storage;
use nanfeng_storage::{credentials::{KeyId,KeyRepository,CredentialError},vault::DatabaseKey,identity_workspace::{IdentityCache,PrivateWorkspace,Profile,ADAPTER},configuration_backup::{preflight,RecoveredConfiguration,MAX_PACKAGE},ai_service_settings::Service,recovery::RecoveryCode};
use nanfeng_core::auth::AuthenticatedSession;
use std::{sync::{Arc,Mutex},collections::{HashMap,BTreeMap}};
#[derive(Default)]struct TestKeys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for TestKeys{
 fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{let mut all=self.0.lock().unwrap();if all.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}let mut bytes=[0;32];getrandom::fill(&mut bytes).unwrap();all.insert(id.to_string(),bytes);Ok(DatabaseKey::from_bytes(bytes))}
 fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)}
}
fn profile(id:&str)->Profile{Profile{authority:"a".repeat(32),user_id:id.into(),username:id.into(),email:"fixture@example.test".into(),device_id:"d".repeat(32),device_label:"test".into(),verified_ms:100,expires_ms:200}}
fn session(p:&Profile)->AuthenticatedSession{AuthenticatedSession::new(p.user_id.clone(),ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap()}
#[test]
fn configuration_backup_nonempty_owner_source_unchanged_and_encrypted_export(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"configuration-no-export-session",&session(&p)).unwrap();
 std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),grant).unwrap();
 let before=workspace.save_preferences(0,&BTreeMap::from([("backup_recovery".into(),nanfeng_storage::workspace_preferences::FeatureReviewChoice::Keep)]),true,Some("CNY"),false).unwrap();
 let destination=root.path().join("configuration.nfzcfg");let exported=workspace.export_configuration_backup(&destination).map_err(|_|"Configuration backup missing").unwrap();
 assert_eq!(workspace.read_preferences().unwrap(),before);
 assert!(exported.bytes>0);let raw=std::fs::read(destination).unwrap();assert!(!raw.windows(b"configuration-no-export-session".len()).any(|w|w==b"configuration-no-export-session"));
}
fn bound_service(owner:&str)->Service{
 use nanfeng_core::{ai_routing::{Role,DisplayModel},ai_workflow::{ProviderBinding,ProviderCredentialRef,BindingVerification}};
 Service{role:Role::Preliminary,display_model:DisplayModel::DeepSeekV4Pro,
  provider:ProviderBinding{provider:"synthetic-provider".into(),endpoint:Some("https://synthetic.example.invalid/v1/chat/completions".into()),model_id:Some("synthetic-model".into()),verification:BindingVerification::Configured},
  credential:ProviderCredentialRef{owner:owner.into(),provider:"synthetic-provider".into(),id:"3".repeat(32),version:1}}
}
#[test]
fn configuration_backup_nonempty_ai_safe_definition_cancel_new_readonly_and_cold_reopen(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"not-in-config-session",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),grant).unwrap();
 let prefs=workspace.save_preferences(0,&BTreeMap::from([("backup_recovery".into(),nanfeng_storage::workspace_preferences::FeatureReviewChoice::Keep)]),true,Some("CNY"),true).unwrap();
 let ai=workspace.save_ai_service_settings(0,vec![bound_service(&p.user_id)]).unwrap();let key_count=keys.0.lock().unwrap().len();
 let destination=root.path().join("configuration.nfzcfg");let export=workspace.export_configuration_backup(&destination).unwrap();
 assert_eq!(keys.0.lock().unwrap().len(),key_count,"export must not register temporary snapshot keys in the platform store");
 let material=RecoveryCode::parse(&export.material.expose()).unwrap();let prepared=preflight(&destination,&material,&p,root.path()).unwrap();
 let snapshot=prepared.snapshot().clone();assert_eq!(snapshot.preferences,prefs);assert_eq!(snapshot.ai.revision,1);assert_eq!(snapshot.ai.services.len(),1);
 assert_eq!(snapshot.ai.services[0].provider,"synthetic-provider");assert_eq!(snapshot.ai.services[0].model_id,"synthetic-model");
 let dto=serde_json::to_string(&snapshot).unwrap();for forbidden in ["credential","session_hash","not-in-config-session",&"3".repeat(32)]{assert!(!dto.contains(forbidden),"portable snapshot must exclude credential references and sessions")}
 let target=root.path().join("recovered");drop(prepared);assert!(!target.exists());
 assert!(preflight(&destination,&material,&profile("22222222222222222222222222222222"),root.path()).is_err());
 let mut recovered=preflight(&destination,&material,&p,root.path()).unwrap().confirm(&target,keys.clone(),&p).unwrap();assert_eq!(recovered.reread(&p,root.path()).unwrap(),&snapshot);
 assert_eq!(workspace.read_preferences().unwrap(),prefs);assert_eq!(workspace.read_ai_service_settings().unwrap(),ai);
 assert!(preflight(&destination,&material,&p,root.path()).unwrap().confirm(&target,keys.clone(),&p).is_err());drop(recovered);
 let cold=RecoveredConfiguration::open(&target,keys,&p,root.path()).unwrap();assert_eq!(cold.snapshot(),&snapshot);
}
#[test]
fn configuration_backup_wrong_material_oversize_and_existing_destination_preserve_source(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"scope-only",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys,grant).unwrap();let before=workspace.configuration_snapshot().unwrap();
 let a=root.path().join("a.nfzcfg");let b=root.path().join("b.nfzcfg");let export=workspace.export_configuration_backup(&a).unwrap();let other=workspace.export_configuration_backup(&b).unwrap();let raw=std::fs::read(&a).unwrap();
 assert!(workspace.export_configuration_backup(&a).is_err());assert_eq!(std::fs::read(&a).unwrap(),raw);
 assert!(preflight(&a,&other.material,&p,root.path()).is_err());
 let large=root.path().join("large.nfzcfg");std::fs::File::create(&large).unwrap().set_len(MAX_PACKAGE+1).unwrap();assert!(preflight(&large,&export.material,&p,root.path()).is_err());
 let changed=root.path().join("changed.nfzcfg");let mut bytes=raw.clone();let last=bytes.len()-1;bytes[last]^=1;std::fs::write(&changed,bytes).unwrap();assert!(preflight(&changed,&export.material,&p,root.path()).is_err());
 assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 assert!(!std::fs::read_dir(root.path()).unwrap().any(|e|e.unwrap().file_name().to_string_lossy().starts_with("configuration-snapshot-")));
}
#[test]
fn configuration_backup_foreign_migration_view_is_rejected_before_content_query(){
 use nanfeng_storage::vault::{EncryptedDatabase,VaultError};
 let root=tempfile::tempdir().unwrap();let path=root.path().join("untrusted.sqlite3");let key=DatabaseKey::generate().unwrap();
 let mut db=EncryptedDatabase::create(&path,Some(&key)).unwrap();
 db.write(|tx|tx.execute_batch("DROP TABLE __nf_schema_migrations; CREATE VIEW __nf_schema_migrations AS SELECT version,name,checksum FROM foreign_content_must_not_be_queried")).unwrap();drop(db);
 let error=EncryptedDatabase::open(&path,Some(&key)).err().unwrap();
 assert!(matches!(error,VaultError::MigrationMismatch),"must reject metadata DDL rather than executing the foreign VIEW: {error}");
}
#[test]
fn configuration_backup_restore_cas_keeps_definition_pending_disables_ai_and_rolls_back_conflict(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"source-only",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),grant).unwrap();
 workspace.save_preferences(0,&BTreeMap::from([("backup_recovery".into(),nanfeng_storage::workspace_preferences::FeatureReviewChoice::Keep)]),true,Some("CNY"),true).unwrap();workspace.save_ai_service_settings(0,vec![bound_service(&p.user_id)]).unwrap();
 let snapshot=workspace.configuration_snapshot().unwrap();
 workspace.save_preferences(1,&BTreeMap::new(),false,Some("USD"),true).unwrap();workspace.save_ai_service_settings(1,vec![]).unwrap();let before=workspace.configuration_snapshot().unwrap();
 assert!(workspace.apply_configuration_snapshot(&snapshot,1,2,true).is_err());assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 assert!(workspace.apply_configuration_snapshot(&snapshot,2,2,false).is_err());assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 let result=workspace.apply_configuration_snapshot(&snapshot,2,2,true).unwrap();assert!(result.changed);assert_eq!(result.preferences_revision,3);assert_eq!(result.ai_revision,3);assert!(!result.ai_execution_enabled);assert_eq!(result.unbound_services,1);
 let applied=workspace.configuration_snapshot().unwrap();assert_eq!(applied.ai.services,snapshot.ai.services);assert_eq!(applied.preferences.feature_review,snapshot.preferences.feature_review);assert_eq!(applied.preferences.report_currency,Some("CNY".into()));assert!(applied.preferences.hide_financial_data);assert!(!applied.preferences.ai_execution_enabled);
 assert!(workspace.read_ai_service_settings().unwrap().services.is_empty(),"restored definitions must never reuse old credential bindings");
 assert!(workspace.apply_configuration_snapshot(&snapshot,2,2,true).is_err());assert_eq!(workspace.configuration_snapshot().unwrap(),applied);
 let stable=workspace.apply_configuration_snapshot(&snapshot,3,3,true).unwrap();assert!(!stable.changed);assert_eq!((stable.preferences_revision,stable.ai_revision),(3,3));
 drop(workspace);let mut cold=PrivateWorkspace::open(&root.path().join("private"),keys,cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(cold.configuration_snapshot().unwrap(),applied);assert_eq!(cold.read_ai_pending_bindings().unwrap(),snapshot.ai.services);
 cold.save_ai_service_settings(3,vec![bound_service(&p.user_id)]).unwrap();assert!(cold.read_ai_pending_bindings().unwrap().is_empty());assert_eq!(cold.configuration_snapshot().unwrap().ai.services,snapshot.ai.services);assert!(!cold.read_preferences().unwrap().ai_execution_enabled);
}
#[test]
fn configuration_backup_current_zero_safe_noop_never_rebuilds_revisions(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"noop",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys,grant).unwrap();let snapshot=workspace.configuration_snapshot().unwrap();
 let result=workspace.apply_configuration_snapshot(&snapshot,0,0,true).unwrap();assert!(!result.changed);assert_eq!((result.preferences_revision,result.ai_revision),(0,0));assert!(!result.ai_execution_enabled);assert_eq!(workspace.configuration_snapshot().unwrap(),snapshot);
}
#[test]
fn configuration_backup_atomic_second_owner_failure_rolls_back_both_original_rows(){
 use nanfeng_storage::vault::EncryptedDatabase;
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"transaction",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),grant).unwrap();let before=workspace.configuration_snapshot().unwrap();let mut replacement=before.clone();replacement.preferences.hide_financial_data=true;replacement.preferences.report_currency=Some("CNY".into());replacement.ai.services=vec![nanfeng_storage::ai_service_settings::PortableService::from_bound(&bound_service(&p.user_id))];
 // A bounded SQLite write failure at the real persistence seam, only in this disposable fixture.
 let files=std::fs::read_dir(root.path().join("private").join(p.key())).unwrap().map(|e|e.unwrap().path()).filter(|p|p.extension().is_some_and(|v|v=="db")).collect::<Vec<_>>();assert_eq!(files.len(),1);
 let id:KeyId=files[0].file_stem().unwrap().to_str().unwrap().strip_prefix("data-").unwrap().parse().unwrap();let key=keys.load(&id).unwrap();let mut fault=EncryptedDatabase::open(&files[0],Some(&key)).unwrap();
 fault.write(|tx|tx.execute_batch("CREATE TRIGGER config_fixture_failure BEFORE UPDATE ON ai_service_pending_bindings BEGIN SELECT RAISE(ABORT,'bounded fixture write failure'); END")).unwrap();
 assert!(workspace.apply_configuration_snapshot(&replacement,0,0,true).is_err());assert_eq!(workspace.configuration_snapshot().unwrap(),before);
 fault.write(|tx|tx.execute_batch("DROP TRIGGER config_fixture_failure")).unwrap();drop(fault);
 assert!(workspace.apply_configuration_snapshot(&replacement,0,0,true).unwrap().changed);assert_eq!(workspace.configuration_snapshot().unwrap().ai.services,replacement.ai.services);
}
#[test]
fn configuration_backup_managed_metadata_view_and_wrong_key_have_distinct_safe_failures(){
 use nanfeng_storage::{managed::{ManagedVault,ManagedVaultError},vault::{EncryptedDatabase,VaultError}};
 let root=tempfile::tempdir().unwrap();let key=DatabaseKey::generate().unwrap();let path=root.path().join("keyed.db");drop(EncryptedDatabase::create(&path,Some(&key)).unwrap());let wrong=DatabaseKey::generate().unwrap();assert!(matches!(EncryptedDatabase::open(&path,Some(&wrong)).err().unwrap(),VaultError::InvalidVault));
 let keys=Arc::new(TestKeys::default());let dir=root.path().join("managed");let mut vault=ManagedVault::create(&dir,keys.clone()).unwrap();vault.database().write(|tx|tx.execute_batch("DROP TABLE __nf_vault_identity; CREATE VIEW __nf_vault_identity AS SELECT * FROM foreign_content_must_not_be_queried")).unwrap();drop(vault);
 assert!(matches!(ManagedVault::open(&dir,keys).err().unwrap(),ManagedVaultError::Vault(VaultError::MigrationMismatch)));
}
#[test]
fn configuration_backup_apply_durable_original_receipt_deduplicates_after_cold_and_rejects_id_reuse(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"durable",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),grant).unwrap();let mut snapshot=workspace.configuration_snapshot().unwrap();snapshot.preferences.hide_financial_data=true;let id="9".repeat(32);
 let result=workspace.apply_configuration_snapshot_with_receipt(&id,&snapshot,0,0,true).unwrap();assert!(result.changed);assert_eq!(result.preferences_revision,1);assert_eq!(workspace.configuration_apply_receipt(&id).unwrap(),Some(result.clone()));
 assert_eq!(workspace.apply_configuration_snapshot_with_receipt(&id,&snapshot,0,0,true).unwrap(),result);assert_eq!(workspace.read_preferences().unwrap().revision,1);drop(workspace);
 let mut cold=PrivateWorkspace::open(&root.path().join("private"),keys,cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(cold.configuration_apply_receipt(&id).unwrap(),Some(result.clone()));assert_eq!(cold.apply_configuration_snapshot_with_receipt(&id,&snapshot,0,0,true).unwrap(),result);
 let before=cold.configuration_snapshot().unwrap();snapshot.preferences.report_currency=Some("USD".into());assert!(cold.apply_configuration_snapshot_with_receipt(&id,&snapshot,0,0,true).is_err());assert_eq!(cold.configuration_snapshot().unwrap(),before);assert_eq!(cold.configuration_apply_receipt(&"8".repeat(32)).unwrap(),None);
}

#[test]
fn configuration_backup_final_receipt_insert_failure_rolls_back_all_owners_and_cold_retry(){
 use nanfeng_storage::vault::EncryptedDatabase;
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile("11111111111111111111111111111111");
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"receipt-fault",&session(&p)).unwrap();std::fs::create_dir(root.path().join("private")).unwrap();
 let mut workspace=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),grant).unwrap();
 let before=workspace.configuration_snapshot().unwrap();let mut replacement=before.clone();replacement.preferences.hide_financial_data=true;replacement.ai.services=vec![nanfeng_storage::ai_service_settings::PortableService::from_bound(&bound_service(&p.user_id))];let receipt="8".repeat(32);
 let files=std::fs::read_dir(root.path().join("private").join(p.key())).unwrap().map(|e|e.unwrap().path()).filter(|p|p.extension().is_some_and(|v|v=="db")).collect::<Vec<_>>();assert_eq!(files.len(),1);
 let key_id:KeyId=files[0].file_stem().unwrap().to_str().unwrap().strip_prefix("data-").unwrap().parse().unwrap();let key=keys.load(&key_id).unwrap();let mut fault=EncryptedDatabase::open(&files[0],Some(&key)).unwrap();
 fault.write(|tx|tx.execute_batch("CREATE TRIGGER config_receipt_fixture_failure BEFORE INSERT ON configuration_apply_receipts BEGIN SELECT RAISE(ABORT,'bounded receipt failure'); END")).unwrap();
 assert!(workspace.apply_configuration_snapshot_with_receipt(&receipt,&replacement,0,0,true).is_err());assert_eq!(workspace.configuration_snapshot().unwrap(),before);assert_eq!(workspace.configuration_apply_receipt(&receipt).unwrap(),None);assert!(workspace.read_ai_pending_bindings().unwrap().is_empty());drop(workspace);
 let mut cold=PrivateWorkspace::open(&root.path().join("private"),keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();assert_eq!(cold.configuration_snapshot().unwrap(),before);assert_eq!(cold.configuration_apply_receipt(&receipt).unwrap(),None);
 fault.write(|tx|tx.execute_batch("DROP TRIGGER config_receipt_fixture_failure")).unwrap();drop(fault);
 let applied=cold.apply_configuration_snapshot_with_receipt(&receipt,&replacement,0,0,true).unwrap();assert!(applied.changed);assert_eq!(applied.unbound_services,1);assert_eq!(cold.configuration_apply_receipt(&receipt).unwrap(),Some(applied));assert_eq!(cold.read_ai_pending_bindings().unwrap(),replacement.ai.services);
}
