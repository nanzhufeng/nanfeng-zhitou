//! Read the same verified encrypted originals in one native startup response.
//! No new ledger facts, inferred trades, or plaintext persistence.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger,fund_account_originals::Document};
use serde::Serialize;
#[derive(Clone,Debug,Serialize)]
pub struct Saved {pub snapshot:serde_json::Value,pub id:String,pub profile:String,pub account:String,pub collected:i64,pub sha256:String}
impl<K:KeyRepository> Ledger<K>{
 pub fn fund_display_bootstrap(&mut self)->Result<Vec<Saved>,String>{
  let view=self.fund_view()?;
  if view.accounts.len()>32{return Err("基金账户数量超过启动恢复上限".into())}
  let mut saved=Vec::new();let mut total_bytes=0usize;
  for entry in view.accounts {
   if !entry.profile.enabled {continue}
   let mut offset=0;
   for page in 0..20 {
    let originals=self.fund_originals(&entry.profile.id,offset)?;
    for row in originals.rows.into_iter().filter(|r|r.label.starts_with("基金截图资产·")){
     let Document::Account(original)=self.fund_original_document(&entry.profile.id,&row.id)? else{return Err("基金截图账户原件类型不一致".into())};
     total_bytes+=original.document.len();
     if total_bytes>8*1024*1024||original.document.len()>1048576||saved.len()>=128{return Err("基金启动资料超过恢复上限".into())}
     if original.scope.owner!=entry.account.owner||original.scope.account_reference!=entry.account.id||original.document_sha256!=row.sha256||nanfeng_core::research::bytes_hash(&original.document)!=row.sha256{return Err("基金启动资料归属或指纹不一致".into())}
     let snapshot:serde_json::Value=serde_json::from_slice(&original.document).map_err(|_|"基金截图内容无法读取")?;
     if snapshot["version"]!="fund-assets-screenshot-v1"||snapshot["channel"]!=entry.account.label{return Err("基金截图渠道不一致".into())}
     saved.push(Saved{snapshot,id:row.id,profile:entry.profile.id.clone(),account:entry.account.id.clone(),collected:row.collected_ms,sha256:row.sha256});
    }
    match originals.next_offset {None=>break,Some(next) if next>offset&&page<19=>offset=next,_=>return Err("基金截图历史未完整恢复".into())}
   }
  }
  Ok(saved)
 }
}

#[cfg(test)]
#[path="../test-support/identity_fixture.rs"] mod fixture;
#[cfg(test)] mod tests {
 use super::*;use std::sync::Arc;use crate::identity_workspace::IdentityCache;
 #[test] fn restart_restores_verified_sources_without_creating_positions_or_crossing_owners(){
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(fixture::TestKeys::default());
  let mut identity=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let owner=fixture::profile(&"1".repeat(32));
  let grant=identity.save_verified(&owner,"SYNTHETIC",&fixture::session(&owner)).unwrap();let finance=root.path().join("finance");std::fs::create_dir(&finance).unwrap();
  let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();assert!(ledger.fund_display_bootstrap().unwrap().is_empty());
  let profile=ledger.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"synthetic channel".into(),true,"synthetic source".into(),true,110).unwrap();
  let scope=ledger.fund_account_original_scope(&profile.id).unwrap();
  let snapshot=serde_json::json!({"version":"fund-assets-screenshot-v1","channel":"synthetic channel","asOf":"2026-10-10","unchanged":true,"total":"200.00","sources":[{"name":"synthetic","sha256":"a".repeat(64)}],"rows":[{"code":"000001","name":"synthetic fund","amount":"200.00","navDate":"2026-10-10"}]});
  let document=serde_json::to_vec(&snapshot).unwrap();let sha256=nanfeng_core::research::bytes_hash(&document);
  let original=crate::fund_account_originals::Original{id:"3".repeat(32),scope,canonical_source:nanfeng_core::research::SourceReference::Archive("基金截图资产·synthetic channel".into()),published_ms:120,collected_ms:130,document,document_sha256:sha256.clone(),archive_extraction:None};
  ledger.archive_fund_account_original(&profile.id,&original,true,140).unwrap();let before=ledger.accounts().unwrap().len();drop(ledger);
  let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();let restored=ledger.fund_display_bootstrap().unwrap();assert_eq!(restored.len(),1);assert_eq!(restored[0].snapshot,snapshot);assert_eq!(restored[0].sha256,sha256);assert_eq!(ledger.accounts().unwrap().len(),before);drop(ledger);
  let other=fixture::profile(&"2".repeat(32));let other_grant=identity.save_verified(&other,"SYNTHETIC OTHER",&fixture::session(&other)).unwrap();let mut ledger=Ledger::open_identity(&finance,keys,&other_grant).unwrap();assert!(ledger.fund_display_bootstrap().unwrap().is_empty());
 }
}
