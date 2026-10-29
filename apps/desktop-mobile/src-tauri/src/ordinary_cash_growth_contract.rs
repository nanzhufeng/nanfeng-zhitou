use super::*;
use nanfeng_core::research::*;
use nanfeng_storage::ordinary_cash_quality::{CaptureDraft,capture_draft_id};
#[test]
fn cash_growth_uses_original_capture_pit_and_readonly_owner_without_a_second_store(){
 let temp=tempfile::tempdir().unwrap();let parent=temp.path();let root=parent.join("ordinary-research");let now=1_743_451_240_000i64;
 let security=Security{id:"US:GROWTHQA:USD:stock".into(),symbol:"GROWTHQA".into(),name:"隔离现金增长验证".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
 let mut store=Store::open(&root,"guest",&security).unwrap();let scope=store.scope.clone();let document=b"isolated manual fiscal history; not real company data".to_vec();let sha=bytes_hash(&document);
 store.save(&ResearchFact::Original(OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("isolated-cash-growth.txt".into()),published_ms:now-40000,collected_ms:now-30000,document,document_sha256:sha.clone(),archive_extraction:None}),true,now-30000).unwrap();drop(store);
 let series=json!({"scope":scope,"currency":"USD","accounting_basis":"US GAAP consolidated","share_basis":"same diluted split-adjusted basis","fiscal_definition":"December year end","provider":"annual report","income_comparable":true});
 let mut runtime=Runtime::default();let mut latest=None;
 for (i,(cash,shares)) in [("1200","100"),("2200","120"),("4200","144"),("8200","172.8"),("16200","207.36"),("32200","248.832")].into_iter().enumerate(){let year=2019+i;
  let mut draft:CaptureDraft=serde_json::from_value(json!({"id":"0".repeat(32),"series":series,"period":{"start":format!("{year}-01-01"),"end":format!("{year}-12-31"),"fiscal_year":format!("FY{year}"),"kind":"annual"},"amount_scale":"units","share_scale":"units","operating":cash,"cash_capex":"200","diluted_shares":shares,"share_compensation":"100","net_income":"500","revenue":"2000","source_record":"7".repeat(32),"document_sha256":sha,"observed_ms":now-10000,"published_ms":now-40000,"quality":"available"})).unwrap();draft.id=capture_draft_id(&draft).unwrap();
  runtime.capture_cash(&root,CashCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:draft.clone(),confirmed:true},now).unwrap();latest=Some(draft);
 }
 let query=serde_json::from_value(json!({"series":series,"window":"annual","period_end":"2024-12-31","as_of_ms":now+1000,"known_ms":now+1000,"near_zero":"0.000001","applicability":"applicable"})).unwrap();
 let positive=runtime.overview(&root,OverviewRequest{financial_query:None,namespace:"guest".into(),security:security.clone(),cash_query:Some(query),estimate_query:None},now+1000).unwrap();
 assert_eq!(positive["cash_growth"]["growth"]["comparisons"][2]["per_share"]["annual_percent"],"66.66666667");
 let mut correction=latest.unwrap();correction.operating=Some("100".parse().unwrap());correction.observed_ms=now+2000;correction.id=capture_draft_id(&correction).unwrap();runtime.capture_cash(&root,CashCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:correction,confirmed:true},now+3000).unwrap();
 let negative_query=serde_json::from_value(json!({"series":series,"window":"annual","period_end":"2024-12-31","as_of_ms":now+4000,"known_ms":now+4000,"near_zero":"0.000001","applicability":"applicable"})).unwrap();
 let negative=runtime.overview(&root,OverviewRequest{financial_query:None,namespace:"guest".into(),security:security.clone(),cash_query:Some(negative_query),estimate_query:None},now+4000).unwrap();
 assert_eq!(negative["cash_growth"]["growth"]["comparisons"][0]["free_cash"]["transition"],"turned_negative");assert_eq!(negative["cash_growth"]["growth"]["comparisons"][0]["shares"]["total_percent"],"20");assert_eq!(negative["cash_view"]["snapshots"].as_array().unwrap().len(),7);
 let historical_query=serde_json::from_value(positive["cash_quality"]["query"].clone()).unwrap();let historical=runtime.overview(&root,OverviewRequest{financial_query:None,namespace:"guest".into(),security:security.clone(),cash_query:Some(historical_query),estimate_query:None},now+4000).unwrap();assert_eq!(historical["cash_growth"],positive["cash_growth"]);
 let watchlist=nanfeng_storage::ordinary_backup::Watchlist{version:1,revision:0,entries:vec![]};let exported=runtime.backup(parent,crate::ordinary_backup::Request::Export{namespace:"guest".into(),id:"6".repeat(32),watchlist},now+5000).unwrap();let preview=runtime.backup(parent,crate::ordinary_backup::Request::Prepare{namespace:"guest".into(),raw:std::fs::read(exported["export"]["package_path"].as_str().unwrap()).unwrap()},now+6000).unwrap();runtime.backup(parent,crate::ordinary_backup::Request::Confirm{namespace:"guest".into(),token:preview["preview"]["token"].as_str().unwrap().into(),confirmed:true},now+7000).unwrap();
 let query=serde_json::from_value(negative["cash_quality"]["query"].clone()).unwrap();let readonly=runtime.overview(&root,OverviewRequest{financial_query:None,namespace:"guest".into(),security:security.clone(),cash_query:Some(query),estimate_query:None},now+8000).unwrap();assert_eq!(readonly["cash_growth"],negative["cash_growth"]);assert_eq!(readonly["cash_capture_allowed"],false);
 if let Some(path)=std::env::var_os("NANFENG_CASH_GROWTH_OUTPUT"){std::fs::write(path,serde_json::to_vec(&json!({"namespace":"guest","security":security,"positive":positive,"negative":negative,"readonly":readonly})).unwrap()).unwrap();}
}
