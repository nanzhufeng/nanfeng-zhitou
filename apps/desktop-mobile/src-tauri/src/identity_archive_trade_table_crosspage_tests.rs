#[test]
#[ignore = "Requires independent four-page text-layer PDF and current ordinary EXE"]
fn archive_trade_table_actual_crosspage_contiguous_fields_source_restore() {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-crosspage-text-gold.json")).unwrap()).unwrap();
    let raw=std::fs::read(dir.join("g11-crosspage-text.pdf")).unwrap();assert_eq!(bytes_hash(&raw),gold["sha256"]);
    let processing=ImageProcessingOptions {rotation_quarters:0,scale_divisor:1};
    let result=crate::research_pdf_scan::execute_specs(exe.parent().unwrap(),&exe,&raw,"zh-Hans-CN",processing.clone(),false,None,false,None).unwrap();
    let extracted=crate::research_pdf_scan::freeze(result,"zh-Hans-CN".into(),processing).unwrap();
    assert_eq!(extracted.pages.len(),4);assert_eq!(extracted.pdf_scan.as_ref().unwrap().pages.len(),4);
    let (_temp,state,p,scope)=setup();
    let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead {scope:scope.clone(),candidate_id:token}).unwrap();
    let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.pdf_scan.as_mut().unwrap().reviewed=true;
    let original=OriginalReport {id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("independent synthetic crosspage field layout; not institution evidence".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed)};
    send(r,&p,crate::ledger::Request::ResearchSave {fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let mut template:table::Template=serde_json::from_value(serde_json::json!({"source_id":"synthetic-crosspage","institution":"本人四页字段测试","version":"v1","columns":table::FIELDS,"lines":[1]})).unwrap();
    let text=&extracted.text;let mut spans=vec![];let mut ranges=vec![];let mut corrections=vec![];
    for record in 0..2 {
        let mut start_line=0;let mut end_line=0;
        for part in 0..2 {
            let page=&extracted.pages[record*2+part];
            let body=&text[page.byte_start as usize..page.byte_end as usize];
            let mut at=0;let mut cells=vec![];
            for value in body.split_whitespace(){let a=at+body[at..].find(value).unwrap();let b=a+value.len();cells.push((page.byte_start as usize+a,page.byte_start as usize+b));at=b;}
            assert_eq!(cells.len(),if part==0{6}else{7},"actual PDF page {} field tokens {:?}",page.number,body);
            if part==0 {start_line=(text[..cells[0].0].bytes().filter(|b|*b==b'\n').count()+1) as u32;}
            for (index,(a,b)) in cells.into_iter().enumerate() {
                let field=if part==0{index}else{index+6};
                spans.push(table::FieldSpan {line:start_line,field:table::FIELDS[field].into(),byte_start:a as u64,byte_end:b as u64});
                let value=gold["records"][record][field].as_str().unwrap();
                if &text[a..b]!=value {corrections.push(table::Correction {line:start_line,field:table::FIELDS[field].into(),value:value.into(),reason:"独立字面金标核对实际PDF原图，保留冻结OCR原文".into()});}
                end_line=(text[..b].bytes().filter(|b|*b==b'\n').count()+1) as u32;
            }
        }
        ranges.push(table::RowRange {line:start_line,end_line});
    }
    template.lines=ranges.iter().map(|v|v.line).collect();template.row_ranges=ranges;template.spans=spans;
    corrections.sort_by(|a,b|a.line.cmp(&b.line).then(a.field.cmp(&b.field)));
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview {original_id:original.id.clone(),template:template.clone(),corrections:corrections.clone()}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();
    assert!(preview.rows.iter().all(|row|row.issues.is_empty()),"{:?}",preview.rows);
    for (record,row) in preview.rows.iter().enumerate(){for (field,cell) in row.cells.iter().enumerate(){assert_eq!(cell.value,gold["records"][record][field]);assert_eq!(cell.page,Some((record*2+if field<6{1}else{2}) as u32));assert!(cell.regions.is_empty(),"text layer must not invent OCR boxes");}}
    let confirmation=table::Confirmation {original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template:template.clone(),corrections:corrections.clone(),expected_preview:preview.fingerprint.clone(),checked:preview.rows.iter().flat_map(|row|table::FIELDS.map(|field|format!("{}:{field}",row.line))).collect()};
    let mut bad=confirmation.clone();bad.template.spans[5].byte_end=bad.template.spans[6].byte_end;
    assert!(table::preview(&original,&bad.template,&bad.corrections).unwrap_err().contains("重叠"),"a crosspage field must not swallow the next field before fingerprint checks");
    let mut omitted=confirmation.clone();omitted.template.spans[6].byte_start+=1;
    assert!(table::preview(&original,&omitted.template,&omitted.corrections).unwrap_err().contains("遗漏原文"),"cannot silently omit a page's text before fingerprint checks");
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:confirmation.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();
    assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    let finance=r.finance.as_mut().unwrap();let backups=_temp.path().join("crosspage-backups");std::fs::create_dir(&backups).unwrap();let backup=finance.backup_finance(&backups).unwrap();let material=finance.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
    let root=_temp.path().join("crosspage-independent-restore");let keys=Arc::new(Keys::default());assert!(keys.0.lock().unwrap().is_empty());
    let (pending,recovery)=nanfeng_storage::financial_recovery::prepare(&root,&grant,&package,&material,100).unwrap();let (mut restored,workspace)=pending.confirm(&recovery.token,&grant,keys.clone(),101).unwrap();
    assert_eq!(restored.archive_table_original(&original.id).unwrap(),original);assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());drop(restored);
    let mut reopened=nanfeng_storage::financial_recovery::open(&root,&workspace.id,&grant,keys,102).unwrap();assert_eq!(serde_json::to_value(reopened.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_CROSSPAGE_SNAPSHOT").unwrap(),serde_json::to_vec(&serde_json::json!({"original":original,"scope":scope,"preview":preview,"file":file,"confirmation":confirmation,"independent_keys":true,"restore_reopen_exact":true})).unwrap()).unwrap();
    println!("CROSSPAGE: actual four PDF text-layer pages; two trades/26 fields complete spans and true pages; source-only independent keys restore/reopen; raster OCR unresolved");
}
