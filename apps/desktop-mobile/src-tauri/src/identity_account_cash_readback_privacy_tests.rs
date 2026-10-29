#[test]
fn native_account_cash_outer_history_privacy() {
    std::thread::Builder::new().name("account-cash-outer-privacy".into()).stack_size(8*1024*1024).spawn(||account_cash_history_privacy(false)).unwrap().join().unwrap();
}
#[test]
fn native_account_cash_nested_history_privacy() {
    std::thread::Builder::new().name("account-cash-nested-privacy".into()).stack_size(8*1024*1024).spawn(||account_cash_history_privacy(true)).unwrap().join().unwrap();
}
fn account_cash_history_privacy(nested:bool) {
    use crate::ledger::Request as F;
    use nanfeng_storage::{ledger_workflow::Input,fund_account_originals::Original,fund_account_cash::Draft};
    use nanfeng_core::{research::{bytes_hash,SourceReference},cash_reconciliation::Reconciliation};
    let (_temp,mut r,p)=runtime();r.mode="offline".into();
    send_finance(&mut r,&p,F::FundAccountConfigure{platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,label:"synthetic cash privacy source".into(),enabled:true,reason:"synthetic human review".into(),confirmed:true}).unwrap();
    let profile=r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
    send_finance(&mut r,&p,F::Preview{input:Input::Account{label:"synthetic cash privacy CNY".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic opening".into()},currency:Some("CNY".into()),listing:None}).unwrap();
    let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();send_finance(&mut r,&p,F::Confirm{token}).unwrap();
    send_finance(&mut r,&p,F::Accounts).unwrap();let normal_accounts=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let account=r.finance_result.as_ref().unwrap().accounts.iter().find(|a|a.label=="synthetic cash privacy CNY"&&a.currency=="CNY").unwrap().id.clone();
    send_finance(&mut r,&p,F::FundAccountOriginalScope{profile_id:profile.id.clone()}).unwrap();
    let scope=r.finance_result.as_ref().unwrap().fund_account_original_scope.as_ref().unwrap().clone();
    let document=b"synthetic original: settled cash CNY 999.75".to_vec();
    let original=Original{id:"00000000000000000000000000000094".into(),scope,canonical_source:SourceReference::Archive("synthetic-cash-privacy.txt".into()),published_ms:10,collected_ms:20,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send_finance(&mut r,&p,F::FundAccountOriginalArchive{profile_id:profile.id.clone(),original:Box::new(original.clone()),authorized:true}).unwrap();
    let normal_original=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r,&p,F::FundOriginals{profile_id:profile.id.clone(),offset:0}).unwrap();let normal_originals=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let cutoff=clock()-1000;
    let draft=Draft{profile_id:profile.id,original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),account_reference:profile.account_reference,cash_account:account.clone(),currency:"CNY".into(),amount:"999.75".parse().unwrap(),cutoff_ms:cutoff,basis:"settled_cash".into(),locator:"page 1 settled cash".into(),mapping_reason:"synthetic person reviewed precise source account".into()};
    send_finance(&mut r,&p,F::FundAccountCashPrepare{draft:draft.clone()}).unwrap();
    let normal_preview=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();let preview=r.finance_result.as_ref().unwrap().fund_account_cash_preview.as_ref().unwrap().clone();
    assert_eq!(preview.comparison,Reconciliation::Difference{derived:"1000.25".parse().unwrap(),stated:"999.75".parse().unwrap(),difference:"0.5".parse().unwrap()});
    assert!(send_finance(&mut r,&p,F::FundAccountCashConfirm{preview:Box::new(preview.clone()),confirmed:false}).is_err());
    send_finance(&mut r,&p,F::FundAccountCashConfirm{preview:Box::new(preview.clone()),confirmed:true}).unwrap();let normal_saved=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r,&p,F::FundAccountCashPage{account:account.clone(),before:None}).unwrap();let normal_page=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r,&p,F::FundAccountCashById{account:account.clone(),id:preview.id.clone()}).unwrap();let normal_lookup=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();assert_eq!(normal_lookup["fund_account_cash_lookup"]["item"]["receipt"],normal_saved["fund_account_cash_receipt"]);
    r.lock();assert!(send_finance(&mut r,&p,F::FundAccountCashPage{account:account.clone(),before:None}).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
    send_finance(&mut r,&p,F::FundAccountCashPage{account:account.clone(),before:None}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap()["fund_account_cash_page"],normal_page["fund_account_cash_page"]);
    let grant=r.cache.offline(&p.key()).unwrap();let root=r.finance_root.join(p.key());drop(r.finance.take());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let snapshot=|vault:&mut nanfeng_storage::managed::ManagedVault<Keys>|vault.database().read(|cn|{
        let names=cn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?.query_map([],|row|row.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;let mut result=std::collections::BTreeMap::new();
        for name in names{let mut statement=cn.prepare(&format!("SELECT * FROM \"{}\" ORDER BY rowid",name.replace('"',"\"\"")))?;let columns=statement.column_count();let rows=statement.query_map([],|row|(0..columns).map(|i|row.get_ref(i).map(|v|format!("{v:?}"))).collect::<Result<Vec<_>,_>>())?.collect::<Result<Vec<_>,_>>()?;result.insert(name,rows);}Ok(result)
    }).unwrap();
    let before=snapshot(&mut vault);let private="synthetic-private-account-cash-C:/private/token-account";let bad_id="0".repeat(32);
    let body=vault.database().read(|cn|cn.query_row("SELECT payload FROM declared_cash_balances WHERE id=?1",[&preview.id],|row|row.get::<_,Vec<u8>>(0))).unwrap();
    let mut value:serde_json::Value=serde_json::from_slice(&body).unwrap();value["id"]=bad_id.clone().into();
    if nested {let raw:Vec<u8>=serde_json::from_value(value["evidence"]["raw"].clone()).unwrap();let mut frozen:serde_json::Value=serde_json::from_slice(&raw).unwrap();frozen["comparison"]["status"]=private.into();value["evidence"]["raw"]=serde_json::to_value(serde_json::to_vec(&frozen).unwrap()).unwrap();} else {value["confidence"]=private.into();}
    let bad_body=serde_json::to_vec(&value).unwrap();let bad_hash=bytes_hash(&bad_body);
    vault.database().write(|tx|{tx.execute("INSERT INTO declared_cash_balances SELECT ?1,owner,account,currency,amount,effective_ms,recorded_ms,confidence,?2,?3 FROM declared_cash_balances WHERE id=?4",(&bad_id,&bad_body,&bad_hash,&preview.id))?;Ok(())}).unwrap();
    drop(vault);r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let requests=vec![serde_json::json!({"action":"fund_account_cash_by_id","account":account,"id":bad_id}),serde_json::json!({"action":"fund_account_cash_page","account":account,"before":null}),serde_json::json!({"action":"fund_account_cash_prepare","draft":draft})];
    let mut errors=vec![];for request in &requests {let result=send_finance(&mut r,&p,serde_json::from_value(request.clone()).unwrap());errors.push(result.err());}
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let last=vault.database().read(|cn|cn.query_row("SELECT payload,payload_sha256 FROM declared_cash_balances WHERE id=?1",[&bad_id],|row|Ok((row.get::<_,Vec<u8>>(0)?,row.get::<_,String>(1)?)))).unwrap();assert_eq!(last,(bad_body,bad_hash));
    let mut after=snapshot(&mut vault);let rows=after.get_mut("declared_cash_balances").unwrap();assert_eq!(rows.len(),before["declared_cash_balances"].len()+1);rows.pop();assert_eq!(after,before,"all original SQLite values retained before privacy assertions");
    eprintln!("G16_ACCOUNT_CASH_ERRORS nested={nested} errors={errors:?}");
    assert!(errors[0].is_some(),"bad historical lookup must fail");for error in errors.iter().flatten(){assert!(!error.contains(private),"public account cash history leaked private value: {error}");}
    if !nested {assert!(errors[0].as_ref().unwrap().contains("第1行，第89列"));}
    println!("G16_ACCOUNT_CASH_FEEDBACK={}",serde_json::json!({"nested":nested,"normalAccounts":normal_accounts,"normalOriginal":normal_original,"normalOriginals":normal_originals,"normalPreview":normal_preview,"normalSaved":normal_saved,"normalPage":normal_page,"normalLookup":normal_lookup,"draft":draft,"requests":requests,"errors":errors,"allOriginalTableValuesPreserved":true,"newBadBytesAndHashPreserved":true}));
}
