use nanfeng_core::market_insights::{Draft,InsightStatus,ReviewDraft};
use nanfeng_storage::ordinary_market::Store;

fn draft()->Draft{Draft{id:"1".repeat(32),title:"Synthetic ordinary observation".into(),source_url:"https://example.com/ordinary-source".into(),published_ms:Some(100),observed_ms:200,viewpoint:"Human-authored hypothesis".into(),confidence_pct:Some(0),catalog:None,instrument:None,theme:Some("Synthetic theme".into()),supporting:"Supporting source".into(),opposing:"Counter evidence".into(),potential_impact:"Unverified impact".into()}}

#[test]
fn ordinary_original_link_uses_verified_security_and_fingerprint_without_rewriting_research(){
 use nanfeng_core::{market_insights::OriginalLinkDraft,research::*};
 use nanfeng_storage::ordinary_research::{Store as Research,Security};
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("market");let research=temp.path().join("research");
 let security=Security{id:"US:SYNTH:USD:stock".into(),symbol:"SYNTH".into(),name:"Synthetic company".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
 let mut store=Research::open(&research,"guest",&security).unwrap();
 let document=b"Human provided synthetic original".to_vec();
 let original=OriginalReport{id:"a".repeat(32),scope:store.scope.clone(),canonical_source:SourceReference::Url(draft().source_url),published_ms:100,collected_ms:250,document_sha256:bytes_hash(&document),document,archive_extraction:None};
 store.save(&ResearchFact::Original(original.clone()),true,260).unwrap();drop(store);
 let research_file=std::fs::read_dir(&research).unwrap().next().unwrap().unwrap().path();let before=std::fs::read(&research_file).unwrap();
 let observation=Store::save(&root,"guest",draft(),true,300).unwrap();
 let link_draft=OriginalLinkDraft{id:"b".repeat(32),insight_id:observation.draft.id.clone(),original_id:original.id.clone()};
 let saved=Store::link_original(&root,&research,"guest",link_draft.clone(),security.clone(),fingerprint(&original),true,400).unwrap();
 assert_eq!(saved.original_scope,original.scope);assert_eq!(saved.original_fingerprint,fingerprint(&original));
 assert_eq!(Store::read_linked(&root,&research,"guest").unwrap().original_links,vec![saved.clone()]);
 assert_eq!(Store::link_original(&root,&research,"guest",link_draft,security,fingerprint(&original),true,500).unwrap(),saved);
 assert_eq!(Store::read(&root,"guest").unwrap().insights,vec![observation]);
 assert_eq!(std::fs::read(research_file).unwrap(),before,"linking must never rewrite or migrate research");
}

#[test]
fn ordinary_original_link_rejects_unverified_targets_and_distinguishes_same_ids_in_two_securities(){
 use nanfeng_core::{market_insights::OriginalLinkDraft,research::*};
 use nanfeng_storage::ordinary_research::{Store as Research,Security};
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("market");let research=temp.path().join("research");
 let security=|symbol:&str|Security{id:format!("US:{symbol}:USD:stock"),symbol:symbol.into(),name:format!("Synthetic {symbol}"),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
 let mut originals=Vec::new();
 for symbol in ["FIRST","SECOND"] {
  let security=security(symbol);let mut store=Research::open(&research,"guest",&security).unwrap();let document=format!("Independent synthetic document {symbol}").into_bytes();
  let original=OriginalReport{id:"a".repeat(32),scope:store.scope.clone(),canonical_source:SourceReference::Url(draft().source_url),published_ms:100,collected_ms:250,document_sha256:bytes_hash(&document),document,archive_extraction:None};
  store.save(&ResearchFact::Original(original.clone()),true,260).unwrap();originals.push((security,original));
 }
 Store::save(&root,"guest",draft(),true,300).unwrap();
 let mut unrelated=draft();unrelated.id="9".repeat(32);unrelated.source_url="https://example.com/different-source".into();Store::save(&root,"guest",unrelated.clone(),true,301).unwrap();
 let file=std::fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();let before=std::fs::read(&file).unwrap();
 let d=OriginalLinkDraft{id:"b".repeat(32),insight_id:draft().id,original_id:"a".repeat(32)};let (first,original)=&originals[0];
 assert!(Store::link_original(&root,&research,"guest",d.clone(),first.clone(),fingerprint(original),false,400).is_err());
 assert!(Store::link_original(&root,&research,"guest",d.clone(),first.clone(),"0".repeat(64),true,400).is_err());
 assert!(Store::link_original(&root,&research,"guest",OriginalLinkDraft{insight_id:unrelated.id,..d.clone()},first.clone(),fingerprint(original),true,400).is_err());
 let mut renamed=first.clone();renamed.name="Other name under same declaration".into();
 assert!(Store::link_original(&root,&research,"guest",d.clone(),renamed,fingerprint(original),true,400).is_err());
 assert!(Store::link_original(&root,&research,"guest",d.clone(),originals[1].0.clone(),fingerprint(original),true,400).is_err());
 assert!(Store::link_original(&root,&research,"another",d.clone(),first.clone(),fingerprint(original),true,400).is_err());
 assert_eq!(std::fs::read(&file).unwrap(),before,"invalid links must not migrate the v1 database");
 let one=Store::link_original(&root,&research,"guest",d.clone(),first.clone(),fingerprint(original),true,400).unwrap();
 let upgraded=std::fs::read(&file).unwrap();let (second,other)=&originals[1];
 assert!(Store::link_original(&root,&research,"guest",d.clone(),second.clone(),fingerprint(other),true,500).is_err());
 assert_eq!(std::fs::read(&file).unwrap(),upgraded);
 let two=Store::link_original(&root,&research,"guest",OriginalLinkDraft{id:"c".repeat(32),..d},second.clone(),fingerprint(other),true,500).unwrap();
 assert_ne!(one.original_scope,two.original_scope);assert_eq!(Store::read_linked(&root,&research,"guest").unwrap().original_links,vec![one,two]);
 let cn=rusqlite::Connection::open(&file).unwrap();assert_eq!(cn.query_row("SELECT version FROM ordinary_market_metadata",[],|r|r.get::<_,i64>(0)).unwrap(),2);
 assert!(cn.execute("DELETE FROM ordinary_market_original_links",[]).is_err());drop(cn);
 let stored=std::fs::read(&file).unwrap();let moved=temp.path().join("moved-research");std::fs::rename(&research,&moved).unwrap();
 assert!(Store::read_linked(&root,&research,"guest").is_err());assert!(!research.exists());assert_eq!(std::fs::read(file).unwrap(),stored);
}

#[test]
fn ordinary_read_is_noncreating_and_confirmed_save_reopens_without_an_identity(){
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("ordinary");
 assert!(Store::read(&root,"guest").unwrap().insights.is_empty());assert!(!root.exists());
 assert!(Store::save(&root,"guest",draft(),false,300).is_err());assert!(!root.exists());
 let saved=Store::save(&root,"guest",draft(),true,300).unwrap();
 assert_eq!(saved.recorded_ms,300);assert_eq!(saved.draft.confidence_pct,Some(0));
 assert_eq!(Store::read(&root,"guest").unwrap().insights,vec![saved.clone()]);
 assert_eq!(Store::save(&root,"guest",draft(),true,400).unwrap(),saved);
 let mut conflict=draft();conflict.viewpoint="Changed body under same ID".into();
 assert!(Store::save(&root,"guest",conflict,true,400).is_err());
 assert!(Store::read(&root,"account:another").unwrap().insights.is_empty());
 assert_eq!(Store::read(&root,"guest").unwrap().insights,vec![saved]);
}

#[test]
fn ordinary_review_preserves_original_and_rejects_stale_state(){
 let temp=tempfile::tempdir().unwrap();let root=temp.path();
 let saved=Store::save(root,"guest",draft(),true,300).unwrap();
 let review=ReviewDraft{id:"2".repeat(32),insight_id:saved.draft.id.clone(),expected_status:InsightStatus::Observing,status:InsightStatus::Verifying,reason:"Explicit human review".into()};
 let result=Store::review(root,"guest",review.clone(),true,400).unwrap();
 assert_eq!(Store::review(root,"guest",review.clone(),true,500).unwrap(),result);
 let mut stale=review;stale.id="3".repeat(32);
 assert!(Store::review(root,"guest",stale,true,600).is_err());
 let read=Store::read(root,"guest").unwrap();assert_eq!(read.insights[0].status,InsightStatus::Verifying);
 assert_eq!(read.insights[0].draft,saved.draft);assert_eq!(read.reviews,vec![result]);
}

#[test]
fn ordinary_rejects_foreign_schema_owner_and_corruption_without_rewriting(){
 for change in ["CREATE TABLE ledger_secret(value TEXT)","UPDATE ordinary_market_metadata SET owner='foreign'","UPDATE market_insights SET body_sha256='invalid'"] {
  let temp=tempfile::tempdir().unwrap();let root=temp.path();
  Store::save(root,"guest",draft(),true,300).unwrap();
  let path=std::fs::read_dir(root).unwrap().next().unwrap().unwrap().path();
  let cn=rusqlite::Connection::open(&path).unwrap();cn.execute_batch(change).unwrap();drop(cn);
  let original=std::fs::read(&path).unwrap();
  assert!(Store::read(root,"guest").is_err());
  assert!(Store::save(root,"guest",draft(),true,400).is_err());
  assert_eq!(std::fs::read(&path).unwrap(),original);
 }
}

#[test]
fn invalid_draft_and_missing_review_do_not_create_a_database(){
 let temp=tempfile::tempdir().unwrap();let root=temp.path().join("missing");
 let mut invalid=draft();invalid.source_url="http://example.com".into();
 assert!(Store::save(&root,"guest",invalid,true,300).is_err());
 let mut unverified_scope=draft();unverified_scope.catalog=Some("a".repeat(32));unverified_scope.instrument=Some("b".repeat(32));
 assert!(Store::save(&root,"guest",unverified_scope,true,300).is_err());
 let review=ReviewDraft{id:"2".repeat(32),insight_id:"1".repeat(32),expected_status:InsightStatus::Observing,status:InsightStatus::Verifying,reason:"Review".into()};
 assert!(Store::review(&root,"guest",review.clone(),false,400).is_err());
 assert!(Store::review(&root,"guest",review,true,400).is_err());
 assert!(!root.exists());
}
