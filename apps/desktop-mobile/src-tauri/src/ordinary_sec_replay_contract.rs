//! Offline real SEC receipts through the public Native Runtime, with bounded
//! phase diagnostics. This does not substitute for Android IPC/UI acceptance.
use super::*;
use std::time::Instant;

#[test]
fn alibaba_full_original_native_preserves_compressed_bytes_cash_facts_and_reopen(){
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let generated=tempfile::tempdir().unwrap();
  let path=std::env::var("NANFENG_ALIBABA_INLINE_PLAN").unwrap_or_else(|_|{let path=generated.path().join("inline-plan.json");let manifest=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));let candidate=manifest.join("../../apps/desktop-mobile");let app=if candidate.join("package.json").is_file(){candidate}else{manifest.parent().unwrap().to_path_buf()};let output=std::process::Command::new("node").args(["--test","src/SecAlibabaInline.contract.mjs"]).env("NANFENG_ALIBABA_CAPTURE_PLAN",&path).current_dir(app).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));path.to_string_lossy().into_owned()});
  let input:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();let now=input["now"].as_i64().unwrap();
  let security:Security=serde_json::from_value(input["security"].clone()).unwrap();
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("ordinary-research");let mut runtime=Runtime::default();
  let request=||OverviewRequest{namespace:"guest".into(),security:security.clone(),estimate_query:None,cash_query:None,financial_query:None};
  let initial=runtime.overview_with_initialization(&root,request(),now,true).unwrap();
  let scope: nanfeng_core::research::ResearchScope=serde_json::from_value(initial["cash_view"]["scope"].clone()).unwrap();
  let mut original=input["plan"]["original"].clone();original["fact"]["scope"]=serde_json::to_value(&scope).unwrap();
  let operation=serde_json::from_value(json!({"action":"research_save","fact":original,"authorized":true})).unwrap();
  runtime.dispatch(&root,Request{namespace:"guest".into(),security:Some(security.clone()),operation},now).unwrap();
  let mut expected=Vec::new();
  for plan in input["history"].as_array().unwrap(){
   let mut draft:nanfeng_storage::ordinary_cash_quality::CaptureDraft=serde_json::from_value(plan["cash"].clone()).unwrap();draft.series.scope=scope.clone();draft.id=nanfeng_storage::ordinary_cash_quality::capture_draft_id(&draft).unwrap();
   runtime.capture_cash(&root,CashCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:draft.clone(),confirmed:true},now).unwrap();
   let mut supplement:nanfeng_core::company_financials::FinancialSupplementDraft=serde_json::from_value(plan["supplement"].clone()).unwrap();supplement.scope=scope.clone();supplement.cash_snapshot_id=draft.id.clone();supplement.id=nanfeng_storage::ordinary_company_financials::supplement_id(&supplement).unwrap();
   runtime.capture_financial(&root,FinancialCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:supplement,confirmed:true},now).unwrap();expected.push(serde_json::to_value(draft).unwrap());
  }
  let actual=runtime.overview(&root,request(),now).unwrap();
  assert_eq!(actual["cash_view"]["snapshots"].as_array().unwrap().len(),5);assert_eq!(actual["financial_view"]["supplements"].as_array().unwrap().len(),5);
  assert_eq!(actual["research_view"]["facts"],json!([original]));
  for plan in expected{let stored=actual["cash_view"]["snapshots"].as_array().unwrap().iter().find(|p|p["id"]==plan["id"]).unwrap();let mut body=stored.clone();body.as_object_mut().unwrap().remove("recorded_ms");assert_eq!(body,plan);}
  let latest=actual["cash_view"]["snapshots"].as_array().unwrap().iter().find(|p|p["period"]["end"]=="2026-03-31").unwrap();
  assert_eq!(latest["cash_capex"],"126063000000");assert_eq!(latest["share_compensation"],"14821000000");assert_eq!(latest["operating"],"76213000000");
  drop(runtime);let reopened=Runtime::default();assert_eq!(reopened.overview(&root,request(),now).unwrap(),actual);
  let mut query=request();query.financial_query=Some(serde_json::from_value(json!({"series":latest["series"],"kind":"annual","period_end":"2026-03-31","as_of_ms":now,"known_ms":now})).unwrap());
  let financial=reopened.overview(&root,query,now).unwrap();assert_eq!(financial["reported_financials"]["result"]["status"],"available");
  if let Ok(path)=std::env::var("NANFENG_ALIBABA_INLINE_NATIVE_RESULT"){std::fs::write(path,serde_json::to_vec(&json!({"namespace":"guest","security":security,"now":now,"response":actual,"financial":financial["reported_financials"],"scope":"isolated Native public Runtime; real official source replay; not Android IPC or private account"})).unwrap()).unwrap();}
 }).unwrap().join().unwrap();
}

