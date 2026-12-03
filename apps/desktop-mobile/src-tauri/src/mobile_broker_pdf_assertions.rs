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

pub fn native_activity_sources(){
 std::thread::Builder::new().name("native-activity-source".into()).stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");let mut service=Service{mismatch:false,offline:false};let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  fn send(runtime:&mut Runtime<Keys>,access:&str,op:F,service:&mut Service)->Box<ledger::Response>{let r=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(op)},service).unwrap();assert!(r.error.is_none(),"{:?}",r.error);r.finance.unwrap()}
  let p=send(&mut runtime,&access,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{label:"Synthetic monthly acceptance target".into(),opening:"0".parse().unwrap(),opening_ms:1000,evidence:"Synthetic identity and target only; originals unchanged".into()},currency:Some("USD".into()),listing:None},&mut service);
  let account=send(&mut runtime,&access,F::Confirm{token:p.preview.unwrap().token},&mut service).snapshot.unwrap().account.id;let before=send(&mut runtime,&access,F::Read{account:account.clone()},&mut service).snapshot.unwrap();
  let input=std::env::var_os("NANFENG_ACTIVITY_ACCEPTANCE_INPUT").map(|p|serde_json::from_slice::<serde_json::Value>(&std::fs::read(p).unwrap()).unwrap());
  let broker=input.as_ref().and_then(|v|v["synthetic_target"].as_str()).unwrap_or("U1234567").to_string();
  let files:Vec<(String,Vec<u8>)>=if let Some(v)=&input{assert_eq!(v["synthetic_identity_and_target"],true);v["files"].as_array().unwrap().iter().map(|f|(f["period"].as_str().unwrap().into(),std::fs::read(f["path"].as_str().unwrap()).unwrap())).collect()}else{vec![("2026-10".into(),pdf_fixture::activity_fixture("U***4567","13.00"))]};
  let mut expected=vec![];for(period,raw)in &files{
   let name=format!("ActivityStatement.{period}.pdf");let inspected=send(&mut runtime,&access,F::BrokerPdfInspect{account:account.clone(),broker_account:broker.clone(),period:period.clone(),name:name.clone(),raw:raw.clone()},&mut service);let r=inspected.broker_activity_report.unwrap();let p=inspected.broker_pdf_preview.unwrap();assert_eq!(r.source_sha256,p.sha256);assert!(!r.daily_nav_available);let h=r.source_history.as_ref().unwrap();assert_eq!(h.version,"ibkr-activity-history-evidence-v1");assert!(h.trades.iter().all(|t|t.source.sha256==r.source_sha256));assert!(h.cash.iter().all(|c|c.source.sha256==r.source_sha256));
   let a=send(&mut runtime,&access,F::BrokerPdfArchive{source:p.source.clone(),sha256:p.sha256,account:account.clone(),broker_account:broker.clone(),period:period.clone(),name,raw:raw.clone(),confirmed:true},&mut service).broker_pdf_archive.unwrap();
   assert!(send(&mut runtime,&access,F::BrokerActivitySources,&mut service).broker_activity_sources.unwrap().reports.iter().all(|r|r.archive.id!=a.id));
   let no=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(F::BrokerActivityBind{source:p.source.clone(),id:a.id.clone(),sha256:a.sha256.clone(),confirmed:false})},&mut service).unwrap();assert!(no.error.is_some());access=runtime.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
   let op=||F::BrokerActivityBind{source:p.source.clone(),id:a.id.clone(),sha256:a.sha256.clone(),confirmed:true};let b=send(&mut runtime,&access,op(),&mut service).broker_activity_binding.unwrap();assert_eq!(send(&mut runtime,&access,op(),&mut service).broker_activity_binding.unwrap(),b);expected.push((a.id,a.sha256));
  }
  drop(runtime);let mut runtime=Runtime::open(base,keys).unwrap();access=runtime.dispatch(login(),&mut service).unwrap().access_id;let sources=send(&mut runtime,&access,F::BrokerActivitySources,&mut service).broker_activity_sources.unwrap();assert_eq!(sources.reports.len(),files.len());for r in &sources.reports{assert!(expected.contains(&(r.archive.id.clone(),r.archive.sha256.clone())));let raw=send(&mut runtime,&access,F::BrokerPdfRead{id:r.archive.id.clone()},&mut service).broker_pdf_raw.unwrap();assert_eq!(raw,files.iter().find(|(period,_)|*period==r.report.period).unwrap().1);}
  let mut analyses=vec![];let selected=&sources.reports[0];
  let analysis_op=|id:String,from_date:Option<String>,to_date:Option<String>|F::BrokerActivityAnalysis{defer_archive:false,id,source:sources.source.clone(),from_date,to_date,benchmark_histories:vec![],risk_reference:None};
  let all=send(&mut runtime,&access,analysis_op(selected.archive.id.clone(),None,None),&mut service).broker_activity_analysis.unwrap();assert_eq!(all.activity_history.len(),files.len());assert!(all.calendar.days.is_empty());assert!(all.performance.points.iter().all(|p|p.profit.is_none()&&p.mwr_period.is_none()));assert!(all.risk.is_some());let allocated=all.allocation.as_ref().unwrap();let last=all.activity_history.last().unwrap();assert_eq!(allocated.net_assets,Some(last.report.nav["Total"].closing));assert!(allocated.financing.is_none());assert_eq!(allocated.reported_source.as_ref().unwrap().positions.len(),last.report.positions.len());assert_eq!(allocated.reported_source.as_ref().unwrap().sha256,last.raw_sha256);
  for r in &sources.reports{let from=format!("{}-01",r.report.period);let first=chrono::NaiveDate::parse_from_str(&from,"%Y-%m-%d").unwrap();let to=first.checked_add_months(chrono::Months::new(1)).unwrap().pred_opt().unwrap().to_string();let a=send(&mut runtime,&access,analysis_op(selected.archive.id.clone(),Some(from),Some(to)),&mut service).broker_activity_analysis.unwrap();assert_eq!(a.activity_history.len(),1);assert_eq!(a.activity_history[0].raw_id,r.archive.id);assert_eq!(a.rows.len(),r.report.stock_profit.len());let allocation=a.allocation.as_ref().unwrap();assert_eq!(allocation.reported_source.as_ref().unwrap().sha256,r.archive.sha256);assert_eq!(allocation.net_assets,Some(r.report.nav["Total"].closing));assert!(allocation.financing.is_none());assert!(a.rows.iter().all(|p|p.realized.is_none()));analyses.push(a);}
  let three=send(&mut runtime,&access,analysis_op(selected.archive.id.clone(),Some("2026-07-01".into()),Some("2026-09-30".into())),&mut service).broker_activity_analysis.unwrap();
  if files.len()==6{assert_eq!(three.activity_history.len(),3);}else{assert!(three.activity_history.is_empty());}
  let bad=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(F::BrokerActivityAnalysis{defer_archive:false,id:selected.archive.id.clone(),source:"0".repeat(64),from_date:None,to_date:None,benchmark_histories:vec![],risk_reference:None})},&mut service).unwrap();assert!(bad.error.is_some());assert!(bad.finance.is_none());access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let mut after=send(&mut runtime,&access,F::Read{account:account.clone()},&mut service).snapshot.unwrap();after.as_of_ms=before.as_of_ms;assert_eq!(serde_json::to_value(&before).unwrap(),serde_json::to_value(&after).unwrap());
  let analysis_wrong_identity=runtime.dispatch(Request::Finance{key:"f".repeat(32),access_id:access.clone(),operation:Box::new(analysis_op(selected.archive.id.clone(),None,None))},&mut service).unwrap();assert!(analysis_wrong_identity.error.is_some());assert!(analysis_wrong_identity.finance.is_none());access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let mismatch=runtime.dispatch(Request::Finance{key:"f".repeat(32),access_id:access.clone(),operation:Box::new(F::BrokerActivitySources)},&mut service).unwrap();assert!(mismatch.error.is_some());assert!(mismatch.finance.is_none());
  if let Some(path)=std::env::var_os("NANFENG_ACTIVITY_ACCEPTANCE_OUTPUT"){std::fs::write(path,serde_json::to_vec_pretty(&json!({"boundary":"Production mobile Runtime, synthetic identity and target account; supplied local original PDF bytes only when input given; no installed App or main-device acceptance","sources":sources,"analysis_all":all,"analysis_months":analyses,"analysis_three_months":three,"analysis_wrong_identity_rejected":true,"cold_reopen":true,"ledger_unchanged":true,"wrong_identity_rejected":true})).unwrap()).unwrap();}
 }).unwrap().join().unwrap();
}
