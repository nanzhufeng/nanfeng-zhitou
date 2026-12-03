//! Preserved official 20-F receipts -> actual ordinary Store -> financial read models.
use nanfeng_core::{cash_quality::*,company_financials::*,research::ResearchFact};
use nanfeng_storage::{ordinary_research::{Store,Security},ordinary_cash_quality::{CaptureDraft,capture_draft_id},ordinary_company_financials::supplement_id,identity_research::Selection};
use serde_json::{Value,json};
#[test]
fn hk_ordinary_cny_financials_reopen_with_real_eps_and_missing_fcf(){
 let generated=tempfile::tempdir().unwrap();
 let path=std::env::var("NANFENG_ALIBABA_CAPTURE_PLAN").unwrap_or_else(|_|{
  let path=generated.path().join("alibaba-plan.json");let app=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop-mobile");
  let output=std::process::Command::new("node").args(["--max-old-space-size=2048","--test","src/SecAlibabaCapture.contract.mjs"]).current_dir(app).env("NANFENG_ALIBABA_CAPTURE_PLAN",&path).output().unwrap();
  assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));path.to_string_lossy().into_owned()
 });
 let input:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();let now=input["now"].as_i64().unwrap();
 let root=tempfile::tempdir().unwrap();let security:Security=serde_json::from_value(input["security"].clone()).unwrap();
 let mut store=Store::open(root.path(),"guest",&security).unwrap();let scope=store.scope.clone();
 let mut original:ResearchFact=serde_json::from_value(input["plan"]["original"].clone()).unwrap();if let ResearchFact::Original(o)=&mut original{o.scope=scope.clone()}else{panic!()};
 store.save(&original,true,now).unwrap();
 let history=input["history"].as_array().unwrap();assert_eq!(history.len(),5);
 for p in history{
  let mut d:CaptureDraft=serde_json::from_value(p["cash"].clone()).unwrap();d.series.scope=scope.clone();d.id=capture_draft_id(&d).unwrap();
  assert!(store.capture_cash(&d,true,now).unwrap().inserted);assert!(!store.capture_cash(&d,true,now+1000).unwrap().inserted);
  let mut s:FinancialSupplementDraft=serde_json::from_value(p["supplement"].clone()).unwrap();s.scope=scope.clone();s.cash_snapshot_id=d.id;s.id=supplement_id(&s).unwrap();
  store.capture_financial_supplement(&s,true,now).unwrap();assert!(!store.capture_financial_supplement(&s,true,now+1000).unwrap().inserted);
 }
 drop(store);
 let store=Store::open_readonly(root.path(),"guest",&security).unwrap();let snapshots=store.cash_snapshots().unwrap();let supplements=store.financial_supplements().unwrap();
 assert_eq!(snapshots.len(),5);assert_eq!(supplements.len(),5);
 assert!(snapshots.iter().all(|p|p.series.currency=="CNY"&&p.cash_capex.is_none()&&p.share_compensation.is_none()));
 let latest=snapshots.iter().find(|p|p.period.end=="2026-03-31").unwrap();assert_eq!(latest.operating.unwrap().to_string(),"76213000000");assert_eq!(latest.revenue.unwrap().to_string(),"1023670000000");assert_eq!(latest.diluted_shares.unwrap().to_string(),"19235000000");
 // Explicit query parameters here do not change the App's unconfirmed default.
 let q:CashQuery=serde_json::from_value(json!({"series":latest.series,"window":"annual","period_end":"2026-03-31","as_of_ms":now,"known_ms":now,"near_zero":"0.000001","applicability":"applicable"})).unwrap();
 let outcome=store.cash_quality(&q).unwrap();assert_eq!(outcome.status,OutcomeStatus::Partial);let values=outcome.values.as_ref().unwrap();assert!(values.free_cash.is_none());assert!(values.per_share.value.is_none());
 let fq=FinancialQuery{series:latest.series.clone(),kind:PeriodKind::Annual,period_end:"2026-03-31".into(),as_of_ms:now,known_ms:now};let result=read_disclosed_financials(&snapshots,&supplements,&fq).unwrap();assert_eq!(result.status,FinancialReadStatus::Available);
 let fields=&result.supplement.as_ref().unwrap().draft.values;assert_eq!(fields[&FinancialField::DilutedEps].to_string(),"5.5");assert_eq!(fields[&FinancialField::OperatingIncome].to_string(),"50150000000");assert_eq!(fields[&FinancialField::TotalAssets].to_string(),"1909570000000");
 let research=store.view(&Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},now).unwrap();assert_eq!(research.facts.len(),1);assert!(research.report.publications.is_empty());
 if let Ok(path)=std::env::var("NANFENG_ALIBABA_STORE_RESULT"){std::fs::write(path,serde_json::to_vec(&json!({"namespace":"guest","security":security,"now":now,"response":{"securities":[{"editable":false,"catalog":scope.catalog,"instrument":scope.entity,"listing":"","symbol":security.symbol,"name":security.name,"venue":"HK","currency":"HKD","kind":"stock","timezone":"","from_ms":0,"revision":1}],"research_view":research,"cash_view":{"scope":scope,"checked_ms":now,"snapshots":snapshots},"financial_view":{"version":1,"scope":scope,"checked_ms":now,"supplements":supplements},"cash_capture_allowed":true,"financial_capture_allowed":true,"cash_quality":{"query":q,"outcome":outcome},"reported_financials":{"query":fq,"result":result}}})).unwrap()).unwrap();}
}
