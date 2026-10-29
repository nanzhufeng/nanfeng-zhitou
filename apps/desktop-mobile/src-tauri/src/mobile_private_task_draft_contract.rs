use super::*;
use nanfeng_storage::private_task_drafts::{Request as D,Scope,Snapshot};

#[test]
fn mobile_private_checkpoint_requires_current_identity_and_reopens_without_business_replay(){
 std::thread::Builder::new().name("private-checkpoint-native".into()).stack_size(8*1024*1024).spawn(||{
  use crate::ledger::Request as F;
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");let mut service=Service{mismatch:false,offline:false};let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
  let scope=Scope{owner:profile().user_id,catalog:"4".repeat(32),entity:"5".repeat(32),thesis_id:"6".repeat(32),branch:"main".into()};
  let send=|runtime:&mut Runtime<Keys>,key:String,access:String,operation:D,service:&mut Service|runtime.dispatch(Request::PrivateTaskDraft{key,access_id:access,operation:Box::new(operation)},service).unwrap();
  let denied=send(&mut runtime,profile().key(),"missing".into(),D::Read{scope:scope.clone()},&mut service);assert!(denied.error.is_some()&&denied.private_task_draft.is_none());
  let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let before=runtime.dispatch(Request::Boot,&mut service).unwrap().preferences;
  let empty=send(&mut runtime,profile().key(),access.clone(),D::Read{scope:scope.clone()},&mut service);assert!(empty.error.is_none());assert_eq!(empty.private_task_draft.unwrap().revision,0);
  let snapshot=Snapshot{version:1,input:json!({"title":"Isolated native draft","body":"Never submit research or AI automatically","timeHorizon":"30 days","valueDrivers":"","assumptions":"","risks":"","invalidationConditions":"","catalysts":"","monitoringMetrics":"","links":[]}),pending_fact:None};
  let saved=send(&mut runtime,profile().key(),access.clone(),D::Save{scope:scope.clone(),expected_revision:0,snapshot:Some(snapshot.clone())},&mut service);assert!(saved.error.is_none());let receipt=saved.private_task_draft.unwrap();assert_eq!(receipt.revision,1);assert_eq!(receipt.snapshot,Some(snapshot));
  assert_eq!(runtime.dispatch(Request::Boot,&mut service).unwrap().preferences,before);
  runtime.lock();for operation in [D::Read{scope:scope.clone()},D::Save{scope:scope.clone(),expected_revision:1,snapshot:None}]{let locked=send(&mut runtime,profile().key(),access.clone(),operation,&mut service);assert!(locked.error.is_some()&&locked.private_task_draft.is_none());}drop(runtime);
  service.offline=true;let mut runtime=Runtime::open(base,keys).unwrap();let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;assert_ne!(fresh,access);
  let read_current=|runtime:&mut Runtime<Keys>,service:&mut Service|{let grant=runtime.dispatch(Request::Offline{key:profile().key()},service).unwrap().access_id;let read=send(runtime,profile().key(),grant.clone(),D::Read{scope:scope.clone()},service);assert!(read.error.is_none());assert_eq!(read.private_task_draft.unwrap(),receipt);grant};
  let stale=send(&mut runtime,profile().key(),access.clone(),D::Read{scope:scope.clone()},&mut service);assert!(stale.error.is_some()&&stale.private_task_draft.is_none());read_current(&mut runtime,&mut service);
  let stale=send(&mut runtime,profile().key(),access,D::Save{scope:scope.clone(),expected_revision:1,snapshot:None},&mut service);assert!(stale.error.is_some()&&stale.private_task_draft.is_none());let fresh=read_current(&mut runtime,&mut service);
  let mut foreign=scope.clone();foreign.owner="7".repeat(32);let denied=send(&mut runtime,profile().key(),fresh,D::Read{scope:foreign.clone()},&mut service);assert!(denied.error.is_some()&&denied.private_task_draft.is_none());let fresh=read_current(&mut runtime,&mut service);
  let denied=send(&mut runtime,profile().key(),fresh,D::Save{scope:foreign,expected_revision:1,snapshot:None},&mut service);assert!(denied.error.is_some()&&denied.private_task_draft.is_none());let fresh=read_current(&mut runtime,&mut service);
  let finance=|runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service|runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap().finance.unwrap();
  let backup=finance(&mut runtime,&fresh,F::Backup,&mut service).backup.unwrap();let raw=std::fs::read(&backup.package_path).unwrap();let material=finance(&mut runtime,&fresh,F::RevealRecovery{backup_id:backup.id},&mut service).recovery_code.unwrap();
  let preview=finance(&mut runtime,&fresh,F::RecoveryPrepare{raw,recovery_code:material},&mut service).recovery_preview.unwrap();assert!(finance(&mut runtime,&fresh,F::RecoveryConfirm{token:preview.token},&mut service).readonly);
  let workspaces=finance(&mut runtime,&fresh,F::RecoveryList,&mut service).recovery_workspaces;assert_eq!(workspaces.len(),1);let workspace=workspaces[0].id.clone();
  let readonly=send(&mut runtime,profile().key(),fresh,D::Save{scope:scope.clone(),expected_revision:1,snapshot:None},&mut service);assert!(readonly.error.as_deref().is_some_and(|e|e.contains("PRIVATE_DRAFT_READONLY_WORKSPACE"))&&readonly.private_task_draft.is_none());let fresh=read_current(&mut runtime,&mut service);
  assert!(finance(&mut runtime,&fresh,F::RecoveryOpen{workspace:Some(workspace)},&mut service).readonly);
  let readonly=send(&mut runtime,profile().key(),fresh,D::Read{scope:scope.clone()},&mut service);assert!(readonly.error.as_deref().is_some_and(|e|e.contains("PRIVATE_DRAFT_READONLY_WORKSPACE"))&&readonly.private_task_draft.is_none());read_current(&mut runtime,&mut service);
}).unwrap().join().unwrap();
}

