use super::*;

struct GoogleService { cancel: bool, mismatch: bool, calls: Vec<String> }
impl Transport for GoogleService {
    fn post(&mut self,path:&str,body:Value,token:Option<&str>)->Result<Value,String> {
        self.calls.push(path.into());
        assert_eq!(body,json!({}),"Google credentials must not come from the renderer");
        if path=="/google-login" && self.cancel{return Err("GOOGLE_LOGIN_CANCELLED".into());}
        let mut p=profile();p.authority="a".repeat(32);
        if path=="/session" {assert_eq!(token,Some("nanfeng-google-v1:fixture"));if self.mismatch{p.user_id="b".repeat(32);}}
        let mut value=serde_json::to_value(p).unwrap();
        if path=="/google-login"{value["token"]=json!("nanfeng-google-v1:fixture");}
        Ok(value)
    }
}

#[test]
fn mobile_google_verified_identity_has_separate_owner_and_no_renderer_token(){
    std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
        let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
        let mut runtime=Runtime::open(root.path().join("identity"),keys).unwrap();
        let old=runtime.dispatch(login(),&mut Service{mismatch:false,offline:false}).unwrap();
        let mut google=GoogleService{cancel:false,mismatch:false,calls:vec![]};
        let reply=runtime.dispatch(Request::GoogleLogin,&mut google).unwrap();
        assert!(reply.error.is_none(),"{:?}",reply.error);
        assert!(reply.google_account);
        assert_ne!(reply.profile.as_ref().unwrap().key(),old.profile.as_ref().unwrap().key());
        assert_ne!(reply.access_id,old.access_id);
        assert_eq!(google.calls,vec!["/google-login","/session"]);
        assert!(!serde_json::to_string(&reply).unwrap().contains("nanfeng-google-v1:fixture"));
        assert!(runtime.require_local_grant(&old.profile.unwrap().key()).is_err());
    }).unwrap().join().unwrap();
}

#[test]
fn mobile_google_cancel_or_wrong_server_owner_never_switches_current_account(){
    std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
        for (cancel,mismatch) in [(true,false),(false,true)] {
            let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
            let mut runtime=Runtime::open(root.path().join("identity"),keys).unwrap();
            let old=runtime.dispatch(login(),&mut Service{mismatch:false,offline:false}).unwrap();
            let reply=runtime.dispatch(Request::GoogleLogin,&mut GoogleService{cancel,mismatch,calls:vec![]}).unwrap();
            assert_eq!(reply.error.as_deref(),Some(if cancel{"GOOGLE_LOGIN_CANCELLED"}else{"IDENTITY_MISMATCH"}));
            assert_eq!(reply.profile.unwrap().key(),old.profile.unwrap().key());
            assert_eq!(reply.access_id,old.access_id);
            assert!(runtime.require_local_grant(&profile().key()).is_ok());
        }
    }).unwrap().join().unwrap();
}

struct AvatarService { image: &'static str, owner: &'static str }
impl Transport for AvatarService {
    fn post(&mut self,path:&str,body:Value,token:Option<&str>)->Result<Value,String>{
        let mut inner=GoogleService{cancel:false,mismatch:false,calls:vec![]};
        let mut value=inner.post(path,body,token)?;
        value["user_id"]=json!(self.owner.repeat(32));
        value["google_avatar"]=json!(self.image);
        Ok(value)
    }
}
#[test]
fn mobile_google_avatar_is_bound_to_verified_owner_and_cleared_on_lock(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
    let root=tempfile::tempdir().unwrap();let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
    let mut first=AvatarService{image:"data:image/png;base64,YQ==",owner:"c"};
    let reply=runtime.dispatch(Request::GoogleLogin,&mut first).unwrap();
    assert!(reply.error.is_none(),"{:?}",reply.error);assert_eq!(reply.google_avatar.as_deref(),Some(first.image));
    let mut second=AvatarService{image:"data:image/png;base64,Yg==",owner:"d"};
    let reply=runtime.dispatch(Request::GoogleLogin,&mut second).unwrap();
    assert!(reply.error.is_none(),"{:?}",reply.error);assert_eq!(reply.google_avatar.as_deref(),Some(second.image));
    assert_eq!(reply.profile.unwrap().user_id,"d".repeat(32));
    second.image="https://untrusted.invalid/avatar.png";
    let reply=runtime.dispatch(Request::Check,&mut second).unwrap();
    assert!(reply.error.is_none());assert!(reply.google_avatar.is_none());
    runtime.lock();assert!(runtime.dispatch(Request::Boot,&mut second).unwrap().google_avatar.is_none());
 }).unwrap().join().unwrap();
}
#[test]
fn mobile_google_avatar_cannot_expand_identity_protocol_or_accept_arbitrary_sources(){
 for source in ["https://lh3.googleusercontent.com/image", "data:image/svg+xml;base64,YQ==", "data:image/png;base64,", "data:image/png;base64,<xml>"]{
    let mut value=serde_json::to_value(profile()).unwrap();value["google_avatar"]=json!(source);
    let (_,avatar)=google_profile(value).unwrap();assert!(avatar.is_none());
 }
 let mut value=serde_json::to_value(profile()).unwrap();value["other_unknown_field"]=json!("denied");assert!(google_profile(value).is_err());
}

