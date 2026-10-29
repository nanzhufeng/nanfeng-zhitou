// Fresh synthetic invalid records model damaged storage. No existing row is
// replaced, no trigger is disabled, and rejection must retain the original.
fn native_history_readback_privacy(kind: &str) {
    let (_temp, mut r, p) = parser_order_fixture();
    let private = "synthetic-private-readback-C:/private/token-account";
    let id = "dddddddddddddddddddddddddddddddd";
    let order = r.finance_result.as_ref().unwrap().fund_orders_view.as_ref().unwrap().rows[0].candidate.order.id.clone();
    send_finance(&mut r, &p, crate::ledger::Request::FundView).unwrap();
    let response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let mut file = response["fund_view"]["files"][0]["file"].clone();
    let profile = file["profile_id"].as_str().unwrap().to_owned();
    let original = b"synthetic damaged historical original";
    let raw_hash = nanfeng_core::research::bytes_hash(original);
    file["raw"] = serde_json::json!(original.to_vec());
    file["raw_sha256"] = raw_hash.clone().into();
    file["id"] = id.into();
    file["received_ms"] = private.into();
    let body = serde_json::to_vec(&match kind {
        "fund" => file,
        "order" => serde_json::json!({"kind":private}),
        "settlement" => serde_json::json!({"id":id,"owner":p.user_id,"order_id":order,"name":"synthetic.json","raw":[],"raw_sha256":raw_hash,"received_ms":private,"local_use_declared":true,"wire":null,"issues":[]}),
        _ => unreachable!(),
    }).unwrap();
    let digest = nanfeng_core::research::bytes_hash(&body);
    drop(r.finance.take());
    let root = r.finance_root.join(p.key());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root, r.keys.clone()).unwrap();
    vault.database().write(|tx| {
        match kind {
            "fund" => { tx.execute("INSERT INTO identity_fund_files VALUES(?1,?2,?3,?4,?5,?6)", (id,&p.user_id,&profile,&raw_hash,&body,&digest))?; },
            "order" => { tx.execute("INSERT INTO identity_fund_order_facts VALUES(?1,?2,?3,?4,?5)", (id,&p.user_id,"file",&body,&digest))?; },
            "settlement" => { tx.execute("INSERT INTO fund_settlement_files VALUES(?1,?2,?3,?4,?5,?6)", (id,&p.user_id,&order,&raw_hash,&body,&digest))?; },
            _ => unreachable!(),
        }
        Ok(())
    }).unwrap();
    drop(vault);
    let grant = r.cache.offline(&p.key()).unwrap();
    r.finance = Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let action = match kind {
        "fund" => crate::ledger::Request::FundFileById {file_id:id.into()},
        "order" => crate::ledger::Request::FundOrdersView,
        _ => crate::ledger::Request::FundSettlementView,
    };
    let error = send_finance(&mut r,&p,action).expect_err("damaged history must be rejected");
    assert!(!error.contains(private),"ordinary {kind} readback echoed private input: {error}");
    assert!(error.contains("行") && error.contains("列"),"safe error must retain location");
    drop(r.finance.take());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let table = match kind {"fund"=>"identity_fund_files","order"=>"identity_fund_order_facts",_=>"fund_settlement_files"};
    let retained: (Vec<u8>,String) = vault.database().read(|cn|cn.query_row(&format!("SELECT body,sha256 FROM {table} WHERE id=?1"),[id],|row|Ok((row.get(0)?,row.get(1)?)))).unwrap();
    assert_eq!(retained,(body,digest),"failed read changed immutable history");
    if std::env::var("NF_G16_READBACK_WIRE").as_deref()==Ok("1") {
        println!("G16_READBACK_FEEDBACK={}",serde_json::json!({"kind":kind,"error":error}));
    }
}

#[test] fn native_fund_history_readback_privacy(){native_history_readback_privacy("fund")}
#[test] fn native_order_history_readback_privacy(){native_history_readback_privacy("order")}
#[test] fn native_settlement_history_readback_privacy(){native_history_readback_privacy("settlement")}
