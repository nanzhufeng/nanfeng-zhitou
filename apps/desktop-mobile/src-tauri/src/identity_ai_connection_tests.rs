fn connection_fixture() -> (tempfile::TempDir,Mutex<Option<Runtime<Keys>>>,Profile,MemoryProviderKey,nanfeng_storage::ai_service_settings::Settings,String) {
    use nanfeng_core::ai_routing::{Role,DisplayModel};
    let (temp,state,p,_,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
    let lease=state.lock().unwrap().as_ref().unwrap().access_id.clone();
    let service=nanfeng_storage::ai_service_settings::Service {role:Role::Preliminary,display_model:DisplayModel::DeepSeekV4Pro,
        provider:ProviderBinding {provider:keys.0.provider.clone(),endpoint:Some("https://synthetic.example.invalid/v1/chat/completions".into()),model_id:Some("synthetic-exact-model".into()),verification:BindingVerification::Configured},credential:keys.0.clone()};
    let settings=ai_send::service_settings(&state,p.key(),lease.clone(),Some(nanfeng_storage::ai_service_settings::Settings {revision:0,services:vec![service],provider_keys:vec![]}),&keys).unwrap();
    (temp,state,p,keys,settings,lease)
}
fn connection_request(settings:&nanfeng_storage::ai_service_settings::Settings)->Option<ai_connection::TestRequest> {
    Some(ai_connection::TestRequest {revision:settings.revision,service:settings.services[0].clone(),confirmed:true,retry_ack:false})
}
fn connection_response(status:crate::ai_provider_http::Status)->crate::ai_provider_http::Receipt {
    crate::ai_provider_http::Receipt {status,candidate:None,usage:Usage {input_tokens:Some(11),output_tokens:Some(7),cache_tokens:None,kind:UsageKind::Reported},cost:CostStatus::Unknown}
}
#[test]
fn connection_native_real_loopback_fixed_payload_then_encrypted_reopen() {
    use nanfeng_storage::ai_service_settings::ConnectionStatus;
    let (_temp,state,p,keys,settings,lease)=connection_fixture();let (listener,endpoint)=listener();
    let server=serve_content(listener,"{\"ok\":true}".into());
    // Only the test transport routes this synthetic HTTPS binding to our owned numeric
    // loopback; production settings validation never accepts HTTP or substitutes endpoints.
    let result=ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,|pending,secret| {
        let mut guard=state.try_lock().unwrap();let r=guard.as_mut().unwrap();assert_eq!(r.workspace.as_mut().unwrap().read_ai_connection_receipts().unwrap()[0],*pending);drop(guard);
        crate::ai_provider_http::execute_connection_once(endpoint,pending.service.provider.model_id.clone().unwrap(),pending.attempt_id.clone(),secret)
    }).unwrap();
    let body=server.join().unwrap();assert_eq!(body["messages"][1]["content"],crate::ai_provider_http::CONNECTION_INPUT);
    assert_eq!(body["max_completion_tokens"],32);assert!(!body.to_string().contains(&p.user_id));assert!(!body.to_string().contains(&p.email));
    assert_eq!(result[0].receipt.status,ConnectionStatus::ResponseVerified);assert_eq!(result[0].receipt.usage.input_tokens,Some(11));assert_eq!(result[0].receipt.cost,CostStatus::Unknown);
    {let mut g=state.lock().unwrap();g.as_mut().unwrap().lock();g.as_mut().unwrap().act(Request::Offline {key:p.key()}).unwrap();}
    let lease=state.lock().unwrap().as_ref().unwrap().access_id.clone();
    let reopened=ai_connection::run(&state,p.key(),lease,None,&keys,|_,_|panic!("read must never send")).unwrap();
    assert_eq!(reopened[0].receipt,result[0].receipt);assert!(!reopened[0].current_session);
}
#[test]
fn connection_native_guards_durable_unknown_history_and_financial_isolation() {
    use nanfeng_storage::ai_service_settings::ConnectionStatus;
    let (_temp,state,p,keys,settings,lease)=connection_fixture();
    let before={let mut g=state.lock().unwrap();serde_json::to_value(g.as_mut().unwrap().finance.as_mut().unwrap().ai_view().unwrap()).unwrap()};
    let never=|_:&nanfeng_storage::ai_service_settings::ConnectionReceipt,_:Zeroizing<String>|->crate::ai_provider_http::Receipt {panic!("unauthorized transport")};
    assert!(ai_connection::run(&state,p.key(),lease.clone(),Some(ai_connection::TestRequest {confirmed:false,revision:settings.revision,service:settings.services[0].clone(),retry_ack:false}),&keys,never).is_err());
    assert!(ai_connection::run(&state,p.key(),"old-lease".into(),connection_request(&settings),&keys,never).is_err());
    let mut stale=settings.clone();stale.revision=0;
    assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&stale),&keys,never).is_err());
    let mut foreign=settings.clone();foreign.services[0].credential.owner="ffffffffffffffffffffffffffffffff".into();
    assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&foreign),&keys,never).is_err());
    let missing=MemoryProviderKey(ProviderCredentialRef {id:"ffffffffffffffffffffffffffffffff".into(),..keys.0.clone()});
    assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&missing,never).is_err());
    assert!(ai_connection::run(&state,p.key(),lease.clone(),None,&keys,never).unwrap().is_empty());
    for status in [crate::ai_provider_http::Status::Authentication,crate::ai_provider_http::Status::Candidate,crate::ai_provider_http::Status::ResultUnknown] {
        ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,|pending,_| {
            // The mutex is available during I/O; the exact Unknown attempt is already durable.
            let mut guard=state.try_lock().unwrap();let r=guard.as_mut().unwrap();
            assert_eq!(r.workspace.as_mut().unwrap().read_ai_connection_receipts().unwrap()[0],*pending);
            drop(guard);
            assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,never).is_err());
            connection_response(status)
        }).unwrap();
    }
    let views=ai_connection::run(&state,p.key(),lease.clone(),None,&keys,never).unwrap();assert_eq!(views.len(),3);
    assert_eq!(views[0].receipt.status,ConnectionStatus::ResultUnknown);assert_eq!(views[1].receipt.status,ConnectionStatus::ResponseVerified);
    assert_eq!(views[1].receipt.actual_model.as_deref(),Some("synthetic-exact-model"));assert!(views.iter().all(|v|v.receipt.cost==CostStatus::Unknown&&v.current_session));
    assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,never).is_err());
    {let mut g=state.lock().unwrap();g.as_mut().unwrap().act(Request::Offline {key:p.key()}).unwrap();}
    let lease=state.lock().unwrap().as_ref().unwrap().access_id.clone();
    assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,never).is_err());
    let mut retry=connection_request(&settings).unwrap();retry.retry_ack=true;
    assert_eq!(ai_connection::run(&state,p.key(),lease.clone(),Some(retry),&keys,|_,_|connection_response(crate::ai_provider_http::Status::Authentication)).unwrap().len(),4);
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    assert_eq!(serde_json::to_value(r.finance.as_mut().unwrap().ai_view().unwrap()).unwrap(),before);
    let prefs=r.workspace.as_mut().unwrap().read_preferences().unwrap();
    r.act(Request::SavePreferences {key:p.key(),expected_revision:prefs.revision,feature_review:prefs.feature_review,hide_financial_data:false,report_currency:None,ai_execution_enabled:false}).unwrap();drop(guard);
    assert!(ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,never).is_err());
    assert_eq!(ai_connection::run(&state,p.key(),lease,None,&keys,never).unwrap().len(),4);
}
#[test]
fn connection_native_late_config_ai_off_and_session_changes_preserve_unknown() {
    use nanfeng_storage::ai_service_settings::ConnectionStatus;
    for change in ["config","off","toggle","lease","lock","other-owner"] {
        let (_temp,state,p,keys,settings,lease)=connection_fixture();
        let result=ai_connection::run(&state,p.key(),lease.clone(),connection_request(&settings),&keys,|_,_| {
            if change=="config" {let mut next=settings.clone();next.services[0].provider.model_id=Some("new-config-model".into());ai_send::service_settings(&state,p.key(),lease.clone(),Some(next),&keys).unwrap();}
            else {let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
                if change=="off"||change=="toggle" {let prefs=r.workspace.as_mut().unwrap().read_preferences().unwrap();r.act(Request::SavePreferences {key:p.key(),expected_revision:prefs.revision,feature_review:prefs.feature_review,hide_financial_data:false,report_currency:None,ai_execution_enabled:false}).unwrap();
                    if change=="toggle" {let prefs=r.workspace.as_mut().unwrap().read_preferences().unwrap();r.act(Request::SavePreferences {key:p.key(),expected_revision:prefs.revision,feature_review:prefs.feature_review,hide_financial_data:false,report_currency:None,ai_execution_enabled:true}).unwrap();}
                }
                else if change=="lease" {r.act(Request::Offline {key:p.key()}).unwrap();}
                else if change=="other-owner" {let mut other=p.clone();other.user_id="dddddddddddddddddddddddddddddddd".into();
                    let session=AuthenticatedSession::new(other.user_id.clone(),ADAPTER.into(),other.device_id.clone(),other.verified_ms).unwrap();
                    r.cache.save_verified(&other,"synthetic-only-other-owner",&session).unwrap();r.act(Request::Offline {key:other.key()}).unwrap();}
                else {r.lock();}
            }
            connection_response(crate::ai_provider_http::Status::Candidate)
        });assert!(result.is_err(),"{change}");
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        if change=="lock" {r.act(Request::Offline {key:p.key()}).unwrap();}
        if change=="other-owner" {assert!(r.workspace.as_mut().unwrap().read_ai_connection_receipts().unwrap().is_empty());
            let session=AuthenticatedSession::new(p.user_id.clone(),ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();
            r.cache.save_verified(&p,"synthetic-only-reverified-original",&session).unwrap();r.act(Request::Offline {key:p.key()}).unwrap();}
        let view=r.workspace.as_mut().unwrap().read_ai_connection_receipts().unwrap();assert_eq!(view.len(),1);assert_eq!(view[0].status,ConnectionStatus::ResultUnknown);
        assert!(view[0].actual_model.is_none());
    }
}