#[test]
fn mobile_google_cold_boot_restores_same_persisted_owner_without_picker_or_new_identity(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());
  let mut service=GoogleService{cancel:false,mismatch:false,calls:vec![]};
  let mut first=Runtime::open(base.clone(),keys.clone()).unwrap();let logged=first.dispatch(Request::GoogleLogin,&mut service).unwrap();let owner=logged.profile.unwrap();let old_access=logged.access_id;drop(first);
  service.calls.clear();let mut rebuilt=Runtime::open(base.clone(),keys.clone()).unwrap();let resumed=rebuilt.dispatch(Request::Boot,&mut service).unwrap();
  assert!(resumed.error.is_none(),"{:?}",resumed.error);assert!(resumed.google_account);let profile=resumed.profile.unwrap();assert_eq!(profile.key(),owner.key());assert_eq!(profile.username,owner.username,"existing ordinary data namespace must remain the same");assert_ne!(resumed.access_id,old_access);assert!(!resumed.access_id.is_empty());assert!(service.calls.is_empty(),"cold boot must return the already-authorized local owner before any provider I/O");assert_eq!(resumed.mode,"offline");
  let checked=rebuilt.dispatch(Request::Check,&mut service).unwrap();assert_eq!(checked.mode,"online");assert_eq!(service.calls,vec!["/session"],"remote verification remains an explicit background check");
  rebuilt.dispatch(Request::Logout,&mut service).unwrap();drop(rebuilt);let mut exited=Runtime::open(base,keys).unwrap();assert!(exited.dispatch(Request::Boot,&mut service).unwrap().profile.is_none(),"explicit logout must survive a process restart");
 }).unwrap().join().unwrap();
}
struct OfflineGoogle;
#[test]
fn mobile_google_stale_asset_request_cannot_log_out_the_current_account(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());
  let mut service=GoogleService{cancel:false,mismatch:false,calls:vec![]};
  let mut first=Runtime::open(base.clone(),keys.clone()).unwrap();
  let old=first.dispatch(Request::GoogleLogin,&mut service).unwrap();let owner=old.profile.unwrap().key();drop(first);
  let mut current=Runtime::open(base,keys).unwrap();let fresh=current.dispatch(Request::Boot,&mut service).unwrap();
  let denied=current.dispatch(Request::Finance{key:owner.clone(),access_id:old.access_id,operation:Box::new(crate::ledger::Request::Accounts)},&mut service).unwrap();
  assert_eq!(denied.error.as_deref(),Some("IDENTITY_MISMATCH"));assert!(denied.finance.is_none());
  assert_eq!(denied.profile.as_ref().map(Profile::key),Some(owner.clone()),"a rejected stale request must not log out the current account");
  assert!(denied.access_id.is_empty(),"a stale request must not acquire the new access grant");
  assert_eq!(current.dispatch(Request::Boot,&mut service).unwrap().access_id,fresh.access_id);
  let read=current.dispatch(Request::Finance{key:owner,access_id:fresh.access_id,operation:Box::new(crate::ledger::Request::Accounts)},&mut service).unwrap();
  assert!(read.error.is_none()&&read.finance.unwrap().unlocked);assert!(read.google_account);
 }).unwrap().join().unwrap();
}
#[test]
fn mobile_google_asset_read_network_failure_keeps_the_saved_account_usable(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
  let signed=runtime.dispatch(Request::GoogleLogin,&mut GoogleService{cancel:false,mismatch:false,calls:vec![]}).unwrap();let owner=signed.profile.unwrap().key();
  let read=runtime.dispatch(Request::Finance{key:owner.clone(),access_id:signed.access_id,operation:Box::new(crate::ledger::Request::Accounts)},&mut OfflineGoogle).unwrap();
  assert!(read.error.is_none(),"temporary network failure must use the existing local grant: {:?}",read.error);
  assert_eq!(read.profile.unwrap().key(),owner);assert_eq!(read.mode,"offline");assert!(read.finance.unwrap().unlocked);
 }).unwrap().join().unwrap();
}
impl Transport for OfflineGoogle { fn post(&mut self,_:&str,_:Value,_:Option<&str>)->Result<Value,String>{Err("NETWORK_UNAVAILABLE".into())} }
#[test]
fn mobile_google_cold_boot_offline_keeps_existing_local_owner_instead_of_an_empty_guest_scope(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());let mut first=Runtime::open(base.clone(),keys.clone()).unwrap();
  let logged=first.dispatch(Request::GoogleLogin,&mut GoogleService{cancel:false,mismatch:false,calls:vec![]}).unwrap();let owner=logged.profile.unwrap().key();drop(first);
  let reply=Runtime::open(base,keys).unwrap().dispatch(Request::Boot,&mut OfflineGoogle).unwrap();assert!(reply.error.is_none());assert_eq!(reply.mode,"offline");assert_eq!(reply.profile.unwrap().key(),owner);
 }).unwrap().join().unwrap();
}

