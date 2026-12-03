use super::*;
use nanfeng_storage::private_task_drafts::{Scope,Snapshot,Request,TaskDrafts};
fn input()->serde_json::Value{serde_json::json!({"title":"进程恢复合成草稿","body":"PRIVATE CHECKPOINT ONLY — never publish automatically","timeHorizon":"30 days","valueDrivers":"","assumptions":"","risks":"","invalidationConditions":"","catalysts":"","monitoringMetrics":"","links":[]})}
#[test]
fn private_candidate_checkpoint_is_encrypted_scoped_cas_checked_and_reopens_without_submission(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let p=profile("11111111111111111111111111111111");
 let grant=cache.save_verified(&p,"fixture",&session(&p)).unwrap();let parent=root.path().join("private");std::fs::create_dir_all(&parent).unwrap();
 let mut identity=PrivateWorkspace::open(&parent,keys.clone(),grant).unwrap();let preferences=identity.read_preferences().unwrap();
 let mut workspace=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();
 let scope=Scope{owner:p.user_id.clone(),catalog:"33333333333333333333333333333333".into(),entity:"44444444444444444444444444444444".into(),thesis_id:"55555555555555555555555555555555".into(),branch:"main".into()};
 let snapshot=Snapshot{version:1,input:input(),pending_fact:None};
 let empty=workspace.request(Request::Read{scope:scope.clone()}).unwrap();assert_eq!(empty.revision,0);assert_eq!(empty.snapshot,None);
 let saved=workspace.request(Request::Save{scope:scope.clone(),expected_revision:0,snapshot:Some(snapshot.clone())}).unwrap();assert_eq!(saved.revision,1);assert_eq!(saved.snapshot,Some(snapshot.clone()));
 assert!(workspace.request(Request::Save{scope:scope.clone(),expected_revision:0,snapshot:None}).unwrap_err().contains("CONFLICT"));
 let mut wrong=scope.clone();wrong.owner="22222222222222222222222222222222".into();assert!(workspace.request(Request::Read{scope:wrong}).unwrap_err().contains("SCOPE_MISMATCH"));
 let mut bad=snapshot.clone();bad.input.as_object_mut().unwrap().insert("confirmed".into(),true.into());assert!(workspace.request(Request::Save{scope:scope.clone(),expected_revision:1,snapshot:Some(bad)}).is_err());
 assert_eq!(identity.read_preferences().unwrap(),preferences);drop(workspace);
 let pending=serde_json::json!({"kind":"candidate","fact":{"id":"6".repeat(32),"scope":{"owner":scope.owner,"catalog":scope.catalog,"entity":scope.entity},"thesis_id":scope.thesis_id,"branch":scope.branch,"base_publication":null,"title":"Synthetic pending checkpoint","body":"Not a research submission","time_horizon":"30 days","value_drivers":["fixture"],"assumptions":["fixture"],"risks":["fixture"],"invalidation_conditions":["fixture"],"catalysts":["fixture"],"monitoring_metrics":["fixture"],"evidence":[],"author":{"kind":"human","user_id":scope.owner},"created_ms":1000}});
 let mut reopened=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();assert_eq!(reopened.request(Request::Read{scope:scope.clone()}).unwrap(),saved);
 let canonical:nanfeng_core::research::ResearchFact=serde_json::from_value(pending.clone()).unwrap();assert_eq!(serde_json::to_value(canonical).unwrap(),pending);
 for nested in [false,true]{let mut hostile=pending.clone();if nested{hostile["fact"]["confirmation_checked"]=true.into();}else{hostile["preview_token"]="never persist authority".into();}let bad=Snapshot{pending_fact:Some(hostile),..snapshot.clone()};assert!(reopened.request(Request::Save{scope:scope.clone(),expected_revision:1,snapshot:Some(bad)}).is_err());}
 assert_eq!(reopened.request(Request::Read{scope:scope.clone()}).unwrap(),saved);
 let valid_pending=Snapshot{pending_fact:Some(pending),..snapshot.clone()};
 let pending_saved=reopened.request(Request::Save{scope:scope.clone(),expected_revision:1,snapshot:Some(valid_pending.clone())}).unwrap();assert_eq!(pending_saved.revision,2);assert_eq!(pending_saved.snapshot,Some(valid_pending));drop(reopened);
 let mut reopened=TaskDrafts::open(&parent,keys,&p).unwrap();assert_eq!(reopened.request(Request::Read{scope:scope.clone()}).unwrap(),pending_saved);
 let tombstone=reopened.request(Request::Save{scope:scope.clone(),expected_revision:2,snapshot:None}).unwrap();assert_eq!(tombstone.revision,3);assert_eq!(tombstone.snapshot,None);
 assert!(reopened.request(Request::Save{scope,expected_revision:2,snapshot:Some(snapshot)}).is_err());
}

