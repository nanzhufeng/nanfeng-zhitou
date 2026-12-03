//! Isolated ordinary Native version lifecycle; never opens an installed workspace.
use super::*;
use nanfeng_core::research::*;
use crate::ledger::Request as F;

#[test]
fn ordinary_two_company_versions_pending_and_reopen() {
 std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
  let temp=tempfile::tempdir().unwrap();let root=temp.path();let mut runtime=Runtime::default();
  let securities=[Security{id:"US:SYNONE:USD:stock".into(),symbol:"SYNONE".into(),name:"独立研究甲（验收样例）".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()},Security{id:"US:SYNTWO:USD:stock".into(),symbol:"SYNTWO".into(),name:"独立研究乙（验收样例）".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}];
  let send=|r:&mut Runtime,s:usize,op:F,now:i64|r.dispatch(root,Request{namespace:"guest".into(),security:Some(securities[s].clone()),operation:op},now);
  let mut receipts=vec![];
  for s in 0..2{
   let boot=send(&mut runtime,s,F::Accounts,100).unwrap();let store=Store::open(root,"guest",&securities[s]).unwrap();let scope=store.scope.clone();drop(store);
   let id=|n:u8|format!("{:032x}",s*100+n as usize);
   let selection=nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:id(1),branch:"main".into()};
   let original=OriginalReport{id:id(2),scope:scope.clone(),canonical_source:SourceReference::Archive("独立验收文本，不是公司财报".into()),published_ms:1,collected_ms:2,document:b"Synthetic evidence only".to_vec(),document_sha256:bytes_hash(b"Synthetic evidence only"),archive_extraction:None};
   let evidence=ResearchEvidence{id:id(3),scope:scope.clone(),original_report_id:original.id.clone(),source:original.canonical_source.clone(),title:"验收证据".into(),author:"Contract".into(),published_ms:1,collected_ms:3,applicable_from_ms:1,applicable_to_ms:None,locator:EvidenceLocator{label:"whole".into(),byte_start:0,byte_end:23},archive_text_reference:None,document:original.document.clone(),document_sha256:original.document_sha256.clone(),kind:EvidenceKind::PublicFact,extraction:ExtractionMethod::Manual,model:None,supersedes:None};
   for fact in [ResearchFact::Original(original),ResearchFact::Evidence(evidence.clone())]{send(&mut runtime,s,F::ResearchSave{fact:Box::new(fact),authorized:true},100).unwrap();}
   let mut previous:Option<String>=None;let mut publications=vec![];
   for version in 1..=3{
    let now=100+version as i64*100;
    let candidate:ThesisCandidate=serde_json::from_value(json!({"id":id(3+version),"scope":scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":previous,"title":format!("{} · 版本{}",securities[s].name,version),"body":format!("{}的独立版本{}正文；不代表真实投资判断。",securities[s].name,version),"time_horizon":"year","value_drivers":["验证"],"assumptions":["独立样例"],"risks":["不可用于投资"],"invalidation_conditions":["来源变化"],"catalysts":["复核"],"monitoring_metrics":["版本"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"}],"author":{"kind":"human","user_id":scope.owner},"created_ms":now})).unwrap();
    send(&mut runtime,s,F::ResearchSave{fact:Box::new(ResearchFact::Candidate(candidate.clone())),authorized:true},now+1).unwrap();
    let mut preview=send(&mut runtime,s,F::ResearchPrepare{candidate_id:candidate.id.clone(),reason:"明确核对隔离验收版本".into()},now+2).unwrap();
    // Wrong-company finish cannot publish; recover only through another explicit preview.
    if version==1{
     assert!(send(&mut runtime,1-s,F::ResearchFinish{token:preview["research_preview"]["token"].as_str().unwrap().into(),publish:true,confirmed:true},now+3).is_err());
     preview=send(&mut runtime,s,F::ResearchPrepare{candidate_id:candidate.id.clone(),reason:"重新明确核对隔离版本".into()},now+3).unwrap();
    }
    // Reading another company must not consume the preview.
    let other=Store::open(root,"guest",&securities[1-s]).unwrap();let foreign=nanfeng_storage::identity_research::Selection{catalog:other.scope.catalog.clone(),entity:other.scope.entity.clone(),thesis_id:id(1),branch:"main".into()};drop(other);
    send(&mut runtime,1-s,F::ResearchView{selection:foreign},now+3).unwrap();
    if version==3{send(&mut runtime,s,F::ResearchFinish{token:preview["research_preview"]["token"].as_str().unwrap().into(),publish:false,confirmed:false},now+4).unwrap();break;}
    let publication=send(&mut runtime,s,F::ResearchFinish{token:preview["research_preview"]["token"].as_str().unwrap().into(),publish:true,confirmed:true},now+4).unwrap()["research_publication"].clone();
    assert_eq!(publication["version"],version);assert_eq!(publication["frozen_candidate"],serde_json::to_value(candidate).unwrap());
    previous=Some(publication["id"].as_str().unwrap().into());publications.push(publication);
   }
   let response=send(&mut runtime,s,F::ResearchView{selection:selection.clone()},600).unwrap();let view=&response["research_view"];
   assert_eq!(view["report"]["publications"],json!(publications));assert_eq!(view["report"]["latest_publication"],publications[1]);
   assert_eq!(view["report"]["publications"][0]["frozen_candidate"]["base_publication"],Value::Null);
   assert_eq!(view["report"]["publications"][1]["frozen_candidate"]["base_publication"],publications[0]["id"]);
   assert!(view["facts"].as_array().unwrap().iter().all(|f|if f["kind"]=="publication"{f["fact"]["frozen_candidate"]["scope"]["entity"]==scope.entity}else{f["fact"]["scope"]["entity"]==scope.entity}));
   let inventory=send(&mut runtime,s,F::ResearchView{selection:nanfeng_storage::identity_research::Selection{thesis_id:"0".repeat(32),..selection.clone()}},600).unwrap();
   receipts.push(json!({"inventory":inventory,"declaration":securities[s],"security":boot["securities"][0],"selection":selection,"response":response}));
  }
  drop(runtime);let mut reopened=Runtime::default();
  for (s,receipt) in receipts.iter().enumerate(){
   let selection=serde_json::from_value(receipt["selection"].clone()).unwrap();
   assert_eq!(send(&mut reopened,s,F::ResearchView{selection},600).unwrap(),receipt["response"]);
   let mut foreign:ThesisCandidate=serde_json::from_value(receipt["response"]["research_view"]["report"]["latest_publication"]["frozen_candidate"].clone()).unwrap();foreign.id=format!("{:032x}",900+s);
   assert!(send(&mut reopened,1-s,F::ResearchSave{fact:Box::new(ResearchFact::Candidate(foreign)),authorized:true},700).is_err());
  }
  if let Ok(path)=std::env::var("NANFENG_RESEARCH_WORKSPACE_RESULT"){std::fs::write(path,serde_json::to_vec_pretty(&json!({"scope":"isolated macOS ordinary Native Runtime; synthetic research, no installed app or personal records","companies":receipts,"runtime_reopened":true,"foreign_save_rejected":true,"third_version_cancelled":true})).unwrap()).unwrap();}
 }).unwrap().join().unwrap();
}
