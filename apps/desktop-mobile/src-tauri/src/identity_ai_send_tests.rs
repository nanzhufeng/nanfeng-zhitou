mod provider_send_contract {
    use super::*;
    use nanfeng_core::{ai_workflow::*,ai_routing::Mode};
    use nanfeng_storage::{identity_ai::{Command,ExternalConfiguration,ExternalStage},provider_credentials::ProviderKeyRepository,
        ai_provider_workflow::ProviderOutcome};
    include!("identity_ai_connection_tests.rs");
    struct MemoryProviderKey(ProviderCredentialRef);
    fn normal_wire(r:&Runtime<Keys>,stage:&str) {
        if std::env::var("NF_G20_NORMAL_WIRE").as_deref()==Ok("1") {
            println!("G20_NORMAL_WIRE_{stage}={}",serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
        }
    }
    impl ProviderKeyRepository for MemoryProviderKey {
        fn load(&self,r:&ProviderCredentialRef)->Result<Zeroizing<String>,&'static str> {
            if r!=&self.0 {return Err("AI凭据版本不符")}
            Ok(Zeroizing::new("synthetic-only-no-real-key".into()))
        }
    }
    fn configured(endpoint:String) -> (tempfile::TempDir,Mutex<Option<Runtime<Keys>>>,Profile,String,MemoryProviderKey) {
        let (temp,mut r,p)=runtime();r.mode="offline".into();
        let (selection,_,candidate)=valuation_candidate(&mut r,&p);
        exercise_valuation_publication_tokens(&mut r,&p,&candidate);
        let valuation_id=r.finance_result.as_ref().unwrap().valuation_publication.as_ref().unwrap().id.clone();
        r.act(Request::SavePreferences {key:p.key(),expected_revision:0,feature_review:Default::default(),
            hide_financial_data:false,report_currency:None,ai_execution_enabled:true}).unwrap();
        send_finance(&mut r,&p,crate::ledger::Request::AiView).unwrap();normal_wire(&r,"initial");
        send_finance(&mut r,&p,crate::ledger::Request::ValuationView {selection:nanfeng_storage::identity_valuation::Selection {catalog:selection.catalog,entity:selection.entity}}).unwrap();normal_wire(&r,"valuation");
        let reference=ProviderCredentialRef {owner:p.user_id.clone(),provider:"own-loopback".into(),
            id:"1234567890abcdef1234567890abcdef".into(),version:1};
        let command=Command::Create {valuation_id,mode:Mode::ManualQuick,risks:vec![],include_preparation:false,
            purpose:"synthetic scoped evidence".into(),budget:"5".parse().unwrap(),reservation:"1".parse().unwrap(),
            allow_private:true,external:Some(ExternalConfiguration {stages:vec![ExternalStage {
                provider:ProviderBinding {provider:reference.provider.clone(),endpoint:Some(endpoint),
                    model_id:Some("synthetic-exact-model".into()),verification:BindingVerification::Configured},credential:reference.clone()}]})};
        send_finance(&mut r,&p,crate::ledger::Request::AiPrepare {command:Box::new(command)}).unwrap();
        normal_wire(&r,"create_preview");
        let token=r.ai_pending.as_ref().unwrap().token.clone();
        send_finance(&mut r,&p,crate::ledger::Request::AiConfirm {token,publish:true,confirmed:true}).unwrap();
        normal_wire(&r,"created");
        let task_id=r.finance.as_mut().unwrap().ai_view().unwrap().tasks[0].task.id.clone();
        (temp,Mutex::new(Some(r)),p,task_id,MemoryProviderKey(reference))
    }
    fn prepare(state:&Mutex<Option<Runtime<Keys>>>,p:&Profile,id:&str)->(String,String) {
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        send_finance(r,p,crate::ledger::Request::AiSendPrepare {task_id:id.into()}).unwrap();
        normal_wire(r,"send_preview");
        (r.access_id.clone(),r.ai_send_pending.as_ref().unwrap().summary().token)
    }
    #[test]
    fn service_settings_native_guards_and_updates_preserve_frozen_task() {
        use nanfeng_storage::ai_service_settings::{Service,Settings};
        use nanfeng_core::ai_routing::{Role,DisplayModel};
        let (_temp,state,p,_id,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,before)={let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
            (r.access_id.clone(),serde_json::to_value(r.finance.as_mut().unwrap().ai_view().unwrap()).unwrap())};
        let service=Service {role:Role::Preliminary,display_model:DisplayModel::DeepSeekV4Pro,
            provider:ProviderBinding {provider:keys.0.provider.clone(),endpoint:Some("https://synthetic.example.invalid/v1/chat/completions".into()),
                model_id:Some("new-model-for-new-tasks".into()),verification:BindingVerification::Configured},credential:keys.0.clone()};
        let saved=ai_send::service_settings(&state,p.key(),lease.clone(),Some(Settings {revision:0,services:vec![service],provider_keys:vec![]}),&keys).unwrap();
        assert_eq!(saved.revision,1);
        assert_eq!(ai_send::service_settings(&state,p.key(),lease.clone(),None,&keys).unwrap(),saved);
        assert!(ai_send::service_settings(&state,p.key(),"old-lease".into(),None,&keys).is_err());
        assert!(ai_send::service_settings(&state,p.key(),lease.clone(),Some(Settings {revision:0,services:vec![],provider_keys:vec![]}),&keys).is_err());
        let mut missing=saved.clone();missing.services[0].credential.id="ffffffffffffffffffffffffffffffff".into();
        assert!(ai_send::service_settings(&state,p.key(),lease.clone(),Some(missing),&keys).is_err());
        let mut foreign=saved.clone();foreign.services[0].credential.owner="ffffffffffffffffffffffffffffffff".into();
        assert!(ai_send::service_settings(&state,p.key(),lease.clone(),Some(foreign),&keys).is_err());
        {let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
            assert_eq!(serde_json::to_value(r.finance.as_mut().unwrap().ai_view().unwrap()).unwrap(),before);
            let prefs=r.workspace.as_mut().unwrap().read_preferences().unwrap();
            r.act(Request::SavePreferences {key:p.key(),expected_revision:prefs.revision,feature_review:prefs.feature_review,
                hide_financial_data:false,report_currency:None,ai_execution_enabled:false}).unwrap();}
        assert!(ai_send::service_settings(&state,p.key(),lease.clone(),Some(saved.clone()),&keys).is_err());
        assert_eq!(ai_send::service_settings(&state,p.key(),lease,None,&keys).unwrap(),saved);
    }
    #[test]
    fn late_preview_token_cancel_preserves_newer_same_lease_pending() {
        let (_temp,state,p,id,_keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (_,old)=prepare(&state,&p,&id);let (_,new)=prepare(&state,&p,&id);assert_ne!(old,new);
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        send_finance(r,&p,crate::ledger::Request::AiSendCancel {token:Some(old)}).unwrap();
        assert_eq!(r.ai_send_pending.as_ref().unwrap().summary().token,new);
        send_finance(r,&p,crate::ledger::Request::AiSendCancel {token:Some(new)}).unwrap();assert!(r.ai_send_pending.is_none());
        assert!(r.finance.as_mut().unwrap().ai_view().unwrap().tasks[0].stages.iter().all(|s|s.attempts.is_empty()));
    }
    // Own single request, bounded accept/read, no permanent process or system credentials.
    fn listener() -> (std::net::TcpListener,String) {
        let l=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint=format!("http://{}/v1/chat/completions",l.local_addr().unwrap());(l,endpoint)
    }
    fn serve(listener:std::net::TcpListener, candidate:CandidateResult) -> std::thread::JoinHandle<serde_json::Value> {
        serve_content(listener,serde_json::to_string(&candidate).unwrap())
    }
    fn serve_content(listener:std::net::TcpListener, content:String) -> std::thread::JoinHandle<serde_json::Value> {
        std::thread::spawn(move || {
            use std::io::{Read,Write};listener.set_nonblocking(true).unwrap();
            let deadline=std::time::Instant::now()+std::time::Duration::from_secs(5);
            let mut stream=loop {match listener.accept() {Ok((s,_))=>break s,
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock&&std::time::Instant::now()<deadline=>std::thread::sleep(std::time::Duration::from_millis(5)),
                Err(e)=>panic!("bounded own listener failed: {e}")}};
            stream.set_nonblocking(false).unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
            let mut bytes=vec![];let mut buf=[0;4096];
            let body=loop {let n=stream.read(&mut buf).unwrap();assert!(n>0);bytes.extend_from_slice(&buf[..n]);
                assert!(bytes.len()<200000);
                if let Some(end)=bytes.windows(4).position(|s|s==b"\r\n\r\n") {
                    let headers=std::str::from_utf8(&bytes[..end]).unwrap();
                    let len:usize=headers.lines().find_map(|s|s.split_once(':').filter(|(k,_)|k.eq_ignore_ascii_case("content-length"))
                        .map(|(_,v)|v.trim().parse().unwrap())).unwrap();
                    if bytes.len()>=end+4+len {break serde_json::from_slice::<serde_json::Value>(&bytes[end+4..end+4+len]).unwrap()}
                }};
            let response=serde_json::json!({"model":"synthetic-exact-model","choices":[{"index":0,"finish_reason":"stop",
                "message":{"role":"assistant","content":content}}],
                "usage":{"prompt_tokens":11,"completion_tokens":7,"total_tokens":18}}).to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",response.len(),response).unwrap();body
        })
    }
    fn candidate(state:&Mutex<Option<Runtime<Keys>>>) -> CandidateResult {
        let mut g=state.lock().unwrap();let t=g.as_mut().unwrap().finance.as_mut().unwrap().ai_view().unwrap().tasks.remove(0).task;
        CandidateResult {schema_version:t.plan.schema_version,citations:t.inputs.iter().map(|i|i.anchor.clone()).collect(),
            numeric_claims:vec![],content:CandidateContent::Analysis {thesis:"synthetic candidate only".into(),
                counter_arguments:vec!["synthetic counterevidence".into()],invalidation_conditions:vec!["synthetic invalidation".into()]}}
    }
    #[test]
    fn one_frozen_attempt_real_loopback_candidate_is_safe_and_owner_reviewed() {
        let (listener,endpoint)=listener();let (_temp,state,p,id,keys)=configured(endpoint);
        let server=serve(listener,candidate(&state));let (lease,token)=prepare(&state,&p,&id);
        ai_send::send_once(&state,p.key(),lease,token,true,&keys,ai_send::execute).unwrap();
        let body=server.join().unwrap();assert_eq!(body["model"],"synthetic-exact-model");
        let input:Value=serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(input["output_template"]["content"]["kind"],"analysis");
        assert!(!input["evidence"].as_array().unwrap().is_empty());
        assert!(!input.to_string().contains(&p.email));assert!(!input.to_string().contains(&p.user_id));
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        send_finance(r,&p,crate::ledger::Request::AiView).unwrap();normal_wire(r,"sent");
        let view=r.finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(view.tasks[0].state,TaskState::CostUnknown);
        assert_eq!(view.tasks[0].completed_stages.len(),1);assert!(!view.tasks[0].formal_write_allowed);
        assert!(view.tasks[0].real_api_called);
        assert!(view.facts.iter().any(|f|matches!(f,WorkflowFact::Finished(v) if v.command.raw_response.is_empty()
            && v.command.usage.input_tokens==Some(11) && v.command.cost.status==CostStatus::Unknown
            && v.command.transport_status==Some(ProviderTransportStatus::ResponseReceived))));
        assert!(r.finance.as_mut().unwrap().ai_prepare_send(&id,clock()).is_err());
        let bytes=serde_json::to_vec(&view.facts).unwrap();let decoded:Vec<WorkflowFact>=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(decoded,view.facts);
        send_finance(r,&p,crate::ledger::Request::AiPrepare {command:Box::new(Command::ResolveCost {task_id:id.clone(),
            attempt_id:view.tasks[0].stages[0].attempts[0].id.clone(),cost:CostStatus::Reported("0.2".parse().unwrap()),reason:"synthetic cost receipt".into()})}).unwrap();
        normal_wire(r,"cost_preview");
        let token=r.ai_pending.as_ref().unwrap().token.clone();send_finance(r,&p,crate::ledger::Request::AiConfirm {token,publish:true,confirmed:true}).unwrap();
        normal_wire(r,"cost_saved");
        send_finance(r,&p,crate::ledger::Request::AiPrepare {command:Box::new(Command::Review {task_id:id.clone(),decision:ReviewDecision::AcceptCandidate,reason:"human candidate review".into()})}).unwrap();
        normal_wire(r,"review_preview");
        let token=r.ai_pending.as_ref().unwrap().token.clone();send_finance(r,&p,crate::ledger::Request::AiConfirm {token,publish:true,confirmed:true}).unwrap();
        normal_wire(r,"review_saved");
        let final_view=r.finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(final_view.tasks[0].state,TaskState::ReviewedCandidate);
        assert!(!final_view.tasks[0].formal_write_allowed);
        r.lock();assert!(send_finance(r,&p,crate::ledger::Request::AiView).is_err());
        r.act(Request::Offline {key:p.key()}).unwrap();
        send_finance(r,&p,crate::ledger::Request::AiView).unwrap();
        normal_wire(r,"reopened");
        let reopened=r.finance.as_mut().unwrap().ai_view().unwrap();
        assert_eq!(reopened.facts,final_view.facts);assert_eq!(reopened.tasks,final_view.tasks);
        let (raw,code)=g14_absent_backup(r,&p);
        send_finance(r,&p,crate::ledger::Request::RecoveryPrepare {raw,recovery_code:code.to_string()}).unwrap();
        let token=r.finance_result.as_ref().unwrap().recovery_preview.as_ref().unwrap().token.clone();
        send_finance(r,&p,crate::ledger::Request::RecoveryConfirm {token}).unwrap();
        let workspace=r.finance_workspace.clone().unwrap();
        send_finance(r,&p,crate::ledger::Request::AiView).unwrap();normal_wire(r,"readonly");
        assert!(r.finance_result.as_ref().unwrap().readonly);
        assert_eq!(serde_json::to_vec(&r.finance.as_mut().unwrap().ai_view().unwrap()).unwrap(),serde_json::to_vec(&final_view).unwrap());
        assert!(send_finance(r,&p,crate::ledger::Request::AiPrepare {command:Box::new(Command::Review {task_id:id.clone(),decision:ReviewDecision::AcceptCandidate,reason:"readonly denied".into()})}).is_err());
        assert!(send_finance(r,&p,crate::ledger::Request::AiSendPrepare {task_id:id}).is_err());
        r.lock();assert!(send_finance(r,&p,crate::ledger::Request::AiView).is_err());
        r.act(Request::Offline {key:p.key()}).unwrap();
        send_finance(r,&p,crate::ledger::Request::RecoveryList).unwrap();
        send_finance(r,&p,crate::ledger::Request::RecoveryOpen {workspace:Some(workspace)}).unwrap();
        send_finance(r,&p,crate::ledger::Request::AiView).unwrap();normal_wire(r,"readonly_reopened");
        assert!(r.finance_result.as_ref().unwrap().readonly);
        assert_eq!(serde_json::to_vec(&r.finance.as_mut().unwrap().ai_view().unwrap()).unwrap(),serde_json::to_vec(&final_view).unwrap());
    }
    #[test]
    fn invalid_role_is_not_saved_but_valid_reported_usage_survives() {
        let (listener,endpoint)=listener();let (_temp,state,p,id,keys)=configured(endpoint);
        let mut c=candidate(&state);c.content=CandidateContent::EvidenceSummary {summary:"secret-invalid-provider-content".into()};
        let server=serve(listener,c);let (lease,token)=prepare(&state,&p,&id);
        ai_send::send_once(&state,p.key(),lease,token,true,&keys,ai_send::execute).unwrap();server.join().unwrap();
        let mut g=state.lock().unwrap();let view=g.as_mut().unwrap().finance.as_mut().unwrap().ai_view().unwrap();
        assert!(!serde_json::to_string(&view.facts).unwrap().contains("secret-invalid-provider-content"));
        assert!(view.tasks[0].completed_stages.is_empty());
        assert!(view.facts.iter().any(|f|matches!(f,WorkflowFact::Finished(v) if v.effective_outcome==AttemptOutcome::InvalidOutput
            && v.command.candidate.is_none() && v.command.usage.input_tokens==Some(11) && v.command.raw_response.is_empty())));
    }
    #[test]
    fn unconfirmed_or_changed_credential_never_calls_transport_or_creates_attempt() {
        let (_temp,state,p,id,mut keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,token)=prepare(&state,&p,&id);
        assert!(ai_send::send_once(&state,p.key(),lease,token,false,&keys,|_,_|panic!("not authorized")).is_err());
        let (lease,token)=prepare(&state,&p,&id);keys.0.version=2;
        assert!(ai_send::send_once(&state,p.key(),lease,token,true,&keys,|_,_|panic!("wrong credential version")).is_err());
        let mut g=state.lock().unwrap();let view=g.as_mut().unwrap().finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(view.facts.len(),1);
    }
    #[test]
    fn uncertain_call_receipt_persists_without_claiming_provider_response_or_retrying() {
        let (_temp,state,p,id,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,token)=prepare(&state,&p,&id);
        ai_send::send_once(&state,p.key(),lease,token,true,&keys,|_,_|ProviderOutcome::ResultUnknown).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        let view=r.finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(view.tasks[0].state,TaskState::ResultUnknown);
        assert!(!view.tasks[0].real_api_called);
        assert!(view.facts.iter().any(|f|matches!(f,WorkflowFact::Finished(v)
            if v.command.transport_status==Some(ProviderTransportStatus::AttemptedUnknown)
            && v.command.candidate.is_none() && v.command.raw_response.is_empty()
            && v.command.cost.status==CostStatus::Unknown)));
        assert!(r.finance.as_mut().unwrap().ai_prepare_send(&id,clock()).is_err());
        r.finance=None;send_finance(r,&p,crate::ledger::Request::AiView).unwrap();
        let reopened=r.finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(reopened.facts,view.facts);
        assert_eq!(reopened.tasks,view.tasks);
    }
    #[test]
    fn locking_during_io_is_possible_and_old_session_cannot_save_a_success() {
        let (_temp,state,p,id,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,token)=prepare(&state,&p,&id);let c=candidate(&state);
        let result=ai_send::send_once(&state,p.key(),lease,token,true,&keys,|_,_| {
            let mut g=state.try_lock().expect("provider I/O must release identity lock");g.as_mut().unwrap().lock();
            ProviderOutcome::Candidate(c,Usage {input_tokens:Some(11),output_tokens:Some(7),cache_tokens:None,kind:UsageKind::Reported})
        });assert!(result.unwrap_err().contains("原attempt须人工处理"));
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();assert_eq!(r.mode,"locked");
        r.act(Request::Offline {key:p.key()}).unwrap();
        send_finance(r,&p,crate::ledger::Request::AiView).unwrap();
        let view=r.finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(view.tasks[0].state,TaskState::ResultUnknown);
        assert!(!view.tasks[0].real_api_called);
        assert_eq!(view.facts.len(),2);assert!(r.finance.as_mut().unwrap().ai_prepare_send(&id,clock()).is_err());
    }
    #[test]
    fn user_key_save_is_owner_bound_immutable_and_denies_stale_lease_before_writing() {
        let (_temp,state,p,_id,_keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let lease=state.lock().unwrap().as_ref().unwrap().access_id.clone();
        let save=|r:&ProviderCredentialRef,s:Zeroizing<String>| {assert_eq!(r.owner,p.user_id);assert_eq!(s.as_str(),"synthetic-only-key");Ok(())};
        let first=ai_send::save_key(&state,p.key(),lease.clone(),"synthetic-provider".into(),Zeroizing::new("synthetic-only-key".into()),save).unwrap();
        let second=ai_send::save_key(&state,p.key(),lease.clone(),"synthetic-provider".into(),Zeroizing::new("synthetic-only-key".into()),save).unwrap();
        assert_ne!(first.id,second.id);assert_eq!(first.version,1);assert_eq!(second.version,1);
        let writes=std::cell::Cell::new(0);
        assert!(ai_send::save_key(&state,p.key(),"expired-lease".into(),"synthetic-provider".into(),Zeroizing::new("synthetic-only-key".into()),|_,_|{writes.set(writes.get()+1);Ok(())}).is_err());
        assert_eq!(writes.get(),0);
        assert!(ai_send::save_key(&state,p.key(),lease,"synthetic-provider".into(),Zeroizing::new("invalid key".into()),|_,_|{writes.set(writes.get()+1);Ok(())}).is_err());assert_eq!(writes.get(),0);
        assert!(!serde_json::to_string(&first).unwrap().contains("synthetic-only-key"));
    }
    #[test]
    fn user_key_save_storage_failure_returns_no_reference_and_does_not_mutate_business_facts() {
        let (_temp,state,p,_id,_keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,before)={let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();(r.access_id.clone(),r.finance.as_mut().unwrap().ai_view().unwrap().facts)};
        let error=ai_send::save_key(&state,p.key(),lease,"synthetic-provider".into(),Zeroizing::new("synthetic-only-key".into()),|_,_|Err("AI系统凭据写入失败；未保存业务配置")).unwrap_err();
        assert_eq!(error,"AI系统凭据写入失败；未保存业务配置");
        assert_eq!(state.lock().unwrap().as_mut().unwrap().finance.as_mut().unwrap().ai_view().unwrap().facts,before);
    }
    #[test]
    fn cancel_send_invalidates_original_token_without_attempt_or_transport() {
        let (_temp,state,p,id,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,token)=prepare(&state,&p,&id);
        {let mut g=state.lock().unwrap();send_finance(g.as_mut().unwrap(),&p,crate::ledger::Request::AiSendCancel {token:None}).unwrap();}
        let result=ai_send::send_once(&state,p.key(),lease,token,true,&keys,|_,_|panic!("cancelled preview cannot send"));assert!(result.is_err());
        assert_eq!(state.lock().unwrap().as_mut().unwrap().finance.as_mut().unwrap().ai_view().unwrap().facts.len(),1);
    }
    #[test]
    fn external_manual_estimated_cost_has_provider_source_and_remains_estimated() {
        let (_temp,state,p,id,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
        let (lease,token)=prepare(&state,&p,&id);
        ai_send::send_once(&state,p.key(),lease,token,true,&keys,|_,_|ProviderOutcome::ResultUnknown).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();let view=r.finance.as_mut().unwrap().ai_view().unwrap();
        let attempt_id=view.tasks[0].stages[0].attempts[0].id.clone();
        send_finance(r,&p,crate::ledger::Request::AiPrepare {command:Box::new(Command::ResolveCost {task_id:id,
            attempt_id,cost:CostStatus::Estimated("0.2".parse().unwrap()),reason:"synthetic manual estimate, not a provider invoice".into()})}).unwrap();
        let preview=r.ai_pending.as_ref().unwrap();
        assert!(preview.additions.iter().any(|f|matches!(f,WorkflowFact::Cost(c) if c.cost.source=="provider-user-declaration")));
        assert!(preview.report.estimated_cost_included);assert_eq!(preview.report.known_cost,"0.2".parse().unwrap());
    }
    #[test]
    fn logout_new_lease_and_other_owner_during_io_reject_original_receipt() {
        for change in ["logout","new-lease","other-owner"] {
            let (temp,state,p,id,keys)=configured("https://synthetic.example.invalid/v1/chat/completions".into());
            let (lease,token)=prepare(&state,&p,&id);let original_lease=lease.clone();
            let result=ai_send::send_once(&state,p.key(),lease,token,true,&keys,|_,_| {
                let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
                match change {
                    "logout"=>{r.act(Request::Logout).unwrap();},
                    "new-lease"=>{r.act(Request::Offline {key:p.key()}).unwrap();assert_ne!(r.access_id,original_lease);},
                    _=>{let mut other=p.clone();other.user_id="dddddddddddddddddddddddddddddddd".into();
                        let session=AuthenticatedSession::new(other.user_id.clone(),ADAPTER.into(),other.device_id.clone(),other.verified_ms).unwrap();
                        r.cache.save_verified(&other,"synthetic-only-other-owner",&session).unwrap();
                        r.act(Request::Offline {key:other.key()}).unwrap();assert_eq!(r.workspace.as_ref().unwrap().profile().user_id,other.user_id);}
                }
                ProviderOutcome::ResultUnknown
            });assert!(result.unwrap_err().contains("原attempt须人工处理"),"{change}");
            let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
            if change=="logout" {
                assert_eq!(r.act(Request::Offline {key:p.key()}).unwrap_err(),"DEVICE_REVOKED");
                // Read the preserved owner vault through a separate, freshly verified synthetic
                // authority grant. This is storage reopen evidence, not a real login claim.
                let mut cache=IdentityCache::open(&temp.path().join("independent-readback"),r.keys.clone()).unwrap();
                let session=AuthenticatedSession::new(p.user_id.clone(),ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();
                let grant=cache.save_verified(&p,"synthetic-readback-only",&session).unwrap();
                let mut ledger=nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap();
                let view=ledger.ai_view().unwrap();assert_eq!(view.facts.len(),2);assert_eq!(view.tasks[0].state,TaskState::ResultUnknown);
                assert!(ledger.ai_prepare_send(&id,clock()).is_err());assert!(r.denied.contains(&p.key()));
            } else {
                if change=="other-owner" {
                    // Switching identity correctly disables the former cached grant.
                    // A synthetic verified session, not blind offline reuse, reauthorizes it.
                    assert!(r.cache.offline(&p.key()).is_err());
                    let session=AuthenticatedSession::new(p.user_id.clone(),ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();
                    r.cache.save_verified(&p,"synthetic-reverified-original-owner",&session).unwrap();
                }
                r.act(Request::Offline {key:p.key()}).unwrap();send_finance(r,&p,crate::ledger::Request::AiView).unwrap();
                let view=r.finance.as_mut().unwrap().ai_view().unwrap();assert_eq!(view.facts.len(),2,"{change}");assert_eq!(view.tasks[0].state,TaskState::ResultUnknown);
                assert!(r.finance.as_mut().unwrap().ai_prepare_send(&id,clock()).is_err());
            }
        }
    }
}
