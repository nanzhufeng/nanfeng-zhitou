#[test]
fn native_fund_execution_history_privacy_complete_public_chain() {
    use crate::ledger::Request as F;
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform, research::*};
    use nanfeng_storage::{identity_fund_orders::{Draft,Preview}, research::decisions::{self as d,fund_links as fl}};
    let (_temp,mut r,p)=runtime();r.mode="offline".into();
    send_finance(&mut r,&p,F::FundAccountConfigure{platform:FundPlatform::Southern,account_id:None,label:"synthetic fund association".into(),enabled:true,reason:"local human declaration".into(),confirmed:true}).unwrap();
    let profile=r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
    let raw=serde_json::to_vec(&serde_json::json!({"version":2,"source_method":"manual_transcription","fund_code":"G16LINK","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic human fund declaration"})).unwrap();
    send_finance(&mut r,&p,F::FundArchive{profile_id:profile.id.clone(),name:"synthetic.json".into(),raw,authorized:true}).unwrap();
    let file=r.finance_result.as_ref().unwrap().fund_file.clone().unwrap();
    send_finance(&mut r,&p,F::FundPrepare{file_id:file.id.clone()}).unwrap();
    let token=r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::FundConfirm{token,confirmed:true}).unwrap();
    let draft=Draft{statement_id:file.id.clone(),kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("20".parse().unwrap()),shares:None,order_ms:170,estimate:None,estimate_ms:None,reason:"actual synthetic subscription".into(),distribution_ref:None,corrects:None};
    send_finance(&mut r,&p,F::FundOrderPrepare{draft}).unwrap();
    let Preview::Candidate(candidate)=r.fund_order_pending.as_ref().unwrap() else {panic!("candidate")};
    let order=candidate.order.clone();let token=candidate.id.clone();
    send_finance(&mut r,&p,F::FundOrderFinish{token,publish:true,confirmed:true}).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"20","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
    send_finance(&mut r,&p,F::FundConfirmationArchive{order_id:order.id.clone(),name:"synthetic-confirmation.json".into(),raw,authorized:true}).unwrap();
    let cf=r.finance_result.as_ref().unwrap().fund_confirmation_file.clone().unwrap();
    send_finance(&mut r,&p,F::FundConfirmationPrepare{file_id:cf.id.clone()}).unwrap();
    let Preview::Confirmation(candidate)=r.fund_order_pending.as_ref().unwrap() else {panic!("confirmation")};
    let token=candidate.id.clone();
    send_finance(&mut r,&p,F::FundOrderFinish{token,publish:true,confirmed:true}).unwrap();
    let now=clock();
    send_finance(&mut r,&p,F::TypedDecisionListings{catalog:order.catalog.clone()}).unwrap();
    let security=r.finance_result.as_ref().unwrap().typed_decision_listings.as_ref().unwrap().iter().find(|s|s.instrument==order.fund).unwrap();
    let body=serde_json::from_value(serde_json::json!({"currency":"CNY","listing":security.id,"listing_revision":security.revision,"title":"Synthetic fund human decision","stage":"decision","action":"buy","planned_price":"2","planned_quantity":"10","planned_amount":"20","target_weight":null,"missing_values":"No target weight or published research declared","reason":"Preserve human retrospective reasoning","assumptions":"stable NAV","risks":"liquidity","invalidation":"source changes","alternatives":"hold cash","opportunity_cost":"cash","validation_ms":(now/86400000+1)*86400000,"validation_metric":"next declaration","confidence":60,"revision_reason":"first human record"})).unwrap();
    send_finance(&mut r,&p,F::TypedDecisionPrepare{draft:Box::new(d::Draft{parent:None,opportunity_id:None,account:order.account.clone(),catalog:order.catalog.clone(),instrument:order.fund.clone(),decision_ms:None,research_ids:vec![],valuation_ids:vec![],snapshot_policy:d::SnapshotPolicy{market_offset:0,market_max_age:86400000,fx_max_age:86400000},body})}).unwrap();
    let token=r.typed_decision_pending.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::TypedDecisionFinish{token,publish:true,confirmed:true}).unwrap();
    let decision=r.finance_result.as_ref().unwrap().typed_decision_frozen.clone().unwrap();
    send_finance(&mut r,&p,F::FundExecutionLinkChoices{decision_id:decision.id.clone()}).unwrap();
    let choices=r.finance_result.as_ref().unwrap().fund_execution_link_choices.as_ref().unwrap();assert_eq!(choices.len(),1);let confirmation_id=choices[0].confirmation.id.clone();let normal_choices=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let attach=fl::Draft{decision_id:decision.id.clone(),kind:fl::Kind::Attach{confirmation_ids:vec![confirmation_id]},retrospective:true,reason:"explicit retrospective human attribution".into(),purchase_tranche:None};
    send_finance(&mut r,&p,F::FundExecutionLinkPrepare{draft:Box::new(attach.clone())}).unwrap();
    let token=r.fund_execution_link_pending.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::FundExecutionLinkFinish{token,publish:true,confirmed:true}).unwrap();
    let saved=r.finance_result.as_ref().unwrap().fund_execution_link_saved.clone().unwrap();
    send_finance(&mut r,&p,F::TypedDecisionView).unwrap();let normal_decision=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r,&p,F::FundExecutionLinkView).unwrap();let normal=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(normal["fund_execution_link_view"]["links"][0]["original"]["shares"],"10");
    r.lock();assert!(send_finance(&mut r,&p,F::FundExecutionLinkView).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
    send_finance(&mut r,&p,F::FundExecutionLinkView).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap()["fund_execution_link_view"],normal["fund_execution_link_view"]);
    let grant=r.cache.offline(&p.key()).unwrap();let root=r.finance_root.join(p.key());drop(r.finance.take());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let snapshot=|vault:&mut nanfeng_storage::managed::ManagedVault<Keys>|vault.database().read(|cn|{
        let names=cn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?.query_map([],|row|row.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;
        let mut result=std::collections::BTreeMap::new();
        for name in names{let mut statement=cn.prepare(&format!("SELECT * FROM \"{}\"",name.replace('"',"\"\"")))?;let columns=statement.column_count();let rows=statement.query_map([],|row|(0..columns).map(|i|row.get_ref(i).map(|v|format!("{v:?}"))).collect::<Result<Vec<_>,_>>())?.collect::<Result<Vec<_>,_>>()?;result.insert(name,rows);}
        Ok(result)
    }).unwrap();
    let original_tables=snapshot(&mut vault);
    let retained=vault.database().read(|cn|{cn.prepare("SELECT id,body,sha256 FROM investment_fund_execution_links ORDER BY id")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?)))?.collect::<Result<Vec<_>,_>>()}).unwrap();
    assert_eq!(retained.len(),1);assert_eq!(retained[0].1,serde_json::to_vec(&saved).unwrap());
    let private="synthetic-private-fund-link-C:/private/token-account";let bad_id="e".repeat(32);
    let mut damaged:serde_json::Value=serde_json::from_slice(&retained[0].1).unwrap();damaged["id"]=bad_id.clone().into();damaged["preview"]["prepared_ms"]=private.into();
    let body=serde_json::to_vec(&damaged).unwrap();let hash=bytes_hash(&body);
    vault.database().write(|tx|{tx.execute("INSERT INTO investment_fund_execution_links(id,owner,decision_id,body,sha256) VALUES(?1,?2,?3,?4,?5)",(&bad_id,&p.user_id,&decision.id,&body,&hash))?;Ok(())}).unwrap();drop(vault);
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let requests=vec![serde_json::json!({"action":"fund_execution_link_view"}),serde_json::json!({"action":"fund_execution_link_choices","decision_id":decision.id}),serde_json::json!({"action":"fund_execution_link_prepare","draft":attach}),serde_json::json!({"action":"typed_decision_view"})];
    let mut errors=vec![];for request in &requests{errors.push(send_finance(&mut r,&p,serde_json::from_value(request.clone()).unwrap()).unwrap_err());}
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let all=vault.database().read(|cn|{cn.prepare("SELECT id,body,sha256 FROM investment_fund_execution_links ORDER BY id")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?)))?.collect::<Result<Vec<_>,_>>()}).unwrap();
    assert!(all.contains(&retained[0]));assert!(all.contains(&(bad_id,body,hash)));assert_eq!(all.len(),2);
    let mut after_tables=snapshot(&mut vault);let links=after_tables.get_mut("investment_fund_execution_links").unwrap();assert_eq!(links.len(),2);links.pop();assert_eq!(after_tables,original_tables,"original financial, source, decision and identity rows must retain exact SQLite values");
    for error in &errors{assert!(!error.contains(private),"public readback leaked private value: {error}");assert!(error.contains("第1行，第"));}
    println!("G16_FUND_LINK_FEEDBACK={}",serde_json::json!({"normal":normal,"normalDecision":normal_decision,"normalChoices":normal_choices,"requests":requests,"errors":errors,"originalAndBadLinkBytesPreserved":true,"allOriginalTableValuesPreserved":true}));
}
