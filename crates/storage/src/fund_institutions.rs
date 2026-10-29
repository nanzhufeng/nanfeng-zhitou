//! Owner-bound purchase-channel metadata. This is never a fund manager declaration.
use nanfeng_core::{fund_platforms::{FundPlatform,MAX_TIME_MS},identity::valid_id,research::bytes_hash};
use rusqlite::{Connection,Transaction,params};
use serde::{Deserialize,Serialize};
pub const SCHEMA:&str=include_str!("fund_institutions.sql");
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Kind { DirectSales, SalesChannel }
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {pub label:String,pub kind:Kind}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Institution {pub version:u32,pub id:String,pub owner:String,pub label:String,pub kind:Kind,pub recorded_ms:i64}
impl Institution {
 fn validate(&self)->Result<(),String>{
  if self.version!=1||!valid_id(&self.id)||self.id.bytes().all(|b|b==b'0')||!valid_id(&self.owner)
   ||self.label.trim()!=self.label||self.label.is_empty()||self.label.len()>120||self.label.chars().any(char::is_control)
   ||self.label.contains("://")||self.label.contains('@')||!(1..=MAX_TIME_MS).contains(&self.recorded_ms){return Err("基金购买渠道名称、身份或时间无效".into());}Ok(())
 }
}
pub(crate) fn read(cn:&Connection,owner:&str,id:&str)->Result<Institution,String>{
 let (bound,body,sha):(String,Vec<u8>,String)=cn.query_row("SELECT owner,body,sha256 FROM identity_fund_institutions WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|"基金购买渠道尚未登记".to_string())?;
 let value:Institution=serde_json::from_slice(&body).map_err(|_|"基金购买渠道记录无法核对")?;value.validate()?;
 if bound!=owner||value.owner!=owner||value.id!=id||bytes_hash(&body)!=sha||serde_json::to_vec(&value).map_err(|e|e.to_string())?!=body{return Err("基金购买渠道身份或原文校验失败".into());}Ok(value)
}
pub(crate) fn list(cn:&Connection,owner:&str)->Result<Vec<Institution>,String>{
 let installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_fund_institutions')",[],|r|r.get(0)).map_err(|e|e.to_string())?;
 if !installed{return Ok(vec![]);}
 let ids=cn.prepare("SELECT id FROM identity_fund_institutions ORDER BY rowid").map_err(|e|e.to_string())?.query_map([],|r|r.get::<_,String>(0)).map_err(|e|e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;
 ids.iter().map(|id|read(cn,owner,id)).collect()
}
pub(crate) fn ensure(tx:&Transaction<'_>,owner:&str,platform:FundPlatform,registration:Option<&Registration>,now:i64)->Result<(),String>{
 let Some(id)=platform.institution_id() else{return if registration.is_none(){Ok(())}else{Err("内置直销渠道不能重新绑定名称或类型".into())}};
 if !platform.valid(){return Err("基金购买渠道标识无效".into());}
 let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM identity_fund_institutions WHERE id=?1)",[&id],|r|r.get(0)).map_err(|e|e.to_string())?;
 if exists{
  let value=read(tx,owner,&id)?;
  if value.recorded_ms>now||registration.is_some_and(|r|r.label!=value.label||r.kind!=value.kind){return Err("购买渠道名称、类型或登记时间不一致".into());}
  if registration.is_some(){return Err("购买渠道已登记；请读取现有渠道后配置独立账户。".into());}return Ok(());
 }
 let r=registration.ok_or("新增购买渠道需要明确名称与类型")?;
 let value=Institution{version:1,id,owner:owner.into(),label:r.label.clone(),kind:r.kind,recorded_ms:now};value.validate()?;
 let body=serde_json::to_vec(&value).map_err(|e|e.to_string())?;
 tx.execute("INSERT INTO identity_fund_institutions VALUES(?1,?2,?3,?4)",params![value.id,value.owner,body,bytes_hash(&body)]).map_err(|e|e.to_string())?;Ok(())
}

#[cfg(test)]
mod tests {
 use super::*;
 use crate::{credentials::{CredentialError,KeyId,KeyRepository},vault::DatabaseKey,identity_workspace::{IdentityCache,Profile,ADAPTER},ledger_workflow::Ledger};
 use nanfeng_core::auth::AuthenticatedSession;
 use std::{collections::HashMap,sync::{Arc,Mutex}};
 #[derive(Default)]struct Keys(Mutex<HashMap<String,[u8;32]>>);
 impl KeyRepository for Keys {
  fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{let mut all=self.0.lock().unwrap();if all.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists);}let mut bytes=[0;32];getrandom::fill(&mut bytes).unwrap();all.insert(id.to_string(),bytes);Ok(DatabaseKey::from_bytes(bytes))}
  fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)}
 }
 fn profile(id:&str)->Profile{Profile{authority:"a".repeat(32),user_id:id.into(),username:id.into(),email:"fixture@local.invalid".into(),device_id:"d".repeat(32),device_label:"isolated".into(),verified_ms:100,expires_ms:200}}
 fn channel(n:u8)->FundPlatform{FundPlatform::Registered([n;16])}
 fn registration()->Registration{Registration{label:"支付宝".into(),kind:Kind::SalesChannel}}
 #[test]
 fn registered_channel_account_is_atomic_owner_bound_and_preserves_legacy_facts(){
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let session=AuthenticatedSession::new(p.user_id.clone(),ADAPTER.into(),p.device_id.clone(),p.verified_ms).unwrap();let grant=cache.save_verified(&p,"isolated channel contract",&session).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let legacy=ledger.configure_fund_account(FundPlatform::Southern,None,"原直销账户".into(),true,"本人本地配置".into(),true,100).unwrap();let original=ledger.fund_view().unwrap().accounts.remove(0);let original_bytes=serde_json::to_vec(&original.account).unwrap();let profile_bytes=serde_json::to_vec(&legacy).unwrap();
  assert!(ledger.configure_fund_institution_account(channel(1),registration(),"支付宝账户".into(),true,"本人本地配置".into(),false,101).is_err());assert!(ledger.fund_institutions().unwrap().is_empty());
  assert!(ledger.configure_fund_institution_account(channel(1),registration()," ".into(),true,"本人本地配置".into(),true,102).is_err());assert!(ledger.fund_institutions().unwrap().is_empty());assert_eq!(ledger.fund_view().unwrap().accounts.len(),1,"failed account must roll back channel registration");
  let saved=ledger.configure_fund_institution_account(channel(1),registration(),"支付宝账户".into(),true,"本人本地配置".into(),true,103).unwrap();let view=ledger.fund_view().unwrap();assert_eq!(view.accounts.len(),2);assert_eq!(view.institutions.len(),1);assert_eq!(view.institutions[0].kind,Kind::SalesChannel);assert_eq!(view.institutions[0].label,"支付宝");assert_eq!(serde_json::to_vec(&view.accounts.iter().find(|a|a.account.id==original.account.id).unwrap().account).unwrap(),original_bytes);assert_eq!(serde_json::to_vec(&view.accounts.iter().find(|a|a.profile.id==legacy.id).unwrap().profile).unwrap(),profile_bytes);
  assert!(ledger.configure_fund_institution_account(channel(1),registration(),"支付宝账户".into(),true,"本人本地配置".into(),true,104).is_err());assert_eq!(ledger.fund_view().unwrap().accounts.len(),2,"replayed registration must not duplicate an account");
  let mut changed=registration();changed.label="另一渠道".into();assert!(ledger.configure_fund_institution_account(channel(1),changed,"不应新增".into(),true,"本人本地配置".into(),true,104).is_err());assert_eq!(ledger.fund_view().unwrap().accounts.len(),2);
  assert!(ledger.fund_order_view(105).unwrap().holdings.is_empty(),"configuring a channel must not create fund holdings");
  let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"CHANNEL001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","book_cost":"18","cost_basis":"remaining_book_cost","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"isolated channel statement"})).unwrap();
  let file=ledger.archive_fund(&saved.id,"channel-source.json".into(),raw,true,170).unwrap();assert!(file.issues.is_empty());ledger.confirm_fund(&file.id,&file.raw_sha256,true,180).unwrap();
  let preview=ledger.prepare_fund_order(crate::identity_fund_orders::Draft{statement_id:file.id.clone(),kind:nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,currency:"CNY".into(),amount:Some("18".parse().unwrap()),shares:Some("10".parse().unwrap()),order_ms:150,estimate:None,estimate_ms:None,reason:"independent isolated opening".into(),distribution_ref:None,corrects:None},190).unwrap();
  let order=match &preview{crate::identity_fund_orders::Preview::Candidate(value)=>value.order.id.clone(),_=>panic!("candidate required")};ledger.finish_fund_order_preview(&preview,true,191).unwrap();
  let pending=serde_json::to_value(ledger.fund_order_view(191).unwrap()).unwrap();assert_ne!(pending["holdings"][0]["projection"]["state"],"ready","an application does not confirm shares");
  let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"10","value":"18","nav":"2","confirmation_ms":150,"nav_ms":140,"disclosure_ms":160,"status":"confirmed"})).unwrap();
  let confirmation=ledger.archive_fund_confirmation(&order,"channel-confirmation.json".into(),raw,true,192).unwrap();assert!(confirmation.issues.is_empty());let preview=ledger.prepare_fund_confirmation(&confirmation.id,193).unwrap();ledger.finish_fund_order_preview(&preview,true,194).unwrap();
  let holdings=serde_json::to_value(ledger.fund_order_view(195).unwrap()).unwrap();assert_eq!(holdings["holdings"].as_array().unwrap().len(),1);assert_eq!(holdings["holdings"][0]["platform"],serde_json::to_value(channel(1)).unwrap());assert_eq!(holdings["holdings"][0]["projection"]["projection"]["confirmed_shares"],"10");
  ledger.configure_fund_account(channel(1),Some(saved.account_reference),"支付宝账户".into(),false,"本人停用本地导入".into(),true,205).unwrap();assert_eq!(ledger.fund_institutions().unwrap().len(),1);assert_eq!(ledger.fund_order_view(206).unwrap().holdings.len(),1,"disabling import must preserve confirmed holdings");
  let other=profile(&"2".repeat(32));let session=AuthenticatedSession::new(other.user_id.clone(),ADAPTER.into(),other.device_id.clone(),other.verified_ms).unwrap();let grant=cache.save_verified(&other,"another isolated owner",&session).unwrap();let mut other=Ledger::open_identity(&parent,keys,&grant).unwrap();assert!(other.fund_institutions().unwrap().is_empty());assert!(other.configure_fund_account(channel(1),None,"不能借用其他身份渠道".into(),true,"本人本地配置".into(),true,107).is_err());
 }
 #[test]
 fn institution_records_are_immutable_and_same_labels_do_not_merge_ids(){
  let mut cn=Connection::open_in_memory().unwrap();cn.execute_batch(SCHEMA).unwrap();let owner="1".repeat(32);let tx=cn.transaction().unwrap();ensure(&tx,&owner,channel(1),Some(&registration()),100).unwrap();ensure(&tx,&owner,channel(2),Some(&registration()),101).unwrap();tx.commit().unwrap();assert_eq!(list(&cn,&owner).unwrap().len(),2);assert!(list(&cn,&"2".repeat(32)).is_err());assert!(cn.execute("UPDATE identity_fund_institutions SET owner=?1",["2".repeat(32)]).is_err());assert!(cn.execute("DELETE FROM identity_fund_institutions",[]).is_err());
  let tx=cn.transaction().unwrap();let changed=Registration{label:"支付宝".into(),kind:Kind::DirectSales};assert!(ensure(&tx,&owner,channel(1),Some(&changed),102).is_err());assert!(ensure(&tx,&owner,FundPlatform::Southern,Some(&registration()),102).is_err());
 }
}
