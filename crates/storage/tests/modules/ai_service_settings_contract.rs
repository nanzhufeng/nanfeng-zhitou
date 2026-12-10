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
fn replacing_a_shared_role_keeps_both_provider_keys_after_reopen() {
    use nanfeng_storage::provider_credentials::ProviderKeyRepository;
    use zeroize::Zeroizing;

    struct ProviderKeys(Vec<(ProviderCredentialRef, &'static str)>);
    impl ProviderKeyRepository for ProviderKeys {
        fn load(&self, reference: &ProviderCredentialRef) -> Result<Zeroizing<String>, &'static str> {
            self.0.iter().find(|(key, _)| key == reference)
                .map(|(_, secret)| Zeroizing::new((*secret).to_owned())).ok_or("missing fixture key")
        }
    }

    for router_first in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let p = profile("11111111111111111111111111111111");
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        cache.save_verified(&p,"fixture",&session(&p)).unwrap();
        let private = root.path().join("private");
        std::fs::create_dir(&private).unwrap();
        let mut workspace = PrivateWorkspace::open(&private, keys.clone(), cache.offline(&p.key()).unwrap()).unwrap();
        workspace.save_preferences(0,&Default::default(),true,None,true).unwrap();

        let mut router = service(&p.user_id);
        router.provider.provider = "OpenRouter".into();
        router.provider.endpoint = Some("https://openrouter.ai/api/v1/chat/completions".into());
        router.credential.provider = router.provider.provider.clone();
        let mut deepseek = service(&p.user_id);
        deepseek.provider.provider = "deepseek".into();
        deepseek.provider.endpoint = Some("https://api.deepseek.com/v1/chat/completions".into());
        deepseek.credential.provider = deepseek.provider.provider.clone();
        deepseek.credential.id = "44444444444444444444444444444444".into();
        let secrets = ProviderKeys(vec![(router.credential.clone(),"router-fixture-secret"),
            (deepseek.credential.clone(),"deepseek-fixture-secret")]);
        let (first, second) = if router_first {(router,deepseek)} else {(deepseek,router)};
        drop(workspace);

        // Pre-upgrade settings contained the first key only in its model binding.
        let old_value = serde_json::json!({"version":1,"services":[first.clone()]}).to_string();
        let mut vault = ManagedVault::open(&private.join(p.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute("UPDATE ai_service_settings SET revision=1,value=?1",[old_value])).unwrap();
        drop(vault);

        let mut workspace = PrivateWorkspace::open(&private, keys.clone(), cache.offline(&p.key()).unwrap()).unwrap();
        let migrated = workspace.read_ai_service_settings().unwrap();
        assert_eq!(migrated.provider_keys[0].credential, first.credential);
        assert!(workspace.save_ai_service_settings_checked(1, vec![second.clone()], |_| Err("unreadable".into())).is_err());
        assert_eq!(workspace.read_ai_service_settings().unwrap(), migrated);
        let receipt = workspace.save_ai_service_settings_checked(1, vec![second.clone()], |service| {
            secrets.load(&service.credential).map(drop).map_err(str::to_owned)
        }).unwrap();
        assert_eq!(receipt.services, vec![second]);
        assert_eq!(receipt.provider_keys.len(), 2);
        drop(workspace);

        let mut workspace = PrivateWorkspace::open(&private, keys.clone(), cache.offline(&p.key()).unwrap()).unwrap();
        assert_eq!(workspace.read_ai_service_settings().unwrap(), receipt);
        for (reference, secret) in &secrets.0 {
            assert_eq!(workspace.reveal_saved_provider_key(receipt.revision, reference, &secrets).unwrap().as_str(), *secret);
            assert_eq!(workspace.reveal_saved_provider_key(1, reference, &secrets).unwrap_err(), "AI_CREDENTIAL_STALE");
        }
        let mut foreign = first.credential.clone();
        foreign.owner = "22222222222222222222222222222222".into();
        assert_eq!(workspace.reveal_saved_provider_key(receipt.revision, &foreign, &secrets).unwrap_err(), "AI_CREDENTIAL_STALE");
        let rebound = workspace.save_ai_service_settings_checked(receipt.revision, vec![first], |service| {
            secrets.load(&service.credential).map(drop).map_err(str::to_owned)
        }).unwrap();
        assert_eq!(rebound.provider_keys.len(), 2);
        for (reference, secret) in &secrets.0 {
            assert_eq!(workspace.reveal_saved_provider_key(rebound.revision, reference, &secrets).unwrap().as_str(), *secret);
        }
        let snapshot = workspace.configuration_snapshot().unwrap();
        let portable = serde_json::to_string(&snapshot).unwrap();
        assert!(secrets.0.iter().all(|(reference, secret)| !portable.contains(&reference.id) && !portable.contains(secret)));
        workspace.apply_configuration_snapshot(&snapshot, snapshot.preferences.revision, rebound.revision, true).unwrap();
        assert!(workspace.read_ai_service_settings().unwrap().provider_keys.is_empty());
    }
}
#[test]
fn connection_tests_use_saved_platform_keys_without_saving_routes() {
    use nanfeng_core::ai_workflow::{CostStatus, Usage, UsageKind};
    use nanfeng_storage::ai_service_settings::{session_hash, ConnectionReceipt, ConnectionStatus};

    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let profile = profile("11111111111111111111111111111111");
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let mut workspace = PrivateWorkspace::open(&private, keys, cache.offline(&profile.key()).unwrap()).unwrap();

    let mut router = service(&profile.user_id);
    router.display_model = DisplayModel::DeepSeekV4Pro0813;
    router.provider.provider = "OpenRouter".into();
    router.provider.endpoint = Some("https://openrouter.ai/api/v1/chat/completions".into());
    router.provider.model_id = Some("deepseek/deepseek-v4-pro-0813".into());
    router.credential.provider = router.provider.provider.clone();
    let mut direct = router.clone();
    direct.provider.provider = "DeepSeek".into();
    direct.provider.endpoint = Some("https://api.deepseek.com/v1/chat/completions".into());
    direct.provider.model_id = Some("deepseek-v4-pro".into());
    direct.credential.provider = direct.provider.provider.clone();
    direct.credential.id = "44444444444444444444444444444444".into();
    let saved_router = workspace.save_ai_service_settings(0, vec![router.clone()]).unwrap();
    let settings = workspace.save_ai_service_settings(saved_router.revision, vec![direct.clone()]).unwrap();

    let mut router_flash = router.clone();
    router_flash.role = Role::BackgroundEvidence;
    router_flash.display_model = DisplayModel::DeepSeekV41Flash1017;
    router_flash.provider.model_id = Some("deepseek/deepseek-v4.1-flash-1017".into());
    let mut direct_flash = direct.clone();
    direct_flash.role = router_flash.role;
    direct_flash.display_model = router_flash.display_model;
    direct_flash.provider.model_id = Some("deepseek-flash".into());
    assert!(!settings.services.contains(&router_flash));
    assert!(!settings.services.contains(&direct_flash));

    let pending = ConnectionReceipt {
        version: 1,
        settings_revision: settings.revision,
        service: router_flash.clone(),
        session_hash: session_hash("synthetic-session"),
        attempt_id: "55555555555555555555555555555555".into(),
        started_ms: 1,
        elapsed_ms: 0,
        status: ConnectionStatus::ResultUnknown,
        actual_model: None,
        usage: Usage { input_tokens: None, output_tokens: None, cache_tokens: None, kind: UsageKind::Unknown },
        cost: CostStatus::Unknown,
    };
    workspace.begin_ai_connection(&pending).unwrap();
    let direct_pending = ConnectionReceipt {
        service: direct_flash.clone(),
        attempt_id: "66666666666666666666666666666666".into(),
        started_ms: 2,
        ..pending.clone()
    };
    workspace.begin_ai_connection(&direct_pending).unwrap();
    let done = ConnectionReceipt {
        status: ConnectionStatus::ResponseVerified,
        actual_model: direct_flash.provider.model_id.clone(),
        ..direct_pending.clone()
    };
    workspace.finish_ai_connection(&direct_pending, &done).unwrap();
    assert_eq!(workspace.latest_ai_connection(&router_flash).unwrap(), Some(pending.clone()));
    assert_eq!(workspace.latest_ai_connection(&direct_flash).unwrap(), Some(done));

    let wrong_id = ProviderBinding { model_id: Some("other-model".into()), ..router_flash.provider.clone() };
    let wrong_endpoint = ProviderBinding {
        endpoint: Some("https://other.invalid/chat/completions".into()),
        ..router_flash.provider.clone()
    };
    let different_key = ProviderCredentialRef { version: 2, ..router_flash.credential.clone() };
    let foreign_key = ProviderCredentialRef { owner: "77777777777777777777777777777777".into(), ..router_flash.credential.clone() };
    let invalid_attempts = [
        Service { provider: wrong_id, ..router_flash.clone() },
        Service { provider: wrong_endpoint, ..router_flash.clone() },
        Service { credential: different_key, ..router_flash.clone() },
        Service { credential: foreign_key, ..router_flash.clone() },
        Service { credential: direct.credential, ..router_flash.clone() },
    ];
    for service in invalid_attempts {
        let invalid = ConnectionReceipt { service, ..pending.clone() };
        assert!(workspace.begin_ai_connection(&invalid).is_err());
    }
    let stale = ConnectionReceipt { settings_revision: saved_router.revision, ..pending };
    assert_eq!(workspace.begin_ai_connection(&stale).unwrap_err(), "AI_CONNECTION_STALE");
    assert_eq!(workspace.read_ai_service_settings().unwrap(), settings);
    assert_eq!(workspace.read_ai_connection_receipts().unwrap().len(), 2);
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
    assert_eq!(a.read_ai_service_settings().unwrap(),Settings {revision:0,services:vec![],provider_keys:vec![]});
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
        "DROP TABLE broker_secret_bindings;
         DROP TABLE configuration_apply_receipts;
         DROP TABLE ai_service_pending_bindings;
         DROP TABLE ai_connection_receipts;
         DROP TABLE ai_service_settings;
         DELETE FROM __nf_schema_migrations WHERE version>=4;")).unwrap();drop(db);
    let mut a=PrivateWorkspace::open(&private,keys.clone(),cache.offline(&p.key()).unwrap()).unwrap();
    assert_eq!(a.read_ai_service_settings().unwrap(),Settings {revision:0,services:vec![],provider_keys:vec![]});assert!(!a.read_preferences().unwrap().ai_execution_enabled);drop(a);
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

#[test]
fn reveal_saved_provider_key_requires_enabled_ai_and_the_current_owner_revision_and_reference() {
    use nanfeng_storage::provider_credentials::ProviderKeyRepository;
    use std::cell::Cell;
    use zeroize::Zeroizing;

    struct FixtureKey<'a> {
        reference: &'a ProviderCredentialRef,
        reads: Cell<usize>,
    }
    impl ProviderKeyRepository for FixtureKey<'_> {
        fn load(&self, reference: &ProviderCredentialRef) -> Result<Zeroizing<String>, &'static str> {
            assert_eq!(reference, self.reference);
            self.reads.set(self.reads.get() + 1);
            Ok(Zeroizing::new("SYNTHETIC_STORED_KEY".into()))
        }
    }

    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let alice = profile("11111111111111111111111111111111");
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let mut workspace = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();
    let saved = workspace.save_ai_service_settings(0, vec![service(&alice.user_id)]).unwrap();
    let reference = &saved.services[0].credential;
    let key_store = FixtureKey { reference, reads: Cell::new(0) };
    assert!(workspace.reveal_saved_provider_key(saved.revision, reference, &key_store).is_err());
    workspace.save_preferences(0, &Default::default(), false, None, true).unwrap();

    for mismatched in [
        ProviderCredentialRef { owner: "22222222222222222222222222222222".into(), ..reference.clone() },
        ProviderCredentialRef { version: 2, ..reference.clone() },
        ProviderCredentialRef { id: "55555555555555555555555555555555".into(), ..reference.clone() },
    ] {
        assert!(workspace.reveal_saved_provider_key(saved.revision, &mismatched, &key_store).is_err());
    }
    assert!(workspace.reveal_saved_provider_key(0, reference, &key_store).is_err());
    assert_eq!(key_store.reads.get(), 0);
    drop(workspace);

    let mut workspace = PrivateWorkspace::open(&private, keys, cache.offline(&alice.key()).unwrap()).unwrap();
    assert_eq!(workspace.reveal_saved_provider_key(saved.revision, reference, &key_store).unwrap().as_str(), "SYNTHETIC_STORED_KEY");
    let current = workspace.save_ai_service_settings(saved.revision, vec![]).unwrap();
    assert!(workspace.reveal_saved_provider_key(current.revision, reference, &key_store).is_err());
    assert_eq!(key_store.reads.get(), 1);
    assert!(!serde_json::to_string(&saved).unwrap().contains("SYNTHETIC_STORED_KEY"));
}

