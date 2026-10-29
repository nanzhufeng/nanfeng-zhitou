#[test]
fn native_independent_template_history_privacy_complete_reuse() {
    use crate::ledger::Request as F;
    use nanfeng_core::archive_trade_table as table;
    let (_temp,state,p,scope)=setup();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    let template=table::Template{source_id:"synthetic-independent".into(),institution:"本人合成列规则".into(),version:"v1".into(),columns:table::FIELDS.map(str::to_owned).to_vec(),lines:vec![1],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]};
    let document=b"R1 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z synthetic 25".to_vec();
    let original=OriginalReport{id:"9".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic independent seed".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(r,&p,F::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    send(r,&p,F::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows[0].issues.is_empty());
    let save=serde_json::json!({"action":"archive_mapping_template_save","original_id":original.id,"template":template,"corrections":[],"expected_preview":preview.fingerprint});
    send(r,&p,serde_json::from_value(save.clone()).unwrap()).unwrap();
    let rule=r.finance_result.as_ref().unwrap().archive_mapping_template.clone().unwrap();
    let grant=r.cache.offline(&p.key()).unwrap();drop(r.finance.take());
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let list=serde_json::json!({"action":"archive_mapping_templates"});
    send(r,&p,serde_json::from_value(list.clone()).unwrap()).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().archive_mapping_templates.as_ref().unwrap(),&vec![rule.clone()]);
    let normal_list=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let document=b"header\nR2 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z synthetic 25".to_vec();
    let instance=OriginalReport{id:"a".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic independent instance".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(r,&p,F::ResearchSave{fact:Box::new(ResearchFact::Original(instance.clone())),authorized:true}).unwrap();
    let mut reused=template.clone();reused.lines=vec![2];
    let reuse=serde_json::json!({"action":"archive_trade_table_preview","original_id":instance.id,"template":reused,"corrections":[]});
    send(r,&p,serde_json::from_value(reuse.clone()).unwrap()).unwrap();
    let second=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert_ne!(second.fingerprint,preview.fingerprint);
    let confirmation=table::Confirmation{original_id:instance.id.clone(),original_sha256:instance.document_sha256.clone(),scope:scope.clone(),template:reused,corrections:vec![],expected_preview:second.fingerprint,checked:table::FIELDS.map(|f|format!("2:{f}")).to_vec()};
    send(r,&p,F::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();
    let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert_eq!(file.archive_mapping_template,Some(rule));
    drop(r.finance.take());r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    send(r,&p,F::ArchiveTradeTableReceipt{confirmation}).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().file.as_ref().unwrap().id,file.id);
    let root=r.finance_root.join(p.key());drop(r.finance.take());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let retained=vault.database().read(|cn|{
        let facts=cn.prepare("SELECT id,fact_json,fact_sha256 FROM research_facts ORDER BY id")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?)))?.collect::<Result<Vec<_>,_>>()?;
        let sources=cn.prepare("SELECT id,raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files ORDER BY id")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?,row.get::<_,Vec<u8>>(3)?,row.get::<_,String>(4)?)))?.collect::<Result<Vec<_>,_>>()?;
        let rule:(Vec<u8>,String)=cn.query_row("SELECT body,sha256 FROM archive_mapping_templates",[],|row|Ok((row.get(0)?,row.get(1)?)))?;Ok((facts,sources,rule))
    }).unwrap();
    let private="synthetic-private-independent-C:/private/token-account";
    let mut damaged:serde_json::Value=serde_json::from_slice(&retained.2.0).unwrap();
    damaged["rule"]["saved_ms"]=serde_json::json!(private);
    damaged["rule"]["id"]=serde_json::json!("e".repeat(64));damaged["rule"]["version"]=serde_json::json!("synthetic-damaged-v2");
    let body=serde_json::to_vec(&damaged).unwrap();let hash=bytes_hash(&body);
    vault.database().write(|tx|{tx.execute("INSERT INTO archive_mapping_templates(id,owner,source_id,version,body,sha256) VALUES(?1,?2,?3,?4,?5,?6)",("e".repeat(64),&p.user_id,"synthetic-independent","synthetic-damaged-v2",&body,&hash))?;Ok(())}).unwrap();drop(vault);
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let mut errors=vec![];
    for request in [list.clone(),reuse.clone(),save.clone(),serde_json::json!({"action":"research_view","selection":{"catalog":scope.catalog,"entity":scope.entity,"thesis_id":"","branch":""}})] {
        let error=send(r,&p,serde_json::from_value(request.clone()).unwrap()).expect_err("damaged independent template must reject");errors.push((request,error));
    }
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let after=vault.database().read(|cn|{
        let facts=cn.prepare("SELECT id,fact_json,fact_sha256 FROM research_facts ORDER BY id")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?)))?.collect::<Result<Vec<_>,_>>()?;
        let sources=cn.prepare("SELECT id,raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files ORDER BY id")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?,row.get::<_,Vec<u8>>(3)?,row.get::<_,String>(4)?)))?.collect::<Result<Vec<_>,_>>()?;
        let rule:(Vec<u8>,String)=cn.query_row("SELECT body,sha256 FROM archive_mapping_templates WHERE version='v1'",[],|row|Ok((row.get(0)?,row.get(1)?)))?;
        let bad:(Vec<u8>,String)=cn.query_row("SELECT body,sha256 FROM archive_mapping_templates WHERE version='synthetic-damaged-v2'",[],|row|Ok((row.get(0)?,row.get(1)?)))?;Ok((facts,sources,rule,bad))
    }).unwrap();assert_eq!((after.0,after.1,after.2),retained);assert_eq!(after.3,(body,hash));drop(vault);
    for (_,error) in &errors {assert!(!error.contains(private),"public independent template echoed private value: {error}");assert!(error.starts_with("历史记录格式无效：第"));}
    if std::env::var("NF_G16_TEMPLATE_WIRE").as_deref()==Ok("1"){println!("G16_TEMPLATE_FEEDBACK={}",serde_json::json!({"errors":errors,"normalList":normal_list,"listRequest":list,"reuseRequest":reuse,"saveRequest":save,"scope":scope,"original":instance,"template":template}));}
}