#[test]
fn mobile_private_draft_index_denies_locked_stale_and_readonly_then_returns_only_current_refs(){
 std::thread::Builder::new().name("private-draft-index".into()).stack_size(8*1024*1024).spawn(||{
  use crate::ledger::Request as F;
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");let mut service=Service{mismatch:false,offline:false};let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
  let query=|r:&mut Runtime<Keys>,access:String,s:&mut Service|r.dispatch(Request::PrivateTaskDraftRefs{key:profile().key(),access_id:access},s).unwrap();
  let locked=query(&mut runtime,"missing".into(),&mut service);assert!(locked.error.is_some()&&locked.private_task_draft_refs.is_none());
  let access=runtime.dispatch(login(),&mut service).unwrap().access_id;assert!(query(&mut runtime,access.clone(),&mut service).private_task_draft_refs.unwrap().is_empty());
  let scope=Scope{owner:profile().user_id,catalog:"4".repeat(32),entity:"5".repeat(32),thesis_id:"6".repeat(32),branch:"main".into()};
  let saved=runtime.dispatch(Request::PrivateTaskDraft{key:profile().key(),access_id:access.clone(),operation:Box::new(D::Save{scope:scope.clone(),expected_revision:0,snapshot:Some(Snapshot{version:1,input:json!({"title":"Current synthetic private study","body":"Private body must not be in index","timeHorizon":"30 days","valueDrivers":"","assumptions":"","risks":"","invalidationConditions":"","catalysts":"","monitoringMetrics":"","links":[]}),pending_fact:None})})},&mut service).unwrap();assert!(saved.error.is_none());
  let refs=query(&mut runtime,access.clone(),&mut service).private_task_draft_refs.unwrap();assert_eq!(refs.len(),1);assert_eq!(refs[0].scope,scope);assert_eq!(refs[0].title,"Current synthetic private study");assert!(serde_json::to_value(&refs).unwrap()[0].get("body").is_none());runtime.lock();assert!(query(&mut runtime,access.clone(),&mut service).private_task_draft_refs.is_none());drop(runtime);
  service.offline=true;let mut runtime=Runtime::open(base,keys).unwrap();let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;assert_ne!(fresh,access);let stale=query(&mut runtime,access,&mut service);assert!(stale.error.is_some()&&stale.private_task_draft_refs.is_none());let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;assert_eq!(query(&mut runtime,fresh.clone(),&mut service).private_task_draft_refs.unwrap(),refs);
  let finance=|r:&mut Runtime<Keys>,o:F,s:&mut Service|r.dispatch(Request::Finance{key:profile().key(),access_id:fresh.clone(),operation:Box::new(o)},s).unwrap().finance.unwrap();let backup=finance(&mut runtime,F::Backup,&mut service).backup.unwrap();let raw=std::fs::read(&backup.package_path).unwrap();let material=finance(&mut runtime,F::RevealRecovery{backup_id:backup.id},&mut service).recovery_code.unwrap();let preview=finance(&mut runtime,F::RecoveryPrepare{raw,recovery_code:material},&mut service).recovery_preview.unwrap();assert!(finance(&mut runtime,F::RecoveryConfirm{token:preview.token},&mut service).readonly);
  let denied=query(&mut runtime,fresh,&mut service);assert!(denied.error.as_deref().is_some_and(|e|e.contains("PRIVATE_DRAFT_READONLY_WORKSPACE"))&&denied.private_task_draft_refs.is_none());let fresh=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;assert_eq!(query(&mut runtime,fresh,&mut service).private_task_draft_refs.unwrap(),refs);
 }).unwrap().join().unwrap();
}
