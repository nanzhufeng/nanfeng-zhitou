use super::*;
use nanfeng_core::{earnings_revisions::*,research::*};
use nanfeng_storage::ordinary_estimates::CaptureDraft;
#[test]
fn estimate_capture_reuses_original_owner_checks_full_declaration_and_retries_same_id(){
 let temp=tempfile::tempdir().unwrap();let parent=temp.path();let ordinary=parent.join("ordinary-research");let root=ordinary.as_path();let now=1_743_451_240_000i64;
 let security=Security{id:"US:ESTIMATE:USD:stock".into(),symbol:"ESTIMATE".into(),name:"隔离预期合成公司".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
 let mut store=Store::open(root,"guest",&security).unwrap();let scope=store.scope.clone();let document=b"isolated consensus EPS FY2025 8.61 USD/share".to_vec();let sha=bytes_hash(&document);
 store.save(&ResearchFact::Original(OriginalReport{id:"7".repeat(32),scope:scope.clone(),canonical_source:SourceReference::Archive("isolated-estimates.txt".into()),published_ms:now-40000,collected_ms:now-30000,document,document_sha256:sha.clone(),archive_extraction:None}),true,now-30000).unwrap();
 let mut draft=CaptureDraft{id:format!("{:032x}",1),series:SeriesKey{scope,metric:Metric::Eps,fiscal_year:"FY2025".into(),fiscal_end:"2025-12-31".into(),fiscal_definition:"calendar fiscal year".into(),currency:"USD".into(),unit:"USD/share".into(),accounting_basis:"GAAP diluted".into(),share_basis:"unadjusted-v1".into(),provider:"isolated-source".into(),timezone:"America/New_York".into()},observed_ms:now-40000,published_ms:Some(now-40000),source_record:"7".repeat(32),document_sha256:sha,value:Some("8.61".parse().unwrap()),analyst_count:Some(20),quality:Quality::Available};draft.id=nanfeng_storage::ordinary_estimates::capture_draft_id(&draft).unwrap();drop(store);
 let file=std::fs::read_dir(root).unwrap().map(|e|e.unwrap().path()).find(|p|p.extension().is_some_and(|e|e=="sqlite3")).unwrap();let before=std::fs::read(&file).unwrap();let mut runtime=Runtime::default();
 assert!(runtime.capture_estimate(&root.join("never-created"),EstimateCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:draft.clone(),confirmed:false},now).is_err());assert!(!root.join("never-created").exists());
 for n in 0..4{let mut bad=draft.clone();let mut declared=security.clone();match n{0=>declared.name="错误名称".into(),1=>bad.series.scope.owner="8".repeat(32),2=>bad.document_sha256="8".repeat(64),_=>bad.source_record="8".repeat(32)}bad.id=nanfeng_storage::ordinary_estimates::capture_draft_id(&bad).unwrap();assert!(runtime.capture_estimate(root,EstimateCaptureRequest{namespace:"guest".into(),security:declared,draft:bad,confirmed:true},now).is_err());assert_eq!(std::fs::read(&file).unwrap(),before);}
 let response=runtime.capture_estimate(root,EstimateCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:draft.clone(),confirmed:true},now).unwrap();assert_eq!(response["estimate_capture"]["inserted"],true);assert_eq!(response["estimate_capture"]["snapshot"]["recorded_ms"],now);let saved=std::fs::read(&file).unwrap();
 let retry=runtime.capture_estimate(root,EstimateCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:draft.clone(),confirmed:true},now+1000).unwrap();assert_eq!(retry["estimate_capture"]["inserted"],false);assert_eq!(retry["estimate_capture"]["snapshot"],response["estimate_capture"]["snapshot"]);assert_eq!(std::fs::read(&file).unwrap(),saved);
 let mut conflict=draft.clone();conflict.value=Some("9".parse().unwrap());assert!(runtime.capture_estimate(root,EstimateCaptureRequest{namespace:"guest".into(),security:security.clone(),draft:conflict,confirmed:true},now+2000).is_err());assert_eq!(std::fs::read(&file).unwrap(),saved);
 let raw=json!({"namespace":"guest","security":security,"draft":draft,"confirmed":true});let mut forged=raw.clone();forged["draft"]["recorded_ms"]=json!(now-50000);assert!(serde_json::from_value::<EstimateCaptureRequest>(forged).is_err());
 let overview=runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,namespace:"guest".into(),security:security.clone(),estimate_query:None},now+1000).unwrap();assert_eq!(overview["estimate_view"]["snapshots"].as_array().unwrap().len(),1);
 if let Some(output)=std::env::var_os("NANFENG_EARNINGS_CAPTURE_OUTPUT"){std::fs::write(output,serde_json::to_vec(&json!({"request":raw,"response":response,"overview":overview,"now_ms":now})).unwrap()).unwrap();}
 let watchlist=nanfeng_storage::ordinary_backup::Watchlist{version:1,revision:1,entries:vec![nanfeng_storage::ordinary_backup::WatchEntry{id:security.id.clone(),symbol:security.symbol.clone(),name:security.name.clone(),venue:security.venue.clone(),currency:security.currency.clone(),kind:security.kind.clone(),changed_ms:now-40000}]};
 let exported=runtime.backup(parent,crate::ordinary_backup::Request::Export{namespace:"guest".into(),id:"6".repeat(32),watchlist},now+2000).unwrap();
 let raw=std::fs::read(exported["export"]["package_path"].as_str().unwrap()).unwrap();
 let prepared=runtime.backup(parent,crate::ordinary_backup::Request::Prepare{namespace:"guest".into(),raw},now+3000).unwrap();
 let token=prepared["preview"]["token"].as_str().unwrap().to_owned();
 runtime.backup(parent,crate::ordinary_backup::Request::Confirm{namespace:"guest".into(),token,confirmed:true},now+4000).unwrap();
 let restored=runtime.overview(root,OverviewRequest{financial_query:None,cash_query:None,namespace:"guest".into(),security:security.clone(),estimate_query:None},now+5000).unwrap();assert_eq!(restored["estimate_capture_allowed"],false);
 let mut blocked=draft.clone();blocked.series.provider="readonly-new-source".into();blocked.id=nanfeng_storage::ordinary_estimates::capture_draft_id(&blocked).unwrap();assert!(runtime.capture_estimate(root,EstimateCaptureRequest{namespace:"guest".into(),security,draft:blocked,confirmed:true},now+5000).is_err());
 assert_eq!(std::fs::read(&file).unwrap(),saved);

}
