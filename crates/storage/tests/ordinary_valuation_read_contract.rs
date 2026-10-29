use nanfeng_storage::{ordinary_research::{Store,Security},identity_valuation::Selection};
fn security()->Security{Security{id:"US:READONLY:USD:stock".into(),symbol:"READONLY".into(),name:"只读估值合成公司".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
#[test]
fn legacy_ordinary_valuation_read_is_empty_without_schema_or_byte_changes(){
 for readonly in [false,true]{
  let root=tempfile::tempdir().unwrap();let s=security();let store=Store::open(root.path(),"guest",&s).unwrap();let selection=Selection{catalog:store.scope.catalog.clone(),entity:store.scope.entity.clone()};drop(store);
  let path=std::fs::read_dir(root.path()).unwrap().map(|p|p.unwrap().path()).find(|p|p.extension().is_some_and(|e|e=="sqlite3")).unwrap();let before=std::fs::read(&path).unwrap();
  let mut store=if readonly{Store::open_readonly(root.path(),"guest",&s)}else{Store::open(root.path(),"guest",&s)}.unwrap();let view=store.valuation_view(&selection,1000).expect("a legacy store without valuation facts is a known empty valuation read");assert!(view.facts.is_empty());assert!(view.calculations.is_empty());drop(store);
  assert_eq!(nanfeng_core::research::bytes_hash(&std::fs::read(&path).unwrap()),nanfeng_core::research::bytes_hash(&before),"reading must not initialize valuation tables or advance user_version");
 }
}
#[test]
fn malformed_ordinary_valuation_table_is_an_error_and_never_an_empty_read(){
 let root=tempfile::tempdir().unwrap();let s=security();let store=Store::open(root.path(),"guest",&s).unwrap();let selection=Selection{catalog:store.scope.catalog.clone(),entity:store.scope.entity.clone()};drop(store);
 let path=std::fs::read_dir(root.path()).unwrap().map(|p|p.unwrap().path()).find(|p|p.extension().is_some_and(|e|e=="sqlite3")).unwrap();let cn=rusqlite::Connection::open(&path).unwrap();cn.execute_batch("CREATE TABLE valuation_facts(unrecognized TEXT)").unwrap();drop(cn);let before=std::fs::read(&path).unwrap();
 let mut store=Store::open(root.path(),"guest",&s).unwrap();assert!(store.valuation_view(&selection,1000).is_err());drop(store);assert_eq!(nanfeng_core::research::bytes_hash(&std::fs::read(&path).unwrap()),nanfeng_core::research::bytes_hash(&before));
}
