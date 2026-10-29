// Insert fresh synthetic damaged cash history through the encrypted database;
// exercise the normal authenticated receipt request after close/reopen.
fn native_cash_history_privacy(kind: &str) {
    use crate::ledger::Request as F;
    let (_temp,mut r,p)=runtime(); r.mode="offline".into();
    send_finance(&mut r,&p,serde_json::from_value(serde_json::json!({"action":"preview","input":{"kind":"account","label":"Synthetic cash history","opening":"100","opening_ms":1,"evidence":"synthetic opening"},"currency":"USD","listing":null})).unwrap()).unwrap();
    let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::Confirm{token}).unwrap();
    let account=r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account.id.clone();
    let raw="账户信息,Header,字段名称,字段值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码,日期/时间,数量,成交价格,佣金,税费\n交易,Data,Order,股票,USD,ABC,2026-01-02 12:00:00,2,100,1,0\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-01-02,Synthetic deposit,10\n".as_bytes().to_vec();
    send_finance(&mut r,&p,F::FileArchiveActivity{name:"synthetic-cash-history.csv".into(),raw}).unwrap();
    let file=r.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    let source_response=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(file.document.activity_cash_flows[0].line,6);
    send_finance(&mut r,&p,F::ActivityCashImportReceipt{file_id:file.id.clone(),source_line:6}).unwrap();
    assert!(r.finance_result.as_ref().unwrap().activity_cash_import_receipt.is_none());
    let id="dddddddddddddddddddddddddddddddd";
    let private="synthetic-private-cash-C:/private/token-account";
    let provenance=serde_json::to_vec(&serde_json::json!({"file_id":file.id,"source_line":private})).unwrap();
    let record=nanfeng_core::events::RecordedEvent {
        data_version:1,event:nanfeng_core::events::NewEvent{id:id.into(),evidence:nanfeng_core::events::Evidence{source:"ibkr-activity-deposit-withdrawal-v1".into(),natural_key:format!("{}:8",file.raw_sha256),version:"v1".into(),raw:provenance},action:nanfeng_core::events::Action::Record{fact:nanfeng_core::events::CashFact{amount:"10".parse().unwrap(),currency:"USD".into(),effective_ms:1,order:1,order_domain:"synthetic".into()}}},root:id.into(),root_source:"synthetic".into(),root_key:"synthetic".into(),revision:1,seq:1,recorded_ms:1,
    };
    let body=if kind=="record" {serde_json::to_vec(&serde_json::json!({"data_version":private})).unwrap()} else {serde_json::to_vec(&record).unwrap()};
    let hex=nanfeng_core::research::bytes_hash(&body);
    let hash:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    drop(r.finance.take()); let root=r.finance_root.join(p.key());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let original:(Vec<u8>,String,Vec<u8>,String)=vault.database().read(|cn|cn.query_row("SELECT raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files WHERE id=?1",[&file.id],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))).unwrap();
    let previous_seq:Option<i64>=vault.database().read(|cn|cn.query_row("SELECT MAX(seq) FROM cash_events",[],|row|row.get(0))).unwrap();
    assert_eq!(previous_seq,None,"account opening is not a cash event");
    vault.database().write(|tx|{
        tx.execute("INSERT INTO cash_commands(owner,account,id,command,receipt) VALUES(?1,?2,?3,X'7B7D',X'7B7D')",(&p.user_id,&account,id))?;
        tx.execute("INSERT INTO cash_events(seq,owner,account,id,command_id,root,root_source,root_key,revision,source,natural_key,source_version,amount,currency,effective_ms,business_order,order_domain,recorded_ms,payload,payload_sha,account_revision,currency_revision) SELECT (SELECT COALESCE(MAX(seq),0)+1 FROM cash_events),owner,account,?3,?3,?3,'synthetic','synthetic',1,'ibkr-activity-deposit-withdrawal-v1',?4,'v1','10','USD',1,1,'synthetic',1,?5,?6,revision,currency_revision FROM cash_accounts WHERE owner=?1 AND account=?2",(&p.user_id,&account,id,format!("{}:6",file.raw_sha256),&body,&hash))?;
        Ok(())
    }).unwrap();drop(vault);
    let grant=r.cache.offline(&p.key()).unwrap();
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let error=send_finance(&mut r,&p,F::ActivityCashImportReceipt{file_id:file.id.clone(),source_line:6}).expect_err("damaged cash history must be rejected");
    assert!(!error.contains(private),"normal {kind} cash receipt echoed private input: {error}");
    assert!(error.contains("行")&&error.contains("列"),"location missing: {error}");
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let retained:(Vec<u8>,Vec<u8>)=vault.database().read(|cn|cn.query_row("SELECT payload,payload_sha FROM cash_events WHERE id=?1",[id],|row|Ok((row.get(0)?,row.get(1)?)))).unwrap();
    assert_eq!(retained,(body,hash));
    let unchanged:(Vec<u8>,String,Vec<u8>,String)=vault.database().read(|cn|cn.query_row("SELECT raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files WHERE id=?1",[&file.id],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))).unwrap();assert_eq!(unchanged,original);
    if std::env::var("NF_G16_CASH_WIRE").as_deref()==Ok("1"){println!("G16_CASH_FEEDBACK={}",serde_json::json!({"kind":kind,"error":error,"fileId":file.id,"sourceResponse":source_response}));}
}
#[test] fn native_cash_record_history_privacy(){native_cash_history_privacy("record")}
#[test] fn native_cash_provenance_history_privacy(){native_cash_history_privacy("provenance")}
