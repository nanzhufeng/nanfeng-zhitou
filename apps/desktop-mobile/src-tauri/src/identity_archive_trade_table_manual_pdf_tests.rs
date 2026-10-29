#[test]
#[ignore = "Requires visible empty-page PDF fixture and current ordinary EXE; disposable source-only acceptance"]
fn archive_trade_table_actual_empty_pdf_manual_last_page_exact_source_restore() {
    let snapshots = [
        manual_empty_pdf_case("g11-manual-empty-pages.pdf", "\n", 2, 2, 2),
        manual_empty_pdf_case("g11-manual-single-empty.pdf", "", 1, 1, 1),
        manual_empty_pdf_case("g11-manual-cover-empty.pdf", "Cover only\n", 2, 2, 2),
    ];
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_MANUAL_PDF_SNAPSHOT").unwrap(),serde_json::to_vec(&snapshots).unwrap()).unwrap();
}
fn manual_empty_pdf_case(name:&str, expected_text:&str, page_count:usize, target_page:u32, target_line:u32)->serde_json::Value {
    use nanfeng_core::archive_trade_table as table;
    let dir = std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe = std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let raw = std::fs::read(dir.join(name)).unwrap();
    let processing = ImageProcessingOptions { rotation_quarters: 0, scale_divisor: 1 };
    let result = crate::research_pdf_scan::execute_specs(exe.parent().unwrap(), &exe, &raw, "zh-Hans-CN", processing.clone(), false, None, false, None).unwrap();
    let extracted = crate::research_pdf_scan::freeze(result, "zh-Hans-CN".into(), processing).unwrap();
    assert_eq!(extracted.text, expected_text, "keep exact original frozen text and page separator");
    assert_eq!(extracted.pdf_scan.as_ref().unwrap().pages.len(), page_count);
    for page in &extracted.pdf_scan.as_ref().unwrap().pages {
        if page.kind=="text_layer" {assert_eq!(page.number,1);continue}
        assert_eq!(page.kind, "ocr_complete_empty");
        assert!(page.extraction.is_none());
        assert!(!page.render_png.is_empty());
        assert_eq!((page.render_width, page.render_height), (200, 160));
    }
    let (_temp, state, p, scope) = setup();
    let token = research_image::run(&state, p.key(), "old-entry".into(), scope.clone(), raw.clone(), "zh-Hans-CN".into(), |_,_| Ok(extracted.clone())).unwrap();
    let mut guard = state.lock().unwrap(); let r = guard.as_mut().unwrap();
    send(r, &p, crate::ledger::Request::ResearchImageRead { scope: scope.clone(), candidate_id: token }).unwrap();
    let mut reviewed = r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
    reviewed.pdf_scan.as_mut().unwrap().reviewed = true;
    let original = OriginalReport { id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("合成空扫描PDF；本人声明值，非机构成交证明".into()), published_ms: 1, collected_ms: 2, document_sha256: bytes_hash(&raw), document: raw, archive_extraction: Some(reviewed) };
    send(r, &p, crate::ledger::Request::ResearchSave { fact: Box::new(ResearchFact::Original(original.clone())), authorized: true }).unwrap();
    let mut template: table::Template = serde_json::from_value(serde_json::json!({"source_id":"manual-empty-pdf","institution":"本人声明，非OCR或机构结果","version":"empty-page-v1","columns":table::FIELDS,"lines":[target_line],"missing_fields":table::FIELDS.map(|field|serde_json::json!({"line":target_line,"field":field}))})).unwrap();
    let initial = table::preview(&original, &template, &[]).expect("visible final empty page must be expressible without fake text or spans");
    assert_eq!(initial.rows[0].cells.len(), 13); assert!(table::csv(&initial).is_err());
    let values = ["EMPTY-1","AAPL","XNAS","USD","buy","2","12.5","0.1","0","2026-10-01T00:00:00Z","2026-10-02T00:00:00Z","personal declaration","25"];
    template.manual_evidence = table::FIELDS.iter().zip(values).map(|(field,value)|table::ManualEvidence { line:target_line, field:(*field).into(), original_sha256:original.document_sha256.clone(), page:Some(target_page), original_bounds:[10,10,40,30], value:value.into(), reason:"隔离模拟本人在真页可见区域声明；空扫描无OCR，不声称原件包含成交文字".into() }).collect();
    send(r, &p, crate::ledger::Request::ArchiveTradeTablePreview { original_id:original.id.clone(), template:template.clone(), corrections:vec![] }).unwrap();
    let preview = r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();
    assert!(preview.rows[0].issues.is_empty(), "{:?}", preview.rows[0].issues);
    for cell in &preview.rows[0].cells { assert!(cell.raw.is_empty()); assert_eq!(cell.byte_start,None); assert_eq!(cell.byte_end,None); assert!(cell.regions.is_empty()); assert_eq!(cell.page,Some(target_page)); }
    for branch in 0..6 {
        let mut bad=template.clone();
        match branch { 0=>bad.manual_evidence[0].page=Some(if target_page==1{2}else{1}), 1=>bad.manual_evidence[0].page=Some(3), 2=>bad.manual_evidence[0].original_bounds[2]=201, 3=>bad.manual_evidence[0].original_sha256="f".repeat(64), 4=>bad.manual_evidence[0].reason.clear(), _=>bad.lines=vec![target_line+1] }
        assert!(table::preview(&original,&bad,&[]).is_err(),"wrong true-page/hash/bounds/reason/line must fail: {branch}");
    }
    if expected_text.contains("Cover") {
        let mut swallowed=template.clone();swallowed.lines=vec![1];for m in &mut swallowed.missing_fields{m.line=1}for m in &mut swallowed.manual_evidence{m.line=1;m.page=Some(1)}
        assert!(table::preview(&original,&swallowed,&[]).is_err(),"all-missing cannot swallow real cover text");
    }
    let confirmation=table::Confirmation { original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template,corrections:vec![],expected_preview:preview.fingerprint.clone(),checked:table::FIELDS.map(|field|format!("{target_line}:{field}")).to_vec() };
    let mut unchecked=confirmation.clone();unchecked.checked.pop();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:unchecked}).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();
    let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();
    assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();
    assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    let backups=_temp.path().join("empty-pdf-backups");std::fs::create_dir(&backups).unwrap();
    let finance=r.finance.as_mut().unwrap();let backup=finance.backup_finance(&backups).unwrap();let material=finance.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();
    let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
    let recovery_root=_temp.path().join("empty-pdf-independent-restore");let independent_keys=Arc::new(Keys::default());
    let (pending,recovery_preview)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&material,100).unwrap();
    let (mut restored,workspace)=pending.confirm(&recovery_preview.token,&grant,independent_keys.clone(),101).unwrap();
    assert_eq!(restored.archive_table_original(&original.id).unwrap(),original);
    assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());drop(restored);
    let mut restored=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,independent_keys,102).unwrap();
    assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());drop(restored);
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:confirmation.clone()}).unwrap();
    assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    assert_eq!(r.finance.as_mut().unwrap().archive_table_original(&original.id).unwrap(),original);
    println!("EMPTY_PDF_MANUAL {name}: actual rendered/OCR-complete-empty page {target_page}; 13 absent raw/span/word fields; source-only exact retry/reopen/independent-keys restore");
    serde_json::json!({"original":original,"scope":scope,"raw_preview":initial,"preview":preview,"file":file,"confirmation":confirmation,"receipt":r.finance_result})
}
