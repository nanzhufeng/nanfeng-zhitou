#[test]
#[ignore = "Requires retained blank PNG and ordinary Windows worker; isolated source-only acceptance"]
fn archive_trade_table_actual_zero_text_image_source_restore() {
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let raw=std::fs::read(dir.join("g11-orientation-blank.png")).unwrap();
    use nanfeng_core::archive_trade_table as table;
    let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let extraction=crate::research_image_crop::execute_plain(&exe,&raw,"zh-Hans-CN",None).expect("ordinary worker must freeze a successful zero-line completion");
    assert!(valid_image_empty(&raw,&extraction,false));assert!(!valid_image_ocr(&raw,&extraction,false));
    assert!(extraction.image_ocr.as_ref().unwrap().processing.is_none());
    let transformed=crate::research_image_crop::execute_plain(&exe,&raw,"zh-Hans-CN",Some(&ImageProcessingOptions{rotation_quarters:1,scale_divisor:2})).unwrap();
    assert!(valid_image_empty(&raw,&transformed,false));let processed=transformed.image_ocr.as_ref().unwrap().processing.as_ref().unwrap();assert_eq!((processed.rotation_quarters,processed.scale_divisor),(1,2));
    let outcome=crate::pdf_process::run_image_archive(&exe,b"malformed request").unwrap();assert_ne!(outcome.exit_code,0);assert!(!outcome.timed_out);assert!(outcome.stdout.is_empty());
    let (_temp,state,p,scope)=setup();
    let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extraction.clone())).unwrap();
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token}).unwrap();
    let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.image_ocr.as_mut().unwrap().reviewed=true;
    let original=OriginalReport{id:"6".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("保留合成空原图；本人声明，非OCR或机构成交证明".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed)};
    for branch in 0..9{
        let mut bad=original.clone();let x=bad.archive_extraction.as_mut().unwrap();
        match branch{0=>x.parser_version=IMAGE_OCR_VERSION.into(),1=>x.text="伪造".into(),2=>x.text_sha256="f".repeat(64),3=>x.paragraphs.push(ArchiveParagraph{number:1,byte_start:0,byte_end:0}),4=>x.image_ocr.as_mut().unwrap().width+=1,5=>x.image_ocr.as_mut().unwrap().reviewed=false,6=>x.image_ocr.as_mut().unwrap().words.push(ArchiveOcrWord{line:1,text:"伪造".into(),bounds:[1,1,2,2]}),7=>x.image_ocr.as_mut().unwrap().language="unknown".into(),_=>x.pages.push(ArchiveParagraph{number:1,byte_start:0,byte_end:0})}
        assert!(!valid_import_original(&bad),"reject malformed empty metadata branch {branch}");
        assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(bad)),authorized:true}).is_err());
    }
    send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let mut template:table::Template=serde_json::from_value(serde_json::json!({"source_id":"manual-zero-image","institution":"本人声明，非OCR或机构结果","version":"empty-image-v1","columns":table::FIELDS,"lines":[1],"missing_fields":table::FIELDS.map(|field|serde_json::json!({"line":1,"field":field}))})).unwrap();
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();
    let initial=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(table::csv(&initial).is_err());
    let values=["EMPTY-IMAGE-1","AAPL","XNAS","USD","buy","2","12.5","0.1","0","2026-10-01T00:00:00Z","2026-10-02T00:00:00Z","本人合成声明","25"];
    template.manual_evidence=table::FIELDS.into_iter().zip(values).map(|(field,value)|table::ManualEvidence{line:1,field:field.into(),original_sha256:original.document_sha256.clone(),page:None,original_bounds:[10,10,40,30],value:value.into(),reason:"隔离模拟本人在可见原图区域声明；白图无成交字形，不冒原件文字或机构证明".into()}).collect();
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows[0].issues.is_empty(),"{:?}",preview.rows[0].issues);
    assert_eq!(preview.rows[0].cells.iter().map(|c|c.value.as_str()).collect::<Vec<_>>(),values);
    for c in &preview.rows[0].cells{assert!(c.raw.is_empty());assert_eq!((c.byte_start,c.byte_end,c.page),(None,None,None));assert!(c.regions.is_empty());}
    for branch in 0..7{let mut bad=template.clone();match branch{0=>bad.manual_evidence[0].page=Some(1),1=>bad.manual_evidence[0].original_bounds[2]=u32::MAX,2=>bad.manual_evidence[0].original_sha256="f".repeat(64),3=>bad.manual_evidence[0].reason.clear(),4=>bad.lines=vec![2],5=>{bad.missing_fields.pop();},_=>bad.row_ranges=vec![table::RowRange{line:1,end_line:1}]};assert!(table::preview(&original,&bad,&[]).is_err());}
    let confirmation=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template,corrections:vec![],expected_preview:preview.fingerprint.clone(),checked:table::FIELDS.map(|f|format!("1:{f}")).to_vec()};
    let mut bad=confirmation.clone();bad.checked.pop();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:bad}).is_err());
    let mut bad=confirmation.clone();bad.template.manual_evidence[0].reason.push('改');assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:bad}).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    let backups=_temp.path().join("zero-image-backups");std::fs::create_dir(&backups).unwrap();let finance=r.finance.as_mut().unwrap();let backup=finance.backup_finance(&backups).unwrap();let material=finance.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
    let root=_temp.path().join("zero-image-independent");let keys=Arc::new(Keys::default());let(pending,recovery)=nanfeng_storage::financial_recovery::prepare(&root,&grant,&package,&material,100).unwrap();let(mut restored,workspace)=pending.confirm(&recovery.token,&grant,keys.clone(),101).unwrap();
    assert_eq!(restored.archive_table_original(&original.id).unwrap(),original);assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());drop(restored);
    let mut restored=nanfeng_storage::financial_recovery::open(&root,&workspace.id,&grant,keys,102).unwrap();assert_eq!(restored.archive_table_original(&original.id).unwrap(),original);assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());drop(restored);
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:confirmation.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_EMPTY_IMAGE_SNAPSHOT").unwrap(),serde_json::to_vec(&serde_json::json!({"original":original,"scope":scope,"raw_preview":initial,"preview":preview,"file":file,"confirmation":confirmation,"receipt":r.finance_result})).unwrap()).unwrap();
    println!("ZERO_IMAGE: retained original, actual bounded ordinary worker, explicit successful zero lines, 13 literal declarations, no OCR raw/span/words, exact source retry/reopen/independent empty Keys restore; not financial or real-source acceptance");
}

