//! Actual reviewed issuer PDF through the existing append-only Store owners.
use nanfeng_core::{cash_quality::*,company_financials::*,research::ResearchFact};
use nanfeng_storage::{ordinary_research::{Store,Security},ordinary_cash_quality::{CaptureDraft,capture_draft_id},ordinary_company_financials::supplement_id};
use serde_json::{Value,json};
#[test]
fn actual_quarter_pdf_reopens_with_independent_cash_eps_gross_margin_and_pit(){
 let generated=tempfile::tempdir().unwrap();
 let path=std::env::var("NANFENG_ALIBABA_QUARTER_PLAN").unwrap_or_else(|_|{
  let path=generated.path().join("quarter-plan.json");let app=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop-mobile");
  let node=std::env::var("NANFENG_NODE").unwrap_or_else(|_|"node".into());
  let output=std::process::Command::new(node).args(["--test","src/AlibabaQuarterDisclosure.contract.mjs"]).current_dir(app).env("NANFENG_ALIBABA_QUARTER_PLAN",&path).output().unwrap();
  assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));path.to_string_lossy().into_owned()
 });
 let p:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
 let now=p["original"]["fact"]["collected_ms"].as_i64().unwrap()+1000;
 let root=tempfile::tempdir().unwrap();let security=Security{id:"HK:9988.HK:HKD:stock".into(),symbol:"9988.HK".into(),name:"阿里巴巴-W".into(),venue:"HK".into(),currency:"HKD".into(),kind:"stock".into()};
 let mut store=Store::open(root.path(),"guest",&security).unwrap();let scope=store.scope.clone();
 let mut original:ResearchFact=serde_json::from_value(p["original"].clone()).unwrap();if let ResearchFact::Original(o)=&mut original{o.scope=scope.clone();assert_eq!(o.document.len(),493574)}else{panic!()}
 let mut draft:CaptureDraft=serde_json::from_value(p["cash"].clone()).unwrap();draft.series.scope=scope.clone();draft.id=capture_draft_id(&draft).unwrap();
 let mut supplement:FinancialSupplementDraft=serde_json::from_value(p["supplement"].clone()).unwrap();supplement.scope=scope.clone();supplement.cash_snapshot_id=draft.id.clone();supplement.id=supplement_id(&supplement).unwrap();
 store.save(&original,true,now).unwrap();store.capture_cash(&draft,true,now).unwrap();store.capture_financial_supplement(&supplement,true,now).unwrap();
 assert!(!store.capture_cash(&draft,true,now+1).unwrap().inserted);assert!(!store.capture_financial_supplement(&supplement,true,now+1).unwrap().inserted);
 drop(store);let store=Store::open_readonly(root.path(),"guest",&security).unwrap();let snapshots=store.cash_snapshots().unwrap();let supplements=store.financial_supplements().unwrap();
 assert_eq!(snapshots.len(),1);assert_eq!(supplements.len(),1);let q:CashQuery=serde_json::from_value(json!({"series":draft.series,"window":"quarter","period_end":"2026-06-30","as_of_ms":now,"known_ms":now,"near_zero":"0.000001","applicability":"applicable"})).unwrap();
 let cash=store.cash_quality(&q).unwrap();assert_eq!(cash.values.as_ref().unwrap().free_cash.unwrap().to_string(),"-44733000000");
 let fq=FinancialQuery{series:draft.series.clone(),kind:PeriodKind::IndependentQuarter,period_end:"2026-06-30".into(),as_of_ms:now,known_ms:now};
 let financial=read_disclosed_financials(&snapshots,&supplements,&fq).unwrap();assert_eq!(financial.status,FinancialReadStatus::Available);
 assert_eq!(financial.supplement.as_ref().unwrap().draft.values[&FinancialField::DilutedEps].to_string(),"0.46");
 assert_eq!(financial.gross_margin.as_ref().unwrap().percent.unwrap().to_string(),"38.24348492");
 let mut before=fq.clone();before.known_ms=now-1;assert_ne!(read_disclosed_financials(&snapshots,&supplements,&before).unwrap().status,FinancialReadStatus::Available);
 let mut ttm=q.clone();ttm.window=CashWindow::Ttm;assert!(store.cash_quality(&ttm).unwrap().values.is_none());
 if let Ok(out)=std::env::var("NANFENG_ALIBABA_QUARTER_RESULT"){std::fs::write(out,serde_json::to_vec(&json!({"source":"actual reviewed Alibaba PDF; isolated Store replay, not Android","cash":cash,"financial":financial,"cash_snapshots":snapshots,"supplements":supplements,"query":q})).unwrap()).unwrap();}
}
