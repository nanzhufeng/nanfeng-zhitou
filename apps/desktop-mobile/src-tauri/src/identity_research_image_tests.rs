mod research_image_contract {
 use super::*;
 use nanfeng_core::research::*;
 include!("identity_research_orientation_tests.rs");
 include!("identity_research_crop_tests.rs");
 include!("identity_research_rectification_tests.rs");
 include!("identity_research_pdf_orientation_tests.rs");
 include!("identity_research_pdf_crop_tests.rs");
 include!("identity_research_pdf_rectification_tests.rs");
 include!("identity_archive_trade_table_tests.rs");
 include!("identity_archive_readback_privacy_tests.rs");
 include!("identity_research_worker_recovery_tests.rs");
 include!("identity_archive_mapping_template_tests.rs");
 include!("identity_archive_template_readback_tests.rs");
 include!("identity_archive_trade_table_empty_image_tests.rs");
 include!("identity_archive_trade_table_actual_tests.rs");
 fn setup()->(tempfile::TempDir,Mutex<Option<Runtime<Keys>>>,Profile,ResearchScope){
  let(temp,mut r,p)=runtime();r.mode="offline".into();
  let lease=r.access_id.clone();r.act(Request::Finance{key:p.key(),access_id:lease,operation:Box::new(crate::ledger::Request::Open{create:true})}).unwrap();
  let security=r.finance.as_mut().unwrap().securities().unwrap().remove(0);
  let scope=ResearchScope{owner:p.user_id.clone(),catalog:security.catalog,entity:security.instrument};
  (temp,Mutex::new(Some(r)),p,scope)
 }
 fn send(r:&mut Runtime<Keys>,p:&Profile,operation:crate::ledger::Request)->Result<(),String>{r.act(Request::Finance{key:p.key(),access_id:r.access_id.clone(),operation:Box::new(operation)})}
 fn raw()->Vec<u8>{std::fs::read(std::env::var("NANFENG_RESEARCH_IMAGE_FIXTURE").expect("synthetic PNG only")).unwrap()}
 #[test]
 #[ignore="Explicit synthetic PDF fixtures and ordinary credential-free worker EXE"]
 fn scan_archive_native_exact_candidate_save_reopen_and_evidence_source_snapshot(){
  let exe=std::path::PathBuf::from(std::env::var("NANFENG_SCAN_WORKER_EXE").unwrap());let mut snapshots=vec![];
  for (name,options) in [("NANFENG_SCAN_PDF_FIXTURE",ImageProcessingOptions{rotation_quarters:0,scale_divisor:1}),("NANFENG_SCAN_EXTRA_FIXTURE",ImageProcessingOptions{rotation_quarters:2,scale_divisor:2})]{
   let raw=std::fs::read(std::env::var(name).unwrap()).unwrap();let(_temp,state,p,scope)=setup();
   let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|raw,language|{
    assert!(state.try_lock().is_ok());let result=crate::research_pdf_scan::execute(exe.parent().unwrap(),&exe,raw,language,options.clone())?;
    crate::research_pdf_scan::freeze(result,language.into(),options.clone())
   }).unwrap();
   let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
   send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token.clone()}).unwrap();
   let mut x=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();let s=x.pdf_scan.as_ref().unwrap();assert_eq!(s.candidate_id,token);assert!(!s.reviewed);assert_eq!(s.processing,options);assert!(valid_pdf_scan(&raw,&x,false));
   if name=="NANFENG_SCAN_PDF_FIXTURE"{assert_eq!(s.pages.len(),6);assert_eq!(s.pages[4].kind,"blank");assert_eq!(s.pages[5].kind,"text_layer");assert_eq!(s.pages[5].number,6);assert!(s.pages[..4].iter().all(|p|p.kind=="ocr_text"));}
   else{assert_eq!(s.pages.len(),4);assert_eq!((s.pages[0].render_width,s.pages[0].render_height),(1601,451));assert_eq!((s.pages[0].processed_width,s.pages[0].processed_height),(800,225));assert_eq!(s.pages[1].kind,"ocr_complete_empty");assert_eq!(s.pages[1].crop_box_millipoints,[0,0,100000,80000]);assert_eq!((s.pages[1].processed_width,s.pages[1].processed_height),(100,80));}
   let mut o=OriginalReport{id:uuid::Uuid::new_v4().simple().to_string(),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic scan, no financial original".into()),published_ms:1,collected_ms:2,document:raw.clone(),document_sha256:bytes_hash(&raw),archive_extraction:Some(x.clone())};
   assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:true}).is_err());
   x.pdf_scan.as_mut().unwrap().reviewed=true;o.archive_extraction=Some(x.clone());
   for change in 0..5 {let mut forged=o.clone();let scan=forged.archive_extraction.as_mut().unwrap().pdf_scan.as_mut().unwrap();match change{0=>scan.candidate_id="f".repeat(32),1=>scan.pages[0].crop_box_millipoints[0]+=1,2=>scan.pages[1].text.push('伪'),3=>scan.processing.scale_divisor=if options.scale_divisor==1{2}else{1},_=>scan.pages[0].render_png[0]^=1};assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(forged)),authorized:true}).is_err());}
   assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:false}).is_err());
   send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:true}).unwrap();
   let position=x.pages.iter().rev().find(|p|p.byte_start<p.byte_end).unwrap().clone();
   let evidence=ResearchEvidence{id:uuid::Uuid::new_v4().simple().to_string(),scope:scope.clone(),original_report_id:o.id.clone(),source:o.canonical_source.clone(),title:"synthetic manually selected PDF evidence".into(),author:"synthetic".into(),published_ms:1,collected_ms:3,applicable_from_ms:1,applicable_to_ms:None,
    locator:EvidenceLocator{label:format!("PDF page {} UTF-8 text",position.number),byte_start:position.byte_start,byte_end:position.byte_end},archive_text_reference:Some(ArchiveTextReference{original_sha256:o.document_sha256.clone(),parser_version:PDF_SCAN_VERSION.into(),format:"pdf".into(),positions:vec![position]}),document:x.text.as_bytes().to_vec(),document_sha256:x.text_sha256.clone(),kind:EvidenceKind::PublicFact,extraction:ExtractionMethod::Manual,model:None,supersedes:None};
   let mut foreign=evidence.clone();foreign.scope.owner="f".repeat(32);assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Evidence(foreign)),authorized:true}).is_err());
   let mut wrong_page=evidence.clone();wrong_page.archive_text_reference.as_mut().unwrap().positions[0].number=1;assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Evidence(wrong_page)),authorized:true}).is_err());
   send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Evidence(evidence.clone())),authorized:true}).unwrap();
   let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;let mut reopened=nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap();
   let view=reopened.research_view(&nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},100).unwrap();assert_eq!(view.facts,vec![ResearchFact::Original(o.clone()),ResearchFact::Evidence(evidence)]);assert!(view.report.publications.is_empty());assert!(view.report.candidates_pending.is_empty());
   println!("SCAN_ARCHIVE_REOPEN fixture={name} pages={} bytes={} owner={} encrypted=true",x.pages.len(),x.text.len(),scope.owner);
   snapshots.push(serde_json::json!({"fixture":name,"original":o}));
  }
  std::fs::write(std::env::var("NANFENG_SCAN_ARCHIVE_OUTPUT").unwrap(),serde_json::to_vec_pretty(&snapshots).unwrap()).unwrap();
 }
 #[test]
 #[ignore="Explicit saved synthetic worker result, no new worker invocation"]
 fn scan_archive_late_identity_lease_scope_readonly_and_old_candidate_refused(){
  let raw=std::fs::read(std::env::var("NANFENG_SCAN_PDF_FIXTURE").unwrap()).unwrap();
  let binary=std::fs::read(std::env::var("NANFENG_SCAN_SAVED_RESULT").unwrap()).unwrap();
  let result=crate::research_pdf_scan::freeze(crate::research_pdf_scan::decode_result(&binary).unwrap(),"zh-Hans-CN".into(),ImageProcessingOptions{rotation_quarters:0,scale_divisor:1}).unwrap();assert!(valid_pdf_scan(&raw,&result,false));
  for change in 0..4{let(_temp,state,p,scope)=setup();let outcome=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|{
   let mut guard=state.try_lock().unwrap();let r=guard.as_mut().unwrap();match change{0=>r.lock(),1=>r.access_id="new-entry".into(),2=>{let mut s=scope.clone();s.entity="d".repeat(32);send(r,&p,crate::ledger::Request::ResearchView{selection:nanfeng_storage::identity_research::Selection{catalog:s.catalog,entity:s.entity,thesis_id:"0".repeat(32),branch:"main".into()}}).ok();},_=>r.finance_workspace=Some("e".repeat(32))};Ok(result.clone())
  });assert!(outcome.is_err(),"late branch {change}");assert!(state.lock().unwrap().as_ref().unwrap().research_image_pending.is_none());}
  let(_temp,state,p,scope)=setup();let old=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(result.clone())).unwrap();let new=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw,"zh-Hans-CN".into(),|_,_|Ok(result)).unwrap();
  let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();assert!(send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:old}).is_err());send(r,&p,crate::ledger::Request::ResearchImageRead{scope,candidate_id:new}).unwrap();
 }
 #[test]
 #[ignore="Explicit generated synthetic PNG fixture; run with NANFENG_RESEARCH_IMAGE_FIXTURE and --include-ignored"]
 fn actual_png_candidate_requires_review_exact_receipt_and_reopens_encrypted_original(){
  reviewed_candidate_reopens(raw(),"png");
 }
 #[test]
 #[ignore="Explicit generated synthetic JPEG fixture; run with NANFENG_RESEARCH_JPEG_FIXTURE and --include-ignored"]
 fn actual_jpeg_candidate_requires_review_exact_receipt_and_reopens_encrypted_original(){
  let raw=std::fs::read(std::env::var("NANFENG_RESEARCH_JPEG_FIXTURE").expect("explicit synthetic JPEG fixture")).unwrap();
  let mut metadata=raw.clone();metadata.splice(2..2,[0xff,0xe1,0,4,0,0]);assert!(crate::research_image_ocr::recognize(&metadata,"zh-Hans-CN").is_err());
  reviewed_candidate_reopens(raw,"jpeg");
 }
 fn reviewed_candidate_reopens(raw:Vec<u8>,format:&str){
  reviewed_processed_candidate_reopens(raw,format,None);
 }
 fn reviewed_processed_candidate_reopens(raw:Vec<u8>,format:&str,options:Option<ImageProcessingOptions>)->ArchiveExtraction{
  let(_temp,state,p,scope)=setup();
  let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|bytes,language|{
   assert!(state.try_lock().is_ok(),"recognition must not hold identity mutex");crate::research_image_ocr::recognize_processed(bytes,language,options.as_ref())
  }).unwrap();
  let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
  send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token.clone()}).unwrap();
  let mut x=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
  assert_eq!(x.format,format);let(w,h)=image_dimensions(&raw,format).unwrap();assert_eq!(x.image_ocr.as_ref().unwrap().width,w);assert_eq!(x.image_ocr.as_ref().unwrap().height,h);
  if let Some(o)=&options {
   let image=x.image_ocr.as_ref().unwrap();let p=image.processing.as_ref().unwrap();assert_eq!(p.rotation_quarters,o.rotation_quarters);assert_eq!(p.scale_divisor,o.scale_divisor);
   let(rw,rh)=if o.rotation_quarters%2==0{(w,h)}else{(h,w)};
   assert_eq!((p.processed_width,p.processed_height),((rw/o.scale_divisor).max(1),(rh/o.scale_divisor).max(1)));
   for(word,bounds)in image.words.iter().zip(&p.processed_bounds){
    let [l,t,r,b]=*bounds;let(l,t,r,b)=(l*rw/p.processed_width,t*rh/p.processed_height,(r*rw).div_ceil(p.processed_width),(b*rh).div_ceil(p.processed_height));
    let expected=match o.rotation_quarters{0=>[l,t,r,b],1=>[t,h-r,b,h-l],2=>[w-r,h-b,w-l,h-t],3=>[w-b,l,w-t,r],_=>unreachable!()};assert_eq!(word.bounds,expected);
   }
   let mut forged=x.clone();forged.image_ocr.as_mut().unwrap().processing.as_mut().unwrap().scale_divisor=1;
   assert!(!valid_image_ocr(&raw,&forged,false));
  }else{assert!(x.image_ocr.as_ref().unwrap().processing.is_none())}
  let compact=x.text.replace(' ',"");assert!(compact.contains("本地研究合成资料"));assert!(compact.contains("123"));assert!(compact.contains("456"));
  println!("ACTUAL_LOCAL_IMAGE format={} lines={} words={} bytes={}",format,x.paragraphs.len(),x.image_ocr.as_ref().unwrap().words.len(),x.text.len());
  assert_eq!(x.image_ocr.as_ref().unwrap().candidate_id,token);
  let mut o=OriginalReport{id:uuid::Uuid::new_v4().simple().to_string(),scope:scope.clone(),canonical_source:SourceReference::Archive(format!("synthetic local {format}; no financial original")),published_ms:1,collected_ms:2,document:raw.clone(),document_sha256:bytes_hash(&raw),archive_extraction:Some(x.clone())};
  assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:true}).is_err());
  x.image_ocr.as_mut().unwrap().reviewed=true;o.archive_extraction=Some(x.clone());
  let mut forged=o.clone();forged.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().words[0].bounds[2]+=1;
  assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(forged)),authorized:true}).is_err());
  assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:false}).is_err());
  if options.is_some(){let mut forged=o.clone();forged.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().processing.as_mut().unwrap().processed_bounds[0][0]+=1;assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(forged)),authorized:true}).is_err());}
  send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(o.clone())),authorized:true}).unwrap();
  let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
  let mut reopened=nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap();
  let selection=nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()};
  let view=reopened.research_view(&selection,100).unwrap();assert_eq!(view.facts,vec![ResearchFact::Original(o)]);
  assert!(view.report.candidates_pending.is_empty());assert!(view.report.publications.is_empty());
  x
 }
 #[test]
 #[ignore="Explicit generated directional PNG/JPEG fixtures and output; run with NANFENG_RESEARCH_TRANSFORM_DIR/OUTPUT and --include-ignored"]
 fn actual_directional_and_half_scale_candidates_reopen_with_both_frozen_coordinates(){
  let dir=std::path::PathBuf::from(std::env::var("NANFENG_RESEARCH_TRANSFORM_DIR").expect("synthetic directional fixture directory"));let mut snapshots=vec![];
  for(format,suffix)in [("png","png"),("jpeg","jpg")] {
   for rotation in 0..4 {let path=dir.join(format!("g11-transform-r{rotation}.{suffix}"));let raw=std::fs::read(&path).unwrap();let q=(4-rotation)%4;
    let extraction=reviewed_processed_candidate_reopens(raw,format,Some(ImageProcessingOptions{rotation_quarters:q,scale_divisor:2}));
    snapshots.push(serde_json::json!({"fixture":path,"extraction":extraction}));
   }
  }
  let path=dir.join("g11-transform-odd-r1.png");let raw=std::fs::read(&path).unwrap();
  let extraction=reviewed_processed_candidate_reopens(raw,"png",Some(ImageProcessingOptions{rotation_quarters:3,scale_divisor:2}));snapshots.push(serde_json::json!({"fixture":path,"extraction":extraction}));
  std::fs::write(std::env::var("NANFENG_RESEARCH_TRANSFORM_OUTPUT").expect("explicit synthetic snapshot output"),serde_json::to_vec_pretty(&snapshots).unwrap()).unwrap();
 }
 #[test]
 #[ignore="Explicit generated synthetic PNG fixture; run with NANFENG_RESEARCH_IMAGE_FIXTURE and --include-ignored"]
 fn locked_changed_lease_scope_and_readonly_refuse_late_ocr_and_old_receipt_cannot_read_new_candidate(){
  let raw=raw();let result=crate::research_image_ocr::recognize(&raw,"zh-Hans-CN").unwrap();
  for change in 0..4 {
   let(_temp,state,p,scope)=setup();
   let outcome=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|{
    let mut guard=state.try_lock().expect("lock free OCR");let r=guard.as_mut().unwrap();
    match change {0=>r.lock(),1=>r.access_id="changed-entry".into(),2=>{let mut s=scope.clone();s.entity="d".repeat(32);send(r,&p,crate::ledger::Request::ResearchView{selection:nanfeng_storage::identity_research::Selection{catalog:s.catalog,entity:s.entity,thesis_id:"0".repeat(32),branch:"main".into()}}).ok();},_=>r.finance_workspace=Some("e".repeat(32))};Ok(result.clone())
   });assert!(outcome.is_err(),"late branch {change}");assert!(state.lock().unwrap().as_ref().unwrap().research_image_pending.is_none());
  }
  let(_temp,state,p,scope)=setup();
  let old=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(result.clone())).unwrap();
  let new=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw,"zh-Hans-CN".into(),|_,_|Ok(result)).unwrap();assert_ne!(old,new);
  let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
  assert!(send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:old}).is_err());
  send(r,&p,crate::ledger::Request::ResearchImageRead{scope,candidate_id:new}).unwrap();
 }
}
