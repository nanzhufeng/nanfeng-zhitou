//! Replay plans produced by the application from preserved real SEC HTTP receipts.
//! The Store, original validation, capture IDs, read models and arithmetic are real.
use nanfeng_core::{cash_quality::*,company_financials::*,research::{ResearchFact,bytes_hash}};
use nanfeng_storage::{ordinary_research::{Store,Security},ordinary_cash_quality::CaptureDraft,ordinary_company_financials::supplement_id,identity_research::Selection};
use serde_json::{Value,json};
#[test]
fn official_capture_reopens_original_store_and_replays_without_touching_manual_facts(){
 let generated=tempfile::tempdir().unwrap();
 let path=std::env::var("NANFENG_SEC_CAPTURE_PLAN").unwrap_or_else(|_|{
  let path=generated.path().join("sec-capture-plan.json");let app=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop-mobile");
  let output=std::process::Command::new("node").args(["--max-old-space-size=2048","--test","src/SecFinancialCapture.contract.mjs"]).current_dir(app).env("NANFENG_SEC_CAPTURE_PLAN",&path).output().expect("Node and the existing frontend dependencies are required for the cross-language capture contract");
  assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));path.to_string_lossy().into_owned()
 });
 let input:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();let now=input["now"].as_i64().unwrap();let p=&input["plan"];
 let root=tempfile::tempdir().unwrap();let security=Security{id:"US:MSFT:USD:stock".into(),symbol:"MSFT".into(),name:"微软".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
 let mut store=Store::open(root.path(),"guest",&security).unwrap();let scope=store.scope.clone();
 let mut original:ResearchFact=serde_json::from_value(p["original"].clone()).unwrap();if let ResearchFact::Original(o)=&mut original{o.scope=scope.clone()}else{panic!()};
 let mut draft:CaptureDraft=serde_json::from_value(p["cash"].clone()).unwrap();draft.series.scope=scope.clone();draft.id=nanfeng_storage::ordinary_cash_quality::capture_draft_id(&draft).unwrap();
 let mut supplement:FinancialSupplementDraft=serde_json::from_value(p["supplement"].clone()).unwrap();supplement.scope=scope.clone();supplement.cash_snapshot_id=draft.id.clone();supplement.id=supplement_id(&supplement).unwrap();
 // Preserve a separate human-entered source/cash record in the same company.
 let mut manual=original.clone();if let ResearchFact::Original(o)=&mut manual{o.id="a".repeat(32);o.document=b"Human preserved original".to_vec();o.document_sha256=bytes_hash(&o.document);o.canonical_source=nanfeng_core::research::SourceReference::Archive("manual-report.txt".into());}
 store.save(&manual,true,now).unwrap();
 store.save(&original,true,now).unwrap();let point=store.capture_cash(&draft,true,now).unwrap().snapshot;store.capture_financial_supplement(&supplement,true,now).unwrap();
 let history=input["history"].as_array().unwrap();assert_eq!(history.len(),5);
 for p in history{
  let mut d:CaptureDraft=serde_json::from_value(p["cash"].clone()).unwrap();d.series.scope=scope.clone();d.id=nanfeng_storage::ordinary_cash_quality::capture_draft_id(&d).unwrap();store.capture_cash(&d,true,now).unwrap();
  if !p["supplement"].is_null(){let mut s:FinancialSupplementDraft=serde_json::from_value(p["supplement"].clone()).unwrap();s.scope=scope.clone();s.cash_snapshot_id=d.id;s.id=supplement_id(&s).unwrap();store.capture_financial_supplement(&s,true,now).unwrap();}
 }
 let mut manual_cash=draft.clone();manual_cash.source_record="a".repeat(32);if let ResearchFact::Original(o)=&manual{manual_cash.document_sha256=o.document_sha256.clone();}manual_cash.series.provider="Manual preserved report".into();manual_cash.operating=Some("7".parse().unwrap());manual_cash.id=nanfeng_storage::ordinary_cash_quality::capture_draft_id(&manual_cash).unwrap();let human=store.capture_cash(&manual_cash,true,now).unwrap().snapshot;
 store.save(&original,true,now+1000).unwrap();assert!(!store.capture_cash(&draft,true,now+1000).unwrap().inserted);assert!(!store.capture_financial_supplement(&supplement,true,now+1000).unwrap().inserted);drop(store);
 let store=Store::open_readonly(root.path(),"guest",&security).unwrap();let snapshots=store.cash_snapshots().unwrap();assert!(snapshots.contains(&human));assert!(snapshots.contains(&point));assert_eq!(snapshots.len(),6);
 assert_eq!(snapshots.iter().find(|p|p.period.end=="2025-06-30").unwrap().operating.unwrap().to_string(),"136162000000");
 let q:CashQuery=serde_json::from_value(json!({"series":point.series,"window":"annual","period_end":"2026-06-30","as_of_ms":now,"known_ms":now,"near_zero":"0.000001","applicability":"applicable"})).unwrap();
 let result=store.cash_quality(&q).unwrap();let values=result.values.as_ref().unwrap();assert_eq!(values.free_cash.unwrap().to_string(),"66987000000");assert_eq!(values.per_share.value.unwrap().to_string(),"8.98792433");
 let history=read_cash_history(&snapshots,&q).unwrap();assert_eq!(history.points.len(),5);assert!(history.points.iter().all(|p|!p.gap_before));
 let supplements=store.financial_supplements().unwrap();let fq=FinancialQuery{series:point.series.clone(),kind:PeriodKind::Annual,period_end:"2026-06-30".into(),as_of_ms:now,known_ms:now};let reported=read_disclosed_financials(&snapshots,&supplements,&fq).unwrap();assert_eq!(reported.status,FinancialReadStatus::Available);assert_eq!(reported.supplement.unwrap().draft.values[&FinancialField::OperatingIncome].to_string(),"155237000000");
 let fields=&supplements.iter().find(|s|s.draft.cash_snapshot_id==point.id).unwrap().draft.values;
 for (field,expected) in [(FinancialField::BasicEps,"18"),(FinancialField::DilutedEps,"17.95"),(FinancialField::TotalAssets,"758376000000"),(FinancialField::TotalLiabilities,"315989000000"),(FinancialField::TotalEquity,"442387000000")]{assert_eq!(fields[&field].to_string(),expected);}
 let research=store.view(&Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},now).unwrap();assert_eq!(research.facts.len(),2);assert!(research.report.publications.is_empty());
 if let Ok(path)=std::env::var("NANFENG_SEC_STORE_RESULT"){std::fs::write(path,serde_json::to_vec(&json!({"namespace":"guest","security":security,"now":now,"response":{"securities":[{"editable":false,"catalog":scope.catalog,"instrument":scope.entity,"listing":"","symbol":"MSFT","name":"微软","venue":"US","currency":"USD","kind":"stock","timezone":"","from_ms":0,"revision":1}],"research_view":research,"cash_view":{"scope":scope,"checked_ms":now,"snapshots":snapshots},"financial_view":{"version":1,"scope":scope,"checked_ms":now,"supplements":supplements},"cash_capture_allowed":true,"financial_capture_allowed":true,"cash_quality":{"query":q,"outcome":result},"reported_financials":{"query":fq,"result":read_disclosed_financials(&snapshots,&supplements,&fq).unwrap()}}})).unwrap()).unwrap();}
}
