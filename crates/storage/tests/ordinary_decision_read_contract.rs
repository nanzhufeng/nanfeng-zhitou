use nanfeng_storage::{ordinary_research::{Store,Security},research::decisions::Draft};
use serde_json::json;
fn security()->Security{Security{id:"US:JOURNAL:USD:stock".into(),symbol:"JOURNAL".into(),name:"合成日志公司".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
fn draft(store:&Store)->Draft{serde_json::from_value(json!({"parent":null,"account":"","catalog":store.scope.catalog,"instrument":store.scope.entity,"decision_ms":null,"research_ids":[],"valuation_ids":[],"opportunity_id":null,"snapshot_policy":{"market_offset":0,"market_max_age":86400000,"fx_max_age":86400000},"body":{"currency":"USD","listing":"","listing_revision":0,"title":"记录尚无估值的研究计划","stage":"plan","action":"buy","planned_price":null,"planned_quantity":null,"planned_amount":null,"target_weight":null,"missing_values":"尚无估值和成交量值","reason":"先核对原文","assumptions":"报告可取得","risks":"现金回收未知","invalidation":"资料无法核实","alternatives":"继续观察","opportunity_cost":"现金","validation_ms":86400000,"validation_metric":"报告","confidence":50,"revision_reason":"本人首版记录"}})).unwrap()}
fn file(root:&std::path::Path)->std::path::PathBuf{std::fs::read_dir(root).unwrap().map(|p|p.unwrap().path()).find(|p|p.extension().is_some_and(|x|x=="sqlite3")).unwrap()}
#[test]
fn first_decision_without_valuation_previews_without_writes_and_reopens_exactly(){
 let root=tempfile::tempdir().unwrap();let security=security();let store=Store::open(root.path(),"guest",&security).unwrap();let draft=draft(&store);drop(store);let path=file(root.path());let before=std::fs::read(&path).unwrap();
 for readonly in [false,true]{let mut store=if readonly{Store::open_readonly(root.path(),"guest",&security)}else{Store::open(root.path(),"guest",&security)}.unwrap();let preview=store.ordinary_decision_prepare(draft.clone(),1000).expect("no valuation is a valid empty source");assert!(preview.sources.valuations.is_empty());assert!(preview.sources.financial.is_none());drop(store);assert_eq!(std::fs::read(&path).unwrap(),before,"preview must not create schema");}
 let mut store=Store::open(root.path(),"guest",&security).unwrap();let p=store.ordinary_decision_prepare(draft,1000).unwrap();let saved=store.ordinary_decision_confirm(&p,true,1001).unwrap();drop(store);let frozen=std::fs::read(&path).unwrap();
 let mut read=Store::open_readonly(root.path(),"guest",&security).unwrap();assert_eq!(serde_json::to_value(read.ordinary_decision_history().unwrap()).unwrap(),json!([saved]));drop(read);assert_eq!(std::fs::read(&path).unwrap(),frozen);
}
#[test]
fn missing_references_and_malformed_valuation_sources_never_become_empty_success(){
 let root=tempfile::tempdir().unwrap();let security=security();let mut store=Store::open(root.path(),"guest",&security).unwrap();let mut d=draft(&store);d.valuation_ids=vec!["a".repeat(32)];assert!(store.ordinary_decision_prepare(d,1000).is_err());drop(store);
 let path=file(root.path());let cn=rusqlite::Connection::open(&path).unwrap();cn.execute_batch("CREATE TABLE valuation_facts(unrecognized TEXT)").unwrap();drop(cn);let before=std::fs::read(&path).unwrap();
 let mut store=Store::open(root.path(),"guest",&security).unwrap();let d=draft(&store);assert!(store.ordinary_decision_prepare(d,1000).is_err());drop(store);assert_eq!(std::fs::read(&path).unwrap(),before);
}