#[test]
fn official_sec_annual_quarters_native_stages_reopen_and_preserve_source() {
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("ordinary-research");
  let security=Security{id:"US:MSFT:USD:stock".into(),symbol:"MSFT".into(),name:"微软".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
  let request=||OverviewRequest{namespace:"guest".into(),security:security.clone(),estimate_query:None,cash_query:None,financial_query:None};
  let now=1_793_604_216_000i64;let mut runtime=Runtime::default();
  let initial=runtime.overview_with_initialization(&root,request(),now,true).unwrap();
  let plan_path=temp.path().join("plans.json");
  let app=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
  let generated=std::process::Command::new("node").args(["tests/sec-financial-native-plan.mjs",&initial["cash_view"]["scope"].to_string()]).arg(&plan_path).current_dir(app).output().unwrap();
  assert!(generated.status.success(),"{}",String::from_utf8_lossy(&generated.stderr));
  let input:Value=serde_json::from_slice(&std::fs::read(&plan_path).unwrap()).unwrap();let now=input["now"].as_i64().unwrap();
  let mut stages=Vec::new();
  for original in input["originals"].as_array().unwrap(){
   let started=Instant::now();
   let operation=serde_json::from_value(json!({"action":"research_save","fact":original,"authorized":true})).unwrap();
   runtime.dispatch(&root,Request{namespace:"guest".into(),security:Some(security.clone()),operation},now).unwrap();
   stages.push(json!({"phase":"original","duration_ms":started.elapsed().as_millis()}));
  }
  for plan in input["plans"].as_array().unwrap(){
   let started=Instant::now();
   runtime.capture_cash(&root,CashCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:serde_json::from_value(plan["cash"].clone()).unwrap(),confirmed:true},now).unwrap();
   stages.push(json!({"phase":"cash","period":plan["cash"]["period"],"duration_ms":started.elapsed().as_millis()}));
   let started=Instant::now();
   runtime.capture_financial(&root,FinancialCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:serde_json::from_value(plan["supplement"].clone()).unwrap(),confirmed:true},now).unwrap();
   stages.push(json!({"phase":"supplement","period":plan["cash"]["period"],"duration_ms":started.elapsed().as_millis()}));
  }
  let started=Instant::now();let actual=runtime.overview(&root,request(),now).unwrap();
  stages.push(json!({"phase":"overview","duration_ms":started.elapsed().as_millis()}));
  assert_eq!(actual["cash_view"]["snapshots"].as_array().unwrap().len(),19);
  assert_eq!(actual["financial_view"]["supplements"].as_array().unwrap().len(),19);
  assert_eq!(actual["research_view"]["facts"].as_array().unwrap().len(),2);
  assert!(actual["research_view"]["report"]["publications"].as_array().unwrap().is_empty());
  for original in input["originals"].as_array().unwrap(){assert!(actual["research_view"]["facts"].as_array().unwrap().contains(original));}
  for plan in input["plans"].as_array().unwrap(){
   let stored=actual["cash_view"]["snapshots"].as_array().unwrap().iter().find(|s|s["id"]==plan["cash"]["id"]).unwrap();
   let mut body=stored.clone();body.as_object_mut().unwrap().remove("recorded_ms");assert_eq!(body,plan["cash"]);
   assert!(actual["financial_view"]["supplements"].as_array().unwrap().iter().any(|s|s["draft"]==plan["supplement"]));
  }
  drop(runtime);let reopened=Runtime::default();let started=Instant::now();
  assert_eq!(reopened.overview(&root,request(),now).unwrap(),actual);
  stages.push(json!({"phase":"reopened_overview","duration_ms":started.elapsed().as_millis()}));
  let mut other=request();other.security.name="错误公司声明".into();assert!(reopened.overview(&root,other,now).is_err());
  let mut queries=serde_json::Map::new();
  for (kind,window,end) in [("annual","annual","2026-06-30"),("independent_quarter","quarter","2026-09-30")]{
   let series=actual["cash_view"]["snapshots"][0]["series"].clone();
   let mut r=request();r.cash_query=Some(serde_json::from_value(json!({"series":series,"window":window,"period_end":end,"as_of_ms":now,"known_ms":now,"near_zero":"0.000001","applicability":"applicable"})).unwrap());
   r.financial_query=Some(serde_json::from_value(json!({"series":series,"kind":kind,"period_end":end,"as_of_ms":now,"known_ms":now})).unwrap());
   let started=Instant::now();let read=reopened.overview(&root,r,now).unwrap();
   assert_eq!(read["reported_financials"]["result"]["status"],"available");
   let mut outcomes=serde_json::Map::new();for key in ["cash_quality","cash_history","cash_growth","reported_financials"]{outcomes.insert(key.into(),read[key].clone());}
   queries.insert(kind.into(),Value::Object(outcomes));stages.push(json!({"phase":format!("query_{kind}"),"duration_ms":started.elapsed().as_millis()}));
  }
  if let Ok(path)=std::env::var("NANFENG_SEC_NATIVE_RESULT"){
   let started=Instant::now();let bytes=serde_json::to_vec(&actual).unwrap();stages.push(json!({"phase":"serialize","duration_ms":started.elapsed().as_millis(),"bytes":bytes.len()}));
   std::fs::write(path,serde_json::to_vec(&json!({"namespace":"guest","security":security,"now":now,"response":actual,"native_queries":queries,"stages":stages,"scope":"macOS Native public Runtime offline replay; no Android IPC, live HTTP or identity ledger"})).unwrap()).unwrap();
  }
 }).unwrap().join().unwrap();
}
