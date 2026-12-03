use super::*;

fn security()->Security {
    Security{id:"US:SYNREAD:USD:stock".into(),symbol:"SYNREAD".into(),
        name:"Isolated read contract".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}
}
fn files(root:&Path)->Vec<(String,Vec<u8>)> {
    let mut result:Vec<_>=std::fs::read_dir(root).unwrap().map(|entry|{
        let entry=entry.unwrap();
        (entry.file_name().to_string_lossy().into_owned(),std::fs::read(entry.path()).unwrap())
    }).collect();
    result.sort_by(|a,b|a.0.cmp(&b.0));result
}

pub(super) fn assert_preview_slots_survive_cross_security_read(runtime:&Runtime,root:&Path,now:i64){
    let original_files=files(root);
    let store=Store::open(root,"guest",&security()).unwrap();
    let filename=format!("{}-{}.sqlite3",store.scope.owner,store.scope.entity);
    let owned_fixture=!original_files.iter().any(|(name,_)|name==&filename);
    drop(store);
    let before=files(root);
    let slots=||serde_json::to_value((&runtime.pending,&runtime.valuation_pending,
        &runtime.observation_pending,&runtime.decision_pending,&runtime.watch_pending)).unwrap();
    let preview_before=slots();
    assert!(preview_before.as_array().unwrap().iter().any(|slot|!slot.is_null()));
    let source=runtime.backup.source(root,"guest",true).unwrap();
    let result=runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,estimate_query:None,namespace:"guest".into(),security:security()},now).unwrap();
    assert!(result["research_view"].is_object());
    assert_eq!(slots(),preview_before);
    assert_eq!(runtime.backup.source(root,"guest",true).unwrap(),source);
    assert_eq!(files(root),before);
    if owned_fixture {
        let path=root.join(filename);
        assert_eq!(path.parent(),Some(root));
        std::fs::remove_file(path).unwrap();
    }
    assert_eq!(files(root),original_files);
}

#[test]
fn ordinary_overview_reads_existing_archive_without_creating_or_changing_files(){
    let temp=tempfile::tempdir().unwrap();let root=temp.path();
    let store=Store::open(root,"guest",&security()).unwrap();let scope=store.scope.clone();drop(store);
    let before=files(root);
    let runtime=Runtime::default();
    let result=runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,estimate_query:None,namespace:"guest".into(),security:security()},10).unwrap();
    assert_eq!(result["securities"][0]["instrument"],scope.entity);
    assert_eq!(result["research_view"]["scope"]["owner"],scope.owner);
    assert_eq!(files(root),before);
}

#[test]
fn ordinary_overview_missing_or_changed_declaration_never_initializes_store(){
    let temp=tempfile::tempdir().unwrap();let root=temp.path();let runtime=Runtime::default();
    assert!(runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,estimate_query:None,namespace:"guest".into(),security:security()},10).is_err());
    assert!(files(root).is_empty());
    drop(Store::open(root,"guest",&security()).unwrap());let before=files(root);
    let mut changed=security();changed.name="Different declaration".into();
    assert!(runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,estimate_query:None,namespace:"guest".into(),security:changed},10).is_err());
    assert!(runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,estimate_query:None,namespace:"account:other".into(),security:security()},10).is_err());
    assert_eq!(files(root),before);
}

#[test]
fn explicit_initialization_does_not_change_default_readonly_or_existing_archive_bytes(){
 let temp=tempfile::tempdir().unwrap();let root=temp.path();let runtime=Runtime::default();
 let request=||OverviewRequest{financial_query:None,cash_query:None,estimate_query:None,namespace:"guest".into(),security:security()};
 assert!(runtime.overview_with_initialization(root,request(),10,false).is_err());assert!(files(root).is_empty());
 let result=runtime.overview_with_initialization(root,request(),10,true).unwrap();assert_eq!(result["research_view"]["facts"],json!([]));assert_eq!(result["cash_view"]["snapshots"],json!([]));assert_eq!(result["financial_view"]["supplements"],json!([]));assert_eq!(result["cash_capture_allowed"],true);assert_eq!(result["financial_capture_allowed"],true);
 let before=files(root);runtime.overview_with_initialization(root,request(),11,true).unwrap();assert_eq!(files(root),before);runtime.overview(root,request(),12).unwrap();assert_eq!(files(root),before);
}
