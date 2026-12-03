//! Original79 quarter history replayed only in a new temporary ordinary Store.
//! The two subsequent manual revisions are synthetic, never phone/user data.
use nanfeng_core::{company_financials::FinancialSupplement,research::{ResearchFact,bytes_hash}};
use nanfeng_storage::{ordinary_research::{Store,Security},ordinary_cash_quality::CaptureDraft,identity_research::Selection,ordinary_backup as backup};
use serde_json::{Value,json};

#[test]
fn original79_quarter_correction_removal_and_reimport_preserve_exact_history_on_reopen(){
 let generated=tempfile::tempdir().unwrap();
 let input_path=std::env::var_os("NANFENG_QUARTER_REVISION_INPUT").map(std::path::PathBuf::from).unwrap_or_else(||{
  let path=generated.path().join("quarter-revisions.json");
  let app=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop-mobile");
  let result=std::process::Command::new("node").args(["--test","--test-concurrency=1","src/AlibabaQuarterRecovery.interaction.mjs"]).current_dir(app).env("NANFENG_QUARTER_REVISION_INPUT",&path).output().unwrap();
  assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));path
 });
 let raw=std::fs::read(&input_path).unwrap();
 let input:Value=serde_json::from_slice(&raw).unwrap();
 let security:Security=serde_json::from_value(input["security"].clone()).unwrap();
 let original:ResearchFact=serde_json::from_value(input["original"].clone()).unwrap();
 let mut cash_draft=input["cash"].clone();cash_draft.as_object_mut().unwrap().remove("recorded_ms");
 let cash:CaptureDraft=serde_json::from_value(cash_draft).unwrap();
 let mut history:Vec<FinancialSupplement>=serde_json::from_value(input["originalHistory"].clone()).unwrap();
 assert_eq!(history.len(),2);
 let manual:FinancialSupplement=serde_json::from_value(input["manual"].clone()).unwrap();
 let removed:FinancialSupplement=serde_json::from_value(input["removed"].clone()).unwrap();
 history.extend([manual,removed.clone()]);
 let now=removed.recorded_ms+10;
 let root=tempfile::tempdir().unwrap();
 let mut store=Store::open(root.path(),"guest",&security).unwrap();
 assert_eq!(store.scope,cash.series.scope,"replay retains original scope and exact IDs");
 store.save(&original,true,cash.observed_ms).unwrap();
 assert!(store.capture_cash(&cash,true,input["cash"]["recorded_ms"].as_i64().unwrap()).unwrap().inserted);
 for point in &history{
  let receipt=store.capture_financial_supplement(&point.draft,true,point.recorded_ms).unwrap();
  assert!(receipt.inserted);assert_eq!(receipt.supplement,*point);
 }
 let reimport=serde_json::from_value(input["reimport"].clone()).unwrap();
 let duplicate=store.capture_financial_supplement(&reimport,true,now).unwrap();
 assert!(!duplicate.inserted);assert_eq!(duplicate.supplement,removed);
 assert!(!store.capture_cash(&cash,true,now).unwrap().inserted);
 drop(store);
 let mut readonly=Store::open_readonly(root.path(),"guest",&security).unwrap();
 assert_eq!(readonly.financial_supplements().unwrap(),history);
 let snapshots=readonly.cash_snapshots().unwrap();assert_eq!(snapshots.len(),1);
 assert_eq!(serde_json::to_value(&snapshots[0]).unwrap(),input["cash"]);
 let view=readonly.view(&Selection{catalog:cash.series.scope.catalog.clone(),entity:cash.series.scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},now).unwrap();
 assert_eq!(view.facts,vec![original.clone()]);
 assert!(readonly.capture_financial_supplement(&reimport,true,now).unwrap_err().contains("只读"));
 assert_eq!(readonly.financial_supplements().unwrap(),history);
 drop(readonly);
 // The restored package is newly exported from this isolated Store; it is not
 // an inherited Android backup or a recovered private/user workspace.
 let packages=tempfile::tempdir().unwrap();
 let watchlist=backup::Watchlist{version:1,revision:1,entries:vec![backup::WatchEntry{id:security.id.clone(),symbol:security.symbol.clone(),name:security.name.clone(),venue:security.venue.clone(),currency:security.currency.clone(),kind:security.kind.clone(),changed_ms:cash.observed_ms}]};
 let exported=backup::export(root.path(),"guest",&watchlist,packages.path(),&"ab".repeat(16),now+1).unwrap();
 let package=std::fs::read(&exported.package_path).unwrap();assert_eq!(bytes_hash(&package),exported.sha256);
 let restored=tempfile::tempdir().unwrap();
 let (cancelled,preview)=backup::prepare(restored.path(),"guest",&package,now+2).unwrap();
 assert_eq!(preview.summary.table_rows["ordinary_financial_supplements"],4);
 drop(cancelled);assert!(backup::list(restored.path(),"guest",now+3).unwrap().is_empty());
 let (pending,preview)=backup::prepare(restored.path(),"guest",&package,now+4).unwrap();
 let workspace=pending.confirm(&preview.token,"guest").unwrap();
 let (reopened,path)=backup::open(restored.path(),"guest",&workspace.id,now+5).unwrap();
 assert_eq!(reopened.watchlist,watchlist);assert_eq!(reopened.summary,preview.summary);
 let mut recovered=Store::open_readonly(&path,"guest",&security).unwrap();
 assert_eq!(recovered.financial_supplements().unwrap(),history);
 assert_eq!(serde_json::to_value(recovered.cash_snapshots().unwrap()).unwrap(),json!([input["cash"]]));
 assert_eq!(recovered.view(&Selection{catalog:cash.series.scope.catalog.clone(),entity:cash.series.scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},now+5).unwrap().facts,vec![original]);
 assert!(recovered.capture_financial_supplement(&reimport,true,now+6).unwrap_err().contains("只读"));
 assert_eq!(std::fs::read(&exported.package_path).unwrap(),package);
 assert_eq!(Store::open_readonly(root.path(),"guest",&security).unwrap().financial_supplements().unwrap(),history);
 assert_eq!(std::fs::read(input_path).unwrap(),raw,"archived input remains byte exact");
 if let Some(output)=std::env::var_os("NANFENG_QUARTER_REVISION_RESULT"){
  std::fs::write(output,serde_json::to_vec_pretty(&json!({"passed":true,"input_sha256":bytes_hash(&raw),"scope":"isolated temporary real ordinary Store and newly exported public backup; original79 quarter only; new manual revisions synthetic; no inherited backup, Android/private/real financial writes","original_history":2,"synthetic_revisions":2,"reopened_records":4,"original_exact":true,"cash_exact":true,"reimport_inserted":false,"readonly_writer_rejected":true,"backup_cancel_published_zero":true,"backup_readonly_reopen_exact":true,"current_source_unchanged":true,"restored_summary":reopened.summary})).unwrap()).unwrap();
 }
}