#[test]
fn remembered_google_display_never_grants_private_assets_or_changes_saved_data_scope(){
 let profile=profile();let username=profile.username.clone();
 let reply=Response::remembered_google(Some(profile),Some("data:image/png;base64,YQ==".into()),None);
 assert_eq!(reply.mode,"remembered");assert_eq!(reply.profile.unwrap().username,username);
 assert!(reply.access_id.is_empty()&&reply.finance.is_none()&&reply.preferences.is_none()&&reply.profiles.is_empty());
 let locked=Response::remembered_google(None,Some("data:image/png;base64,YQ==".into()),None);assert!(!locked.google_account&&locked.google_avatar.is_none());
}

struct SessionFailure(&'static str);
impl Transport for SessionFailure {fn post(&mut self,_:&str,_:Value,_:Option<&str>)->Result<Value,String>{Err(self.0.into())}}
#[test]
fn mobile_google_temporary_asset_gate_failure_does_not_erase_the_saved_login(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());let mut online=GoogleService{cancel:false,mismatch:false,calls:vec![]};
  let mut first=Runtime::open(base.clone(),keys.clone()).unwrap();let owner=first.dispatch(Request::GoogleLogin,&mut online).unwrap().profile.unwrap().key();drop(first);
  let mut restored=Runtime::open(base,keys).unwrap();let boot=restored.dispatch(Request::Boot,&mut online).unwrap();assert!(boot.error.is_none());let unavailable=restored.dispatch(Request::Check,&mut SessionFailure("ASSET_ACCESS_CHANGED")).unwrap();assert!(unavailable.profile.is_none());assert_eq!(unavailable.error.as_deref(),Some("ASSET_ACCESS_CHANGED"));
  let recovered=restored.dispatch(Request::Boot,&mut online).unwrap();assert!(recovered.error.is_none());assert_eq!(recovered.profile.unwrap().key(),owner);
 }).unwrap().join().unwrap();
}
#[test]
fn mobile_google_missing_original_workspace_never_creates_an_empty_replacement(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());let mut online=GoogleService{cancel:false,mismatch:false,calls:vec![]};
  let mut first=Runtime::open(base.clone(),keys.clone()).unwrap();let key=first.dispatch(Request::GoogleLogin,&mut online).unwrap().profile.unwrap().key();drop(first);
  let original=base.join("private").join(&key);let parked=root.path().join("retained-original");std::fs::rename(&original,&parked).unwrap();
  let response=Runtime::open(base,keys).unwrap().dispatch(Request::Boot,&mut online).unwrap();assert_eq!(response.error.as_deref(),Some("IDENTITY_WORKSPACE_MISSING"));assert!(response.profile.is_none());assert!(!original.exists());assert!(parked.is_dir());
 }).unwrap().join().unwrap();
}
#[test]
fn mobile_google_background_check_refuses_a_different_verified_server_owner(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());let mut first=Runtime::open(base.clone(),keys.clone()).unwrap();first.dispatch(Request::GoogleLogin,&mut GoogleService{cancel:false,mismatch:false,calls:vec![]}).unwrap();drop(first);
  let mut restored=Runtime::open(base,keys).unwrap();let local=restored.dispatch(Request::Boot,&mut GoogleService{cancel:false,mismatch:true,calls:vec![]}).unwrap();assert_eq!(local.mode,"offline");let response=restored.dispatch(Request::Check,&mut GoogleService{cancel:false,mismatch:true,calls:vec![]}).unwrap();assert_eq!(response.error.as_deref(),Some("IDENTITY_MISMATCH"));assert!(response.profile.is_none()&&response.access_id.is_empty());let denied=restored.dispatch(Request::Boot,&mut OfflineGoogle).unwrap();assert!(denied.profile.is_none()&&denied.access_id.is_empty(),"known denial survives future offline boot");
 }).unwrap().join().unwrap();
}

