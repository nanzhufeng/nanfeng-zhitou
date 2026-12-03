#[path = "../test-support/identity_fixture.rs"] mod identity_fixture;
use identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input}};
use std::sync::Arc;
#[path="../../core/test-support/broker_pdf_fixture.rs"]mod pdf_fixture;

#[test]
fn masked_monthly_source_requires_explicit_binding_and_survives_encrypted_reopen_without_posting(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC IDENTITY ONLY",&session(&p)).unwrap();
  let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let opening=ledger.preview(Input::Account{label:"Synthetic activity source".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC fixture only".into()},100).unwrap();let account=ledger.confirm(&opening.token,101).unwrap().result.account.id;
  let before=serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap();
  let raw=pdf_fixture::activity_fixture_with_extra("U***4567","13.00","Trades\nSymbol\nDate/Time\nQuantity\nT. Price\nC. Price\nProceeds\nComm/Fee\nBasis\nRealized P/L\nMTM P/L\nCode\nStocks\nUSD\nABC\n2026-10-05,10:34:34\n1\n90\n98\n-90\n-1\n91\n0\n8\nO\nDividends\nDate\nDescription\nAmount\nUSD\n2026-10-01\nABC dividend\n2.50\nNotes/Legal Notes\nTrade execution times are displayed in Eastern Time.");
  let preview=ledger.broker_pdf_preview(&account,"U1234567","2026-10","synthetic.pdf",&raw).unwrap();assert!(!preview.matched);
  let archived=ledger.broker_pdf_archive(&preview.source,&preview.sha256,&account,"U1234567","2026-10","synthetic.pdf",&raw,true,150).unwrap();
  assert!(ledger.broker_activity_sources().unwrap().reports.is_empty());
  assert!(ledger.broker_activity_bind(&preview.source,&archived.id,&archived.sha256,false,151).is_err());
  assert!(ledger.broker_activity_bind("wrong-source",&archived.id,&archived.sha256,true,151).is_err());
  let binding=ledger.broker_activity_bind(&preview.source,&archived.id,&archived.sha256,true,151).unwrap();
  assert_eq!(ledger.broker_activity_bind(&preview.source,&archived.id,&archived.sha256,true,152).unwrap(),binding);
  let sources=ledger.broker_activity_sources().unwrap();assert_eq!(sources.reports.len(),1);let report=&sources.reports[0];
  assert_eq!(report.binding.parser_version,"ibkr-activity-monthly-evidence-v1");let history=report.report.source_history.as_ref().unwrap();assert_eq!(history.trades.len(),1);assert_eq!(history.cash.len(),1);assert_eq!(history.trades[0].source.sha256,archived.sha256);
  assert_eq!(report.binding.account,account);assert_eq!(report.binding.broker_account,"U1234567");assert_eq!(report.report.nav["Total"].closing.to_string(),"113");assert_eq!(report.report.reported_twr_percent.to_string(),"13");assert!(!report.report.daily_nav_available);assert!(!report.report.authenticity_verified);
  let snapshot = serde_json::from_value(serde_json::json!({
   "version":1,"broker":"ibkr","account":"U1234567","currency":"USD","captured_ms":160,
   "source_date":"2026-11-02","source_time":"10:00","source_hashes":["1".repeat(64)],
   "securities_value":"0","holding_profit":"0","positions":[],
   "principal":{"amount":"100","opening":"90","net_inflows":"10"},
   "account_summary":{"source_hash":"1".repeat(64),"source_date":"2026-11-02","source_time":"10:00","net_asset":"108","securities_value":"0"}
  })).unwrap();
  ledger.ibkr_screenshot_save(snapshot,true,160).unwrap();
  let with_principal=ledger.broker_activity_analysis(&archived.id,&sources.source,None,None,&[]).unwrap();
  assert_eq!(with_principal.principal_return.net_profit.unwrap().to_string(),"8");
  assert_eq!(with_principal.principal_dates,["2026-11-02"]);
  assert_eq!(with_principal.allocation.unwrap().net_assets.unwrap().to_string(),"113");
  let analysis=ledger.broker_activity_analysis(&archived.id,&sources.source,None,None,&[]).unwrap();let allocation=analysis.allocation.as_ref().unwrap();assert_eq!(allocation.net_assets.unwrap().to_string(),"113");assert!(allocation.financing.is_none());assert_eq!(allocation.reported_source.as_ref().unwrap().sha256,archived.sha256);assert_eq!(analysis.account,"U1234567");assert_eq!(analysis.local_account,account);assert_eq!(analysis.rows[0].profit.unwrap().to_string(),"8");assert!(analysis.rows[0].realized.is_none());assert_eq!(analysis.activity_history.len(),1);assert!(analysis.calendar.days.is_empty());assert_eq!(analysis.calendar.months.len(),1);assert!(analysis.performance.points[0].profit.is_none());
  assert!(ledger.broker_activity_analysis(&archived.id,"wrong-source",None,None,&[]).is_err());assert!(ledger.broker_activity_analysis(&"f".repeat(64),&sources.source,None,None,&[]).is_err());
  assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);
  drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.broker_activity_sources().unwrap().reports[0].report.source_history.as_ref().unwrap().trades.len(),1);assert_eq!(ledger.broker_activity_sources().unwrap().reports.len(),1);assert_eq!(ledger.broker_pdf_raw(&archived.id).unwrap().as_slice(),raw);
  let revised_raw=pdf_fixture::activity_fixture("U***4567","12.00");let revised=ledger.broker_pdf_preview(&account,"U1234567","2026-10","revised.pdf",&revised_raw).unwrap();let revised=ledger.broker_pdf_archive(&revised.source,&revised.sha256,&account,"U1234567","2026-10","revised.pdf",&revised_raw,true,153).unwrap();assert_eq!(revised.version,2);ledger.broker_activity_bind(&preview.source,&revised.id,&revised.sha256,true,154).unwrap();let sources=ledger.broker_activity_sources().unwrap();assert_eq!(sources.reports.len(),2);let chosen=ledger.broker_activity_analysis(&revised.id,&sources.source,None,None,&[]).unwrap();assert_eq!(chosen.activity_history[0].report.reported_twr_percent.to_string(),"12");let chosen=ledger.broker_activity_analysis(&archived.id,&sources.source,None,None,&[]).unwrap();assert_eq!(chosen.activity_history[0].report.reported_twr_percent.to_string(),"13");assert_eq!(sources.reports[0].archive.version,2);assert_eq!(sources.reports[0].report.reported_twr_percent.to_string(),"12");assert_eq!(sources.reports[1].report.reported_twr_percent.to_string(),"13");
  let backups=root.path().join("backups");std::fs::create_dir(&backups).unwrap();let backup=ledger.backup_finance(&backups).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let encrypted=std::fs::read(&backup.package_path).unwrap();
  let (pending,preview_restore)=nanfeng_storage::financial_recovery::prepare(&root.path().join("restored"),&grant,&encrypted,&material,155).unwrap();let (mut readonly,_)=pending.confirm(&preview_restore.token,&grant,Arc::new(TestKeys::default()),156).unwrap();assert_eq!(readonly.broker_activity_sources().unwrap().reports.len(),2);assert_eq!(readonly.broker_activity_sources().unwrap().reports[1].report.source_history.as_ref().unwrap().cash[0].amount.to_string(),"2.5");let readonly_source=readonly.broker_activity_sources().unwrap().source;assert_eq!(readonly.broker_activity_analysis(&archived.id,&readonly_source,None,None,&[]).unwrap().rows[0].profit.unwrap().to_string(),"8");assert!(readonly.broker_activity_bind(&preview.source,&archived.id,&archived.sha256,true,157).is_err());
  assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);
  let wrong=ledger.broker_pdf_preview(&account,"U1234568","2026-10","wrong.pdf",&raw).unwrap();let wrong=ledger.broker_pdf_archive(&wrong.source,&wrong.sha256,&account,"U1234568","2026-10","wrong.pdf",&raw,true,153).unwrap();assert!(ledger.broker_activity_bind(&preview.source,&wrong.id,&wrong.sha256,true,154).is_err());
 }).unwrap().join().unwrap();
}
