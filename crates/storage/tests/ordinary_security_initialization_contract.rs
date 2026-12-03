use nanfeng_storage::ordinary_research::{Store,Security};
fn security()->Security{Security{id:"US:MSFT:USD:stock".into(),symbol:"MSFT".into(),name:"微软".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
fn files(root:&std::path::Path)->Vec<(std::path::PathBuf,Vec<u8>)>{let mut files=std::fs::read_dir(root).unwrap().map(|p|{let p=p.unwrap().path();let bytes=std::fs::read(&p).unwrap();(p,bytes)}).collect::<Vec<_>>();files.sort();files}
#[test]
fn explicit_missing_initialization_is_empty_idempotent_and_default_read_stays_readonly(){
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("not-created");let declaration=security();
 assert!(Store::open_readonly(&root,"guest",&declaration).is_err());assert!(!root.exists());
 Store::initialize_missing(&root,"guest",&declaration).unwrap();let s=Store::open_readonly(&root,"guest",&declaration).unwrap();
 assert_eq!(s.security,declaration);assert!(s.cash_snapshots().unwrap().is_empty());assert!(s.estimate_snapshots().unwrap().is_empty());assert!(s.financial_supplements().unwrap().is_empty());drop(s);
 let before=files(&root);Store::initialize_missing(&root,"guest",&declaration).unwrap();assert_eq!(files(&root),before);
 let mut changed=declaration.clone();changed.name="different declaration".into();assert!(Store::initialize_missing(&root,"guest",&changed).is_err());assert_eq!(files(&root),before);
 let foreign=Store::open_readonly(&root,"account:other",&declaration);assert!(foreign.is_err());assert_eq!(files(&root),before);
}
#[test]
fn invalid_namespace_and_corrupt_existing_file_never_get_replaced(){
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");
 assert!(Store::initialize_missing(&root,"",&security()).is_err());assert!(!root.exists());
 Store::initialize_missing(&root,"guest",&security()).unwrap();let path=files(&root)[0].0.clone();std::fs::write(path,b"corrupt-but-preserved").unwrap();let before=files(&root);
 assert!(Store::initialize_missing(&root,"guest",&security()).is_err());assert_eq!(files(&root),before);
}