struct MalformedSessionTime;
impl Transport for MalformedSessionTime {
 fn post(&mut self,path:&str,_:Value,_:Option<&str>)->Result<Value,String>{
  assert_eq!(path,"/session");let mut p=profile();p.authority="a".repeat(32);p.verified_ms=p.expires_ms;Ok(serde_json::to_value(p).unwrap())
 }
}
#[test]
fn mobile_google_open_restores_encrypted_broker_display_after_restart(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  use nanfeng_storage::broker_months::Request as MonthRequest;
  use nanfeng_storage::broker_credentials::BrokerCredentialRef;
  let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());
  let mut online=GoogleService{cancel:false,mismatch:false,calls:vec![]};
  let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
  let signed=runtime.dispatch(Request::GoogleLogin,&mut online).unwrap();let owner=signed.profile.unwrap();
  let open=runtime.dispatch(Request::Finance{key:owner.key(),access_id:signed.access_id,operation:Box::new(crate::ledger::Request::Open{create:false})},&mut online).unwrap();
  assert!(open.error.is_none(),"{:?}",open.error);
  let ledger=runtime.finance.as_mut().unwrap();
  let r=MonthRequest{id:"2".repeat(32),account:"U_SYN_CACHE".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:owner.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:1};
  ledger.broker_month_prepare(r.clone()).unwrap();ledger.broker_month_start_send(&r.id).unwrap();ledger.broker_month_save_reference(&r.id,"123456789").unwrap();
  let xml=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_CACHE" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_CACHE" currency="USD"/><ChangeInNAV accountId="U_SYN_CACHE" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="1099.87"/><CashReport/><Trades/><OpenPositions/><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  let raw=ledger.broker_month_archive(&r.id,xml,150).unwrap();let display=ledger.broker_month_display_read(&raw.id).unwrap();drop(runtime);
  online.calls.clear();let mut restored=Runtime::open(base,keys).unwrap();let signed=restored.dispatch(Request::Boot,&mut online).unwrap();
  let reply=restored.dispatch(Request::Finance{key:owner.key(),access_id:signed.access_id,operation:Box::new(crate::ledger::Request::Open{create:false})},&mut online).unwrap();
  assert!(reply.error.is_none(),"{:?}",reply.error);let finance=reply.finance.unwrap();assert!(finance.unlocked);
  assert!(online.calls.is_empty(),"the initial local asset read must finish before provider I/O");
  let bootstrap=finance.broker_display_bootstrap.expect("first native open must include the last successful display");
  assert_eq!(bootstrap.raw.id,raw.id);assert_eq!(serde_json::to_value(bootstrap.data).unwrap(),serde_json::to_value(display).unwrap());
  assert!(restored.finance.as_mut().unwrap().accounts().unwrap().is_empty(),"restoring a report must not create ledger accounts");
 }).unwrap().join().unwrap();
}
#[test]
fn mobile_google_invalid_refresh_timestamp_retains_only_prior_local_authorization(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
  let signed=runtime.dispatch(Request::GoogleLogin,&mut GoogleService{cancel:false,mismatch:false,calls:vec![]}).unwrap();let prior=signed.profile.unwrap();
  let read=runtime.dispatch(Request::Finance{key:prior.key(),access_id:signed.access_id.clone(),operation:Box::new(crate::ledger::Request::Accounts)},&mut MalformedSessionTime).unwrap();
  assert!(read.error.is_none(),"malformed remote timestamp must not replace an existing authorized local session: {:?}",read.error);
  assert_eq!(read.mode,"offline");assert_eq!(read.access_id,signed.access_id);assert!(read.finance.unwrap().unlocked);
  assert_eq!(read.profile.unwrap().verified_ms,prior.verified_ms,"untrusted verification time is never adopted");
  let checked=runtime.dispatch(Request::Check,&mut MalformedSessionTime).unwrap();assert!(checked.error.is_none());assert_eq!(checked.mode,"offline");
  let rejected=runtime.dispatch(Request::Check,&mut GoogleService{cancel:false,mismatch:true,calls:vec![]}).unwrap();assert_eq!(rejected.error.as_deref(),Some("IDENTITY_MISMATCH"));assert!(rejected.access_id.is_empty());
 }).unwrap().join().unwrap();
}

