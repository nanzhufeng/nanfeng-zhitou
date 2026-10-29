#[test]
#[ignore = "Explicit retained synthetic blank PNG and ordinary credential-free worker"]
fn research_worker_panic_allows_authenticated_retry_review_save_and_reopen() {
    let exe=std::path::PathBuf::from(std::env::var("NF_G16_WORKER_EXE").unwrap());
    let raw=std::fs::read(std::env::var("NF_G16_WORKER_PNG").unwrap()).unwrap();
    let (_temp,state,p,scope)=setup();
    let initial=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|raw,language|crate::research_image_crop::execute_plain(&exe,raw,language,None)).unwrap();
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:initial.clone()}).unwrap();
    let unreviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
    assert!(valid_image_empty(&raw,&unreviewed,false));
    let mut original=OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic worker recovery blank image".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&raw),document:raw.clone(),archive_extraction:Some(unreviewed)};
    assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).is_err());
    drop(guard);
    let missing=exe.with_file_name("synthetic-private-worker-token-account-missing.exe");
    assert!(!missing.exists());
    let pipe_error=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|raw,language|crate::research_image_crop::execute_plain(&missing,raw,language,None)).unwrap_err();
    assert_eq!(pipe_error,"PDF解析隔离进程无法安全启动或回收；未生成正文。");
    println!("G16_WORKER_PIPE_ERROR={}",serde_json::to_string(&pipe_error).unwrap());
    // Only the unstable recognizer boundary is fault-injected. The same
    // authenticated use case and scoped-thread join as the IPC command run.
    let failed=std::thread::scope(|threads|std::thread::Builder::new().stack_size(8*1024*1024).spawn_scoped(threads,||{
        research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|panic!("synthetic-worker-panic"))
    }).unwrap().join());
    assert!(failed.is_err());
    let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    assert!(send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:initial}).is_err());
    assert!(send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).is_err());
    drop(guard);
    let retry=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|raw,language|crate::research_image_crop::execute_plain(&exe,raw,language,None));
    assert!(retry.is_ok(),"same authenticated identity must recover after joined recognizer panic: {retry:?}");
    let token=retry.unwrap();let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
    send(r,&p,crate::ledger::Request::ResearchImageRead{scope:scope.clone(),candidate_id:token}).unwrap();
    let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
    assert!(valid_image_empty(&raw,&reviewed,false));reviewed.image_ocr.as_mut().unwrap().reviewed=true;original.archive_extraction=Some(reviewed);
    send(r,&p,crate::ledger::Request::ResearchSave{fact:Box::new(ResearchFact::Original(original.clone())),authorized:true}).unwrap();
    let grant=r.cache.offline(&p.key()).unwrap();r.finance=None;
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let selection=nanfeng_storage::identity_research::Selection{catalog:scope.catalog,entity:scope.entity,thesis_id:"0".repeat(32),branch:"main".into()};
    send(r,&p,crate::ledger::Request::ResearchView{selection}).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().research_view.as_ref().unwrap().facts,vec![ResearchFact::Original(original)]);
    println!("G16_WORKER_RECOVERY: original worker empty candidate; joined recognizer panic; stale candidate refused; explicit retry review save encrypted reopen preserved; injected worker boundary, not production panic-log acceptance");
}

#[test]
#[ignore = "Explicit retained synthetic blank PNG and ordinary credential-free worker"]
fn research_worker_old_panic_preserves_replacement_scope_job() {
    let exe=std::path::PathBuf::from(std::env::var("NF_G16_WORKER_EXE").unwrap());
    let raw=std::fs::read(std::env::var("NF_G16_WORKER_PNG").unwrap()).unwrap();
    let extraction=crate::research_image_crop::execute_plain(&exe,&raw,"zh-Hans-CN",None).unwrap();
    let (_temp,state,p,scope)=setup();
    {
        let mut guard=state.lock().unwrap();send(guard.as_mut().unwrap(),&p,crate::ledger::Request::DefineSecurity{symbol:"MSFT".into(),venue:"XNAS".into(),currency:"USD".into(),name:"synthetic replacement scope".into(),evidence:"explicit isolated synthetic catalog declaration".into(),kind:nanfeng_core::securities::InstrumentKind::Stock,timezone:"America/New_York".into(),from_ms:1_735_689_600_000}).unwrap();
    }
    let security=state.lock().unwrap().as_mut().unwrap().finance.as_mut().unwrap().securities().unwrap().into_iter().find(|s|s.instrument!=scope.entity).expect("second real synthetic catalog security");
    let replacement=ResearchScope{owner:p.user_id.clone(),catalog:security.catalog,entity:security.instrument};
    let (old_ready_tx,old_ready_rx)=std::sync::mpsc::channel();
    let (panic_tx,panic_rx)=std::sync::mpsc::channel();
    let (new_ready_tx,new_ready_rx)=std::sync::mpsc::channel();
    let (finish_tx,finish_rx)=std::sync::mpsc::channel();
    std::thread::scope(|threads| {
        let state=&state;let p=&p;let scope=&scope;let replacement=&replacement;let raw=&raw;
        let old=std::thread::Builder::new().stack_size(8*1024*1024).spawn_scoped(threads,move|| {
            research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_| {
                let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
                send(r,&p,crate::ledger::Request::ResearchView{selection:nanfeng_storage::identity_research::Selection{catalog:replacement.catalog.clone(),entity:replacement.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()}}).unwrap();
                drop(guard);old_ready_tx.send(()).unwrap();panic_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();panic!("synthetic-old-worker-panic")
            })
        }).unwrap();
        old_ready_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let current=std::thread::Builder::new().stack_size(8*1024*1024).spawn_scoped(threads,move|| {
            research_image::run(&state,p.key(),"old-entry".into(),replacement.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_| {
                new_ready_tx.send(()).unwrap();finish_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();Ok(extraction)
            })
        }).unwrap();
        new_ready_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();panic_tx.send(()).unwrap();assert!(old.join().is_err());
        let competing=research_image::run(&state,p.key(),"old-entry".into(),replacement.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|panic!("must not start a duplicate recognizer"));
        assert_eq!(competing.unwrap_err(),"当前OCR仍在进行，请等待或取消当前会话");
        finish_tx.send(()).unwrap();let token=current.join().unwrap().unwrap();
        let mut guard=state.lock().unwrap();send(guard.as_mut().unwrap(),&p,crate::ledger::Request::ResearchImageRead{scope:replacement.clone(),candidate_id:token}).unwrap();
    });
}
