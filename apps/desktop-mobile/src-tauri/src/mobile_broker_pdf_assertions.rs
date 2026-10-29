//! Original public mobile facade; isolated identity service and credential fixtures only.
use super::*;
use crate::ledger::Request as F;
#[path="../../../../crates/core/test-support/broker_pdf_fixture.rs"] mod pdf_fixture;

pub fn native_pdf_archive(){
 std::thread::Builder::new().name("native-pdf-archive".into()).stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");let mut service=Service{mismatch:false,offline:false};
  let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  fn send(runtime:&mut Runtime<Keys>,access:&str,operation:F,service:&mut Service)->Box<ledger::Response>{
   let response=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap();assert!(response.error.is_none(),"{:?}",response.error);response.finance.unwrap()
  }
  let candidate=send(&mut runtime,&access,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{label:"SYNTHETIC PDF facade account".into(),opening:"1000".parse().unwrap(),opening_ms:1000,evidence:"Synthetic Native contract only".into()},currency:Some("USD".into()),listing:None},&mut service);
  let account=send(&mut runtime,&access,F::Confirm{token:candidate.preview.unwrap().token},&mut service).snapshot.unwrap().account.id;
  let before=send(&mut runtime,&access,F::Read{account:account.clone()},&mut service).snapshot.unwrap();
  let raw=pdf_fixture::fixture("U1234567","September 1, 2026 - September 30, 2026","SYNTHETIC v1");
  let operation: F=serde_json::from_value(json!({"action":"broker_pdf_inspect","account":account,"broker_account":"U1234567","period":"2026-09","name":"synthetic.pdf","raw":raw})).unwrap();
  let preview=send(&mut runtime,&access,operation,&mut service).broker_pdf_preview.unwrap();assert!(preview.matched);assert!(!preview.authenticity_verified);
  let view=||F::BrokerPdfView{account:account.clone(),broker_account:"U1234567".into(),period:"2026-09".into()};
  assert!(send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap().archives.is_empty());
  // Cancel/abandon inspection never creates an archive. Native source and consent are checked before persistence.
  let commit=|source:String,confirmed|F::BrokerPdfArchive{source,sha256:preview.sha256.clone(),account:account.clone(),broker_account:"U1234567".into(),period:"2026-09".into(),name:"synthetic.pdf".into(),raw:raw.clone(),confirmed};
  let rejected=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(commit(preview.source.clone(),false))},&mut service).unwrap();assert!(rejected.error.is_some());
  access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
  assert!(send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap().archives.is_empty());
  let fresh=send(&mut runtime,&access,F::BrokerPdfInspect{account:account.clone(),broker_account:"U1234567".into(),period:"2026-09".into(),name:"synthetic.pdf".into(),raw:raw.clone()},&mut service).broker_pdf_preview.unwrap();
  let saved=send(&mut runtime,&access,commit(fresh.source.clone(),true),&mut service).broker_pdf_archive.unwrap();assert_eq!(saved.version,1);
  assert_eq!(send(&mut runtime,&access,commit(fresh.source.clone(),true),&mut service).broker_pdf_archive.unwrap(),saved);
  let read=send(&mut runtime,&access,F::BrokerPdfRead{id:saved.id.clone()},&mut service);assert_eq!(read.broker_pdf_archive.unwrap(),saved);assert_eq!(read.broker_pdf_raw.unwrap(),raw);
  let changed=pdf_fixture::fixture("U1234567","September 1, 2026 - September 30, 2026","SYNTHETIC v2");let next=send(&mut runtime,&access,F::BrokerPdfInspect{account:account.clone(),broker_account:"U1234567".into(),period:"2026-09".into(),name:"synthetic.pdf".into(),raw:changed.clone()},&mut service).broker_pdf_preview.unwrap();
  let revised=send(&mut runtime,&access,F::BrokerPdfArchive{source:next.source,sha256:next.sha256,account:account.clone(),broker_account:"U1234567".into(),period:"2026-09".into(),name:"synthetic.pdf".into(),raw:changed.clone(),confirmed:true},&mut service).broker_pdf_archive.unwrap();assert_eq!(revised.version,2);assert!(revised.source_changed);
  let archived=send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap();assert_eq!(archived.archives.len(),2);assert_eq!(archived.completeness,"pdf_only");assert!(archived.archive_only);assert!(archived.financially_submitted.is_none());
  drop(runtime);let mut runtime=Runtime::open(base,keys).unwrap();access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  assert_eq!(send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap().archives,archived.archives);
  let read=send(&mut runtime,&access,F::BrokerPdfRead{id:saved.id.clone()},&mut service);assert_eq!(read.broker_pdf_archive.unwrap(),saved);assert_eq!(read.broker_pdf_raw.unwrap(),raw);
  let read=send(&mut runtime,&access,F::BrokerPdfRead{id:revised.id.clone()},&mut service);assert_eq!(read.broker_pdf_archive.unwrap(),revised);assert_eq!(read.broker_pdf_raw.unwrap(),changed);
  let after=send(&mut runtime,&access,F::Read{account:account.clone()},&mut service).snapshot.unwrap();
  assert_eq!(serde_json::to_value(&before.account).unwrap(),serde_json::to_value(&after.account).unwrap());assert_eq!(before.cash_events,after.cash_events);assert_eq!(before.trades,after.trades);assert_eq!(before.trade_sources,after.trade_sources);assert_eq!(before.trade_source_locations,after.trade_source_locations);
  let backup=send(&mut runtime,&access,F::Backup,&mut service).backup.unwrap();let package=std::fs::read(&backup.package_path).unwrap();let code=send(&mut runtime,&access,F::RevealRecovery{backup_id:backup.id},&mut service).recovery_code.unwrap();
  send(&mut runtime,&access,F::RecoveryPrepare{raw:package.clone(),recovery_code:code.clone()},&mut service);send(&mut runtime,&access,F::RecoveryCancel,&mut service);assert!(send(&mut runtime,&access,F::RecoveryList,&mut service).recovery_workspaces.is_empty());
  let restore=send(&mut runtime,&access,F::RecoveryPrepare{raw:package,recovery_code:code},&mut service).recovery_preview.unwrap();assert!(send(&mut runtime,&access,F::RecoveryConfirm{token:restore.token.clone()},&mut service).readonly);
  assert_eq!(send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap().archives,archived.archives);
  let read=send(&mut runtime,&access,F::BrokerPdfRead{id:saved.id.clone()},&mut service);assert_eq!(read.broker_pdf_archive.unwrap(),saved);assert_eq!(read.broker_pdf_raw.unwrap(),raw);
  let rejected=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(commit(fresh.source,true))},&mut service).unwrap();assert_eq!(rejected.error.as_deref(),Some("BROKER_READONLY_WORKSPACE"));assert!(rejected.finance.is_none());
  access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;assert!(send(&mut runtime,&access,F::RecoveryOpen{workspace:Some(restore.token)},&mut service).readonly);
  assert_eq!(send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap().archives,archived.archives);assert!(!send(&mut runtime,&access,F::RecoveryOpen{workspace:None},&mut service).readonly);
  assert_eq!(send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap().archives,archived.archives);
  if let Some(path)=std::env::var_os("NANFENG_PDF_CONTRACT_OUT"){
   use std::io::Write;let path=std::path::PathBuf::from(path);assert_eq!(path.parent().unwrap().file_name().unwrap(),"service");
   let initial=send(&mut runtime,&access,F::Accounts,&mut service);let read=send(&mut runtime,&access,F::BrokerPdfRead{id:saved.id.clone()},&mut service);let preview=send(&mut runtime,&access,F::BrokerPdfInspect{account:account.clone(),broker_account:"U1234567".into(),period:"2026-09".into(),name:"synthetic.pdf".into(),raw:raw.clone()},&mut service).broker_pdf_preview.unwrap();
   let payload=json!({"syntheticOnly":true,"actualAppOrServerIdentityGranted":false,"initial":initial,"preview":preview,"archive1":saved,"view":send(&mut runtime,&access,view(),&mut service).broker_pdf_view.unwrap(),"read":read,"raw":raw});
   let mut file=std::fs::OpenOptions::new().create_new(true).write(true).open(path).unwrap();file.write_all(&serde_json::to_vec(&payload).unwrap()).unwrap();file.sync_all().unwrap();
  }
  let mismatch=runtime.dispatch(Request::Finance{key:"f".repeat(32),access_id:access,operation:Box::new(view())},&mut service).unwrap();assert!(mismatch.error.is_some());assert!(mismatch.finance.is_none());
 }).unwrap().join().unwrap();
}