#[test]
fn private_draft_reference_index_reopens_without_exposing_body_or_reviving_cleared_rows(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let parent=root.path().join("private");std::fs::create_dir_all(&parent).unwrap();let p=profile("11111111111111111111111111111111");let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"fixture",&session(&p)).unwrap();let _identity=PrivateWorkspace::open(&parent,keys.clone(),grant).unwrap();
 let mut workspace=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();assert!(workspace.draft_refs().unwrap().is_empty());
 let scope=Scope{owner:p.user_id.clone(),catalog:"2".repeat(32),entity:"3".repeat(32),thesis_id:"4".repeat(32),branch:"main".into()};
 let saved=workspace.request(Request::Save{scope:scope.clone(),expected_revision:0,snapshot:Some(Snapshot{version:1,input:input(),pending_fact:None})}).unwrap();
 let mut cleared=scope.clone();cleared.thesis_id="5".repeat(32);workspace.request(Request::Save{scope:cleared.clone(),expected_revision:0,snapshot:Some(Snapshot{version:1,input:input(),pending_fact:None})}).unwrap();workspace.request(Request::Save{scope:cleared,expected_revision:1,snapshot:None}).unwrap();drop(workspace);
 let mut reopened=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();let refs=reopened.draft_refs().unwrap();assert_eq!(refs.len(),1);assert_eq!(refs[0].scope,scope);assert_eq!(refs[0].revision,1);assert_eq!(refs[0].title,"进程恢复合成草稿");assert!(!refs[0].pending);
 let value=serde_json::to_value(&refs[0]).unwrap();assert_eq!(value.as_object().unwrap().len(),4);assert!(value.get("input").is_none()&&value.get("body").is_none()&&value.get("pending_fact").is_none());assert_eq!(reopened.request(Request::Read{scope}).unwrap(),saved);
 let mut foreign=p;foreign.user_id="9".repeat(32);let foreign_grant=cache.save_verified(&foreign,"foreign-fixture",&session(&foreign)).unwrap();let _foreign_identity=PrivateWorkspace::open(&parent,keys.clone(),foreign_grant).unwrap();let mut isolated=TaskDrafts::open(&parent,keys,&foreign).unwrap();assert!(isolated.draft_refs().unwrap().is_empty());
}

