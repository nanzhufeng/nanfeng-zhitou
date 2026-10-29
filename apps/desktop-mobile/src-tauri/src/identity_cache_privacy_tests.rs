#[test]
fn native_identity_cache_privacy_preserves_owner_reopen_and_rejection() {
    std::thread::Builder::new().name("identity-cache-privacy".into()).stack_size(8*1024*1024)
        .spawn(identity_cache_privacy_lifecycle).unwrap().join().unwrap();
}
fn identity_cache_privacy_lifecycle() {
    use crate::ledger::Request as F;
    use nanfeng_storage::managed::ManagedVault;
    let (temp,mut r,p)=runtime();
    r.act(Request::Offline{key:p.key()}).unwrap();
    r.act(Request::SaveSample{key:p.key(),value:"synthetic retained owner sample".into()}).unwrap();
    r.act(Request::SavePreferences{key:p.key(),expected_revision:0,feature_review:Default::default(),hide_financial_data:true,report_currency:Some("USD".into()),ai_execution_enabled:false}).unwrap();
    let sample=r.workspace.as_mut().unwrap().read_sample().unwrap();
    let preferences=r.workspace.as_mut().unwrap().read_preferences().unwrap();
    let send=|r:&mut Runtime<Keys>,operation:F|r.act(Request::Finance{key:p.key(),access_id:r.access_id.clone(),operation:Box::new(operation)});
    send(&mut r,F::Open{create:false}).unwrap();
    send(&mut r,F::Preview{input:Input::Account{label:"synthetic cache privacy USD".into(),opening:"1234.5".parse().unwrap(),opening_ms:1_735_689_600_000,evidence:"explicit isolated synthetic opening".into()},currency:Some("USD".into()),listing:None}).unwrap();
    let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send(&mut r,F::Confirm{token}).unwrap();
    let normal_finance=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let account=serde_json::to_value(&r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account).unwrap();
    r.lock();r.act(Request::Offline{key:p.key()}).unwrap();send(&mut r,F::Accounts).unwrap();
    assert!(r.finance_result.as_ref().unwrap().accounts.iter().any(|a|serde_json::to_value(a).unwrap()==account));
    assert_eq!(r.workspace.as_mut().unwrap().read_sample().unwrap(),sample);
    assert_eq!(r.workspace.as_mut().unwrap().read_preferences().unwrap(),preferences);
    let normal_profiles=serde_json::to_value(r.cache.profiles().unwrap()).unwrap();
    let cache_root=temp.path().join("cache");
    let park_root=temp.path().join("parked-cache");
    let snapshot=|vault:&mut ManagedVault<Keys>|vault.database().read(|cn|{
        let names=cn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?.query_map([],|row|row.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;let mut result=std::collections::BTreeMap::new();
        for name in names{let mut statement=cn.prepare(&format!("SELECT * FROM \"{}\" ORDER BY rowid",name.replace('"',"\"\"")))?;let columns=statement.column_count();let rows=statement.query_map([],|row|(0..columns).map(|i|row.get_ref(i).map(|v|format!("{v:?}"))).collect::<Result<Vec<_>,_>>())?.collect::<Result<Vec<_>,_>>()?;result.insert(name,rows);}Ok(result)
    }).unwrap();
    let before=identity_cache_vault(&mut r,&cache_root,&park_root,|vault|snapshot(vault));
    let private="synthetic-private-cache-C:/private/token-account";
    let mut bad=serde_json::to_value(&p).unwrap();bad["user_id"]="eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee".into();bad["expires_ms"]=private.into();
    let bad_key=format!("{}-{}",p.authority,"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee");
    let body=serde_json::to_vec(&bad).unwrap();
    identity_cache_vault(&mut r,&cache_root,&park_root,|vault|vault.database().write(|tx|{tx.execute("INSERT INTO identities VALUES(?1,?2,'synthetic-never-return-token',1,'verified')",(&bad_key,&body))?;Ok(())}).unwrap());
    let verify=|vault:&mut ManagedVault<Keys>|{
        let mut after=snapshot(vault);let rows=after.get_mut("identities").unwrap();assert_eq!(rows.len(),before["identities"].len()+1);rows.pop();assert_eq!(after,before,"all original cache values including credential bytes retained");
        let actual:Vec<u8>=vault.database().read(|cn|cn.query_row("SELECT profile FROM identities WHERE id=?1",[&bad_key],|row|row.get(0))).unwrap();assert_eq!(actual,body);
    };
    identity_cache_vault(&mut r,&cache_root,&park_root,|vault|verify(vault));
    let list_error=r.cache.profiles().err().expect("invalid cache list rejected");
    let offline_error=r.act(Request::Offline{key:bad_key.clone()}).expect_err("invalid cached identity cannot unlock");
    assert_eq!(r.mode,"locked");assert!(r.workspace.is_none()&&r.finance.is_none()&&r.key.is_none()&&r.access_id.is_empty());
    identity_cache_vault(&mut r,&cache_root,&park_root,|vault|verify(vault));
    // A bad additional cached identity must never unlock or damage the existing owner.
    r.act(Request::Offline{key:p.key()}).unwrap();send(&mut r,F::Accounts).unwrap();
    assert!(r.finance_result.as_ref().unwrap().accounts.iter().any(|a|serde_json::to_value(a).unwrap()==account));
    assert_eq!(r.workspace.as_mut().unwrap().read_sample().unwrap(),sample);
    assert_eq!(r.workspace.as_mut().unwrap().read_preferences().unwrap(),preferences);
    identity_cache_vault(&mut r,&cache_root,&park_root,|vault|verify(vault));
    println!("G16_IDENTITY_CACHE_ACTUAL={}",serde_json::json!({"normalProfiles":normal_profiles,"normalFinance":normal_finance,"sample":sample,"preferences":preferences,"listError":list_error,"offlineError":offline_error,"badKey":bad_key,"originalCacheValuesPreserved":true,"badProfileBytesPreserved":true,"existingOwnerReopened":true,"invalidOwnerLocked":true,"fullTauriIpc":false}));
    for error in [&list_error,&offline_error]{assert!(!error.contains(private),"identity cache feedback echoes private field: {error}");assert!(!error.contains("synthetic-never-return-token"));assert!(error.contains("行")&&error.contains("列"),"safe source location required: {error}");}
}
fn identity_cache_vault<T>(r:&mut Runtime<Keys>,root:&std::path::Path,park:&std::path::Path,operation:impl FnOnce(&mut nanfeng_storage::managed::ManagedVault<Keys>)->T)->T {
    let parked=IdentityCache::open(park,r.keys.clone()).unwrap();
    drop(std::mem::replace(&mut r.cache,parked));
    let mut vault=nanfeng_storage::managed::ManagedVault::open(root,r.keys.clone()).unwrap();
    let result=operation(&mut vault);drop(vault);
    let reopened=IdentityCache::open(root,r.keys.clone()).unwrap();
    drop(std::mem::replace(&mut r.cache,reopened));result
}
