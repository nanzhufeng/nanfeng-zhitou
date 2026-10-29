use super::*;
use crate::ledger_workflow::Ledger;
#[path="../test-support/identity_fixture.rs"] mod fixture;
use std::sync::Arc;
#[test]fn successful_report_display_is_durable_and_invalid_cache_is_rebuilt(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(fixture::TestKeys::default());let mut identity=crate::identity_workspace::IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=fixture::profile(&"1".repeat(32));let grant=identity.save_verified(&p,"SYNTHETIC",&fixture::session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
 let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
 let r=Request{id:"2".repeat(32),account:"U_SYN_CACHE".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:1};
 ledger.broker_month_prepare(r.clone()).unwrap();ledger.broker_month_start_send(&r.id).unwrap();ledger.broker_month_save_reference(&r.id,"123456789").unwrap();
 let xml=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_CACHE" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_CACHE" currency="USD"/><ChangeInNAV accountId="U_SYN_CACHE" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="1099.87"/><CashReport/><Trades/><OpenPositions/><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 let raw=ledger.broker_month_archive(&r.id,xml,150).unwrap();let first=ledger.broker_month_display_read(&raw.id).unwrap();
 let restored=ledger.broker_month_display_bootstrap().unwrap().unwrap();assert_eq!(restored.raw.id,raw.id);assert_eq!(serde_json::to_value(&first).unwrap(),serde_json::to_value(&restored.data).unwrap());
 let count:i64=ledger.vault.database().read(|db|db.query_row("SELECT COUNT(*) FROM broker_month_display_cache",[],|r|r.get(0))).unwrap();assert_eq!(count,1);
 assert!(ledger.broker_month_current_parsed(&raw.id).unwrap().is_none(),"display cache is not a financial/parser receipt");assert!(ledger.accounts().unwrap().is_empty());drop(ledger);
 let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(serde_json::to_value(&first).unwrap(),serde_json::to_value(ledger.broker_month_display_read(&raw.id).unwrap()).unwrap());
 ledger.vault.database().write(|tx|tx.execute("UPDATE broker_month_display_cache SET payload='bad'",[])).unwrap();
 assert_eq!(serde_json::to_value(&first).unwrap(),serde_json::to_value(ledger.broker_month_display_read(&raw.id).unwrap()).unwrap());assert_eq!(ledger.broker_month_raw(&raw.id).unwrap().as_slice(),xml);
 let restored=ledger.broker_month_display_bootstrap().unwrap().unwrap();assert_eq!(restored.raw.id,raw.id);
 // A second account is deliberately not guessed by the bootstrap.
 let mut other=r.clone();other.id="4".repeat(32);other.account="U_SYN_OTHER".into();ledger.broker_month_prepare(other.clone()).unwrap();ledger.broker_month_start_send(&other.id).unwrap();ledger.broker_month_save_reference(&other.id,"987654321").unwrap();let xml2=String::from_utf8(xml.to_vec()).unwrap().replace("U_SYN_CACHE","U_SYN_OTHER");ledger.broker_month_archive(&other.id,xml2.as_bytes(),160).unwrap();assert!(ledger.broker_month_display_bootstrap().unwrap().is_none());
}