#[test]
fn saving_a_latest_model_consumes_a_restored_older_model_for_the_same_role() {
    use nanfeng_storage::ai_service_settings::PortableService;

    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let owner = profile("11111111111111111111111111111111");
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let grant = cache.offline(&owner.key()).unwrap();
    let mut workspace = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();

    let previous = [
        (Role::BackgroundEvidence, DisplayModel::DeepSeekV4Flash),
        (Role::CoreJudgment, DisplayModel::Gpt61Sol),
        (Role::IndependentReview, DisplayModel::ClaudeOpus55),
        (Role::EvidenceOnly, DisplayModel::Grok47),
    ].map(|(role, display_model)| Service { role, display_model, ..service(&owner.user_id) });
    let original = workspace.save_ai_service_settings(0, previous.to_vec()).unwrap();
    drop(workspace);

    let pending = PortableService::from_bound(&service(&owner.user_id));
    let unrelated_pending = PortableService::from_bound(&Service {
        role: Role::CoreJudgment,
        display_model: DisplayModel::Gpt62Sol,
        ..service(&owner.user_id)
    });
    let mut vault = ManagedVault::open(&private.join(owner.key()), keys.clone()).unwrap();
    let encoded = serde_json::json!({"version":1,"services":[pending.clone(), unrelated_pending.clone()]}).to_string();
    vault.database().write(|tx| {
        tx.execute("UPDATE ai_service_pending_bindings SET value=?1 WHERE id=1", [&encoded])
    }).unwrap();
    drop(vault);

    let grant = cache.offline(&owner.key()).unwrap();
    let mut workspace = PrivateWorkspace::open(&private, keys, grant).unwrap();
    assert_eq!(workspace.read_ai_pending_bindings().unwrap(), vec![pending, unrelated_pending.clone()]);
    let mut next = original.services.clone();
    next.push(Service {
        display_model: DisplayModel::DeepSeekV4Pro0813,
        ..service(&owner.user_id)
    });
    let saved = workspace.save_ai_service_settings(original.revision, next).unwrap();
    assert_eq!(saved.revision, original.revision + 1);
    assert_eq!(&saved.services[..original.services.len()], &original.services);
    assert_eq!(workspace.read_ai_pending_bindings().unwrap(), vec![unrelated_pending]);
}

