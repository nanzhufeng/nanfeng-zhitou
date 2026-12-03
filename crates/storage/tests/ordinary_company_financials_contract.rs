use nanfeng_core::{cash_quality::CashSnapshot,company_financials::*,research::{ResearchFact,OriginalReport,SourceReference,bytes_hash}};
use nanfeng_storage::{ordinary_research::{Store,Security},ordinary_cash_quality::{CaptureDraft,capture_draft_id},ordinary_company_financials::supplement_id};
const NOW:i64=1743451200000;
fn security()->Security{Security{id:"US:REPORT:USD:stock".into(),symbol:"REPORT".into(),name:"隔离公司财报".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
fn populated(root:&std::path::Path)->(Store,CashSnapshot){
 let mut s=Store::open(root,"guest",&security()).unwrap();let document="隔离年度报告：资产1000，负债700，权益300；披露基本每股盈利1.25，稀释每股盈利1.20。".as_bytes().to_vec();let sha=bytes_hash(&document);
 s.save(&ResearchFact::Original(OriginalReport{id:"7".repeat(32),scope:s.scope.clone(),canonical_source:SourceReference::Archive("annual-report.txt".into()),published_ms:NOW-10000,collected_ms:NOW-1000,document,document_sha256:sha.clone(),archive_extraction:None}),true,NOW).unwrap();
 let mut d:CaptureDraft=serde_json::from_value(serde_json::json!({"id":"0".repeat(32),"series":{"scope":s.scope,"currency":"USD","accounting_basis":"reported","share_basis":"diluted weighted average","fiscal_definition":"December year end","provider":"annual report","income_comparable":true},"period":{"start":"2024-01-01","end":"2024-12-31","fiscal_year":"FY2024","kind":"annual"},"amount_scale":"units","share_scale":"units","operating":"120","cash_capex":"20","diluted_shares":"100","share_compensation":null,"net_income":"120","revenue":"500","source_record":"7".repeat(32),"document_sha256":sha,"observed_ms":NOW,"published_ms":NOW-10000,"quality":"available"})).unwrap();
 d.id=capture_draft_id(&d).unwrap();let p=s.capture_cash(&d,true,NOW).unwrap().snapshot;(s,p)
}
fn draft(s:&Store,p:&CashSnapshot)->FinancialSupplementDraft{
 let mut d:FinancialSupplementDraft=serde_json::from_value(serde_json::json!({"id":"0".repeat(32),"scope":s.scope,"cash_snapshot_id":p.id,"previous_id":null,"values":{"total_assets":"1000","total_liabilities":"700","total_equity":"300","basic_eps":"1.25","diluted_eps":"1.20"},"eps":{"accounting":"reported","unit":"currency_per_share"}})).unwrap();d.id=supplement_id(&d).unwrap();d
}
fn hash(root:&std::path::Path)->String{let p=std::fs::read_dir(root).unwrap().next().unwrap().unwrap().path();bytes_hash(&std::fs::read(p).unwrap())}
#[test]
fn supplement_preserves_parent_replays_and_reopens_without_read_migration(){
 let t=tempfile::tempdir().unwrap();let(mut s,p)=populated(t.path());let d=draft(&s,&p);let before=hash(t.path());assert!(s.capture_financial_supplement(&d,false,NOW+1).is_err());assert_eq!(hash(t.path()),before);
 let first=s.capture_financial_supplement(&d,true,NOW+1).unwrap();assert!(first.inserted);let before=hash(t.path());let replay=s.capture_financial_supplement(&d,true,NOW+100).unwrap();assert!(!replay.inserted);assert_eq!(replay.supplement,first.supplement);assert_eq!(hash(t.path()),before);assert_eq!(s.cash_snapshots().unwrap(),vec![p]);drop(s);
 let r=Store::open_readonly(t.path(),"guest",&security()).unwrap();assert_eq!(r.financial_supplements().unwrap(),vec![first.supplement]);drop(r);assert_eq!(hash(t.path()),before);
}
#[test]
fn correction_is_append_only_and_stale_or_forged_scope_cannot_overwrite(){
 let t=tempfile::tempdir().unwrap();let(mut s,p)=populated(t.path());let first=draft(&s,&p);s.capture_financial_supplement(&first,true,NOW+1).unwrap();
 let mut next=first.clone();next.previous_id=Some(first.id.clone());next.values.insert(FinancialField::TotalEquity,"-30".parse().unwrap());next.id=supplement_id(&next).unwrap();s.capture_financial_supplement(&next,true,NOW+2).unwrap();
 let mut stale=next.clone();stale.values.insert(FinancialField::TotalEquity,"310".parse().unwrap());stale.id=supplement_id(&stale).unwrap();let before=hash(t.path());assert!(s.capture_financial_supplement(&stale,true,NOW+3).is_err());assert_eq!(hash(t.path()),before);
 let mut foreign=next.clone();foreign.scope.entity="f".repeat(32);foreign.id=supplement_id(&foreign).unwrap();assert!(s.capture_financial_supplement(&foreign,true,NOW+3).is_err());assert_eq!(hash(t.path()),before);
 assert_eq!(s.financial_supplements().unwrap().len(),2);
}
#[test]
fn reported_eps_requires_its_own_unit_and_legacy_empty_reads_are_byte_pure(){
 let t=tempfile::tempdir().unwrap();let(mut s,p)=populated(t.path());let before=hash(t.path());assert!(s.financial_supplements().unwrap().is_empty());assert_eq!(hash(t.path()),before);
 let mut d=draft(&s,&p);d.eps=None;d.id=supplement_id(&d).unwrap();assert!(s.capture_financial_supplement(&d,true,NOW+1).is_err());assert_eq!(hash(t.path()),before);
 let d=draft(&s,&p);assert!(s.capture_financial_supplement(&d,true,NOW-1).is_err());drop(s);let mut read=Store::open_readonly(t.path(),"guest",&security()).unwrap();assert!(read.capture_financial_supplement(&d,true,NOW+1).is_err());assert_eq!(hash(t.path()),before);
 let mut raw=serde_json::to_value(d).unwrap();raw["recorded_ms"]=serde_json::json!(1);assert!(serde_json::from_value::<FinancialSupplementDraft>(raw).is_err());
}

#[test]
fn supplement_backup_roundtrip_keeps_original_cash_and_readonly_authority(){
 use nanfeng_storage::ordinary_backup;
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");let(mut s,p)=populated(&root);let d=draft(&s,&p);let saved=s.capture_financial_supplement(&d,true,NOW+1).unwrap().supplement;drop(s);let before=hash(&root);
 let watch=ordinary_backup::Watchlist{version:1,revision:0,entries:vec![]};let package=ordinary_backup::export(&root,"guest",&watch,&temp.path().join("packages"),&"a".repeat(32),NOW+2).unwrap();assert_eq!(package.summary.table_rows.get("ordinary_financial_supplements"),Some(&1));assert_eq!(hash(&root),before);
 let raw=std::fs::read(package.package_path).unwrap();let json:serde_json::Value=serde_json::from_slice(&raw).unwrap();assert_eq!(json["body"]["version"],6);let target=temp.path().join("restored");let(pending,preview)=ordinary_backup::prepare(&target,"guest",&raw,NOW+3).unwrap();let workspace=pending.confirm(&preview.token,"guest").unwrap();let(_,restored)=ordinary_backup::open(&target,"guest",&workspace.id,NOW+4).unwrap();
 let mut read=Store::open_readonly(&restored,"guest",&security()).unwrap();assert_eq!(read.cash_snapshots().unwrap(),vec![p]);assert_eq!(read.financial_supplements().unwrap(),vec![saved]);assert!(read.capture_financial_supplement(&d,true,NOW+5).is_err());assert_eq!(hash(&root),before);
}

fn check_overview_matches_independent_reads(read:&mut Store,now:i64) {
 use nanfeng_storage::{identity_research,identity_valuation};
 let expected_research=read.view(&identity_research::Selection{catalog:read.scope.catalog.clone(),entity:read.scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()},now);
 let expected_valuation=read.valuation_view(&identity_valuation::Selection{catalog:read.scope.catalog.clone(),entity:read.scope.entity.clone()},now);
 let expected_cash=read.cash_snapshots();let expected_estimates=read.estimate_snapshots();let expected_financial=read.financial_supplements();
 let actual=read.read_overview(now).unwrap();
 assert_eq!(serde_json::to_value(actual.research).unwrap(),serde_json::to_value(expected_research).unwrap());
 assert_eq!(serde_json::to_value(actual.valuation).unwrap(),serde_json::to_value(expected_valuation).unwrap());
 assert_eq!(actual.cash,expected_cash);assert_eq!(actual.estimates,expected_estimates);assert_eq!(actual.financial,expected_financial);
}

#[test]
fn overview_snapshot_keeps_full_results_and_refreshes_after_later_revision() {
 let t=tempfile::tempdir().unwrap();let(mut writer,parent)=populated(t.path());let first=draft(&writer,&parent);
 writer.capture_financial_supplement(&first,true,NOW+1).unwrap();
 assert!(writer.read_overview(NOW+1).is_err());
 let mut read=Store::open_readonly(t.path(),"guest",&security()).unwrap();let before=hash(t.path());
 check_overview_matches_independent_reads(&mut read,NOW+2);
 let original=read.read_overview(NOW+2).unwrap();assert_eq!(original.cash.unwrap(),vec![parent]);
 assert_eq!(original.financial.unwrap()[0].draft.values[&FinancialField::DilutedEps].to_string(),"1.2");assert_eq!(hash(t.path()),before);
 let mut correction=first.clone();correction.previous_id=Some(first.id.clone());correction.values.insert(FinancialField::DilutedEps,"1.15".parse().unwrap());correction.id=supplement_id(&correction).unwrap();
 writer.capture_financial_supplement(&correction,true,NOW+3).unwrap();let after=hash(t.path());
 let fresh=read.read_overview(NOW+4).unwrap();assert_eq!(fresh.financial.as_ref().unwrap().len(),2);assert_eq!(fresh.financial.unwrap()[1].draft,correction);
 check_overview_matches_independent_reads(&mut read,NOW+4);assert_eq!(hash(t.path()),after);
 assert!(Store::open_readonly(t.path(),"another-owner",&security()).is_err());
}

fn corrupt_payload(root:&std::path::Path,table:&str,trigger_name:&str,column:&str) {
 let p=std::fs::read_dir(root).unwrap().next().unwrap().unwrap().path();let cn=rusqlite::Connection::open(p).unwrap();
 let trigger:String=cn.query_row("SELECT sql FROM sqlite_schema WHERE name=?1",[trigger_name],|r|r.get(0)).unwrap();
 cn.execute_batch(&format!("DROP TRIGGER {trigger_name};UPDATE {table} SET {column}=x'7b7d';")).unwrap();cn.execute_batch(&trigger).unwrap();
}

#[test]
fn overview_bad_cash_does_not_hide_valid_research_and_never_reuses_previous_cash() {
 let t=tempfile::tempdir().unwrap();let(mut writer,parent)=populated(t.path());writer.capture_financial_supplement(&draft(&writer,&parent),true,NOW+1).unwrap();drop(writer);
 let mut read=Store::open_readonly(t.path(),"guest",&security()).unwrap();assert_eq!(read.read_overview(NOW+2).unwrap().cash.unwrap().len(),1);
 corrupt_payload(t.path(),"ordinary_cash_snapshots","ordinary_cash_no_update","snapshot_json");let before=hash(t.path());
 let bad=read.read_overview(NOW+3).unwrap();assert!(bad.research.is_ok());assert!(bad.valuation.is_ok());assert!(bad.cash.is_err());assert!(bad.financial.is_err());
 check_overview_matches_independent_reads(&mut read,NOW+3);assert_eq!(hash(t.path()),before);
}

#[test]
fn overview_rechecks_original_bytes_and_preserves_absent_estimate_result() {
 let t=tempfile::tempdir().unwrap();let(mut writer,parent)=populated(t.path());writer.capture_financial_supplement(&draft(&writer,&parent),true,NOW+1).unwrap();drop(writer);
 let mut read=Store::open_readonly(t.path(),"guest",&security()).unwrap();assert!(read.read_overview(NOW+2).unwrap().research.is_ok());
 corrupt_payload(t.path(),"research_facts","research_facts_no_update","fact_json");let before=hash(t.path());
 let bad=read.read_overview(NOW+3).unwrap();assert!(bad.research.is_err());assert!(bad.valuation.is_err());assert!(bad.cash.is_err());assert!(bad.financial.is_err());assert_eq!(bad.estimates.unwrap().len(),0);
 check_overview_matches_independent_reads(&mut read,NOW+3);assert_eq!(hash(t.path()),before);
}

#[test]
fn overview_legacy_empty_archive_stays_byte_pure() {
 let t=tempfile::tempdir().unwrap();drop(Store::open(t.path(),"guest",&security()).unwrap());let before=hash(t.path());
 let mut read=Store::open_readonly(t.path(),"guest",&security()).unwrap();check_overview_matches_independent_reads(&mut read,NOW);
 let value=read.read_overview(NOW).unwrap();assert!(value.research.unwrap().facts.is_empty());assert!(value.cash.unwrap().is_empty());assert!(value.financial.unwrap().is_empty());assert_eq!(hash(t.path()),before);
}
