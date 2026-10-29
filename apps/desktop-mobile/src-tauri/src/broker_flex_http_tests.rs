use super::*;
#[test]fn monthly_request_persists_reference_resumes_without_second_send_and_archives_original(){
 use nanfeng_storage::{broker_months as journal,vault::{EncryptedDatabase,DatabaseKey,Migration}};
 let dir=tempfile::tempdir().unwrap();let path=dir.path().join("same-financial-journal.db");let key=DatabaseKey::from_bytes([39;32]);
 let mut db=EncryptedDatabase::create(&path,Some(&key)).unwrap();db.migrate(&[Migration{version:1,name:"broker monthly journal fixture",sql:journal::SCHEMA}]).unwrap();
 let owner="a".repeat(32);let request=journal::Request{id:"c".repeat(32),account:"U_SYN_M3".into(),period:"2026-09".into(),query_id:"900001".into(),credential:nanfeng_storage::broker_credentials::BrokerCredentialRef{owner:owner.clone(),id:"b".repeat(32),version:1},requested_ms:1};
 journal::prepare(&mut db,&owner,request.clone()).unwrap();
 let mut first=script(vec![GENERATED]);
 let result=single_month_journal(&mut first,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:request.id.clone()});
 assert!(matches!(result,Err(Failure::NetworkUnknown)));
 let saved=journal::load(&db,&owner,&request.id).unwrap().unwrap();assert_eq!(saved.reference.as_deref(),Some("123456789"),"Reference must be durable before GetStatement");assert_eq!(saved.state,journal::State::GetUnknown);
 drop(db);let mut db=EncryptedDatabase::open(&path,Some(&key)).unwrap();let mut resumed=script(vec![RAW]);
 let result=single_month_journal(&mut resumed,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:request.id.clone()}).unwrap_or_else(|_|panic!("known Reference must resume"));
 assert_eq!(first.calls,["SendRequest","GetStatement"]);assert_eq!(resumed.calls,["GetStatement"]);
 let completed=journal::load(&db,&owner,&request.id).unwrap().unwrap();assert_eq!(completed.state,journal::State::Downloaded);
 let raw_id=completed.raw_id.unwrap();assert_eq!(journal::read_raw(&db,&owner,&raw_id).unwrap().as_slice(),RAW);assert_eq!(result.sha256,"cdddc4e6ca77ab7c87dded7c093cf98568920c953cf5aebeaeb5f355df8d550e");
 let meta=journal::metadata(&db,&owner,&raw_id).unwrap().unwrap();assert_eq!(meta.version,1);assert!(!meta.complete_numeric_schema_verified);assert!(meta.parser_version.is_none());
}
#[test]fn monthly_archive_preserves_changed_versions_quarantine_and_unknown_send_without_auto_retry(){
 use nanfeng_storage::{broker_months as journal,vault::{EncryptedDatabase,DatabaseKey,Migration}};
 let dir=tempfile::tempdir().unwrap();let mut db=EncryptedDatabase::create(&dir.path().join("same-original-vault.db"),Some(&DatabaseKey::from_bytes([40;32]))).unwrap();db.migrate(&[Migration{version:1,name:"broker monthly archive fixture",sql:journal::SCHEMA}]).unwrap();let owner="a".repeat(32);
 let request=|id:&str|journal::Request{id:id.repeat(32),account:"U_SYN_M3".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:owner.clone(),id:"b".repeat(32),version:1},requested_ms:1};
 let mut originals=vec![];
 for (id,raw,version) in [("1",RAW.to_vec(),1),("2",String::from_utf8(RAW.to_vec()).unwrap().replace("SYNTHETIC M3 ONLY","SYNTHETIC M3 REVISION").into_bytes(),2),("3",RAW.to_vec(),1)]{
  let job=journal::prepare(&mut db,&owner,request(id)).unwrap();let mut http=script(vec![GENERATED,&raw]);
  single_month_journal(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:job.request.id.clone()}).unwrap_or_else(|_|panic!("valid raw rejected"));
  let raw_id=journal::load(&db,&owner,&job.request.id).unwrap().unwrap().raw_id.unwrap();let meta=journal::metadata(&db,&owner,&raw_id).unwrap().unwrap();assert_eq!(meta.version,version);assert!(!meta.complete_numeric_schema_verified);assert_eq!(journal::read_raw(&db,&owner,&raw_id).unwrap().as_slice(),raw.as_slice());originals.push(raw_id);
 }
 assert_eq!(originals[0],originals[2]);assert_ne!(originals[0],originals[1]);assert_eq!(journal::read_raw(&db,&owner,&originals[0]).unwrap().as_slice(),RAW);
 let changed=journal::Request{query_id:"900002".into(),..request("1")};assert!(journal::prepare(&mut db,&owner,changed).unwrap_err().contains("ID_CONFLICT"));
 let job=journal::prepare(&mut db,&owner,request("4")).unwrap();let wrong=String::from_utf8(RAW.to_vec()).unwrap().replace("U_SYN_M3","U_SYN_WRONG").into_bytes();let mut http=script(vec![GENERATED,&wrong]);
 let downloaded=single_month_journal(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:job.request.id.clone()}).unwrap_or_else(|_|panic!("quarantined raw must remain available"));assert!(downloaded.inspection.is_err());
 let quarantined=journal::load(&db,&owner,&job.request.id).unwrap().unwrap();assert_eq!(quarantined.state,journal::State::Quarantined);let meta=journal::metadata(&db,&owner,quarantined.raw_id.as_ref().unwrap()).unwrap().unwrap();assert!(!meta.envelope_accepted);assert_eq!(meta.format,"unclassified");assert_eq!(journal::read_raw(&db,&owner,&meta.id).unwrap().as_slice(),wrong.as_slice());
 let unknown=journal::prepare(&mut db,&owner,request("5")).unwrap();let mut disconnected=script(vec![]);
 assert!(matches!(single_month_journal(&mut disconnected,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:unknown.request.id.clone()}),Err(Failure::NetworkUnknown)));
 assert_eq!(journal::load(&db,&owner,&unknown.request.id).unwrap().unwrap().state,journal::State::RequestUnknown);
 let mut forbidden_retry=script(vec![]);assert!(matches!(single_month_journal(&mut forbidden_retry,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:unknown.request.id.clone()}),Err(Failure::SendOutcomeUnknown)));assert!(forbidden_retry.calls.is_empty());
 let denied=journal::prepare(&mut db,&owner,request("6")).unwrap();let mut http=script(vec![]);http.responses.push_back(Response{status:403,body:Zeroizing::new(vec![])});
 assert!(matches!(single_month_journal(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:denied.request.id.clone()}),Err(Failure::Authentication)));
 let failed=journal::load(&db,&owner,&denied.request.id).unwrap().unwrap();assert_eq!(failed.state,journal::State::Failed);assert_eq!(failed.failure,Some(journal::KnownFailure::Authentication));
 let cancelled=journal::prepare(&mut db,&owner,request("7")).unwrap();journal::cancel(&mut db,&owner,&cancelled.request.id).unwrap();let mut idle=script(vec![]);assert!(matches!(single_month_journal(&mut idle,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true,&mut DatabaseJournal{db:&mut db,owner:owner.clone(),id:cancelled.request.id}),Err(Failure::CancelledOrStale)));assert!(idle.calls.is_empty());
 let rows:i64=db.read(|cn|cn.query_row("SELECT COUNT(*) FROM broker_month_raw",[],|row|row.get(0))).unwrap();assert_eq!(rows,3);assert_eq!(journal::read_raw(&db,&owner,&originals[0]).unwrap().as_slice(),RAW);
}
const RAW:&[u8]=br#"<FlexQueryResponse queryName="SYNTHETIC M3 ONLY" type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades><Trade tradeID="SYN_M3_T1"/></Trades><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
const GENERATED:&[u8]=br#"<FlexStatementResponse><Status>Success</Status><ReferenceCode>123456789</ReferenceCode><url>https://attacker.invalid/steal-token</url></FlexStatementResponse>"#;
fn credential()->Credentials{
 struct BrokerPlatform;
 impl nanfeng_storage::broker_credentials::Backend for BrokerPlatform{
  fn read(&self,slot:&str)->Result<Zeroizing<Vec<u8>>,nanfeng_storage::broker_credentials::Error>{assert_eq!(slot.len(),64);Ok(Zeroizing::new(b"ISOLATED-SYNTHETIC-TOKEN-NOT-A-CREDENTIAL".to_vec()))}
  fn create(&self,_:&str,_:&[u8])->Result<(),nanfeng_storage::broker_credentials::Error>{panic!("transport cannot create secrets")}
  fn delete(&self,_:&str)->Result<bool,nanfeng_storage::broker_credentials::Error>{panic!("transport cannot delete secrets")}
 }
 let reference=BrokerCredentialRef{owner:"a".repeat(32),id:"b".repeat(32),version:1};
 let store=nanfeng_storage::broker_credentials::ScopedSecrets::new(reference.owner.clone(),BrokerPlatform).unwrap();Credentials::from_broker_store(&store,reference).unwrap_or_else(|_|panic!("scoped broker store rejected"))
}
#[derive(Default)]struct TestClock(Duration);
impl Clock for TestClock{fn elapsed(&self)->Duration{self.0}fn wait(&mut self,d:Duration){self.0+=d;}fn utc_month(&self)->String{"2026-10".into()}}
struct Script{responses:VecDeque<Response>,calls:Vec<String>,invalidate:Option<std::sync::Arc<std::sync::atomic::AtomicBool>>}
impl Transport for Script{
 fn get(&mut self,request:Request<'_>,credentials:&Credentials,remaining:Duration)->Result<Response,Failure>{
  assert!(remaining>Duration::ZERO);assert_eq!(credentials.reference.owner,"a".repeat(32));assert_eq!(credentials.reference.id,"b".repeat(32));assert_eq!(credentials.reference.version,1);
  match request{Request::Send{query,from,to}=>{assert_eq!((query,from,to),("900001","20260901","20260930"));self.calls.push("SendRequest".into())},Request::Get{reference}=>{assert_eq!(reference,"123456789");self.calls.push("GetStatement".into())}}
  if let Some(flag)=&self.invalidate{flag.store(false,std::sync::atomic::Ordering::SeqCst)}
  self.responses.pop_front().ok_or(Failure::NetworkUnknown)
 }
}
fn script(bodies:Vec<&[u8]>)->Script{Script{responses:bodies.into_iter().map(|b|Response{status:200,body:Zeroizing::new(b.to_vec())}).collect(),calls:vec![],invalidate:None}}
#[test]fn manual_month_uses_reference_and_bounded_generation_then_returns_original_only(){
 let pending=b"<FlexStatementResponse><Status>Fail</Status><ErrorCode>1019</ErrorCode><ErrorMessage>synthetic generation</ErrorMessage></FlexStatementResponse>";
 let mut http=script(vec![GENERATED,pending,RAW]);let mut clock=TestClock::default();
 let result=single_month(&mut http,&mut clock,credential(),"900001","2026-09","U_SYN_M3",||true).unwrap_or_else(|_|panic!("valid isolated provider source rejected"));
 assert_eq!(http.calls,["SendRequest","GetStatement","GetStatement"]);assert_eq!(clock.elapsed(),Duration::from_secs(7));assert_eq!(result.raw.as_slice(),RAW);
 assert_eq!(result.inspection.unwrap().sha256,"cdddc4e6ca77ab7c87dded7c093cf98568920c953cf5aebeaeb5f355df8d550e");assert_eq!(result.sha256,"cdddc4e6ca77ab7c87dded7c093cf98568920c953cf5aebeaeb5f355df8d550e");
 assert_eq!(BASE,"https://ndcdyn.interactivebrokers.com/AccountManagement/FlexWebService");
}
#[test]fn stale_or_protocol_failures_stop_while_downloaded_invalid_reports_are_quarantined(){
 let mut expired=script(vec![]);assert!(matches!(single_month(&mut expired,&mut TestClock(Duration::from_secs(90)),credential(),"900001","2026-09","U_SYN_M3",||true),Err(Failure::TimeoutUnknown)));assert!(expired.calls.is_empty());
 let mut future=script(vec![]);assert!(matches!(single_month(&mut future,&mut TestClock::default(),credential(),"900001","2026-10","U_SYN_M3",||true),Err(Failure::Configuration)));assert!(future.calls.is_empty());
 let flag=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));let mut http=script(vec![GENERATED]);http.invalidate=Some(flag.clone());
 assert!(matches!(single_month(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||flag.load(std::sync::atomic::Ordering::SeqCst)),Err(Failure::CancelledOrStale)));assert_eq!(http.calls.len(),1);
 for (code,expected) in [(1012,Failure::Authentication),(1013,Failure::IpRestricted),(1014,Failure::InvalidQuery),(1018,Failure::RateLimited)]{
  let body=format!("<FlexStatementResponse><Status>Fail</Status><ErrorCode>{code}</ErrorCode><ErrorMessage>ISOLATED-SYNTHETIC-TOKEN-NOT-A-CREDENTIAL</ErrorMessage></FlexStatementResponse>");let mut http=script(vec![body.as_bytes()]);
  let Err(actual)=single_month(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true)else{panic!("unsafe raw returned")};assert_eq!(actual,expected);assert!(!format!("{actual:?}").contains("TOKEN"));assert_eq!(http.calls.len(),1);
 }
 let mut http=script(vec![GENERATED]);http.responses[0].status=302;assert!(matches!(single_month(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true),Err(Failure::RedirectRefused)));
 for (from,to) in [("20260930","20260929"),("U_SYN_M3","U_WRONG_SYN"),("<CashReport/>","")]{
  let wrong=String::from_utf8(RAW.to_vec()).unwrap().replace(from,to);let mut http=script(vec![GENERATED,wrong.as_bytes()]);let quarantined=single_month(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true).unwrap_or_else(|_|panic!("failed report must remain available for private quarantine"));assert!(quarantined.inspection.is_err());assert_eq!(quarantined.raw.as_slice(),wrong.as_bytes());
 }
 let echo=String::from_utf8(RAW.to_vec()).unwrap().replace("SYNTHETIC M3 ONLY","ISOLATED-SYNTHETIC-TOKEN-NOT-A-CREDENTIAL");let mut http=script(vec![GENERATED,echo.as_bytes()]);assert!(matches!(single_month(&mut http,&mut TestClock::default(),credential(),"900001","2026-09","U_SYN_M3",||true),Err(Failure::CredentialEcho)));
}
#[test]fn same_actual_token_cannot_reset_pacing_by_rotating_credential_references(){
 let mut pace=Pacer::default();let start=Instant::now();let first=credential();let mut rotated=credential();rotated.reference.id="c".repeat(32);rotated.reference.version=2;
 for second in 0..10{assert_eq!(pace.allow(&first.secret,start+Duration::from_secs(second)),Ok(()));}
 assert_eq!(pace.allow(&rotated.secret,start+Duration::from_secs(10)),Err(Failure::RateLimited));
 assert_eq!(pace.allow(&rotated.secret,start+Duration::from_secs(60)),Ok(()));assert_eq!(pace.allow(&rotated.secret,start+Duration::from_secs(60)),Err(Failure::RateLimited));
}
