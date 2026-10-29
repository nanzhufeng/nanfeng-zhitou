#[test]
fn archive_mapping_templates_authenticated_retry_reopen_and_instance_binding() {
    use nanfeng_core::archive_trade_table as table;
    let (_temp,state,p,scope)=setup();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    let document=b"R1 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z sample 25".to_vec();
    let o=OriginalReport{id:"9".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic rule seed".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:true}).unwrap();
    let t=table::Template{source_id:"本人机构A".into(),institution:"本人映射".into(),version:"v1".into(),columns:table::FIELDS.map(str::to_owned).to_vec(),lines:vec![1],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]};
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:o.id.clone(),template:t.clone(),corrections:vec![]}).unwrap();
    let seed=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(seed.rows[0].issues.is_empty());
    let operation=serde_json::json!({"action":"archive_mapping_template_save","original_id":o.id,"template":t,"corrections":[],"expected_preview":seed.fingerprint});
    for (key,lease) in [("foreign".into(),r.access_id.clone()),(p.key(),"expired".into())] {
        assert!(r.act(Request::Finance{key,access_id:lease,operation:Box::new(serde_json::from_value(operation.clone()).unwrap())}).is_err());
    }
    send(r,&p,serde_json::from_value(operation.clone()).unwrap()).unwrap();let rule=r.finance_result.as_ref().unwrap().archive_mapping_template.clone().unwrap();
    send(r,&p,serde_json::from_value(operation.clone()).unwrap()).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().archive_mapping_template.as_ref(),Some(&rule));
    assert_eq!(rule.owner,p.user_id);assert_eq!(rule.seed_preview_fingerprint,seed.fingerprint);
    let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    send(r,&p,serde_json::from_value(serde_json::json!({"action":"archive_mapping_templates"})).unwrap()).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().archive_mapping_templates.as_ref().unwrap(),&vec![rule.clone()]);
    let document=b"header\nR9 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z new 25".to_vec();
    let other=OriginalReport{id:"a".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic independent instance".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(other.clone())),authorized:true}).unwrap();
    let mut reused=t;reused.lines=vec![2];
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:other.id.clone(),template:reused.clone(),corrections:vec![]}).unwrap();let instance=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert_ne!(instance.fingerprint,seed.fingerprint);assert_eq!(instance.rows[0].cells[0].raw,"R9");
    let c=table::Confirmation{original_id:other.id.clone(),original_sha256:other.document_sha256.clone(),scope:scope.clone(),template:reused,corrections:vec![],expected_preview:instance.fingerprint.clone(),checked:table::FIELDS.map(|f|format!("2:{f}")).to_vec()};
    let mut bad=c.clone();bad.checked.pop();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:bad}).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert_eq!(file.archive_mapping_template,Some(rule.clone()));
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:c}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    if let Ok(path)=std::env::var("NANFENG_MAPPING_TEMPLATE_SNAPSHOT") {std::fs::write(path,serde_json::to_vec(&serde_json::json!({"scope":scope,"rule":rule,"seed":o,"original":other,"preview":instance,"file":file})).unwrap()).unwrap();}
    r.finance=None;r.lock();assert!(send(r,&p,serde_json::from_value(operation).unwrap()).is_err());
}
