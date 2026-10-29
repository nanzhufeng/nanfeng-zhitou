// Insert synthetic canonical pre-fix records once; never replace or migrate a record.
fn legacy_parser_history(kind: &str) {
    use crate::identity_fund_orders::{Draft, Preview};
    use nanfeng_core::{fund_platforms::FundPlatform, fund_orders::FundOrderKind};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    use crate::identity_workspace::{Profile,IdentityCache,ADAPTER};
    let path = root.path().join("finance");
    std::fs::create_dir(&path).unwrap();
    let profile = Profile {authority:"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),user_id:"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),device_id:"cccccccccccccccccccccccccccccccc".into(),username:"fixture".into(),email:"fixture@example.test".into(),device_label:"fixture".into(),verified_ms:100,expires_ms:1000};
    let session = nanfeng_core::auth::AuthenticatedSession::new(profile.user_id.clone(),ADAPTER.into(),profile.device_id.clone(),100).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let grant = cache.save_verified(&profile,"synthetic historical contract",&session).unwrap();
    let mut l = Ledger::open_identity(&path,keys.clone(),&grant).unwrap();
    let p = l.configure_fund(FundPlatform::Southern, true, "synthetic historical parser".into(), true, 100).unwrap();
    let good = l.archive_fund(&p.id, "good.json".into(), br#"{"version":1,"fund_code":"HISTORY","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(), true, 170).unwrap();
    l.confirm_fund(&good.id, &good.raw_sha256, true, 180).unwrap();
    let preview = l.prepare_fund_order(Draft {distribution_ref:None,corrects:None,statement_id:good.id,kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("20".parse().unwrap()),shares:None,order_ms:100,estimate:None,estimate_ms:None,reason:"synthetic historical order".into()}, 190).unwrap();
    let order = match &preview {Preview::Candidate(c)=>c.order.clone(),_=>panic!()};
    l.finish_fund_order_preview(&preview, true, 191).unwrap();
    if kind == "settlement" {
        let raw = serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap();
        let f = l.archive_fund_confirmation(&order.id,"good-confirm.json".into(),raw,true,200).unwrap();
        let cp = l.prepare_fund_confirmation(&f.id,201).unwrap();
        l.finish_fund_order_preview(&cp,true,202).unwrap();
    }
    let private = "synthetic-private-history-C:/private/account-old";
    let raw = serde_json::to_vec(&match kind {
        "fund"=>serde_json::json!({"version":private}),
        "confirmation"=>serde_json::json!({"order_id":order.id,"confirmation_ms":private}),
        "termination"=>serde_json::json!({"order_id":order.id,"kind":private}),
        _=>serde_json::json!({"settlement_ms":private}),
    }).unwrap();
    let rh = nanfeng_core::research::bytes_hash(&raw);
    let id = KeyId::generate().unwrap().to_string();
    let legacy_error = match kind {
        "fund"=>format!("JSON协议解析失败: {}",serde_json::from_slice::<crate::identity_funds::Wire>(&raw).unwrap_err()),
        "confirmation"=>format!("确认JSON解析失败: {}",serde_json::from_slice::<crate::identity_fund_orders::Wire>(&raw).unwrap_err()),
        "termination"=>format!("终止JSON解析失败: {}",serde_json::from_slice::<crate::identity_fund_orders::TerminationWire>(&raw).unwrap_err()),
        _=>format!("结算JSON无效：{}",serde_json::from_slice::<nanfeng_core::fund_settlements::SettlementWire>(&raw).unwrap_err()),
    };
    assert!(legacy_error.contains(private));
    let value = match kind {
        "fund"=>serde_json::json!({"id":id,"owner":l.owner,"profile_id":p.id,"name":"old.json","raw":raw,"raw_sha256":rh,"received_ms":210,"parsed":null,"issues":[legacy_error]}),
        _=>serde_json::json!({"id":id,"owner":l.owner,"order_id":order.id,"name":"old.json","raw":raw,"raw_sha256":rh,"received_ms":210,"local_use_declared":true,"wire":null,"issues":[legacy_error]}),
    };
    let table = if kind=="fund" {"identity_fund_files"} else if kind=="settlement" {"fund_settlement_files"} else {"identity_fund_order_facts"};
    let body = if kind=="fund" {
        serde_json::to_vec(&serde_json::from_value::<crate::identity_funds::File>(value).unwrap()).unwrap()
    } else if kind=="settlement" {
        serde_json::to_vec(&serde_json::from_value::<crate::fund_settlements::SourceFile>(value).unwrap()).unwrap()
    } else {
        serde_json::to_vec(&serde_json::from_value::<crate::identity_fund_orders::Fact>(serde_json::json!({"kind":if kind=="confirmation"{"file"}else{"termination_file"},"file":value})).unwrap()).unwrap()
    };
    let digest = nanfeng_core::research::bytes_hash(&body);
    l.vault.database().write(|tx| {
        match kind {
            "fund"=>{tx.execute("INSERT INTO identity_fund_files VALUES(?1,?2,?3,?4,?5,?6)",params![id,l.owner,p.id,rh,body,digest])?;},
            "settlement"=>{tx.execute("INSERT INTO fund_settlement_files VALUES(?1,?2,?3,?4,?5,?6)",params![id,l.owner,order.id,rh,body,digest])?;},
            _=>{tx.execute("INSERT INTO identity_fund_order_facts VALUES(?1,?2,?3,?4,?5)",params![id,l.owner,if kind=="confirmation"{"file"}else{"termination_file"},body,digest])?;},
        }
        Ok(())
    }).unwrap();
    drop(l);
    let mut l = Ledger::open_identity(&path,keys,&grant).unwrap();
    let shown = match kind {
        "fund"=>serde_json::to_value(l.fund_file_by_id(&id).expect("legacy fund must remain readable")).unwrap()["item"]["file"].clone(),
        "settlement"=>serde_json::to_value(l.fund_settlement_view().expect("legacy settlement must remain readable")).unwrap()["files"][0].clone(),
        _=>serde_json::to_value(l.fund_order_view(220).expect("legacy order source must remain readable")).unwrap()["facts"].as_array().unwrap().iter().find(|f| f["file"]["id"]==id).unwrap()["file"].clone(),
    };
    assert!(!shown["issues"].to_string().contains(private),"historical default feedback echoed private input");
    assert!(shown["issues"].to_string().contains("行"));
    assert_eq!(shown["raw"],serde_json::json!(raw));
    let duplicate = match kind {
        "fund"=>serde_json::to_value(l.archive_fund(&p.id,"old.json".into(),raw.clone(),true,220).unwrap()).unwrap(),
        "confirmation"=>serde_json::to_value(l.archive_fund_confirmation(&order.id,"old.json".into(),raw.clone(),true,220).unwrap()).unwrap(),
        "termination"=>serde_json::to_value(l.archive_fund_termination(&order.id,"old.json".into(),raw.clone(),true,220).unwrap()).unwrap(),
        _=>serde_json::to_value(l.archive_fund_settlement(&order.id,"old.json".into(),raw.clone(),true,220).unwrap()).unwrap(),
    };
    assert_eq!(duplicate,shown,"duplicate archive returned unsafe legacy feedback");
    if kind=="fund" {
        assert!(shown["parsed"].is_null());
        assert!(l.confirm_fund(&id,&rh,true,220).is_err());
        let history=l.fund_view().unwrap();
        assert!(history.files.iter().find(|f|f.file.id==id).unwrap().file.issues.iter().all(|s|!s.contains(private)));
    } else {assert!(shown["wire"].is_null());}
    if kind=="confirmation" {assert!(l.prepare_fund_confirmation(&id,220).is_err());}
    if kind=="termination" {assert!(l.prepare_fund_termination(crate::identity_fund_orders::TerminationDraft{order_id:order.id.clone(),kind:nanfeng_core::fund_orders::TerminationKind::SourceFailed,reason:"synthetic reject".into(),effective_ms:215,source_file:Some(id.clone())},220).is_err());}
    if kind=="settlement" {assert!(l.prepare_fund_settlement(crate::fund_settlements::Draft{file_id:id.clone(),cash_account:"missing".into(),choice:crate::fund_settlements::Choice::Create{business_order:1,order_domain:"synthetic".into()},reason:"synthetic reject".into()},220).is_err());}
    let retained: Vec<u8> = l.vault.database().read(|cn|cn.query_row(&format!("SELECT body FROM {table} WHERE id=?1"),[&id],|r|r.get(0))).unwrap();
    assert_eq!(retained,body,"readonly presentation rewrote immutable history");
    assert_eq!(nanfeng_core::research::bytes_hash(&retained),digest);
}
#[test] fn historical_fund_parser_feedback_is_safe_without_rewriting(){legacy_parser_history("fund")}
#[test] fn historical_confirmation_parser_feedback_is_safe_without_rewriting(){legacy_parser_history("confirmation")}
#[test] fn historical_termination_parser_feedback_is_safe_without_rewriting(){legacy_parser_history("termination")}
#[test] fn historical_settlement_parser_feedback_is_safe_without_rewriting(){legacy_parser_history("settlement")}
