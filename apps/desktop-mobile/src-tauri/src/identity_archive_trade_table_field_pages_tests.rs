#[test]
#[ignore = "Requires independent split-field PDF, literal gold and ordinary worker EXE"]
fn archive_trade_table_actual_text_field_across_true_pages_source_restore() { field_pages_case(false); }
#[test]
#[ignore = "Requires independent split-field raster PDF, literal gold and ordinary worker EXE"]
fn archive_trade_table_actual_raster_field_across_true_pages_source_restore() { field_pages_case(true); }
fn field_pages_case(raster:bool) {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let kind=if raster{"raster"}else{"text"};
    let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join(format!("g11-field-pages-{kind}-gold.json"))).unwrap()).unwrap();
    let raw=std::fs::read(dir.join(format!("g11-field-pages-{kind}.pdf"))).unwrap();assert_eq!(bytes_hash(&raw),gold["sha256"]);
    let processing=ImageProcessingOptions{rotation_quarters:0,scale_divisor:1};
    let result=crate::research_pdf_scan::execute_specs(exe.parent().unwrap(),&exe,&raw,"zh-Hans-CN",processing.clone(),false,None,false,None).unwrap();
    let extracted=crate::research_pdf_scan::freeze(result,"zh-Hans-CN".into(),processing).unwrap();
    assert_eq!(extracted.pages.len(),2);
    let (_temp,state,p,scope)=setup();
    let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token}).unwrap();
    let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.pdf_scan.as_mut().unwrap().reviewed=true;
    let original=OriginalReport{id:"6".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic split-field PDF; independent literal gold, not institution evidence".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed)};
    send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let text=&extracted.text;
    // Locate observed OCR via real word geometry in independently drawn row slots.
    // Missing slots remain missing; never create text or boxes from gold.
    let mut located=vec![];
    for (part,page) in extracted.pages.iter().enumerate(){
        let body=&text[page.byte_start as usize..page.byte_end as usize];let scan=&extracted.pdf_scan.as_ref().unwrap().pages[part];
        println!("FIELD_PAGES {kind} true_page={} frozen={body:?}",page.number);
        assert_eq!(scan.kind,if raster{"ocr_text"}else{"text_layer"});
        let mut word_locations=vec![];
        if raster{assert_eq!((scan.render_width,scan.render_height),(2048,1194),"1200x700 PDF page renders at the bounded 2048 edge with integer floor");let mut at=0;for w in &scan.extraction.as_ref().unwrap().image_ocr.as_ref().unwrap().words{let a=at+body[at..].find(&w.text).unwrap();at=a+w.text.len();word_locations.push((a,at,w));}}
        let mut cursor=0;
        for (i,value) in if raster{body.split('\n').filter(|v|!v.trim().is_empty()).collect::<Vec<_>>()}else{body.split_whitespace().collect::<Vec<_>>()}.into_iter().enumerate(){
            let a=cursor+body[cursor..].find(value).unwrap();let b=a+value.len();cursor=b;
            let slot=if raster{
                let word=word_locations.iter().find(|v|v.0<b&&v.1>a).expect("observed frozen OCR line has actual word box").2;
                let y=u64::from(word.bounds[1])*1400/u64::from(scan.render_height);
                (y.saturating_sub(30)/110) as usize
            }else{i};
            assert!(slot<if part==0{12}else{2});
            located.push((part,slot,page.byte_start as usize+a,page.byte_start as usize+b));
        }
    }
    let first=located.iter().find(|v|v.0==0&&v.1==11).expect("first real description fragment OCR/text present");
    let last=located.iter().find(|v|v.0==1&&v.1==0).expect("second real description fragment OCR/text present");
    let start=located[0].2;let end=located.last().unwrap().3;
    let line=(text[..start].bytes().filter(|b|*b==b'\n').count()+1) as u32;
    let end_line=(text[..end].bytes().filter(|b|*b==b'\n').count()+1) as u32;
    let mut t:table::Template=serde_json::from_value(serde_json::json!({"source_id":"split-field-source","institution":"本人跨真页字段样例","version":"v1","columns":table::FIELDS,"lines":[line],"row_ranges":[{"line":line,"end_line":end_line}]})).unwrap();
    let mut corrections=vec![];
    for (field,name) in table::FIELDS.iter().enumerate(){
        let position=if field==11{Some((first.2,last.3))}else{located.iter().find(|v|v.0==if field==12{1}else{0}&&v.1==if field==12{1}else{field}).map(|v|(v.2,v.3))};
        let value=gold["record"][field].as_str().unwrap();
        if let Some((a,b))=position{
            t.spans.push(table::FieldSpan{line,field:(*name).into(),byte_start:a as u64,byte_end:b as u64});
            if &text[a..b]!=value||field==11{corrections.push(table::Correction{line,field:(*name).into(),value:value.into(),reason:"本人核对两张原PDF真页与独立字面金标，冻结原文和每页片段不改写".into()});}
        }else{
            assert!(raster);let slot=if field==12{1}else{field} as u32;
            t.missing_fields.push(table::MissingField{line,field:(*name).into()});
            let scan=&extracted.pdf_scan.as_ref().unwrap().pages[if field==12{1}else{0}];
            let bounds=[55*scan.render_width/2400,(25+110*slot)*scan.render_height/1400,1000*scan.render_width/2400,(95+110*slot)*scan.render_height/1400];
            t.manual_evidence.push(table::ManualEvidence{line,field:(*name).into(),original_sha256:original.document_sha256.clone(),page:Some(if field==12{2}else{1}),original_bounds:bounds,value:value.into(),reason:"本人核对原扫描页字形，真实OCR缺失；不伪造跨度和OCR框".into()});
        }
    }
    corrections.sort_by(|a,b|a.line.cmp(&b.line).then(a.field.cmp(&b.field)));
    // Public authenticated seam must return a blocked raw preview instead of rejecting the new structure.
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:t.clone(),corrections:vec![]}).expect("single field spanning true pages must remain reviewable");
    let raw_preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(table::csv(&raw_preview).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:t.clone(),corrections:corrections.clone()}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows[0].issues.is_empty(),"{:?}",preview.rows[0].issues);
    assert!(raw_preview.rows[0].issues.iter().any(|v|v.contains("跨PDF真页")));
    // Persisted pre-change four-page source: optional fragment metadata must not alter old fingerprints.
    let legacy:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-crosspage-final-snapshot.json")).unwrap()).unwrap();
    let old:OriginalReport=serde_json::from_value(legacy["original"].clone()).unwrap();let old_preview:table::Preview=serde_json::from_value(legacy["preview"].clone()).unwrap();
    assert_eq!(old_preview.fingerprint,"d69a53f3fcf544113245ef26d891db534be35ac03359c979a81729423deb8856");
    assert_eq!(table::preview(&old,&old_preview.template,&old_preview.corrections).unwrap(),old_preview,"legacy fingerprint and JSON remain exact");
    assert!(serde_json::to_value(&old_preview).unwrap()["rows"][0]["cells"][0].get("page_fragments").is_none());
    for (i,cell) in preview.rows[0].cells.iter().enumerate(){assert_eq!(cell.value,gold["record"][i]);}
    let split=serde_json::to_value(&preview.rows[0].cells[11]).unwrap();assert!(split["page"].is_null());assert_eq!(split["raw"],text[first.2..last.3]);
    let fragments=split["page_fragments"].as_array().expect("crosspage cell must expose every exact true-page fragment");assert_eq!(fragments.len(),2);
    for (i,fragment) in fragments.iter().enumerate(){assert_eq!(fragment["page"],i+1);let a=fragment["byte_start"].as_u64().unwrap() as usize;let b=fragment["byte_end"].as_u64().unwrap() as usize;assert_eq!(fragment["raw"],text[a..b]);assert_eq!(fragment["regions"].as_array().unwrap().is_empty(),!raster);}
    for mutation in 0..4{let mut bad=t.clone();let span=bad.spans.iter_mut().find(|s|s.field=="description").unwrap();match mutation{0=>span.byte_start+=1,1=>span.byte_end-=1,2=>span.byte_end=text.len() as u64+1,_=>bad.row_ranges[0].end_line=bad.row_ranges[0].line};assert!(table::preview(&original,&bad,&corrections).is_err(),"unsafe split-field range {mutation}");}
    let mut checked=table::FIELDS.map(|f|format!("{line}:{f}")).to_vec();
    let mut c=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template:t.clone(),corrections:corrections.clone(),expected_preview:preview.fingerprint.clone(),checked:checked.clone()};
    assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).is_err(),"whole-field check does not review both fragments");
    for (i,f) in fragments.iter().enumerate(){checked.push(format!("{line}:description:page:{}:{}:{}",f["page"],f["byte_start"],f["byte_end"]));if i==0{c.checked=checked.clone();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).is_err(),"one reviewed fragment is insufficient");}}c.checked=checked;
    let mut bad=c.clone();let index=bad.corrections.iter().position(|v|v.field=="description").unwrap();bad.corrections[index].reason.push('!');assert!(table::confirmed(&original,&bad).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    raster_crosspage_restore(r,&p,&_temp.path().join("field-pages-independent-restore"),&original,&c,&file,None);
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:c.clone()}).unwrap();let receipt=serde_json::to_value(&r.finance_result).unwrap();
    std::fs::write(dir.join(format!("g11-field-pages-{}-{kind}-snapshot.json",std::env::var("NANFENG_FIELD_PAGES_PHASE").unwrap())),serde_json::to_vec(&serde_json::json!({"original":original,"scope":scope,"raw_preview":raw_preview,"preview":preview,"file":file,"confirmation":c,"receipt":receipt,"independent_keys":true,"restore_reopen_exact":true})).unwrap()).unwrap();
    println!("FIELD_PAGES {kind}: actual two-page split field; original raw/true fragments/boxes frozen; explicit correction and per-fragment review; exact source retry, independent empty keys restore/reopen; source only");
}
#[test]
#[ignore = "Requires frozen old single-page and contiguous-page Native JSON plus ordinary worker EXE"]
fn archive_trade_table_actual_field_pages_legacy_exact_public_replay() {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let singles:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-crosspage-final-partial-snapshots.json")).unwrap()).unwrap();
    let cross:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-crosspage-final-snapshot.json")).unwrap()).unwrap();
    for (saved,fp) in [(&singles[0],"47cb45cacfaff24d4348fc61e2c141465f09bda6a56dcb8ed208c806a57e762b"),(&cross,"d69a53f3fcf544113245ef26d891db534be35ac03359c979a81729423deb8856")] {
        let original:OriginalReport=serde_json::from_value(saved["original"].clone()).unwrap();let c:table::Confirmation=serde_json::from_value(saved["confirmation"].clone()).unwrap();
        assert_eq!(saved["preview"]["fingerprint"],fp);assert_eq!(serde_json::to_value(table::confirmed(&original,&c).unwrap()).unwrap(),saved["preview"]);
        let historical_file:nanfeng_storage::financial_files::FileSummary=serde_json::from_value(saved["file"].clone()).unwrap();assert_eq!(serde_json::to_value(historical_file).unwrap(),saved["file"],"frozen full old FileSummary JSON including its historical id remains exact");
        let (_temp,state,p,scope)=setup();assert_eq!(original.scope,scope);
        let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
        // Seed a historical saved original through the authenticated public repository.
        // A new worker candidate replaces its ephemeral token and is not historical replay.
        let historical_ms=saved["file"]["archive_table_confirmation"]["confirmed_ms"].as_i64().unwrap();
        r.finance.as_mut().unwrap().research_save(&ResearchFact::Original(original.clone()),true,historical_ms).unwrap();
        // The Native facade accepts an injected clock for deterministic replay; do not change the historical audit JSON.
        let result=crate::ledger::execute_context(r.finance.as_mut().unwrap(),crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()},historical_ms,Some(&_temp.path().join("finance")),None).unwrap();let file=result.file.unwrap();
        let actual=serde_json::to_value(&file).unwrap();let fields=actual.as_object().unwrap().keys().chain(saved["file"].as_object().unwrap().keys()).collect::<std::collections::BTreeSet<_>>();let differences=fields.into_iter().filter(|key|actual.get(*key)!=saved["file"].get(*key)).collect::<Vec<_>>();assert_eq!(differences,vec![&"id".to_string()],"replaying into a fresh empty workspace creates a new random source id; every historical source/audit field must remain exact");
        send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),actual);
        raster_crosspage_restore(r,&p,&_temp.path().join("legacy-independent-restore"),&original,&c,&file,None);
    }
    println!("FIELD_PAGES legacy: frozen single-page scan and four-page text PDF original/confirmation/preview/fingerprint plus full historical FileSummary JSON exact; fresh Native facade replay at recorded clock differs only in new random source id; authenticated exact retry and independent restore/reopen");
}
#[test]
#[ignore = "Requires actual three-page PDF with empty middle page and ordinary worker EXE"]
fn archive_trade_table_actual_field_pages_reject_skip_empty_true_page() {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-field-pages-gap-gold.json")).unwrap()).unwrap();let raw=std::fs::read(dir.join("g11-field-pages-gap.pdf")).unwrap();assert_eq!(bytes_hash(&raw),gold["sha256"]);
    let processing=ImageProcessingOptions{rotation_quarters:0,scale_divisor:1};let result=crate::research_pdf_scan::execute_specs(exe.parent().unwrap(),&exe,&raw,"zh-Hans-CN",processing.clone(),false,None,false,None).unwrap();let extracted=crate::research_pdf_scan::freeze(result,"zh-Hans-CN".into(),processing).unwrap();assert_eq!(extracted.pages.len(),3);assert_eq!(extracted.pages[1].byte_start,extracted.pages[1].byte_end);
    let (_temp,state,p,scope)=setup();let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token}).unwrap();let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.pdf_scan.as_mut().unwrap().reviewed=true;
    let original=OriginalReport{id:"6".repeat(32),scope,canonical_source:SourceReference::Archive("synthetic field skip-empty-page denial".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed)};send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let prior:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-field-pages-verified-text-snapshot.json")).unwrap()).unwrap();let mut t:table::Template=serde_json::from_value(prior["preview"]["template"].clone()).unwrap();
    let original_text=prior["original"]["archive_extraction"]["text"].as_str().unwrap();let shift=i64::from(extracted.pages[2].byte_start)-prior["original"]["archive_extraction"]["pages"][1]["byte_start"].as_i64().unwrap();let old_end=original_text.len() as u64;
    for span in &mut t.spans{if span.field=="description"{span.byte_end=(span.byte_end as i64+shift) as u64}else if span.field=="gross"{span.byte_start=(span.byte_start as i64+shift) as u64;span.byte_end=(span.byte_end as i64+shift) as u64}}assert_eq!(old_end as i64+shift,extracted.text.len() as i64);t.row_ranges[0].end_line=(extracted.text.bytes().filter(|b|*b==b'\n').count()+1) as u32;
    let corrections:Vec<table::Correction>=serde_json::from_value(prior["preview"]["corrections"].clone()).unwrap();let reason=send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:t,corrections}).unwrap_err();assert!(reason.contains("空页"),"{reason}");println!("FIELD_PAGES public denial: actual empty true page 2 cannot be silently skipped between fragments 1 and 3");
}
