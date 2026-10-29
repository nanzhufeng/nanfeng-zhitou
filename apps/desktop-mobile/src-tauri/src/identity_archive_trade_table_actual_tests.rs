include!("identity_archive_trade_table_omitted_tests.rs");
#[test]
#[ignore = "Requires retained failing v1/v2 PNGs and current ordinary worker EXE"]
fn archive_trade_table_actual_missing_gross_manual_region_save_audit_restore() {
    archive_trade_table_manual_actual_case(false, false);
}
#[test]
#[ignore = "Requires retained failing PNGs and current ordinary worker EXE; disposable financial confirmation only"]
fn archive_trade_table_actual_manual_financial_consumers_dedupe_independent_keys_restore() {
    archive_trade_table_manual_actual_case(true, false);
}
include!("identity_archive_trade_table_manual_finance_tests.rs");
include!("identity_archive_trade_table_manual_pdf_tests.rs");
include!("identity_archive_trade_table_crosspage_tests.rs");
include!("identity_archive_trade_table_field_pages_tests.rs");
include!("identity_archive_trade_table_crosspage_manual_tests.rs");
#[test]
#[ignore = "Requires retained raster PDFs, independent PNG glyph gold and current ordinary EXE"]
fn archive_trade_table_actual_pdf_missing_gross_manual_region_exact_source() {
    archive_trade_table_manual_actual_case(false, true);
}
#[test]
#[ignore = "Requires retained raster PDFs, independent PNG glyph gold and current ordinary EXE; disposable financial confirmation only"]
fn archive_trade_table_actual_pdf_manual_financial_consumers_dedupe_independent_keys_restore() {
    archive_trade_table_manual_actual_case(true, true);
}
fn archive_trade_table_manual_actual_case(financial: bool, pdf: bool) {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());let mut snapshots=vec![];
    let legacy:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-table-real-crlf-authenticated-snapshot.json")).unwrap()).unwrap();let legacy_original:OriginalReport=serde_json::from_value(legacy["original"].clone()).unwrap();let old:table::Preview=serde_json::from_value(legacy["preview"].clone()).unwrap();let replay=table::preview(&legacy_original,&old.template,&old.corrections).unwrap();assert_eq!(serde_json::to_value(replay).unwrap(),legacy["preview"],"old JSON and fingerprint must remain exact");
    for suffix in ["","-v2"] {
        let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join(format!("g11-table-rows-real{suffix}-gold.json"))).unwrap()).unwrap();let png=std::fs::read(dir.join(format!("g11-table-rows-real{suffix}.png"))).unwrap();assert_eq!(bytes_hash(&png),gold["sha256"].as_str().unwrap());
        let raw=if pdf{std::fs::read(dir.join(format!("g11-manual-retained{suffix}.pdf"))).unwrap()}else{png};
        let rect=ImageRectification{corners:[[0,0],[2047,0],[2047,439],[0,439]],width:2048,height:440,enhancement:ImageEnhancement::Original};
        let processing=ImageProcessingOptions{rotation_quarters:0,scale_divisor:1};
        let extracted=if pdf{let result=crate::research_pdf_scan::execute_specs(exe.parent().unwrap(),&exe,&raw,"zh-Hans-CN",processing.clone(),false,None,false,Some(vec![PdfPageRectification{number:1,rectification:rect,rotation_quarters:0,scale_divisor:1}])).unwrap();crate::research_pdf_scan::freeze(result,"zh-Hans-CN".into(),processing).unwrap()}else{crate::research_image_rectification::execute(&exe,&raw,"zh-Hans-CN",&processing,&rect).unwrap()};
        let (_temp,state,p,scope)=setup();let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token}).unwrap();let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();if pdf{reviewed.pdf_scan.as_mut().unwrap().reviewed=true}else{reviewed.image_ocr.as_mut().unwrap().reviewed=true}
        let original=OriginalReport{id:"6".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("retained failing multiline PNG; synthetic source real engine".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed.clone())};send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
        let image=if pdf{let page=&reviewed.pdf_scan.as_ref().unwrap().pages[0];assert_eq!((page.render_width,page.render_height),(2048,440));page.extraction.as_ref().unwrap().image_ocr.as_ref().unwrap()}else{reviewed.image_ocr.as_ref().unwrap()};
        let mut at=0;let words=image.words.iter().map(|w|{let a=reviewed.text[at..].find(&w.text).unwrap()+at;at=a+w.text.len();(w,a,at)}).collect::<Vec<_>>();
        let intersects=|b:[u32;4],g:&serde_json::Value|(b[0] as f64)<g[2].as_f64().unwrap()&&(b[2] as f64)>g[0].as_f64().unwrap()&&(b[1] as f64)<g[3].as_f64().unwrap()&&(b[3] as f64)>g[1].as_f64().unwrap();
        let mut value=serde_json::json!({"source_id":"retained-failing-multiline","institution":"本人补充金标，非机构准确率","version":"manual-v1","columns":table::FIELDS,"lines":[],"spans":[],"row_ranges":[],"missing_fields":[]});
        let mut entries=vec![];
        for (i,record) in gold["records"].as_array().unwrap().iter().enumerate(){let mut found=vec![];for (field,cell) in table::FIELDS.iter().zip(record.as_array().unwrap()){let chosen=words.iter().filter(|(w,_,_)|cell["glyphs"].as_array().unwrap().iter().any(|g|intersects(w.bounds,g))).collect::<Vec<_>>();found.push((*field,chosen.first().map(|w|w.1),chosen.last().map(|w|w.2)));}
            if i==0{assert_eq!(found[12].1,None,"retained real failure must still lack first gross")}
            let begin=found.iter().filter_map(|(_,a,_)|*a).min().unwrap();let stop=found.iter().filter_map(|(_,_,b)|*b).max().unwrap();let line=(reviewed.text[..begin].bytes().filter(|b|*b==b'\n').count()+1) as u32;let end=(reviewed.text[..stop].bytes().filter(|b|*b==b'\n').count()+1) as u32;
            value["lines"].as_array_mut().unwrap().push(line.into());value["row_ranges"].as_array_mut().unwrap().push(serde_json::json!({"line":line,"end_line":end}));
            for (j,(field,a,b)) in found.iter().enumerate(){if let (Some(a),Some(b))=(a,b){value["spans"].as_array_mut().unwrap().push(serde_json::json!({"line":line,"field":field,"byte_start":a,"byte_end":b}));}else{value["missing_fields"].as_array_mut().unwrap().push(serde_json::json!({"line":line,"field":field}));let glyph=&record[j]["glyphs"][0];entries.push(table::ManualEvidence{line,field:(*field).into(),original_sha256:original.document_sha256.clone(),page:if pdf{Some(1)}else{None},original_bounds:[glyph[0].as_f64().unwrap().floor() as u32,glyph[1].as_f64().unwrap().floor() as u32,glyph[2].as_f64().unwrap().ceil() as u32,glyph[3].as_f64().unwrap().ceil() as u32],value:record[j]["value"].as_str().unwrap().into(),reason:"隔离验收模拟本人从实际原图拖选可见字形并逐字填写；未识别OCR不造词框或字节".into()});}}
        }
        let mut template:table::Template=serde_json::from_value(value).unwrap();let initial=table::preview(&original,&template,&[]).unwrap();assert!(initial.rows[0].issues.iter().any(|i|i.contains("缺失")));assert!(table::csv(&initial).is_err());assert_eq!(initial.rows[0].cells[12].byte_start,None);
        template.manual_evidence=entries;let mut corrections=vec![];for (i,row) in initial.rows.iter().enumerate(){for (j,cell) in row.cells.iter().enumerate(){let expected=gold["records"][i][j]["value"].as_str().unwrap();if cell.byte_start.is_some()&&cell.raw!=expected{corrections.push(table::Correction{line:row.line,field:cell.field.clone(),value:expected.into(),reason:"独立金标核对原图，冻结OCR原样保留".into()});}}}
        corrections.sort_by(|a,b|a.line.cmp(&b.line).then(a.field.cmp(&b.field)));send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:corrections.clone()}).unwrap();let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows.iter().all(|row|row.issues.is_empty()),"{:?}",preview.rows);
        let confirmation=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template:template.clone(),corrections:corrections.clone(),expected_preview:preview.fingerprint.clone(),checked:preview.rows.iter().flat_map(|r|table::FIELDS.map(|f|format!("{}:{f}",r.line))).collect()};
        for branch in 0..8{let mut bad=confirmation.clone();let m=&mut bad.template.manual_evidence[0];match branch{0=>m.original_sha256="f".repeat(64),1=>m.page=Some(if pdf{2}else{1}),2=>m.original_bounds[2]=2049,3=>m.reason.clear(),4=>m.value="26".into(),5=>m.original_bounds[0]+=1,6=>m.reason.push('变'),_=>bad.checked.pop().map(|_|()).unwrap()};assert!(table::confirmed(&original,&bad).is_err(),"stale/invalid manual evidence {branch}");}
        send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert_eq!(file.archive_table,Some(preview.clone()));assert_eq!(file.archive_table_confirmation.as_ref().unwrap().confirmed_by,scope.owner);assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
        let backups=_temp.path().join("manual-backups");std::fs::create_dir(&backups).unwrap();let finance=r.finance.as_mut().unwrap();let backup=finance.backup_finance(&backups).unwrap();let material=finance.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
        let recovery_root=_temp.path().join("manual-independent-restore");
        let independent_keys=Arc::new(Keys::default());
        assert!(independent_keys.0.lock().unwrap().is_empty());
        assert!(!Arc::ptr_eq(&independent_keys,&r.keys));
        let (pending,restore_preview)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&package,&material,100).unwrap();
        let (mut restored,workspace)=pending.confirm(&restore_preview.token,&grant,independent_keys.clone(),101).unwrap();
        assert_eq!(restored.archive_table_original(&original.id).unwrap(),original);
        assert_eq!(serde_json::to_value(restored.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
        assert!(restored.file_receipt(&file.id).unwrap().is_none(),"source restore must not create a financial commit");
        drop(restored);
        assert!(nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,Arc::new(Keys::default()),102).is_err());
        let mut reopened=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,independent_keys,102).unwrap();
        assert_eq!(reopened.archive_table_original(&original.id).unwrap(),original);
        assert_eq!(serde_json::to_value(reopened.archive_table_receipt(&confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
        assert!(reopened.file_receipt(&file.id).unwrap().is_none());drop(reopened);
        r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:confirmation.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
        snapshots.push(serde_json::json!({"original":original,"scope":scope,"preview":preview,"raw_preview":initial,"file":file,"confirmation":confirmation,"receipt":r.finance_result,"independent_source_keys":true,"wrong_source_key_rejected":true,"source_restore_reopen_exact":true,"financial_commit":false}));println!("MANUAL_ACTUAL retained{suffix} pdf={pdf}: 26 fields; first gross OCR missing; manual original region; audit/encrypted reopen/fresh independent keys restore; no financial commit");
        if financial {
            manual_financial_chain(r, &p, _temp.path(), &original, &confirmation, &file, suffix);
        }
    }
    if !financial {
        std::fs::write(std::env::var(if pdf{"NANFENG_ARCHIVE_TABLE_MANUAL_PDF_PARTIAL_SNAPSHOT"}else{"NANFENG_ARCHIVE_TABLE_MANUAL_SNAPSHOT"}).unwrap(),serde_json::to_vec(&snapshots).unwrap()).unwrap();
    }
}
#[test]
#[ignore = "Requires independent multiline PNG glyph gold and current ordinary EXE"]
fn archive_trade_table_actual_multiline_engine_ranges_regions_and_encrypted_reopen() {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let legacy:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-table-real-crlf-authenticated-snapshot.json")).unwrap()).unwrap();let legacy_original:OriginalReport=serde_json::from_value(legacy["original"].clone()).unwrap();let legacy_preview:table::Preview=serde_json::from_value(legacy["preview"].clone()).unwrap();let replay=table::preview(&legacy_original,&legacy_preview.template,&legacy_preview.corrections).unwrap();assert_eq!(replay,legacy_preview);assert_eq!(serde_json::to_value(replay).unwrap(),legacy["preview"],"legacy JSON and fingerprint must be byte-semantically unchanged");
    let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-table-rows-real-v3-gold.json")).unwrap()).unwrap();let raw=std::fs::read(dir.join("g11-table-rows-real-v3.png")).unwrap();assert_eq!(bytes_hash(&raw),gold["sha256"].as_str().unwrap());
    let options=ImageProcessingOptions{rotation_quarters:0,scale_divisor:1};let rect=ImageRectification{corners:[[0,0],[2047,0],[2047,439],[0,439]],width:2048,height:440,enhancement:ImageEnhancement::Original};
    let extracted=crate::research_image_rectification::execute(&exe,&raw,"zh-Hans-CN",&options,&rect).unwrap();println!("MULTILINE_ACTUAL raw={:?}",extracted.text);
    let (_temp,state,p,scope)=setup();let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token}).unwrap();let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.image_ocr.as_mut().unwrap().reviewed=true;
    let original=OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("independent multiline synthetic real OCR".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed.clone())};send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let image=reviewed.image_ocr.as_ref().unwrap();let mut at=0;let mut words=vec![];for w in &image.words{let start=reviewed.text[at..].find(&w.text).unwrap()+at;at=start+w.text.len();words.push((w,start,at));}
    let intersects=|b:[u32;4],g:&serde_json::Value|{(b[0] as f64)<g[2].as_f64().unwrap()&&(b[2] as f64)>g[0].as_f64().unwrap()&&(b[1] as f64)<g[3].as_f64().unwrap()&&(b[3] as f64)>g[1].as_f64().unwrap()};
    let mut template=table::Template{source_id:"independent-multiline-source".into(),institution:"本人合成跨行金标，非机构模板".into(),version:"multiline-glyph-v1".into(),columns:table::FIELDS.map(str::to_owned).to_vec(),lines:vec![],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]};
    for record in gold["records"].as_array().unwrap(){let mut row=vec![];for (field,cell) in table::FIELDS.iter().zip(record.as_array().unwrap()){let selected=words.iter().filter(|(w,_,_)|cell["glyphs"].as_array().unwrap().iter().any(|g|intersects(w.bounds,g))).collect::<Vec<_>>();assert!(!selected.is_empty(),"field {field} missing actual OCR word");row.push((field,selected[0].1,selected.last().unwrap().2));}
        let line=(reviewed.text[..row[0].1].bytes().filter(|b|*b==b'\n').count()+1) as u32;let end_line=(reviewed.text[..row[12].2].bytes().filter(|b|*b==b'\n').count()+1) as u32;assert!(end_line>line);template.lines.push(line);template.row_ranges.push(table::RowRange{line,end_line});for(field,a,b)in row{template.spans.push(table::FieldSpan{line,field:(*field).into(),byte_start:a as u64,byte_end:b as u64});}}
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();let initial=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert_eq!(initial.rows.len(),2);let mut corrections=vec![];
    for(i,row)in initial.rows.iter().enumerate(){assert_eq!(row.cells.len(),13);assert!(row.cells[11].raw.contains('\n'));for(j,cell)in row.cells.iter().enumerate(){assert_eq!(&reviewed.text.as_bytes()[cell.byte_start.unwrap() as usize..cell.byte_end.unwrap() as usize],cell.raw.as_bytes());assert_eq!(cell.page,None);assert!(!cell.regions.is_empty());for region in &cell.regions{let b=region.original_bounds;let n=image.words.iter().position(|w|w.bounds==b).unwrap();assert_eq!(region.processed_bounds,Some(image.processing.as_ref().unwrap().processed_bounds[n]));assert_eq!(region.pdf_bounds,None);let pb=region.processed_bounds.unwrap();assert_eq!(b,[pb[0]*2047/2048,pb[1]*439/440,(pb[2]*2047+2047)/2048,(pb[3]*439+439)/440]);assert!(gold["records"][i][j]["glyphs"].as_array().unwrap().iter().any(|g|intersects(b,g)));}let expected=gold["records"][i][j]["value"].as_str().unwrap();if cell.raw!=expected{corrections.push(table::Correction{line:row.line,field:cell.field.clone(),value:expected.into(),reason:"依据独立绘制原件字面金标逐字核对，冻结OCR及换行原样保留".into()});}}}
    corrections.sort_by(|a,b|a.line.cmp(&b.line).then(a.field.cmp(&b.field)));send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:template.clone(),corrections:corrections.clone()}).unwrap();let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows.iter().all(|r|r.issues.is_empty()));
    let confirmation=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template,corrections,expected_preview:preview.fingerprint.clone(),checked:preview.rows.iter().flat_map(|r|table::FIELDS.map(|f|format!("{}:{f}",r.line))).collect()};send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:confirmation.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert_eq!(file.archive_table,Some(preview.clone()));assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:confirmation.clone()}).unwrap();let receipt=r.finance_result.as_ref().unwrap();assert_eq!(serde_json::to_value(receipt.file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_MULTILINE_ACTUAL_SNAPSHOT").unwrap(),serde_json::to_vec(&serde_json::json!({"original":original,"scope":scope,"preview":preview,"raw_preview":initial,"file":file,"receipt":receipt,"confirmation":confirmation})).unwrap()).unwrap();println!("MULTILINE_ACTUAL 2 records/26 fields real worker UTF8+regions+corrections exact encrypted reopen; no financial commit");
}
#[test]
#[ignore = "Explicit independent rendered PNG/PDF glyph gold and current ordinary worker EXE required"]
fn archive_trade_table_actual_engine_field_regions_exact_save_encrypted_reopen() {
    use nanfeng_core::archive_trade_table as table;
    let dir = std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe = std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let gold: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("g11-table-real-gold.json")).unwrap()).unwrap();
    let processing = ImageProcessingOptions { rotation_quarters: 0, scale_divisor: 1 };
    let rectification = ImageRectification { corners: [[0,0],[2047,0],[2047,219],[0,219]], width: 2048, height: 220, enhancement: ImageEnhancement::Original };
    let mut snapshots = vec![];
    for kind in ["png", "pdf"] {
        let raw = std::fs::read(dir.join(if kind == "png" { "g11-table-real-1.png" } else { "g11-table-real.pdf" })).unwrap();
        let extracted = if kind == "png" {
            crate::research_image_rectification::execute(&exe, &raw, "zh-Hans-CN", &processing, &rectification).unwrap()
        } else {
            let specs = (2..=3).map(|number| PdfPageRectification { number, rectification: rectification.clone(), rotation_quarters: 0, scale_divisor: 1 }).collect();
            let result = crate::research_pdf_scan::execute_specs(exe.parent().unwrap(), &exe, &raw, "zh-Hans-CN", processing.clone(), false, None, false, Some(specs)).unwrap();
            let frozen = crate::research_pdf_scan::freeze(result, "zh-Hans-CN".into(), processing.clone()).unwrap();
            assert_eq!(frozen.pdf_scan.as_ref().unwrap().pages.iter().map(|p|p.kind.as_str()).collect::<Vec<_>>(), vec!["text_layer", "ocr_text", "ocr_text"]);
            frozen
        };
        println!("ACTUAL_ENGINE {kind} text={:?}", extracted.text);
        let (_temp, state, p, scope) = setup();
        let token = research_image::run(&state, p.key(), "old-entry".into(), scope.clone(), raw.clone(), "zh-Hans-CN".into(), |_,_| Ok(extracted.clone())).unwrap();
        let mut guard = state.lock().unwrap(); let r = guard.as_mut().unwrap();
        send(r, &p, crate::ledger::Request::ResearchImageRead { scope: scope.clone(), candidate_id: token }).unwrap();
        let mut reviewed = r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
        if kind == "png" { reviewed.image_ocr.as_mut().unwrap().reviewed = true; }
        else { reviewed.pdf_scan.as_mut().unwrap().reviewed = true; }
        let original = OriginalReport { id: "9".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive(format!("independent synthetic real engine {kind}")), published_ms: 1, collected_ms: 2, document_sha256: bytes_hash(&raw), document: raw, archive_extraction: Some(reviewed.clone()) };
        let mut wrong = original.clone();
        let x = wrong.archive_extraction.as_mut().unwrap();
        if kind == "png" { x.image_ocr.as_mut().unwrap().words[0].bounds[0] += 1; }
        else { x.pdf_scan.as_mut().unwrap().pages[1].pdf_bounds[0][0] += 1; }
        assert!(send(r, &p, crate::ledger::Request::ResearchSave { fact: Box::new(ResearchFact::Original(wrong)), authorized: true }).is_err());
        send(r, &p, crate::ledger::Request::ResearchSave { fact: Box::new(ResearchFact::Original(original.clone())), authorized: true }).unwrap();
        let lines: Vec<u32> = reviewed.text.lines().enumerate().filter(|(_,line)| line.contains("sample")).map(|(i,_)| (i+1) as u32).collect();
        assert_eq!(lines.len(), if kind == "png" { 1 } else { 2 });
        let mut template = table::Template { source_id: format!("independent-source-{kind}"), institution: "本人合成金标；非机构准确率".into(), version: "glyph-gold-v1".into(), columns: table::FIELDS.map(str::to_owned).to_vec(), lines: lines.clone(),spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![] };
        // Independent glyph rectangles select actual OCR pieces; no product grouping helper.
        // This simulates explicit human range selection, never substitutes OCR metadata.
        for (i,line) in lines.iter().enumerate() {
            let (local,base)=if kind=="png"{(&reviewed,0u64)}else{let page=&reviewed.pdf_scan.as_ref().unwrap().pages[i+1];(page.extraction.as_deref().unwrap(),reviewed.pages.iter().find(|p|p.number==page.number).unwrap().byte_start as u64)};
            let mut cursor=0usize;let mut words=vec![];
            for word in &local.image_ocr.as_ref().unwrap().words {let at=local.text[cursor..].find(&word.text).unwrap()+cursor;cursor=at+word.text.len();words.push((word,at,cursor));}
            for (j,field) in table::FIELDS.iter().enumerate() {
                let glyph=&gold["rows"][i]["cells"][j]["glyph_bounds"];
                let a=glyph[0].as_f64().unwrap();let b=glyph[2].as_f64().unwrap();
                let selected=words.iter().filter(|(w,_,_)|w.bounds[1]>=90&&((w.bounds[0]+w.bounds[2]) as f64/2.0)>=a&&((w.bounds[0]+w.bounds[2]) as f64/2.0)<=b).collect::<Vec<_>>();
                assert!(!selected.is_empty(),"{kind} no real word in gold field {field}");
                template.spans.push(table::FieldSpan {line:*line,field:(*field).into(),byte_start:base+selected[0].1 as u64,byte_end:base+selected.last().unwrap().2 as u64});
            }
        }
        if kind=="pdf" {let mut cross=template.clone();cross.lines.truncate(1);cross.spans.truncate(13);cross.row_ranges=vec![table::RowRange{line:lines[0],end_line:*lines.last().unwrap()}];let reason=send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:cross,corrections:vec![]}).unwrap_err();assert!(reason.contains("遗漏原文"),"{reason}");}
        send(r, &p, crate::ledger::Request::ArchiveTradeTablePreview { original_id: original.id.clone(), template: template.clone(), corrections: vec![] }).unwrap();
        let initial = r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();
        let mut corrections = vec![];
        for (i,row) in initial.rows.iter().enumerate() {
            assert_eq!(row.cells.len(), 13, "{kind} line {} OCR columns: {:?}", row.line, row.issues);
            for (j,cell) in row.cells.iter().enumerate() {
                let expected = gold["rows"][i]["cells"][j]["raw"].as_str().unwrap();
                assert_eq!(&reviewed.text.as_bytes()[cell.byte_start.unwrap() as usize..cell.byte_end.unwrap() as usize], cell.raw.as_bytes());
                assert_eq!(cell.page, if kind == "png" { None } else { Some(i as u32 + 2) });
                assert!(!cell.regions.is_empty(), "{kind} {} missing OCR glyph regions", cell.field);
                for region in &cell.regions {
                    assert_eq!(region.page, cell.page);
                    assert!(region.processed_bounds.is_some());
                    assert_eq!(region.pdf_bounds.is_some(), kind == "pdf");
                    let b = region.original_bounds;
                    let image=if kind=="png"{reviewed.image_ocr.as_ref().unwrap()}else{reviewed.pdf_scan.as_ref().unwrap().pages[i+1].extraction.as_ref().unwrap().image_ocr.as_ref().unwrap()};
                    let word_index=image.words.iter().position(|w|w.bounds==b).unwrap();
                    assert_eq!(region.processed_bounds,Some(image.processing.as_ref().unwrap().processed_bounds[word_index]));
                    let pb=region.processed_bounds.unwrap();
                    assert_eq!(b,[pb[0]*2047/2048,pb[1]*219/220,(pb[2]*2047+2047)/2048,(pb[3]*219+219)/220]);
                    if kind=="pdf"{assert_eq!(region.pdf_bounds,Some([10000+500*b[0] as i64,140000-500*b[3] as i64,10000+500*b[2] as i64,140000-500*b[1] as i64]));}
                    let glyph = gold["rows"][i]["cells"][j]["glyph_bounds"].as_array().unwrap().iter().map(|v|v.as_f64().unwrap()).collect::<Vec<_>>();
                    assert!((b[0] as f64) < glyph[2] && (b[2] as f64) > glyph[0] && (b[1] as f64) < glyph[3] && (b[3] as f64) > glyph[1], "{kind} {} box {:?} missed independent glyph {:?}", cell.field, b, glyph);
                }
                if cell.raw != expected { corrections.push(table::Correction { line: row.line, field: cell.field.clone(), value: expected.into(), reason: "隔离验收模拟本人逐字核对实际渲染原件；独立字面金标修正真实OCR误差".into() }); }
            }
        }
        corrections.sort_by(|a,b|a.line.cmp(&b.line).then(a.field.cmp(&b.field)));
        send(r, &p, crate::ledger::Request::ArchiveTradeTablePreview { original_id: original.id.clone(), template: template.clone(), corrections: corrections.clone() }).unwrap();
        let preview = r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();
        for (i,row) in preview.rows.iter().enumerate() {
            assert!(row.issues.is_empty(), "{kind} corrected issues {:?}", row.issues);
            for (j,cell) in row.cells.iter().enumerate() { assert_eq!(cell.value, gold["rows"][i]["cells"][j]["raw"].as_str().unwrap()); }
        }
        let confirmation = table::Confirmation { original_id: original.id.clone(), original_sha256: original.document_sha256.clone(), scope: scope.clone(), template, corrections: corrections.clone(), expected_preview: preview.fingerprint.clone(), checked: lines.iter().flat_map(|line| table::FIELDS.map(|field|format!("{line}:{field}"))).collect() };
        let mut unchecked = confirmation.clone(); unchecked.checked.pop();
        assert!(send(r, &p, crate::ledger::Request::ArchiveTradeTableConfirm { confirmation: unchecked }).is_err());
        send(r, &p, crate::ledger::Request::ArchiveTradeTableConfirm { confirmation: confirmation.clone() }).unwrap();
        let file = r.finance_result.as_ref().unwrap().file.clone().unwrap();
        assert_eq!(file.archive_table.as_ref(), Some(&preview));
        assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
        let grant = r.cache.offline(&p.key()).unwrap(); r.finance = None;
        r.finance = Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root, r.keys.clone(), &grant).unwrap()));
        send(r, &p, crate::ledger::Request::ArchiveTradeTableReceipt { confirmation: confirmation.clone() }).unwrap();
        let receipt = r.finance_result.as_ref().unwrap();
        assert_eq!(receipt.archive_trade_table_preview.as_ref(), Some(&preview));
        assert_eq!(serde_json::to_value(receipt.file.as_ref().unwrap()).unwrap(), serde_json::to_value(&file).unwrap());
        let view = r.finance.as_mut().unwrap().research_view(&nanfeng_storage::identity_research::Selection { catalog: scope.catalog.clone(), entity: scope.entity.clone(), thesis_id: "0".repeat(32), branch: "main".into() }, 100).unwrap();
        assert_eq!(view.facts, vec![ResearchFact::Original(original.clone())]);
        snapshots.push(serde_json::json!({"kind":kind,"original":original,"scope":scope,"preview":preview,"file":file,"receipt":receipt,"confirmation":confirmation,"raw_preview":initial,"actual_ocr_corrections":corrections}));
        println!("ACTUAL_TABLE {kind} rows={} independently-checked-fields={} actual-OCR-corrections={} UTF8+page+regions=true exact-reopen=true financial-commit=false", lines.len(), lines.len()*13, corrections.len());
    }
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_SNAPSHOTS").unwrap(), serde_json::to_vec(&snapshots).unwrap()).unwrap();
}
