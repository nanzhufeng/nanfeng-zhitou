#[test]
fn archive_trade_table_native_authenticated_exact_receipt_reopen_and_serialized_snapshot() {
    archive_trade_table_native_case(false);
}
#[test]
fn archive_trade_table_native_multiline_authenticated_exact_receipt_reopen_and_snapshot() {
    archive_trade_table_native_case(true);
}
fn archive_trade_table_native_case(multiline:bool) {
    use nanfeng_core::archive_trade_table as table;
    let (_temp,state,p,scope)=setup();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    let s=r.finance.as_mut().unwrap().securities().unwrap().into_iter().find(|s|s.instrument==scope.entity).unwrap();
    let row=format!("R1 {} {} {} buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文交易 25",s.symbol,s.venue,s.currency);
    let text=if multiline{format!("本人表头😀\r\n{}\r\n{}",row.replace(" 中文交易 ","\r\n中文\r\n😀交易 "),row.replace("R1","R2").replace(" 中文交易 ","\r\n中文\r\n卖出 "))}else{format!("本人表头\n{row}")};let document=text.as_bytes().to_vec();
    let o=OriginalReport {id:"8".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("本人合成Native成交文字表".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(r,&p,crate::ledger::Request::ResearchSave {fact:Box::new(ResearchFact::Original(o.clone())),authorized:true}).unwrap();
    let mut template=table::Template {source_id:"本人声明来源-账户A".into(),institution:"本人列模板，非官方".into(),version:"v1".into(),columns:table::FIELDS.map(str::to_owned).to_vec(),lines:vec![2],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]};let mut reviewed_corrections=vec![];
    if multiline {template.lines=vec![2,5];template.row_ranges=vec![table::RowRange{line:2,end_line:4},table::RowRange{line:5,end_line:7}];let mut at="本人表头😀\r\n".len();for (line,description,reference) in [(2,"中文\r\n😀交易","R1"),(5,"中文\r\n卖出","R2")] {let record=row.replace("R1",reference);let chunks=record.split_whitespace().take(11).chain([description,"25"]);for (field,raw) in table::FIELDS.iter().zip(chunks){let start=text[at..].find(raw).unwrap()+at;template.spans.push(table::FieldSpan{line,field:(*field).into(),byte_start:start as u64,byte_end:(start+raw.len()) as u64});at=start+raw.len();}reviewed_corrections.push(table::Correction{line,field:"description".into(),value:description.replace("\r\n",""),reason:"依据合成原件确认同一描述的排版换行".into()});}}
    let raw_operation=serde_json::json!({"action":"archive_trade_table_preview","original_id":o.id,"template":template,"corrections":[]});send(r,&p,serde_json::from_value(raw_operation).unwrap()).unwrap();let raw_preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();if multiline{assert!(raw_preview.rows.iter().all(|r|!r.issues.is_empty()));assert_eq!(raw_preview.rows[0].cells[11].raw,"中文\r\n😀交易");}
    let operation=serde_json::json!({"action":"archive_trade_table_preview","original_id":o.id,"template":template,"corrections":reviewed_corrections});
    send(r,&p,serde_json::from_value(operation.clone()).unwrap()).unwrap();let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();
    assert_eq!(preview.original_sha256,o.document_sha256);assert!(preview.rows[0].issues.is_empty());
    let c=table::Confirmation {original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:scope.clone(),template:template.clone(),corrections:reviewed_corrections,expected_preview:preview.fingerprint.clone(),checked:template.lines.iter().flat_map(|line|table::FIELDS.map(|field|format!("{line}:{field}"))).collect()};
    if multiline{let mut wrong=c.clone();wrong.template.row_ranges[0].end_line=3;assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:wrong}).is_err());}
    let corrections=vec![table::Correction {line:2,field:"trade_utc".into(),value:"2026-10-01T00:00:00.000900Z".into(),reason:"隔离回执精度边界测试".into()},table::Correction {line:2,field:"settlement_utc".into(),value:"2026-10-01T00:00:00.000100Z".into(),reason:"隔离回执逆序测试".into()}];
    send(r,&p,serde_json::from_value(serde_json::json!({"action":"archive_trade_table_preview","original_id":o.id,"template":template,"corrections":corrections})).unwrap()).unwrap();let invalid=r.finance_result.as_ref().unwrap().archive_trade_table_preview.as_ref().unwrap();assert!(invalid.rows[0].issues.iter().any(|i|i.contains("毫秒")));let mut invalid_confirmation=c.clone();invalid_confirmation.corrections=corrections;invalid_confirmation.expected_preview=invalid.fingerprint.clone();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:invalid_confirmation}).is_err());
    let mut bad=c.clone();bad.checked.pop();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:bad}).is_err());
    let mut bad=c.clone();bad.scope.owner="f".repeat(32);assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:bad}).is_err());
    let mut bad=c.clone();bad.scope.entity="e".repeat(32);assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:bad}).is_err());
    for (key,lease) in [("foreign-identity".to_string(),r.access_id.clone()),(p.key(),"stale-lease".into())] {
        assert!(r.act(Request::Finance {key,access_id:lease,operation:Box::new(serde_json::from_value(operation.clone()).unwrap())}).is_err());
    }
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt {confirmation:c.clone()}).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().archive_trade_table_absent,Some(true));assert!(r.finance_result.as_ref().unwrap().file.is_none());
    let confirm=serde_json::json!({"action":"archive_trade_table_confirm","confirmation":c});
    send(r,&p,serde_json::from_value(confirm.clone()).unwrap()).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();
    let audit=file.archive_table_confirmation.as_ref().unwrap();assert_eq!(audit.confirmed_by,p.user_id);assert_eq!(audit.preview_fingerprint,preview.fingerprint);assert!(audit.confirmed_ms>0);
    assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    send(r,&p,serde_json::from_value(confirm).unwrap()).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().file.as_ref().unwrap().id,file.id);
    let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt {confirmation:c.clone()}).unwrap();let result=r.finance_result.as_ref().unwrap();assert_eq!(result.archive_trade_table_absent,Some(false));assert_eq!(serde_json::to_value(result.file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());assert_eq!(result.archive_trade_table_preview.as_ref(),Some(&preview));
    if let Ok(path)=std::env::var(if multiline{"NANFENG_ARCHIVE_TABLE_MULTILINE_SNAPSHOT"}else{"NANFENG_ARCHIVE_TABLE_NATIVE_SNAPSHOT"}) {
        std::fs::write(path,serde_json::to_vec(&serde_json::json!({"original":o,"scope":scope,"raw_preview":raw_preview,"preview":preview,"file":file,"receipt":result,"confirmation":c})).unwrap()).unwrap();
    }
    println!("ARCHIVE_TABLE_NATIVE authenticated serialized preview/confirm/receipt exact encrypted-reopen=true financial-commit=false");
}
