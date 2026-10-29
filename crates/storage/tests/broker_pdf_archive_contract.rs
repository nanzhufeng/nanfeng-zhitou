#[path = "../test-support/identity_fixture.rs"] mod identity_fixture;
use identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input}};
use std::sync::Arc;
#[path="../../core/test-support/broker_pdf_fixture.rs"]mod pdf_fixture;

#[test]
fn private_pdf_archive_is_idempotent_revised_preserved_and_no_financial_write(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC IDENTITY ONLY",&session(&p)).unwrap();
  let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let opening=ledger.preview(Input::Account{label:"Synthetic PDF archive account".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC fixture only".into()},100).unwrap();let account=ledger.confirm(&opening.token,101).unwrap().result.account.id;
  let before=serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap();
  // Invalid/unidentified PDF remains an encrypted isolated archive; never counted as an official match.
  let raw=b"%PDF-1.4\nSYNTHETIC MALFORMED FIXTURE ONLY\n%%EOF";
  let preview=ledger.broker_pdf_preview(&account,"U1234567","2026-09","fixture.pdf",raw).unwrap();
  assert!(!preview.matched);assert!(!preview.authenticity_verified);
  assert!(ledger.broker_pdf_archive(&preview.source,&preview.sha256,&account,"U1234567","2026-09","fixture.pdf",raw,false,150).is_err());
  assert!(ledger.broker_pdf_archives(&account,"U1234567","2026-09").unwrap().archives.is_empty());
  let first=ledger.broker_pdf_archive(&preview.source,&preview.sha256,&account,"U1234567","2026-09","fixture.pdf",raw,true,150).unwrap();assert_eq!(first.version,1);assert!(!first.matched);
  let again=ledger.broker_pdf_archive(&preview.source,&preview.sha256,&account,"U1234567","2026-09","fixture.pdf",raw,true,151).unwrap();assert_eq!(again,first);
  let changed=b"%PDF-1.4\nSYNTHETIC MALFORMED CHANGED FIXTURE\n%%EOF";let preview=ledger.broker_pdf_preview(&account,"U1234567","2026-09","fixture.pdf",changed).unwrap();let second=ledger.broker_pdf_archive(&preview.source,&preview.sha256,&account,"U1234567","2026-09","fixture.pdf",changed,true,152).unwrap();assert_eq!(second.version,2);assert!(second.source_changed);
  assert_eq!(ledger.broker_pdf_raw(&first.id).unwrap().as_slice(),raw);assert_eq!(ledger.broker_pdf_raw(&second.id).unwrap().as_slice(),changed);
  let view=ledger.broker_pdf_archives(&account,"U1234567","2026-09").unwrap();assert_eq!(view.archives.len(),2);assert_eq!(view.completeness,"neither");assert!(view.archive_only);assert!(view.financially_submitted.is_none());
  assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);drop(ledger);
  let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.broker_pdf_raw(&first.id).unwrap().as_slice(),raw);assert_eq!(ledger.broker_pdf_archives(&account,"U1234567","2026-09").unwrap(),view);
  let actual=pdf_fixture::fixture("U1234567","September 1, 2026 - September 30, 2026","matched");let preview=ledger.broker_pdf_preview(&account,"U1234567","2026-09","synthetic.pdf",&actual).unwrap();assert!(preview.matched);
  let matched=ledger.broker_pdf_archive(&preview.source,&preview.sha256,&account,"U1234567","2026-09","synthetic.pdf",&actual,true,153).unwrap();
  assert_eq!(ledger.broker_pdf_archives(&account,"U1234567","2026-09").unwrap().completeness,"pdf_only");
  use nanfeng_storage::{broker_months::Request,broker_credentials::BrokerCredentialRef};
  let request=Request{id:"2".repeat(32),account:"U1234567".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:1};
  ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456789").unwrap();
  let flex=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U1234567" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades/><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  ledger.broker_month_archive(&request.id,flex,154).unwrap();let both=ledger.broker_pdf_archives(&account,"U1234567","2026-09").unwrap();assert_eq!(both.completeness,"both");assert!(both.archive_only);assert!(both.financially_submitted.is_none());
  assert!(ledger.broker_pdf_archives(&"9".repeat(32),"U1234567","2026-09").is_err());
  let other=ledger.preview(Input::Account{label:"Second synthetic archive scope".into(),opening:"0".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC fixture only".into()},154).unwrap();let other=ledger.confirm(&other.token,155).unwrap().result.account.id;
  assert_eq!(ledger.broker_pdf_archives(&other,"U1234567","2026-09").unwrap().completeness,"flex_only");
  let backups=root.path().join("backups");std::fs::create_dir(&backups).unwrap();let backup=ledger.backup_finance(&backups).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let encrypted=std::fs::read(&backup.package_path).unwrap();
  let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&root.path().join("restored"),&grant,&encrypted,&material,155).unwrap();let (mut readonly,_)=pending.confirm(&preview.token,&grant,Arc::new(TestKeys::default()),156).unwrap();
  assert_eq!(readonly.broker_pdf_archives(&account,"U1234567","2026-09").unwrap().archives,both.archives);assert_eq!(readonly.broker_pdf_raw(&matched.id).unwrap().as_slice(),actual.as_slice());assert_eq!(readonly.broker_pdf_raw(&first.id).unwrap().as_slice(),raw);
  assert!(readonly.broker_pdf_preview(&account,"U1234567","2026-09","synthetic.pdf",&actual).is_err());
  assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);
 }).unwrap().join().unwrap();
}