#[test]
fn private_draft_reference_index_limit_is_atomic_and_cleared_scopes_release_capacity(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let parent=root.path().join("private");std::fs::create_dir_all(&parent).unwrap();
 let p=profile("11111111111111111111111111111111");let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
 let grant=cache.save_verified(&p,"isolated-limit-fixture",&session(&p)).unwrap();let _identity=PrivateWorkspace::open(&parent,keys.clone(),grant).unwrap();
 let mut workspace=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();let mut scopes=Vec::new();
 for index in 0..64 {
  let scope=Scope{owner:p.user_id.clone(),catalog:if index%2==0{"2".repeat(32)}else{"7".repeat(32)},entity:if index%3==0{"3".repeat(32)}else{"8".repeat(32)},thesis_id:format!("{:032x}",index+1),branch:if index%2==0{"main".into()}else{"review".into()}};
  let mut content=input();content["title"]=format!("Isolated scope {index}").into();
  workspace.request(Request::Save{scope:scope.clone(),expected_revision:0,snapshot:Some(Snapshot{version:1,input:content,pending_fact:None})}).unwrap();scopes.push(scope);
 }
 let exact=workspace.draft_refs().unwrap();assert_eq!(exact.len(),64);
 for (index,scope) in scopes.iter().enumerate(){let row=exact.iter().find(|r|&r.scope==scope).unwrap();assert_eq!(row.revision,1);assert_eq!(row.title,format!("Isolated scope {index}"));assert!(!row.pending);}
 let extra=Scope{owner:p.user_id.clone(),catalog:"2".repeat(32),entity:"3".repeat(32),thesis_id:"f".repeat(32),branch:"overflow".into()};
 workspace.request(Request::Save{scope:extra.clone(),expected_revision:0,snapshot:Some(Snapshot{version:1,input:input(),pending_fact:None})}).unwrap();
 assert_eq!(workspace.draft_refs().unwrap_err(),"PRIVATE_DRAFT_INDEX_TOO_LARGE");drop(workspace);
 let mut reopened=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();assert_eq!(reopened.draft_refs().unwrap_err(),"PRIVATE_DRAFT_INDEX_TOO_LARGE");
 let cleared=scopes[17].clone();let tombstone=reopened.request(Request::Save{scope:cleared.clone(),expected_revision:1,snapshot:None}).unwrap();assert_eq!(tombstone.revision,2);assert_eq!(tombstone.snapshot,None);
 let released=reopened.draft_refs().unwrap();assert_eq!(released.len(),64);assert!(released.iter().any(|r|r.scope==extra));assert!(!released.iter().any(|r|r.scope==cleared));
 for scope in scopes.iter().filter(|s|**s!=cleared){assert!(released.iter().any(|r|&r.scope==scope));}
 drop(reopened);let mut final_read=TaskDrafts::open(&parent,keys,&p).unwrap();assert_eq!(final_read.draft_refs().unwrap(),released);
 assert_eq!(final_read.request(Request::Read{scope:cleared}).unwrap(),tombstone);
}

#[test]
fn private_valuation_checkpoint_encrypted_cold_cas_owner_and_authority_contract(){
 use nanfeng_storage::private_task_drafts::{ValuationScope,ValuationSnapshot};
 let snapshot:ValuationSnapshot=serde_json::from_str(include_str!("../fixtures/private_valuation_pending.json")).unwrap();
 let scope:ValuationScope=serde_json::from_value(snapshot.candidate["scope"].clone()).unwrap();
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile(&scope.owner);std::fs::create_dir_all(root.path().join(p.key())).unwrap();
 let mut workspace=TaskDrafts::open(root.path(),keys.clone(),&p).unwrap();
 let saved=workspace.request_valuation(Request::SaveValuation{scope:scope.clone(),expected_revision:0,snapshot:Some(snapshot.clone())}).unwrap();
 assert_eq!(saved.revision,1);assert_eq!(saved.snapshot,Some(snapshot.clone()));
 assert!(workspace.request_valuation(Request::SaveValuation{scope:scope.clone(),expected_revision:0,snapshot:None}).is_err());
 for field in ["confirmed","preview_token"]{let mut bad=snapshot.clone();bad.input[field]=true.into();assert!(workspace.request_valuation(Request::SaveValuation{scope:scope.clone(),expected_revision:1,snapshot:Some(bad)}).is_err());}
 let mut bad=snapshot.clone();bad.candidate["confirmed"]=true.into();assert!(workspace.request_valuation(Request::SaveValuation{scope:scope.clone(),expected_revision:1,snapshot:Some(bad)}).is_err());
 let mut foreign=scope.clone();foreign.owner="f".repeat(32);assert!(workspace.request_valuation(Request::ReadValuation{scope:foreign}).is_err());
 assert!(workspace.draft_refs().unwrap().is_empty(),"valuation recovery must not appear as research draft");
 drop(workspace);
 fn inspect(path:&std::path::Path,needle:&[u8]){for entry in std::fs::read_dir(path).unwrap(){let path=entry.unwrap().path();if path.is_dir(){inspect(&path,needle)}else{let bytes=std::fs::read(path).unwrap();assert!(!bytes.windows(needle.len()).any(|w|w==needle),"plaintext leaked");assert!(!bytes.starts_with(b"SQLite format 3"));}}}
 inspect(root.path(),snapshot.input["reason"].as_str().unwrap().as_bytes());
 let mut reopened=TaskDrafts::open(root.path(),keys,&p).unwrap();let read=reopened.request_valuation(Request::ReadValuation{scope:scope.clone()}).unwrap();assert_eq!(read.snapshot,saved.snapshot);assert_eq!(read.revision,1);
 let cleared=reopened.request_valuation(Request::SaveValuation{scope:scope.clone(),expected_revision:1,snapshot:None}).unwrap();assert_eq!(cleared.revision,2);assert_eq!(cleared.snapshot,None);
 assert!(reopened.request_valuation(Request::SaveValuation{scope:scope.clone(),expected_revision:1,snapshot:Some(snapshot)}).is_err());
 assert_eq!(reopened.request_valuation(Request::ReadValuation{scope}).unwrap().snapshot,None);
}

