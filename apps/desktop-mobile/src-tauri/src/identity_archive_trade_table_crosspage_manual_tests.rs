#[test]
#[ignore = "Requires retained failing four-page raster PDF, independent literal gold and ordinary EXE"]
fn archive_trade_table_actual_raster_crosspage_missing_manual_source_finance_restore() {
    use nanfeng_core::archive_trade_table as table;
    let dir=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_DIR").unwrap());
    let exe=std::path::PathBuf::from(std::env::var("NANFENG_ARCHIVE_TABLE_ACTUAL_EXE").unwrap());
    let gold:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("g11-crosspage-contiguous-gold.json")).unwrap()).unwrap();
    let raw=std::fs::read(dir.join("g11-crosspage-contiguous.pdf")).unwrap();assert_eq!(bytes_hash(&raw),gold["sha256"]);
    let processing=ImageProcessingOptions {rotation_quarters:0,scale_divisor:1};
    let result=crate::research_pdf_scan::execute_specs(exe.parent().unwrap(),&exe,&raw,"zh-Hans-CN",processing.clone(),false,None,false,None).unwrap();
    let extracted=crate::research_pdf_scan::freeze(result,"zh-Hans-CN".into(),processing).unwrap();
    assert_eq!(extracted.pages.len(),4);
    for page in &extracted.pages {let body=&extracted.text[page.byte_start as usize..page.byte_end as usize];println!("RETAINED_RASTER page={} frozen={body:?}",page.number);}
    let (_temp,state,p,scope)=setup();
    let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(extracted.clone())).unwrap();
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead {scope:scope.clone(),candidate_id:token}).unwrap();
    let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.pdf_scan.as_mut().unwrap().reviewed=true;
    let original=OriginalReport {id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("retained synthetic raster failure; manually reviewed glyphs, not institution evidence".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(reviewed)};
    send(r,&p,crate::ledger::Request::ResearchSave {fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let mut t:table::Template=serde_json::from_value(serde_json::json!({"source_id":"retained-raster-crosspage","institution":"本人扫描跨页手工模板","version":"v1","columns":table::FIELDS,"lines":[1]})).unwrap();
    let mut corrections=vec![];
    for record in 0..2 {
        let mut start_line=0;let mut end_line=0;
        for part in 0..2 {
            let page=&extracted.pages[record*2+part];let scan=&extracted.pdf_scan.as_ref().unwrap().pages[record*2+part];
            assert_eq!(scan.kind,"ocr_text");assert!(!scan.render_png.is_empty());assert!(scan.extraction.as_ref().unwrap().image_ocr.is_some());
            assert_eq!((scan.render_width,scan.render_height),(1800,700));
            let body=&extracted.text[page.byte_start as usize..page.byte_end as usize];let mut cursor=0;let mut tokens=vec![];
            for value in body.split('\n').filter(|v|!v.trim().is_empty()){let a=cursor+body[cursor..].find(value).unwrap();let b=a+value.len();tokens.push((value,page.byte_start as usize+a,page.byte_start as usize+b));cursor=b;}
            // Independent field positions follow the retained PDF's original creation layout.
            // Freeze the observed omissions, do not pad OCR or shift remaining field identities.
            let field_indices:&[usize]=match (record,part){(0,0)=>&[1,2,3,4],(0,1)=>&[6,8,9,10,11],(1,0)=>&[1,2,3,4,5],_=>&[8,9,10,11,12]};
            assert_eq!(tokens.len(),field_indices.len(),"retained actual page {} no substituted fixture",page.number);
            if part==0 {start_line=(extracted.text[..tokens[0].1].bytes().filter(|b|*b==b'\n').count()+1) as u32;}
            for ((raw,a,b),&field) in tokens.into_iter().zip(field_indices){
                t.spans.push(table::FieldSpan {line:start_line,field:table::FIELDS[field].into(),byte_start:a as u64,byte_end:b as u64});
                let value=gold["records"][record][field].as_str().unwrap();if raw!=value{corrections.push(table::Correction {line:start_line,field:table::FIELDS[field].into(),value:value.into(),reason:"本人对照保留原扫描页与独立字面金标，冻结OCR不改写".into()});}
                end_line=(extracted.text[..b].bytes().filter(|b|*b==b'\n').count()+1) as u32;
            }
        }
        t.row_ranges.push(table::RowRange{line:start_line,end_line});
        let missing_indices:&[usize]=if record==0{&[0,5,7,12]}else{&[0,6,7]};
        for &field in missing_indices {
            let row=if field<6{field}else{field-6} as u32;let box_=[55,25+90*row,215,80+90*row];
            t.missing_fields.push(table::MissingField{line:start_line,field:table::FIELDS[field].into()});
            t.manual_evidence.push(table::ManualEvidence{line:start_line,field:table::FIELDS[field].into(),original_sha256:original.document_sha256.clone(),page:Some((record*2+if field<6{1}else{2}) as u32),original_bounds:box_,value:gold["records"][record][field].as_str().unwrap().into(),reason:"本人核对原扫描页可见字形；OCR未识别，独立字面金标仅用于隔离验收".into()});
        }
    }
    t.lines=t.row_ranges.iter().map(|v|v.line).collect();corrections.sort_by(|a,b|a.line.cmp(&b.line).then(a.field.cmp(&b.field)));
    let mut absent=t.clone();absent.manual_evidence.clear();let raw_preview=table::preview(&original,&absent,&[]).unwrap();assert!(table::csv(&raw_preview).is_err());
    // Public preview is the red seam: the old whole-trade same-page rule rejects this original.
    table::preview(&original,&t,&corrections).expect("same retained raster: missing fields bound to rendered page within explicit crosspage trade range");
    send(r,&p,crate::ledger::Request::ArchiveTradeTablePreview{original_id:original.id.clone(),template:t.clone(),corrections:corrections.clone()}).unwrap();
    let preview=r.finance_result.as_ref().unwrap().archive_trade_table_preview.clone().unwrap();assert!(preview.rows.iter().all(|v|v.issues.is_empty()));
    for (record,row) in preview.rows.iter().enumerate(){for (index,cell) in row.cells.iter().enumerate(){assert_eq!(cell.value,gold["records"][record][index]);assert_eq!(cell.page,Some((record*2+if index<6{1}else{2}) as u32));
        if t.missing_fields.iter().any(|m|m.line==row.line&&m.field==cell.field){assert!(cell.raw.is_empty());assert_eq!((cell.byte_start,cell.byte_end),(None,None));assert!(cell.regions.is_empty());assert!(cell.manual_evidence.is_some());}
        else {let a=cell.byte_start.unwrap() as usize;let b=cell.byte_end.unwrap() as usize;assert_eq!(cell.raw,extracted.text[a..b]);assert!(!cell.regions.is_empty());}
    }}
    for branch in 0..6 {let mut bad=t.clone();match branch{0=>bad.manual_evidence[0].page=Some(3),1=>bad.manual_evidence[0].page=Some(2),2=>bad.manual_evidence[0].original_bounds[2]=1801,3=>bad.manual_evidence[0].original_sha256="f".repeat(64),4=>bad.manual_evidence[0].reason.clear(),_=>bad.row_ranges[0].end_line=bad.row_ranges[0].line+3};assert!(table::preview(&original,&bad,&corrections).is_err(),"unsafe manual mutation {branch}");}
    let c=table::Confirmation{original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),scope:scope.clone(),template:t.clone(),corrections:corrections.clone(),expected_preview:preview.fingerprint.clone(),checked:preview.rows.iter().flat_map(|row|table::FIELDS.map(|field|format!("{}:{field}",row.line))).collect()};
    let mut unchecked=c.clone();unchecked.checked.pop();assert!(send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:unchecked}).is_err());
    let mut stale=c.clone();stale.template.manual_evidence[0].reason.push('!');assert!(table::confirmed(&original,&stale).is_err());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).unwrap();let file=r.finance_result.as_ref().unwrap().file.clone().unwrap();assert!(r.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    send(r,&p,crate::ledger::Request::ArchiveTradeTableConfirm{confirmation:c.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());
    raster_crosspage_restore(r,&p,&_temp.path().join("source-restore"),&original,&c,&file,None);
    send(r,&p,crate::ledger::Request::ArchiveTradeTableReceipt{confirmation:c.clone()}).unwrap();let source_receipt=serde_json::to_value(&r.finance_result).unwrap();
    let finance=raster_crosspage_finance(r,&p,&_temp.path().join("finance-restore"),&original,&c,&file);
    std::fs::write(std::env::var("NANFENG_ARCHIVE_TABLE_CROSSPAGE_MANUAL_SNAPSHOT").unwrap(),serde_json::to_vec(&serde_json::json!({"original":original,"scope":scope,"raw_preview":raw_preview,"preview":preview,"file":file,"confirmation":c,"receipt":source_receipt,"financial":finance,"source_independent_keys":true,"restore_reopen_exact":true})).unwrap()).unwrap();
    println!("RETAINED_RASTER crosspage manual: original 07e51692; 26 gold fields, seven truly missing with null/null/no OCR boxes; source and finance independent keys restore/reopen exact");
}

fn raster_crosspage_restore(r:&mut Runtime<Keys>,p:&Profile,root:&std::path::Path,o:&OriginalReport,c:&nanfeng_core::archive_trade_table::Confirmation,file:&nanfeng_storage::financial_files::FileSummary,account:Option<(&str,&serde_json::Value)>) {
    let backups=root.with_extension("backups");std::fs::create_dir(&backups).unwrap();let ledger=r.finance.as_mut().unwrap();let backup=ledger.backup_finance(&backups).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();let grant=r.cache.offline(&p.key()).unwrap();let keys=Arc::new(Keys::default());assert!(keys.0.lock().unwrap().is_empty());
    let (pending,preview)=nanfeng_storage::financial_recovery::prepare(root,&grant,&package,&material,100).unwrap();let (mut restored,workspace)=pending.confirm(&preview.token,&grant,keys.clone(),101).unwrap();
    for reopen in 0..2 {assert_eq!(restored.archive_table_original(&o.id).unwrap(),*o);assert_eq!(serde_json::to_value(restored.archive_table_receipt(c).unwrap().unwrap()).unwrap(),serde_json::to_value(file).unwrap());if let Some((id,snapshot))=account{assert_eq!(serde_json::to_value(restored.read(id,1_791_158_400_000).unwrap()).unwrap(),*snapshot);assert!(restored.file_receipt(&file.id).unwrap().is_some());}else{assert!(restored.file_receipt(&file.id).unwrap().is_none());}if reopen==0{drop(restored);restored=nanfeng_storage::financial_recovery::open(root,&workspace.id,&grant,keys.clone(),102).unwrap();}}
}

fn raster_crosspage_finance(r:&mut Runtime<Keys>,p:&Profile,root:&std::path::Path,o:&OriginalReport,c:&nanfeng_core::archive_trade_table::Confirmation,file:&nanfeng_storage::financial_files::FileSummary)->serde_json::Value {
    use nanfeng_core::import_batches::{RowChoice,RowDecision};use nanfeng_storage::{ledger_workflow::Input,financial_files::{Mapping,FileDecision}};
    const NOW:i64=1_791_158_400_000;
    let security=r.finance.as_mut().unwrap().define_security("AAPL","XNAS","USD","synthetic raster gold","explicit independent listing, not research scope",nanfeng_core::securities::InstrumentKind::Stock,"America/New_York",1,12).unwrap();
    let ledger=r.finance.as_mut().unwrap();let preview=ledger.preview(Input::Account{label:"raster isolated USD".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"synthetic opening".into()},10).unwrap();let account=ledger.confirm(&preview.token,11).unwrap().result.account.id;
    let mappings=vec![Mapping{group:file.groups[0].id.clone(),account:account.clone(),listing:security.listing.clone()}];
    send(r,p,crate::ledger::Request::FilePrepare{file_id:file.id.clone(),mappings:mappings.clone()}).unwrap();let real_review=r.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();let wall_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let last=nanfeng_core::archive_trade_table::utc_ms("2026-10-03T00:00:00Z").unwrap();if wall_ms<last{assert!(real_review.groups.iter().flat_map(|g|&g.preview.rows).any(|v|v.status==nanfeng_core::import_batches::RowStatus::Invalid));}
    assert!(r.finance.as_mut().unwrap().read(&account,NOW).unwrap().trades.is_empty());
    manual_financial_request(r,p,crate::ledger::Request::FilePrepare{file_id:file.id.clone(),mappings},NOW).unwrap();let review=r.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
    let decisions=review.groups.iter().map(|g|FileDecision{batch_id:g.batch_id.clone(),decisions:g.preview.rows.iter().map(|v|RowDecision{candidate_id:v.row.id.clone(),choice:RowChoice::Import,reason:"independent literal gold and manual scan reviewed in disposable Native acceptance".into()}).collect()}).collect::<Vec<_>>();
    let operation=||crate::ledger::Request::FileConfirm{review_id:review.id.clone(),decisions:decisions.clone()};manual_financial_request(r,p,operation(),NOW).unwrap();let receipt=r.finance_result.as_ref().unwrap().file_receipt.clone().unwrap();manual_financial_request(r,p,operation(),NOW).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().file_receipt.as_ref().unwrap()).unwrap(),serde_json::to_value(&receipt).unwrap());
    let snapshot=r.finance.as_mut().unwrap().read(&account,NOW).unwrap();assert_eq!(snapshot.trades.len(),2);assert_eq!(snapshot.view.cash,"1004.8".parse().unwrap());let value=serde_json::to_value(&snapshot).unwrap();raster_crosspage_restore(r,p,root,o,c,file,Some((&account,&value)));
    println!("RETAINED_RASTER financial wall_ms={wall_ms} controlled_handler_ms={NOW}; real future guard retained; two trades cash=1004.8 source-only before explicit commit");
    serde_json::json!({"review":review,"receipt":receipt,"snapshot":snapshot,"wall_ms":wall_ms,"controlled_handler_ms":NOW,"independent_keys":true,"restore_reopen_exact":true})
}
