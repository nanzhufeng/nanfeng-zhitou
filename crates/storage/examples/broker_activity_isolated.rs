//! Local private acceptance only: real bytes, synthetic identity and explicit
//! synthetic target account. Never opens the installed application's vault.
#[path="../test-support/identity_fixture.rs"]mod identity_fixture;
use identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input}};
use std::{path::PathBuf,sync::Arc};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=std::env::args().collect();if args.len()<4{return Err("usage: broker_activity_isolated PRIVATE_OUTPUT SYNTHETIC_TARGET PERIOD=PDF...".into())}
 let out=PathBuf::from(&args[1]);let broker=&args[2];let root=tempfile::tempdir()?;let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone())?;let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC IDENTITY ONLY",&session(&p))?;
 let parent=root.path().join("finance");std::fs::create_dir(&parent)?;let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant)?;
 let opening=ledger.preview(Input::Account{label:"Isolated monthly source acceptance".into(),opening:"0".parse()?,opening_ms:1,evidence:"Synthetic target only; original PDF facts unchanged".into()},100)?;let account=ledger.confirm(&opening.token,101)?.result.account.id;
 let before=serde_json::to_value(ledger.read(&account,150)?)?;let mut hashes=vec![];
 for input in &args[3..]{let (period,file)=input.split_once('=').ok_or("PERIOD=PDF required")?;let raw=std::fs::read(file)?;let name=format!("ActivityStatement.{period}.pdf");let v=ledger.broker_pdf_preview(&account,broker,period,&name,&raw)?;let a=ledger.broker_pdf_archive(&v.source,&v.sha256,&account,broker,period,&name,&raw,true,150)?;assert!(ledger.broker_activity_sources()?.reports.iter().all(|r|r.archive.id!=a.id));let b=ledger.broker_activity_bind(&v.source,&a.id,&a.sha256,true,151)?;assert_eq!(ledger.broker_activity_bind(&v.source,&a.id,&a.sha256,true,152)?,b);assert_eq!(ledger.broker_pdf_raw(&a.id)?.as_slice(),raw);hashes.push((period.to_owned(),a.id,a.sha256));}
 assert_eq!(serde_json::to_value(ledger.read(&account,150)?)?,before);drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant)?;let sources=ledger.broker_activity_sources()?;assert_eq!(sources.reports.len(),args.len()-3);
 for r in &sources.reports{assert!(hashes.iter().any(|(period,id,sha)|*period==r.report.period&&*id==r.archive.id&&*sha==r.report.source_sha256));}
 let selected=&sources.reports[0];let analysis_before_restore=ledger.broker_activity_analysis(&selected.archive.id,&sources.source,None,None,&[])?;
 let backups=root.path().join("backups");std::fs::create_dir(&backups)?;let backup=ledger.backup_finance(&backups)?;let material=ledger.reveal_recovery(&backup.id)?;let encrypted=std::fs::read(&backup.package_path)?;let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&root.path().join("restored"),&grant,&encrypted,&material,155)?;let (mut readonly,_)=pending.confirm(&preview.token,&grant,Arc::new(TestKeys::default()),156)?;let restored=readonly.broker_activity_sources()?;assert_eq!(serde_json::to_value(&restored.reports)?,serde_json::to_value(&sources.reports)?);
 let analysis_restored=readonly.broker_activity_analysis(&selected.archive.id,&restored.source,None,None,&[])?;assert_eq!(serde_json::to_value(&analysis_before_restore)?,serde_json::to_value(&analysis_restored)?);assert!(analysis_restored.allocation.as_ref().unwrap().financing.is_none());
 std::fs::write(out,serde_json::to_vec_pretty(&serde_json::json!({"analysis_before_restore":analysis_before_restore,"analysis_restored":analysis_restored,"allocation_restore_equal":true,"boundary":"Actual PDF originals through production SQLCipher archive/binding/projection/reopen/backup/readonly restore; synthetic local identity + target only, not installed-account acceptance","sources":sources,"reopened":true,"restored":true,"ledger_unchanged":true,"daily_nav_available":false}))?)?;
 println!("originals={} reopened=true restored=true ledger_unchanged=true target_identity=synthetic",hashes.len());Ok(())
}