#[test]
fn private_valuation_migrates_existing_v2_without_changing_research_and_bounds_live_records(){
 use nanfeng_storage::{managed::ManagedVault,vault::Migration,private_task_drafts::{ValuationScope,ValuationSnapshot}};
 let fixture:ValuationSnapshot=serde_json::from_str(include_str!("../fixtures/private_valuation_pending.json")).unwrap();
 let vscope:ValuationScope=serde_json::from_value(fixture.candidate["scope"].clone()).unwrap();
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let p=profile(&vscope.owner);let directory=root.path().join(p.key());std::fs::create_dir_all(&directory).unwrap();
 let frozen:serde_json::Value=serde_json::from_str(include_str!("../fixtures/private_task_drafts_v2_schema.json")).unwrap();
 let sql=format!("{} INSERT INTO private_task_owner(owner) VALUES('{}');",frozen["SCHEMA"].as_str().unwrap(),p.user_id);
 let mut legacy=ManagedVault::create(&directory.join("task-drafts-v1"),keys.clone()).unwrap();
 legacy.database().migrate(&[Migration{version:1,name:"encrypted private task checkpoints",sql:&sql},Migration{version:2,name:"typed economic pending checkpoint",sql:frozen["ECONOMIC_SCHEMA"].as_str().unwrap()}]).unwrap();
 let scope=Scope{owner:p.user_id.clone(),catalog:vscope.catalog.clone(),entity:vscope.entity.clone(),thesis_id:"5".repeat(32),branch:"main".into()};let snapshot=Snapshot{version:1,input:input(),pending_fact:None};
 legacy.database().write(|tx|tx.execute("INSERT INTO private_task_drafts(scope,revision,snapshot) VALUES(?1,7,?2)",rusqlite::params![serde_json::to_string(&scope).unwrap(),serde_json::to_string(&snapshot).unwrap()])).unwrap();drop(legacy);
 let mut workspace=TaskDrafts::open(root.path(),keys,&p).unwrap();let research=workspace.request(Request::Read{scope:scope.clone()}).unwrap();assert_eq!(research.revision,7);assert_eq!(research.snapshot,Some(snapshot));
 for i in 0..32{let mut scope=vscope.clone();scope.entity=format!("{:032x}",i+1);let mut snapshot=fixture.clone();snapshot.candidate["scope"]=serde_json::to_value(&scope).unwrap();workspace.request_valuation(Request::SaveValuation{scope,expected_revision:0,snapshot:Some(snapshot)}).unwrap();}
 let mut extra=vscope.clone();extra.entity=format!("{:032x}",33);let mut snapshot=fixture.clone();snapshot.candidate["scope"]=serde_json::to_value(&extra).unwrap();assert!(workspace.request_valuation(Request::SaveValuation{scope:extra.clone(),expected_revision:0,snapshot:Some(snapshot.clone())}).is_err());
 let first=ValuationScope{entity:format!("{:032x}",1),..vscope};workspace.request_valuation(Request::SaveValuation{scope:first,expected_revision:1,snapshot:None}).unwrap();workspace.request_valuation(Request::SaveValuation{scope:extra,expected_revision:0,snapshot:Some(snapshot)}).unwrap();
 assert_eq!(workspace.request(Request::Read{scope}).unwrap(),research);
}

