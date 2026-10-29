#[test]
#[ignore = "Requires independent four-page PDF with headers and current ordinary EXE"]
fn archive_trade_table_actual_omitted_headers_source_audit_restore() {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let legacy:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-crosspage-final-snapshot.json")).unwrap()).unwrap();
    let legacy_original:OriginalReport=serde_json::from_value(legacy["original"].clone()).unwrap();let legacy_confirmation:table::Confirmation=serde_json::from_value(legacy["confirmation"].clone()).unwrap();
    let legacy_preview=table::preview(&legacy_original,&legacy_confirmation.template,&legacy_confirmation.corrections).unwrap();
    assert_eq!(legacy_preview.fingerprint,legacy["preview"]["fingerprint"]);assert_eq!(serde_json::to_value(table::confirmed(&legacy_original,&legacy_confirmation).unwrap()).unwrap(),legacy["preview"],"frozen legacy preview and confirmation remain byte-shape compatible");
    let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-omitted-gold.json")).unwrap()).unwrap();
    let raw=std::fs::read(dir.join("g11-omitted.pdf")).unwrap();assert_eq!(bytes_hash(&raw),gold["sha256"]);
    let processing=ImageProcessingOptions {rotation_quarters:0,scale_divisor:1};
    let result=crate::research_pdf_scan::execute_specs(exe.parent().unwrap(),&exe,&raw,"zh-Hans-CN",processing.clone(),false,None,false,None).unwrap();
    let extracted=crate::research_pdf_scan::freeze(result,"zh-Hans-CN".into(),processing).unwrap();assert_eq!(extracted.pages.len(),4);
    let (_temp,state,p,scope)=setup();let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead {scope:scope.clone(),candidate_id:token}).unwrap();
    let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.pdf_scan.as_mut().unwrap().reviewed=true;
    let original=OriginalReport {id:"8".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("independent synthetic PDF with preserved headers; not institution accuracy".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed)};
    send(r,&p,crate::ledger::Request::ResearchSave {fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let mut template:table::Template=serde_json::from_value(serde_json::json!({"source_id":"synthetic-omitted","institution":"本人非连续字段测试","version":"v1","columns":table::FIELDS,"lines":[1]})).unwrap();
    let text=&extracted.text;
    for record in 0..2 {
        let mut line=0;let mut end_line=0;
        for part in 0..2 {
            let page=&extracted.pages[record*2+part];let body=&text[page.byte_start as usize..page.byte_end as usize];let mut cursor=0;
            if part==1 {let header=gold["headers"][record].as_str().unwrap();let a=body.find(header).expect("actual frozen PDF header must match literal gold");assert!(body[..a].trim().is_empty());let b=a+header.len();
                template.omitted_text.push(table::OmittedText{line,byte_start:u64::from(page.byte_start)+a as u64,byte_end:u64::from(page.byte_start)+b as u64,raw:header.into(),page:Some(page.number),reason:"本人核对：这是页头，非当前成交字段".into()});cursor=b;
            }
            let mut cells=vec![];for value in body[cursor..].split_whitespace(){let a=cursor+body[cursor..].find(value).unwrap();let b=a+value.len();cells.push((page.byte_start as usize+a,page.byte_start as usize+b));cursor=b;}
            assert_eq!(cells.len(),if part==0{6}else{7});
            if part==0 {line=(text[..cells[0].0].bytes().filter(|b|*b==b'\n').count()+1) as u32;template.lines.push(line);}
            for (i,(a,b)) in cells.into_iter().enumerate(){let field=if part==0{i}else{i+6};assert_eq!(&text[a..b],gold["records"][record][field].as_str().unwrap(),"actual field must match independent literal gold");template.spans.push(table::FieldSpan{line,field:table::FIELDS[field].into(),byte_start:a as u64,byte_end:b as u64});end_line=(text[..b].bytes().filter(|b|*b==b'\n').count()+1) as u32;}
        }
        template.row_ranges.push(table::RowRange{line,end_line});
    }
    template.lines.remove(0);
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview {original_id:original.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows.iter().all(|v|v.issues.is_empty()));assert_eq!(preview.template.omitted_text.len(),2);
    for (record,row) in preview.rows.iter().enumerate(){for (i,cell) in row.cells.iter().enumerate(){assert_eq!(cell.value,gold["records"][record][i]);assert_eq!(cell.page,Some((record*2+if i<6{1}else{2}) as u32));assert!(cell.regions.is_empty());}}
    let mut confirmation=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template:template.clone(),corrections:vec![],expected_preview:preview.fingerprint.clone(),checked:preview.rows.iter().flat_map(|row|table::FIELDS.map(|field|format!("{}:{field}",row.line))).collect()};
    assert!(table::confirmed(&original,&confirmation).is_err(),"all fields alone cannot authorize omissions");
    confirmation.checked.extend(template.omitted_text.iter().map(|v|format!("{}:omitted:{}:{}",v.line,v.byte_start,v.byte_end)));
    for mutation in 0..6 {let mut bad=template.clone();match mutation{0=>bad.omitted_text.clear(),1=>bad.omitted_text[0].page=Some(1),2=>bad.omitted_text[0].raw="fabricated".into(),3=>bad.omitted_text[0].reason=" ".into(),4=>bad.spans[5].byte_end=bad.spans[6].byte_end,_=>bad.omitted_text[0].byte_end=bad.omitted_text[1].byte_end};assert!(table::preview(&original,&bad,&[]).is_err(),"direct preview rejects unsafe omission {mutation}");}
    let mut bad=confirmation.clone();bad.template.omitted_text[0].reason="changed reason".into();assert!(table::confirmed(&original,&bad).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:confirmation.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();
    assert_eq!(serde_json::to_value(file.archive_table.as_ref().unwrap()).unwrap(),serde_json::to_value(&preview).unwrap());assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt {confirmation:confirmation.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    let finance=r.finance.as_mut().unwrap();let backups=_temp.path().join("omitted-backups");std::fs::create_dir(&backups).unwrap();let backup=finance.backup_finance(&backups).unwrap();let material=finance.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
    let root=_temp.path().join("omitted-independent-restore");let keys=Arc::new(Keys::default());assert!(keys.0.lock().unwrap().is_empty());
    let (pending,recovery)=nanfeng_storage::financial_recovery::prepare(&root,&grant,&package,&material,100).unwrap();let (mut restored,workspace)=pending.confirm(&recovery.token,&grant,keys.clone(),101).unwrap();
    assert_eq!(restored.archive_table_original(&original.id).unwrap(),original);assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());drop(restored);
    let mut reopened=nanfeng_storage::financial_recovery::open(&root,&workspace.id,&grant,keys,102).unwrap();assert_eq!(serde_json::to_value(reopened.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    assert!(reopened.archive_table_receipt(&bad).is_err(),"changed reason cannot read old source receipt");
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_OMITTED_SNAPSHOT").unwrap(),serde_json::to_vec(&serde_json::json!({"original":original,"scope":scope,"preview":preview,"file":file,"confirmation":confirmation,"independent_keys":true,"restore_reopen_exact":true})).unwrap()).unwrap();
    println!("OMITTED: frozen legacy fingerprint+confirmation exact; actual four-page text PDF; 26 literal fields, two exact header raw/UTF8/true-pages/reasons; fields+omissions explicit review, edited authority refused, source-only receipt; independent new keys restore/reopen exact; raster missing/manual remains separate");
}