#[test]
#[ignore = "Requires retained frozen positive PNG snapshot and ordinary worker"]
fn archive_image_plain_worker_preserves_frozen_positive_snapshot() {
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let legacy:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-rectification-compat-old-image-snapshots.json")).unwrap()).unwrap();
    let mut expected:ArchiveExtraction=serde_json::from_value(legacy[0]["reviewed"]["image_ocr"]["orientation"]["trials"][0]["extraction"].clone()).unwrap();
    let raw=std::fs::read(dir.join("g11-transform-r0.png")).unwrap();
    let options=expected.image_ocr.as_ref().unwrap().processing.as_ref().map(|p|ImageProcessingOptions{rotation_quarters:p.rotation_quarters,scale_divisor:p.scale_divisor});
    let actual=crate::research_image_crop::execute_plain(&exe,&raw,&expected.image_ocr.as_ref().unwrap().language,options.as_ref()).unwrap();
    expected.image_ocr.as_mut().unwrap().candidate_id=actual.image_ocr.as_ref().unwrap().candidate_id.clone();expected.image_ocr.as_mut().unwrap().reviewed=false;
    assert_eq!(actual,expected,"positive parser/text/hash/UTF8/words/geometry remain the frozen historical literal snapshot");
    assert!(valid_image_ocr(&raw,&actual,false));assert!(!valid_image_empty(&raw,&actual,false));
}