#[test]
fn question_checkpoint_separates_new_revision_scope_and_reopens_without_authority(){
 use nanfeng_storage::private_task_drafts::{QuestionScope,QuestionSnapshot,QuestionInput};
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let parent=root.path().join("private");std::fs::create_dir_all(&parent).unwrap();let p=profile(&"1".repeat(32));
 let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&p,"question-fixture",&session(&p)).unwrap();let _identity=PrivateWorkspace::open(&parent,keys.clone(),grant).unwrap();
 let mut w=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();
 let scope=QuestionScope{owner:p.user_id.clone(),catalog:"2".repeat(32),entity:"3".repeat(32),thesis_id:"4".repeat(32),branch:"main".into(),question_id:None};
 let input=QuestionInput{body:"原问题".into(),source:String::new(),answer:String::new(),action:String::new(),action_status:"none".into(),reason:String::new(),base_id:String::new(),original:None};
 let pending=serde_json::json!({"id":"5".repeat(32),"scope":{"owner":scope.owner,"catalog":scope.catalog,"entity":scope.entity},"body":"原问题","source_fact_id":null,"created_ms":1000});
 let snapshot=QuestionSnapshot{version:1,input:input.clone(),pending:Some(pending.clone())};
 w.request_question(Request::SaveQuestion{scope:scope.clone(),expected_revision:0,snapshot:Some(snapshot.clone())}).unwrap();
 assert!(w.request_question(Request::SaveQuestion{scope:scope.clone(),expected_revision:0,snapshot:None}).is_err());
 let mut wrong=scope.clone();wrong.owner="a".repeat(32);assert!(w.request_question(Request::ReadQuestion{scope:wrong}).is_err());
 for dimension in ["entity","thesis_id","branch"]{let mut other=scope.clone();match dimension{"entity"=>other.entity="a".repeat(32),"thesis_id"=>other.thesis_id="b".repeat(32),_=>other.branch="other".into()};assert!(w.request_question(Request::ReadQuestion{scope:other}).unwrap().snapshot.is_none());}
 let revision_scope=QuestionScope{question_id:Some("5".repeat(32)),..scope.clone()};
 let revision_input=QuestionInput{base_id:"5".repeat(32),original:Some(pending.clone()),answer:"回答草稿".into(),action:"待核对".into(),action_status:"planned".into(),reason:"补充".into(),..input};
 let revision_pending=serde_json::json!({"id":"6".repeat(32),"scope":pending["scope"],"question_id":"5".repeat(32),"previous_id":"5".repeat(32),"body":"原问题","answer":"回答草稿","action":"待核对","action_status":"planned","reason":"补充","created_ms":2000});
 let revised=QuestionSnapshot{version:1,input:revision_input,pending:Some(revision_pending)};
 w.request_question(Request::SaveQuestion{scope:revision_scope.clone(),expected_revision:0,snapshot:Some(revised.clone())}).unwrap();drop(w);
 let mut w=TaskDrafts::open(&parent,keys.clone(),&p).unwrap();assert_eq!(w.request_question(Request::ReadQuestion{scope:scope.clone()}).unwrap().snapshot,Some(snapshot.clone()));assert_eq!(w.request_question(Request::ReadQuestion{scope:revision_scope.clone()}).unwrap().snapshot,Some(revised.clone()));
 for field in ["authorized","preview_token"]{let mut bad=snapshot.clone();bad.pending.as_mut().unwrap()[field]=true.into();assert!(w.request_question(Request::SaveQuestion{scope:scope.clone(),expected_revision:1,snapshot:Some(bad)}).is_err());}
 let mut bad=revised.clone();bad.pending.as_mut().unwrap()["answer"]="wrong".into();assert!(w.request_question(Request::SaveQuestion{scope:revision_scope.clone(),expected_revision:1,snapshot:Some(bad)}).is_err());
 w.request_question(Request::SaveQuestion{scope:revision_scope.clone(),expected_revision:1,snapshot:None}).unwrap();drop(w);
 let mut w=TaskDrafts::open(&parent,keys,&p).unwrap();assert!(w.request_question(Request::ReadQuestion{scope:revision_scope.clone()}).unwrap().snapshot.is_none());assert!(w.request_question(Request::SaveQuestion{scope:revision_scope,expected_revision:1,snapshot:Some(revised)}).is_err());assert_eq!(w.request_question(Request::ReadQuestion{scope}).unwrap().snapshot,Some(snapshot));
}
