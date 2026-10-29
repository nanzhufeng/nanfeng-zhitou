// Only fresh synthetic damaged history is inserted; immutable rows and triggers
// remain untouched. Exercise the same authenticated requests as the client.
fn native_broker_readback_privacy(kind: &str) {
    use crate::ledger::Request as F;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let raw = "账户信息,Header,字段名称,字段值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码,日期/时间,数量,成交价格,佣金,税费\n交易,Data,Order,股票,USD,ABC,2026-01-02 12:00:00,2,100,1,0\n".as_bytes().to_vec();
    send_finance(&mut r,&p,F::FileArchiveActivity {name:"synthetic-broker.csv".into(),raw}).unwrap();
    let file = r.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    let source_response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r,&p,F::FileReceipt {file_id:file.id.clone()}).unwrap();
    assert!(r.finance_result.as_ref().unwrap().file_receipt.is_none());
    let id = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    let private = "synthetic-private-broker-C:/private/token-account";
    let body = serde_json::to_vec(&match kind {
        "source" => serde_json::json!({"document":private}),
        "review" => serde_json::json!({"id":id,"file":file,"groups":private}),
        "receipt" => serde_json::json!({"file_id":file.id,"review_id":id,"commits":private}),
        _ => unreachable!(),
    }).unwrap();
    let hash = nanfeng_core::research::bytes_hash(&body);
    drop(r.finance.take());
    let root = r.finance_root.join(p.key());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let original: (Vec<u8>,String,Vec<u8>,String) = vault.database().read(|cn|cn.query_row("SELECT raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files WHERE id=?1",[&file.id],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))).unwrap();
    vault.database().write(|tx| {
        if kind == "source" {
            tx.execute("INSERT INTO financial_source_files VALUES(?1,?2,?3,?4,?5,?6,?7)",(id,&p.user_id,"synthetic-damaged.csv",&original.0,&original.1,&body,&hash))?;
        } else {
            let review = if kind == "review" { body.clone() } else { serde_json::to_vec(&serde_json::json!({"id":id,"file":file,"groups":[]})).unwrap() };
            tx.execute("INSERT INTO financial_file_reviews VALUES(?1,?2,?3,?4)",(id,&file.id,&review,nanfeng_core::research::bytes_hash(&review)))?;
            if kind == "receipt" {
                tx.execute("INSERT INTO financial_file_commits VALUES(?1,?2,?3,?4)",(&file.id,id,&body,&hash))?;
            }
        }
        Ok(())
    }).unwrap();
    drop(vault);
    let grant = r.cache.offline(&p.key()).unwrap();
    r.finance = Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let action = match kind {
        "source" => F::FileSource {file_id:id.into()},
        "review" => F::FileConfirm {review_id:id.into(),decisions:vec![]},
        _ => F::FileReceipt {file_id:file.id.clone()},
    };
    let error = send_finance(&mut r,&p,action).expect_err("damaged history must be rejected");
    assert!(!error.contains(private),"ordinary {kind} readback echoed private input: {error}");
    assert!(error.contains("行") && error.contains("列"),"safe error must retain location: {error}");
    drop(r.finance.take());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let (sql,key) = match kind {
        "source" => ("SELECT normalized,normalized_sha256 FROM financial_source_files WHERE id=?1",id),
        "review" => ("SELECT review,review_sha256 FROM financial_file_reviews WHERE id=?1",id),
        _ => ("SELECT receipt,receipt_sha256 FROM financial_file_commits WHERE file_id=?1",file.id.as_str()),
    };
    let retained: (Vec<u8>,String) = vault.database().read(|cn|cn.query_row(sql,[key],|row|Ok((row.get(0)?,row.get(1)?)))).unwrap();
    assert_eq!(retained,(body,hash),"failure changed immutable damaged history");
    let unchanged: (Vec<u8>,String,Vec<u8>,String) = vault.database().read(|cn|cn.query_row("SELECT raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files WHERE id=?1",[&file.id],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))).unwrap();
    assert_eq!(unchanged,original,"failure changed original source and mapping");
    if std::env::var("NF_G16_BROKER_WIRE").as_deref()==Ok("1") {
        println!("G16_BROKER_FEEDBACK={}",serde_json::json!({"kind":kind,"error":error,"fileId":file.id,"sourceResponse":source_response}));
    }
}
#[test] fn native_broker_source_readback_privacy(){native_broker_readback_privacy("source")}
#[test] fn native_broker_review_readback_privacy(){native_broker_readback_privacy("review")}
#[test] fn native_broker_receipt_readback_privacy(){native_broker_readback_privacy("receipt")}

#[test]
fn native_broker_receipt_identity_gates() {
    let (_temp,mut r,p)=runtime();r.mode="offline".into();
    let invoke=|r:&mut Runtime<Keys>,key:String,access_id:String|r.act(Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::FileReceipt {file_id:"synthetic-missing".into()})});
    let access=r.access_id.clone();
    assert_eq!(invoke(&mut r,"another-owner".into(),access).unwrap_err(),"IDENTITY_MISMATCH");
    assert_eq!(invoke(&mut r,p.key(),"stale-lease".into()).unwrap_err(),"IDENTITY_MISMATCH");
    r.denied.insert(p.key());let access=r.access_id.clone();
    assert_eq!(invoke(&mut r,p.key(),access).unwrap_err(),"DEVICE_REVOKED");
    r.denied.clear();r.cache.set_state(&p.key(),"revoked",false).unwrap();let access=r.access_id.clone();
    assert!(invoke(&mut r,p.key(),access).is_err());
    r.lock();assert_eq!(invoke(&mut r,p.key(),"old-lease".into()).unwrap_err(),"IDENTITY_MISMATCH");
}
