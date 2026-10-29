mod fund_account_ocr_contract {
    use super::*;
    use crate::ledger::Request as F;
    use nanfeng_core::{fund_platforms::FundPlatform,research::*};
    use nanfeng_storage::fund_account_originals::{Scope,Original,Document};
    fn send(r:&mut Runtime<Keys>,p:&Profile,op:F)->Result<(),String>{r.act(Request::Finance{key:p.key(),access_id:r.access_id.clone(),operation:Box::new(op)})}
    fn setup()->(tempfile::TempDir,Mutex<Option<Runtime<Keys>>>,Profile,Scope){
        let(t,mut r,p)=runtime();r.mode="offline".into();send(&mut r,&p,F::Open{create:true}).unwrap();
        let profile=r.finance.as_mut().unwrap().configure_fund_account(FundPlatform::Southern,None,"synthetic account A".into(),true,"local review".into(),true,10).unwrap();
        send(&mut r,&p,F::FundAccountOriginalScope{profile_id:profile.id}).unwrap();
        let scope=r.finance_result.as_ref().unwrap().fund_account_original_scope.clone().unwrap();
        (t,Mutex::new(Some(r)),p,scope)
    }
    fn original(scope:Scope,raw:Vec<u8>,x:ArchiveExtraction)->Original{Original{id:uuid::Uuid::new_v4().simple().to_string(),scope,canonical_source:SourceReference::Archive("synthetic account local original".into()),published_ms:1,collected_ms:20,document_sha256:bytes_hash(&raw),document:raw,archive_extraction:Some(x)}}
    fn archive(o:Original)->F{F::FundAccountOriginalArchive{profile_id:o.scope.profile_id.clone(),original:Box::new(o),authorized:true}}
    fn image(format:&str)->Vec<u8>{std::fs::read(std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_OCR_ROOT").unwrap()).join(format!("g11-synthetic-research.{format}"))).unwrap()}
    #[test]
    fn account_ocr_formats_authenticated_save_reopen_and_empty_keys_readonly_restore(){
        let(t,state,p,scope)=setup();let mut originals=vec![];
        let before={let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();serde_json::to_value(r.finance.as_mut().unwrap().fund_view().unwrap()).unwrap()};
        let mut fixtures:Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read(std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_OCR_ROOT").unwrap()).join("g09-account-format-fixtures.json")).unwrap()).unwrap();
        let receipt:serde_json::Value=serde_json::from_slice(&std::fs::read(std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_OCR_ROOT").unwrap()).join("windows-release-build.json")).unwrap()).unwrap();
        let resources=std::path::PathBuf::from(receipt["resources"].as_str().unwrap());let package=resources.join("pdf-parser");let library=package.join("library");
        let raw=std::fs::read(std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_OCR_ROOT").unwrap()).join("g09-account-text-layer.pdf")).unwrap();
        let parsed=crate::pdf_process::run(&resources.join("identity-service/node.exe"),&package.join("src/worker.mjs"),&library,&[library.to_str().unwrap().into()],&raw).unwrap();
        assert_eq!(parsed.exit_code,0);assert!(!parsed.timed_out&&!parsed.pipe_limit_hit);let x:ArchiveExtraction=serde_json::from_slice(&parsed.stdout).unwrap();assert_eq!(x.parser_version,"pdfjs-6.3.289-text-layer-v1");assert_eq!(x.text,"Synthetic PDF original\nProfit & risk: isolated test only.");
        fixtures.push(serde_json::json!({"name":"pdf-text-layer","document":raw,"extraction":x}));
        for extension in ["png","jpg"]{let raw=image(extension);let x=crate::research_image_ocr::recognize(&raw,"zh-Hans-CN").unwrap();fixtures.push(serde_json::json!({"name":extension,"document":raw,"extraction":x}));}
        for fixture in fixtures {
            let raw:Vec<u8>=serde_json::from_value(fixture["document"].clone()).unwrap();let mut x:ArchiveExtraction=serde_json::from_value(fixture["extraction"].clone()).unwrap();
            if research_image::needs_candidate(Some(&x)) {
                if let Some(s)=&mut x.pdf_scan{s.reviewed=false}else{x.image_ocr.as_mut().unwrap().reviewed=false}
                let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(x)).unwrap();
                let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
                send(r,&p,F::FundAccountImageRead{scope:scope.clone(),candidate_id:token}).unwrap();x=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
                assert!(send(r,&p,archive(original(scope.clone(),raw.clone(),x.clone()))).is_err(),"unreviewed must refuse");
                if let Some(s)=&mut x.pdf_scan{s.reviewed=true}else{x.image_ocr.as_mut().unwrap().reviewed=true}
            }
            let o=original(scope.clone(),raw,x);
            let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();
            let mut forged=o.clone();forged.archive_extraction.as_mut().unwrap().text.push('!');assert!(send(r,&p,archive(forged)).is_err());
            send(r,&p,archive(o.clone())).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_account_original.as_ref(),Some(&o));
            send(r,&p,archive(o.clone())).unwrap();originals.push(o);
        }
        let mut guard=state.lock().unwrap();let r=guard.as_mut().unwrap();let grant=r.cache.offline(&p.key()).unwrap();
        assert_eq!(serde_json::to_value(r.finance.as_mut().unwrap().fund_view().unwrap()).unwrap(),before);
        let backup=r.finance.as_mut().unwrap().backup_finance(&t.path().join("backup")).unwrap();let code=r.finance.as_mut().unwrap().reveal_recovery(&backup.id).unwrap();r.finance=None;
        let mut reopened=nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap();
        for o in &originals{assert!(matches!(reopened.fund_original_document(&scope.profile_id,&o.id).unwrap(),Document::Account(saved) if saved==*o));}
        assert_eq!(serde_json::to_value(reopened.fund_view().unwrap()).unwrap(),before);drop(reopened);
        let root=t.path().join("recovered");let(pending,preview)=nanfeng_storage::financial_recovery::prepare(&root,&grant,&std::fs::read(backup.package_path).unwrap(),&code,30).unwrap();
        let empty=Arc::new(Keys::default());let(copy,workspace)=pending.confirm(&preview.token,&grant,empty.clone(),31).unwrap();drop(copy);
        let mut copy=nanfeng_storage::financial_recovery::open(&root,&workspace.id,&grant,empty,32).unwrap();
        for o in &originals{assert!(matches!(copy.fund_original_document(&scope.profile_id,&o.id).unwrap(),Document::Account(saved) if saved==*o));assert!(copy.archive_fund_account_original(&scope.profile_id,o,true,40).is_err());let mut new=o.clone();new.id=uuid::Uuid::new_v4().simple().to_string();assert!(copy.archive_fund_account_original(&scope.profile_id,&new,true,40).is_err());}
        assert_eq!(serde_json::to_value(copy.fund_view().unwrap()).unwrap(),before);
        std::fs::write(std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_OCR_ROOT").unwrap()).join("g09-account-ocr-native-snapshot.json"),serde_json::to_vec(&serde_json::json!({"scope":scope,"originals":originals,"fund_view":before})).unwrap()).unwrap();
    }
    #[test]
    fn account_ocr_late_session_profile_scope_and_wrong_candidate_refused(){
        let raw=image("png");let x=crate::research_image_ocr::recognize(&raw,"zh-Hans-CN").unwrap();
        for change in 0..5 {
            let(_t,state,p,scope)=setup();
            let out=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|{
                let mut g=state.try_lock().expect("recognizer must release lock");let r=g.as_mut().unwrap();
                match change{0=>r.lock(),1=>r.access_id="changed".into(),2=>r.finance_workspace=Some("e".repeat(32)),3=>{
                    r.finance.as_mut().unwrap().configure_fund_account(scope.platform,Some(scope.account_reference.clone()),"synthetic account A".into(),true,"local review".into(),true,25).unwrap();
                },_=>{let b=r.finance.as_mut().unwrap().configure_fund_account(scope.platform,None,"synthetic B".into(),true,"local review".into(),true,25).unwrap();send(r,&p,F::FundAccountOriginalScope{profile_id:b.id}).unwrap();}}
                Ok(x.clone())
            });assert!(out.is_err(),"late change {change}");assert!(state.lock().unwrap().as_ref().unwrap().research_image_pending.is_none());
        }
        let(_t,state,p,scope)=setup();let old=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(x.clone())).unwrap();
        let new=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(x.clone())).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        assert!(send(r,&p,F::FundAccountImageRead{scope:scope.clone(),candidate_id:old}).is_err());
        let mut foreign=scope.clone();foreign.owner="f".repeat(32);assert!(send(r,&p,F::FundAccountImageRead{scope:foreign,candidate_id:new.clone()}).is_err());
        assert!(r.research_image_pending.is_none());drop(g);
        let new=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(x.clone())).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
        send(r,&p,F::FundAccountImageRead{scope:scope.clone(),candidate_id:new.clone()}).unwrap();let mut reviewed=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();reviewed.image_ocr.as_mut().unwrap().reviewed=true;
        let o=original(scope.clone(),raw.clone(),reviewed);let mut forged=o.clone();forged.document.push(0);forged.document_sha256=bytes_hash(&forged.document);assert!(send(r,&p,archive(forged)).is_err());
        let mut token=o.clone();token.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().candidate_id="f".repeat(32);assert!(send(r,&p,archive(token)).is_err());
        let security=r.finance.as_mut().unwrap().securities().unwrap().remove(0);assert!(send(r,&p,F::ResearchImageRead{scope:ResearchScope{owner:p.user_id.clone(),catalog:security.catalog,entity:security.instrument},candidate_id:new}).is_err());
        r.finance.as_mut().unwrap().configure_fund_account(scope.platform,Some(scope.account_reference.clone()),"synthetic account A".into(),true,"local review".into(),true,26).unwrap();assert!(send(r,&p,archive(o)).is_err());
    }
    #[test]
    fn account_ocr_explicit_direction_is_frozen_and_required_before_save(){
        let(_t,state,p,scope)=setup();let raw=image("png");
        let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|raw,lang|crate::research_orientation::recognize(raw,lang,1,std::time::Instant::now())).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();send(r,&p,F::FundAccountImageRead{scope:scope.clone(),candidate_id:token.clone()}).unwrap();
        let mut unresolved=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();unresolved.image_ocr.as_mut().unwrap().reviewed=true;assert!(send(r,&p,archive(original(scope.clone(),raw.clone(),unresolved))).is_err());
        assert!(send(r,&p,F::FundAccountImageChoose{scope:scope.clone(),candidate_id:"f".repeat(32),rotation_quarters:0}).is_err());
        send(r,&p,F::FundAccountImageChoose{scope:scope.clone(),candidate_id:token,rotation_quarters:0}).unwrap();let mut x=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();assert!(x.image_ocr.as_ref().unwrap().orientation.as_ref().unwrap().selection_confirmed);x.image_ocr.as_mut().unwrap().reviewed=true;
        send(r,&p,archive(original(scope,raw,x))).unwrap();
    }
    #[test]
    fn confirmed_fund_original_upload_checks_the_same_ephemeral_research_candidate(){
        let(_t,state,p,account)=setup();let raw=image("png");let result=crate::research_image_ocr::recognize(&raw,"zh-Hans-CN").unwrap();
        let (file,scope)={let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();
            let raw=br#"{"version":2,"source_method":"manual_transcription","fund_code":"OCR","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":15,"nav_date_ms":14,"disclosure_date_ms":16,"status":"confirmed","source":"synthetic local statement"}"#.to_vec();
            send(r,&p,F::FundArchive{profile_id:account.profile_id.clone(),name:"source.json".into(),raw,authorized:true}).unwrap();let file=r.finance_result.as_ref().unwrap().fund_file.as_ref().unwrap().id.clone();
            send(r,&p,F::FundPrepare{file_id:file.clone()}).unwrap();let token=r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();send(r,&p,F::FundConfirm{token,confirmed:true}).unwrap();
            send(r,&p,F::FundOriginalScope{profile_id:account.profile_id.clone(),file_id:file.clone()}).unwrap();(file,r.finance_result.as_ref().unwrap().fund_original_scope.clone().unwrap())};
        let upload=|o:OriginalReport|F::FundOriginalArchive{profile_id:account.profile_id.clone(),file_id:file.clone(),original:Box::new(o),authorized:true};
        let mut x=result.clone();x.image_ocr.as_mut().unwrap().reviewed=true;
        let mut o=OriginalReport{id:uuid::Uuid::new_v4().simple().to_string(),scope:scope.clone(),canonical_source:SourceReference::Archive("synthetic.png".into()),published_ms:1,collected_ms:20,document:raw.clone(),document_sha256:bytes_hash(&raw),archive_extraction:Some(x)};
        {let mut g=state.lock().unwrap();assert!(send(g.as_mut().unwrap(),&p,upload(o.clone())).is_err());}
        research_image::run(&state,p.key(),"old-entry".into(),account.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(result.clone())).unwrap();
        {let mut g=state.lock().unwrap();assert!(send(g.as_mut().unwrap(),&p,upload(o.clone())).is_err());}
        let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(result)).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();send(r,&p,F::ResearchImageRead{scope,candidate_id:token}).unwrap();let mut x=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();x.image_ocr.as_mut().unwrap().reviewed=true;o.archive_extraction=Some(x);
        let mut forged=o.clone();forged.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().candidate_id="f".repeat(32);assert!(send(r,&p,upload(forged)).is_err());
        send(r,&p,upload(o.clone())).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref(),Some(&o));r.lock();r.act(Request::Offline{key:p.key()}).unwrap();assert!(send(r,&p,upload(o.clone())).is_err());
        send(r,&p,F::FundOriginalCandidate{profile_id:account.profile_id,original_id:o.id.clone()}).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref(),Some(&o));
    }
    #[test]
    fn account_scan_pdf_direction_selection_checks_each_frozen_page(){
        let(_t,state,p,scope)=setup();let root=std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_OCR_ROOT").unwrap());
        let sample:serde_json::Value=serde_json::from_slice(&std::fs::read(root.join("g11-pdf-orientation-native-snapshots.json")).unwrap()).unwrap();
        let raw:Vec<u8>=serde_json::from_value(sample["original"]["document"].clone()).unwrap();let x:ArchiveExtraction=serde_json::from_value(sample["unresolved"].clone()).unwrap();
        let token=research_image::run(&state,p.key(),"old-entry".into(),scope.clone(),raw.clone(),"zh-Hans-CN".into(),|_,_|Ok(x)).unwrap();
        let mut g=state.lock().unwrap();let r=g.as_mut().unwrap();send(r,&p,F::FundAccountImageRead{scope:scope.clone(),candidate_id:token.clone()}).unwrap();let unresolved=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
        let mut reviewed=unresolved.clone();reviewed.pdf_scan.as_mut().unwrap().reviewed=true;assert!(send(r,&p,archive(original(scope.clone(),raw.clone(),reviewed))).is_err());
        assert!(send(r,&p,F::FundAccountPdfChoose{scope:scope.clone(),candidate_id:"f".repeat(32),page_number:1,rotation_quarters:3}).is_err());
        let first=F::FundAccountPdfChoose{scope:scope.clone(),candidate_id:token.clone(),page_number:1,rotation_quarters:3};send(r,&p,first).unwrap();let first=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();
        let mut partial=first.clone();partial.pdf_scan.as_mut().unwrap().reviewed=true;assert!(send(r,&p,archive(original(scope.clone(),raw.clone(),partial))).is_err());
        send(r,&p,F::FundAccountPdfChoose{scope:scope.clone(),candidate_id:token,page_number:2,rotation_quarters:2}).unwrap();let selected=r.finance_result.as_ref().unwrap().research_image_ocr.clone().unwrap();let mut x=selected.clone();x.pdf_scan.as_mut().unwrap().reviewed=true;let o=original(scope.clone(),raw.clone(),x);send(r,&p,archive(o.clone())).unwrap();
        std::fs::write(root.join("g09-account-pdf-direction-native-snapshot.json"),serde_json::to_vec(&serde_json::json!({"scope":scope,"original":o,"unresolved":unresolved,"first":first,"selected":selected})).unwrap()).unwrap();
    }
}
