#[path = "../test-support/identity_fixture.rs"] mod shared_identity_fixture;
use shared_identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::Ledger,broker_auto::Config,broker_credentials::BrokerCredentialRef};
use std::sync::Arc;
fn ms(s:&str)->i64{chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp_millis()}
#[test]fn auto_download_is_persistent_idempotent_and_unknown_send_never_repeats(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();
 let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
 let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert!(ledger.broker_auto_read().unwrap().config.is_none());
 let config=Config{enabled:true,account:"U_SYN_AUTO".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1}};
 let mut wrong=config.clone();wrong.credential.owner="9".repeat(32);assert!(ledger.broker_auto_save(0,wrong).is_err());
 assert_eq!(ledger.broker_auto_save(0,config.clone()).unwrap().revision,1);assert!(ledger.broker_auto_save(0,config.clone()).is_err());
 assert!(ledger.broker_auto_plan(ms("2026-10-06T09:59:59+08:00")).unwrap().is_none());
 let now=ms("2026-10-06T10:00:00+08:00");let plan=ledger.broker_auto_plan(now).unwrap().unwrap();assert!(!plan.resume);assert_eq!(plan.request.period,"2026-09");
 assert_eq!(ledger.broker_auto_plan(now).unwrap().unwrap().request,plan.request,"prepared restart reuses identity");
 ledger.broker_month_start_send(&plan.request.id).unwrap();assert!(ledger.broker_auto_plan(now+1000).unwrap().is_none());
 ledger.broker_month_unknown(&plan.request.id).unwrap();drop(ledger);
 let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert!(ledger.broker_auto_plan(ms("2026-10-07T22:00:00+08:00")).unwrap().is_none());
 let mut off=config.clone();off.enabled=false;ledger.broker_auto_save(1,off).unwrap();assert!(ledger.broker_auto_plan(now).unwrap().is_none());ledger.broker_auto_save(2,config.clone()).unwrap();
 assert!(ledger.broker_auto_plan(ms("2026-10-10T22:00:00+08:00")).unwrap().is_none(),"toggle cannot erase unknown Send");
 let mut other=config.clone();other.query_id="900002".into();ledger.broker_auto_save(3,other).unwrap();ledger.broker_auto_save(4,config.clone()).unwrap();
 assert!(ledger.broker_auto_plan(ms("2026-10-10T22:00:00+08:00")).unwrap().is_none(),"switching query cannot erase unknown Send");
 let later=ledger.broker_auto_plan(ms("2026-11-06T10:00:00+08:00")).unwrap().unwrap();assert_eq!(later.request.period,"2026-10");assert_ne!(later.request.id,plan.request.id);
 ledger.broker_month_start_send(&later.request.id).unwrap();ledger.broker_month_save_reference(&later.request.id,"123456789").unwrap();ledger.broker_month_unknown(&later.request.id).unwrap();
 assert!(ledger.broker_auto_plan(ms("2026-11-06T10:01:00+08:00")).unwrap().is_none());
 let resume=ledger.broker_auto_plan(ms("2026-11-06T22:00:00+08:00")).unwrap().unwrap();assert!(resume.resume);assert_eq!(resume.request.id,later.request.id);
 let mut rotated=config;rotated.credential.version=2;ledger.broker_auto_save(5,rotated).unwrap();
 assert!(ledger.broker_auto_plan(ms("2026-11-07T10:00:00+08:00")).unwrap().is_none(),"a pending reference cannot silently use a rotated credential");
}
