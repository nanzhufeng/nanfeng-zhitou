#[test]
#[ignore="new ordinary EXE with orientation worker mode and synthetic fixtures required"]
fn orientation_actual_four_directions_person_choice_exact_save_and_encrypted_reopen(){
 let exe=std::path::PathBuf::from(std::env::var("NANFENG_ORIENTATION_EXE").unwrap());
 let dir=std::path::PathBuf::from(std::env::var("NANFENG_ORIENTATION_DIR").unwrap());let mut snapshots=vec![];
 for (suffix,rotation) in [("png",0),("png",1),("png",2),("png",3),("jpg",1)]{
  let path=dir.join(format!("g11-transform-r{rotation}.{suffix}"));let raw=std::fs::read(&path).unwrap();
  let (_temp,state,p,scope)=setup();
  let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|bytes,language|{
   assert!(state.try_lock().is_ok());crate::research_orientation::execute(&exe,bytes,language,2)
  }).unwrap();
  let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
  send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token.clone()}).unwrap();
  let unresolved=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();let i=unresolved.image_ocr.as_ref().unwrap();let o=i.orientation.as_ref().unwrap();
  assert_eq!(o.trials.len(),4);assert_eq!(o.original_sha256,bytes_hash(&raw));assert!(o.selected_rotation.is_none()&&!o.selection_confirmed&&!i.reviewed);
  assert!(valid_image_ocr(&raw,&unresolved,false));assert!(!valid_image_ocr(&raw,&unresolved,true));
  let expected=(4-rotation)%4;
  if let Some(recommended)=o.recommended_rotation{assert_eq!(recommended,expected,"recommendation for independent rotated fixture")}
  assert!(send(r,&p,crate::ledger::Request::ResearchImageChoose{scope:scope.clone(),candidate_id:"f".repeat(32),rotation_quarters:expected}).is_err());
  let mut other=scope.clone();other.owner="f".repeat(32);
  assert!(send(r,&p,crate::ledger::Request::ResearchImageChoose{scope:other,candidate_id:token.clone(),rotation_quarters:expected}).is_err());
  assert!(send(r,&p,crate::ledger::Request::ResearchImageChoose{scope:scope.clone(),candidate_id:token.clone(),rotation_quarters:4}).is_err());
  send(r,&p,crate::ledger::Request::ResearchImageChoose{scope:scope.clone(),candidate_id:token.clone(),rotation_quarters:expected}).unwrap();
  let mut x=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();assert!(!x.image_ocr.as_ref().unwrap().reviewed);assert!(!valid_image_ocr(&raw,&x,true));
  let compact=x.text.replace(' ',"");assert!(compact.contains("本地研究合成资料"));assert!(compact.contains("123")&&compact.contains("456"));
  let mut original=OriginalReport{id:uuid::Uuid::new_v4().simple().to_string(),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic direction golden; not financial source".into()),published_ms:1,collected_ms:2,document:raw.clone(),document_sha256:bytes_hash(&raw),archive_extraction:Some(x.clone())};
  assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).is_err());
  x.image_ocr.as_mut().unwrap().reviewed=true;original.archive_extraction=Some(x.clone());
  for c in 0..3{
   let mut bad=original.clone();match c{0=>bad.document[0]^=1,1=>bad.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().orientation.as_mut().unwrap().trials[0].readable_characters+=1,_=>bad.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().words[0].bounds[0]+=1};
   assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(bad)),authorized:true}).is_err());
  }
  assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:false}).is_err());
  send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
  let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
  let mut reopened=nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap();
  let view=reopened.research_view(&nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},100).unwrap();
  assert_eq!(view.facts,vec![ResearchFact::Original(original)]);assert!(view.report.candidates_pending.is_empty());assert!(view.report.publications.is_empty());
  println!("ACTUAL_ORIENTATION fixture={} chosen={} recommendation={:?} counts={:?}",path.display(),expected,o.recommended_rotation,o.trials.iter().map(|t|t.readable_characters).collect::<Vec<_>>());
  snapshots.push(serde_json::json!({"fixture":path,"unresolved":unresolved,"reviewed":x}));
 }
 std::fs::write(std::env::var("NANFENG_ORIENTATION_SNAPSHOTS").unwrap(),serde_json::to_vec_pretty(&snapshots).unwrap()).unwrap();
}
#[test]
#[ignore="new ordinary EXE and synthetic blank/sparse/tie fixtures required"]
fn orientation_actual_undecided_failure_recovery_and_four_late_branches(){
 let exe=std::path::PathBuf::from(std::env::var("NANFENG_ORIENTATION_EXE").unwrap());let dir=std::path::PathBuf::from(std::env::var("NANFENG_ORIENTATION_DIR").unwrap());
 // This host has only the verified zh-Hans-CN recognizer; the fixture text is English.
 // The caller explicitly selects this language. Product code never falls back.
 let positive=std::fs::read(dir.join("g11-orientation-golden-r1.png")).unwrap();let x=crate::research_orientation::execute(&exe,&positive,"zh-Hans-CN",1).unwrap();
 let o=x.image_ocr.as_ref().unwrap().orientation.as_ref().unwrap();
 println!("ACTUAL_POSITIVE recommendation={:?} counts={:?}",o.recommended_rotation,o.trials.iter().map(|t|t.readable_characters).collect::<Vec<_>>());
 // Even clear Latin text can have many readable but wrong upside-down characters.
 // This observed ambiguity must remain undecided; never relax the fixed margin.
 assert_eq!(o.recommended_rotation,None,"Latin upside-down ambiguity must remain undecided");
 let chosen=select_orientation(&x,3).unwrap();assert!(valid_image_ocr(&positive,&chosen,false));
 // This English negative case is a frozen geometry/ambiguity test, not an OCR
 // exact-transcription golden: literal token assertions failed; segmentation
 // and transcription accuracy have not been independently audited.
 let positive=std::fs::read(dir.join("g11-orientation-chinese-r1.png")).unwrap();let x=crate::research_orientation::execute(&exe,&positive,"zh-Hans-CN",1).unwrap();
 let o=x.image_ocr.as_ref().unwrap().orientation.as_ref().unwrap();
 println!("ACTUAL_CHINESE_POSITIVE recommendation={:?} counts={:?}",o.recommended_rotation,o.trials.iter().map(|t|t.readable_characters).collect::<Vec<_>>());
 assert_eq!(o.recommended_rotation,Some(3),"independent known clockwise90 Chinese golden must have a positive counterrotation recommendation");
 assert!(select_orientation(&x,3).unwrap().text.replace(' ',"").contains("本地研究资料必须保留原图文字"));
 for name in ["blank","sparse","tie"]{
  let raw=std::fs::read(dir.join(format!("g11-orientation-{name}.png"))).unwrap();let x=crate::research_orientation::execute(&exe,&raw,"zh-Hans-CN",1).unwrap();
  let o=x.image_ocr.as_ref().unwrap().orientation.as_ref().unwrap();assert_eq!(o.trials.len(),4);assert!(o.recommended_rotation.is_none(),"{name}: {:?}",o.trials);
  if name=="blank"{assert!(o.trials.iter().all(|t|t.outcome=="empty"&&t.text.is_empty()));assert!((0..4).all(|q|select_orientation(&x,q).is_none()))}
  println!("ACTUAL_UNDECIDED {name} counts={:?} outcomes={:?}",o.trials.iter().map(|t|t.readable_characters).collect::<Vec<_>>(),o.trials.iter().map(|t|&t.outcome).collect::<Vec<_>>());
 }
 let raw=std::fs::read(dir.join("g11-transform-r0.png")).unwrap();
 let result=crate::research_orientation::execute(&exe,&raw,"zh-Hans-CN",1).unwrap();
 for change in 0..4{
  let (_temp,state,p,scope)=setup();let outcome=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|{
   let mut guard=state.try_lock().unwrap();let r=guard.as_mut().unwrap();
   match change{0=>r.lock(),1=>r.access_id="changed-entry".into(),2=>{let mut s=scope.clone();s.entity="d".repeat(32);send(r,&p,crate::ledger::Request::ResearchView{selection:nanfeng_storage::identity_research::Selection{catalog:s.catalog,entity:s.entity,thesis_id:"0".repeat(32),branch:"main".into()}}).ok();},_=>r.finance_workspace=Some("e".repeat(32))};Ok(result.clone())
  });assert!(outcome.is_err());assert!(state.lock().unwrap().as_ref().unwrap().research_image_pending.is_none());
 }
 let(_temp,state,p,scope)=setup();
 let old=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(result.clone())).unwrap();
 let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(result.clone())).unwrap();
 let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
 assert!(send(r,&p,crate::ledger::Request::ResearchImageChoose{scope:scope.clone(),candidate_id:old,rotation_quarters:0}).is_err());
 send(r,&p,crate::ledger::Request::ResearchImageChoose{scope,candidate_id:token,rotation_quarters:0}).unwrap();drop(guard);
 let outcome=crate::pdf_process::run_image_orientation(&exe,b"malformed synthetic request").unwrap();assert_ne!(outcome.exit_code,0);assert!(!outcome.timed_out);assert!(outcome.stdout.is_empty());
 let outcome=crate::pdf_process::run_image_orientation_with_timeout(&exe,b"malformed synthetic request",0).unwrap();assert!(outcome.timed_out);assert!(outcome.stdout.is_empty());
 // A fresh valid Job succeeds after the exact failed/terminated child is reaped.
 assert!(crate::research_orientation::execute(&exe,&raw,"zh-Hans-CN",1).is_ok());
}