#[test]
fn saving_a_new_binding_does_not_need_access_to_an_untouched_retired_key() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let owner = profile("11111111111111111111111111111111");
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut workspace = PrivateWorkspace::open(root.path(), keys, grant).unwrap();

    let retired = Service {
        role: Role::EvidenceOnly,
        display_model: DisplayModel::Grok47,
        ..service(&owner.user_id)
    };
    let original = workspace.save_ai_service_settings(0, vec![retired.clone()]).unwrap();
    let mut active = service(&owner.user_id);
    active.credential.id = "44444444444444444444444444444444".into();
    let check_key = |binding: &Service| {
        if binding.credential == active.credential { Ok(()) } else { Err("FIXTURE_KEY_MISSING".into()) }
    };

    let saved = workspace.save_ai_service_settings_checked(
        original.revision, vec![retired.clone(), active.clone()], check_key,
    ).unwrap();
    assert_eq!(saved.services, vec![retired.clone(), active.clone()]);

    let mut invalid = active.clone();
    invalid.credential = retired.credential.clone();
    assert_eq!(workspace.save_ai_service_settings_checked(
        saved.revision, vec![retired, invalid], check_key,
    ).unwrap_err(), "FIXTURE_KEY_MISSING");
    assert_eq!(workspace.read_ai_service_settings().unwrap(), saved);
}
