// Preserve the normal source/rule/confirmation and insert only a fresh damaged
// derived source. Public finance reads must reject it without copying its value.
fn native_archive_policy_privacy(kind:&str) {
    use crate::ledger::Request as F;
    use nanfeng_core::archive_trade_table as table;
    let (_temp,state,p,scope)=setup();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    let document=b"R1 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z synthetic 25".to_vec();
    let original=OriginalReport{id:"9".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic archive privacy source".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(r,&p,F::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let template=table::Template{source_id:"synthetic-archive".into(),institution:"本人合成声明".into(),version:"v1".into(),columns:table::FIELDS.map(str::to_owned).to_vec(),lines:vec![1],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]};
    send(r,&p,F::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows[0].issues.is_empty());
    send(r,&p,serde_json::from_value(serde_json::json!({"action":"archive_mapping_template_save","original_id":original.id,"template":template,"corrections":[],"expected_preview":preview.fingerprint})).unwrap()).unwrap();
    let rule=r.finance_result.as_ref().unwrap().archive_mapping_template.clone().unwrap();
    let confirmation=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template,corrections:vec![],expected_preview:preview.fingerprint.clone(),checked:table::FIELDS.map(|f|format!("1:{f}")).to_vec()};
    send(r,&p,F::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();
    let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert_eq!(file.archive_mapping_template,Some(rule));
    send(r,&p,F::ArchiveTradeTableReceipt{confirmation:confirmation.clone()}).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().file.as_ref().unwrap().id,file.id);
    let grant=r.cache.offline(&p.key()).unwrap();drop(r.finance.take());
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    send(r,&p,F::FileSource{file_id:file.id.clone()}).unwrap();
    let normal=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send(r,&p,F::FileReceipt{file_id:file.id.clone()}).unwrap();
    let normal_receipt=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let root=r.finance_root.join(p.key());drop(r.finance.take());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let read_source=|v:&mut nanfeng_storage::managed::ManagedVault<Keys>,id:&str|->(Vec<u8>,String,Vec<u8>,String){v.database().read(|cn|cn.query_row("SELECT raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files WHERE id=?1",[id],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))).unwrap()};
    let saved=read_source(&mut vault,&file.id);
    let history=vault.database().read(|cn|{
        let fact:(Vec<u8>,String)=cn.query_row("SELECT fact_json,fact_sha256 FROM research_facts WHERE id=?1",[&original.id],|row|Ok((row.get(0)?,row.get(1)?)))?;
        let rule:(Vec<u8>,String)=cn.query_row("SELECT body,sha256 FROM archive_mapping_templates",[],|row|Ok((row.get(0)?,row.get(1)?)))?;Ok((fact,rule))
    }).unwrap();
    let private="synthetic-private-archive-C:/private/token-account";
    let mut damaged:serde_json::Value=serde_json::from_slice(&saved.2).unwrap();
    match kind{
        "confirmation"=>damaged["policy"]["archive_trade_table"]["template"]["lines"]=serde_json::json!(private),
        "rule"=>damaged["policy"]["archive_mapping_template"]["columns"]=serde_json::json!(private),
        "audit"=>damaged["policy"]["archive_table_confirmation"]["confirmed_ms"]=serde_json::json!(private),
        _=>unreachable!(),
    }
    let bad_id="eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";let bad=serde_json::to_vec(&damaged).unwrap();let bad_hash=bytes_hash(&bad);
    vault.database().write(|tx|{tx.execute("INSERT INTO financial_source_files VALUES(?1,?2,?3,?4,?5,?6,?7)",(bad_id,&p.user_id,"synthetic-damaged-derived-table",&saved.0,&saved.1,&bad,&bad_hash))?;Ok(())}).unwrap();drop(vault);
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let request=serde_json::json!({"action":"file_source","file_id":bad_id});
    let error=send(r,&p,serde_json::from_value(request.clone()).unwrap()).expect_err("damaged derived history must fail");
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    assert_eq!(read_source(&mut vault,&file.id),saved,"normal source/confirmation/hash changed");
    assert_eq!(read_source(&mut vault,bad_id),(saved.0.clone(),saved.1.clone(),bad,bad_hash),"damaged history changed");
    let retained=vault.database().read(|cn|{
        let fact:(Vec<u8>,String)=cn.query_row("SELECT fact_json,fact_sha256 FROM research_facts WHERE id=?1",[&original.id],|row|Ok((row.get(0)?,row.get(1)?)))?;
        let rule:(Vec<u8>,String)=cn.query_row("SELECT body,sha256 FROM archive_mapping_templates",[],|row|Ok((row.get(0)?,row.get(1)?)))?;Ok((fact,rule))
    }).unwrap();assert_eq!(retained,history,"original research and saved rule changed");drop(vault);
    assert!(!error.contains(private),"public {kind} echoed private value: {error}");
    assert_eq!(error,"历史记录字段格式无效；请核对资料库完整性，原记录未修改。","Value has no original line/column");
    if std::env::var("NF_G16_ARCHIVE_WIRE").as_deref()==Ok("1"){println!("G16_ARCHIVE_FEEDBACK={}",serde_json::json!({"kind":kind,"error":error,"normal":normal,"normalReceipt":normal_receipt,"request":request,"fileId":file.id,"original":original,"confirmation":confirmation}));}
}
#[test]fn native_archive_confirmation_policy_privacy(){native_archive_policy_privacy("confirmation")}
#[test]fn native_archive_rule_policy_privacy(){native_archive_policy_privacy("rule")}
#[test]fn native_archive_audit_policy_privacy(){native_archive_policy_privacy("audit")}