#[test]
fn mobile_google_refresh_fallback_cannot_restore_revoked_or_locked_access(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  for revoked in [false,true] {
   let root=tempfile::tempdir().unwrap();let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
   let signed=runtime.dispatch(Request::GoogleLogin,&mut GoogleService{cancel:false,mismatch:false,calls:vec![]}).unwrap();
   if revoked {
    let rejected=runtime.dispatch(Request::Check,&mut SessionFailure("DEVICE_REVOKED")).unwrap();
    assert_eq!(rejected.error.as_deref(),Some("DEVICE_REVOKED"));assert!(rejected.access_id.is_empty());
   } else {runtime.lock();}
   let read=runtime.dispatch(Request::Finance{key:signed.profile.unwrap().key(),access_id:signed.access_id,operation:Box::new(crate::ledger::Request::Accounts)},&mut MalformedSessionTime).unwrap();
   assert!(read.error.is_some());assert!(read.access_id.is_empty());assert!(read.finance.is_none());
  }
 }).unwrap().join().unwrap();
}

#[test]
fn mobile_google_warm_resume_reads_local_assets_before_provider_io(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
  let mut service=GoogleService{cancel:false,mismatch:false,calls:vec![]};
  let logged=runtime.dispatch(Request::GoogleLogin,&mut service).unwrap();let owner=logged.profile.unwrap().key();
  let resume=runtime.resume_identity().unwrap();runtime.lock();service.calls.clear();
  runtime.restore_native_identity(resume,&mut service).unwrap();
  assert!(service.calls.is_empty(),"a valid local resume must not wait for the provider");
  assert_eq!(runtime.mode,"offline");assert_eq!(runtime.access_id,logged.access_id);
  let read=runtime.dispatch(Request::Finance{key:owner,access_id:logged.access_id,operation:Box::new(crate::ledger::Request::Open{create:false})},&mut service).unwrap();
  assert!(read.error.is_none()&&read.finance.unwrap().unlocked);assert!(service.calls.is_empty());
  let checked=runtime.dispatch(Request::Check,&mut SessionFailure("DEVICE_REVOKED")).unwrap();
  assert_eq!(checked.error.as_deref(),Some("DEVICE_REVOKED"));assert!(checked.access_id.is_empty()&&checked.finance.is_none());
 }).unwrap().join().unwrap();
}
