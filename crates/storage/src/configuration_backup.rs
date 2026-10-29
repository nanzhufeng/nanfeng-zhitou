//! Scoped configuration backups; never an identity-database or credential dump.
#[cfg(test)]
#[path="configuration_backup_contract.rs"]
mod contract;
use crate::{credentials::{KeyRepository,KeyId,CredentialError}, identity_workspace::{PrivateWorkspace,Profile},
    managed::ManagedVault, recovery::{BackupManifest,RecoveryCode,BackupPolicy,BackupPreview,VerifiedBackup},
    vault::{DatabaseKey,EncryptedDatabase,Migration,VaultError},ai_service_settings::{PortableService,validate_portable},workspace_preferences::{self,WorkspacePreferences}};
use std::{path::{Path,PathBuf},sync::{Arc,Mutex},collections::BTreeMap,io::Read};
use serde::{Serialize,Deserialize};
use zeroize::Zeroizing;
use nanfeng_core::research::bytes_hash;
pub const MAX_PACKAGE:u64=1024*1024;
const MAX_SNAPSHOT:usize=64*1024;
const SCHEMA:&str="CREATE TABLE configuration_snapshot(id INTEGER PRIMARY KEY CHECK(id=1),value TEXT NOT NULL);";
const CATALOG:&[Migration<'static>]=&[Migration{version:1,name:"scoped portable configuration",sql:SCHEMA}];
fn policy()->BackupPolicy<'static,'static>{BackupPolicy{data_version:2,algorithm_version:1,catalog:CATALOG}}
fn err(_:impl std::fmt::Display)->String{"配置备份或恢复未完成；原资料保留。".into()}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortableAiSettings{pub revision:u64,pub services:Vec<PortableService>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot{pub version:u8,pub authority:String,pub principal:String,pub preferences:WorkspacePreferences,pub ai:PortableAiSettings}
impl Snapshot{
 pub fn validate(&self,profile:&Profile)->Result<(),String>{
  profile.validate()?;
  if self.version!=1 || self.authority!=profile.authority || self.principal!=profile.user_id
   || self.preferences.revision>9_007_199_254_740_991 || self.ai.revision>9_007_199_254_740_991{return Err("CONFIGURATION_SCOPE_OR_VERSION_INVALID".into())}
  workspace_preferences::validate(&self.preferences.feature_review)?;
  workspace_preferences::validate_report_currency(self.preferences.report_currency.as_deref())?;
  validate_portable(&self.ai.services)
 }
}
/// Keys of the temporary narrow snapshot never reach a platform credential store.
#[derive(Default)]struct SnapshotKeys(Mutex<BTreeMap<String,Zeroizing<Vec<u8>>>>);
impl KeyRepository for SnapshotKeys{
 fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{
  let mut keys=self.0.lock().map_err(|_|CredentialError::Unavailable)?;
  if keys.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}
  let key=DatabaseKey::generate().map_err(|_|CredentialError::Unavailable)?;
  keys.insert(id.to_string(),Zeroizing::new(key.secret_bytes().to_vec()));Ok(key)
 }
 fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{
  let keys=self.0.lock().map_err(|_|CredentialError::Unavailable)?;
  DatabaseKey::from_secret(keys.get(&id.to_string()).ok_or(CredentialError::Missing)?).map_err(|_|CredentialError::Unavailable)
 }
}
fn narrow_vault(parent:&Path)->Result<(tempfile::TempDir,ManagedVault<SnapshotKeys>),String>{
 let directory=tempfile::Builder::new().prefix("configuration-snapshot-").tempdir_in(parent).map_err(err)?;
 let mut vault=ManagedVault::create(&directory.path().join("vault"),Arc::new(SnapshotKeys::default())).map_err(err)?;
 vault.database().migrate(CATALOG).map_err(err)?;Ok((directory,vault))
}
pub struct Export {pub manifest:BackupManifest,pub material:RecoveryCode,pub bytes:u64,pub sha256:String,pub path:PathBuf}
pub(crate) const APPLY_RECEIPTS_SCHEMA:&str="CREATE TABLE configuration_apply_receipts(id TEXT PRIMARY KEY CHECK(length(id)=32),value TEXT NOT NULL);";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyResult{pub changed:bool,pub preferences_revision:u64,pub ai_revision:u64,pub ai_execution_enabled:bool,pub unbound_services:usize}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplyReceipt{version:u8,id:String,input_sha256:String,result:ApplyResult}
fn decode_apply_receipt(id:&str,raw:&str)->Result<ApplyReceipt,String>{
 if raw.len()>16384{return Err("CONFIGURATION_RECEIPT_INVALID".into())}
 let receipt:ApplyReceipt=serde_json::from_str(raw).map_err(|_|"CONFIGURATION_RECEIPT_INVALID")?;
 if receipt.version!=1 || receipt.id!=id || receipt.input_sha256.len()!=64
  || !receipt.input_sha256.bytes().all(|b|b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
  || receipt.result.ai_execution_enabled || receipt.result.unbound_services>6
  || receipt.result.preferences_revision>9_007_199_254_740_991 || receipt.result.ai_revision>9_007_199_254_740_991{return Err("CONFIGURATION_RECEIPT_INVALID".into())}
 Ok(receipt)
}
fn raw_apply_receipt(cn:&rusqlite::Connection,id:&str)->rusqlite::Result<Option<String>>{
 use rusqlite::OptionalExtension;
 cn.query_row("SELECT CASE WHEN length(CAST(value AS BLOB))<=16384 THEN value ELSE NULL END FROM configuration_apply_receipts WHERE id=?1",[id],|r|r.get(0)).optional()
}
struct Current{snapshot:Snapshot,preferences_value:String,ai_value:String,pending_value:String,bound_count:usize}
impl<K:KeyRepository> PrivateWorkspace<K>{
 pub fn apply_configuration_snapshot_with_receipt(&mut self,id:&str,snapshot:&Snapshot,preferences_revision:u64,ai_revision:u64,confirmed:bool)->Result<ApplyResult,String>{
  if !confirmed{return Err("CONFIGURATION_CONFIRMATION_REQUIRED".into())}
  if !nanfeng_core::identity::valid_id(id){return Err("CONFIGURATION_RECEIPT_ID_INVALID".into())}
  snapshot.validate(self.profile())?;
  let input_sha256=bytes_hash(&serde_json::to_vec(&(snapshot,preferences_revision,ai_revision)).map_err(err)?);
  if let Some(raw)=self.ai_settings_database().read(|cn|raw_apply_receipt(cn,id)).map_err(|_|"CONFIGURATION_RECEIPT_UNAVAILABLE")?{
   let receipt=decode_apply_receipt(id,&raw)?;
   if receipt.input_sha256!=input_sha256{return Err("CONFIGURATION_RECEIPT_ID_REUSED".into())}return Ok(receipt.result)
  }
  self.apply_configuration_new(id,input_sha256,snapshot,preferences_revision,ai_revision)
 }
 pub fn configuration_apply_receipt(&mut self,id:&str)->Result<Option<ApplyResult>,String>{
  if !nanfeng_core::identity::valid_id(id){return Err("CONFIGURATION_RECEIPT_ID_INVALID".into())}
  self.ai_settings_database().read(|cn|raw_apply_receipt(cn,id)).map_err(|_|"CONFIGURATION_RECEIPT_UNAVAILABLE")?
   .map(|raw|decode_apply_receipt(id,&raw).map(|receipt|receipt.result)).transpose()
 }
 pub fn apply_configuration_snapshot(&mut self,snapshot:&Snapshot,preferences_revision:u64,ai_revision:u64,confirmed:bool)->Result<ApplyResult,String>{
  let id=KeyId::generate().map_err(err)?.to_string();
  self.apply_configuration_snapshot_with_receipt(&id,snapshot,preferences_revision,ai_revision,confirmed)
 }
 fn apply_configuration_new(&mut self,id:&str,input_sha256:String,snapshot:&Snapshot,preferences_revision:u64,ai_revision:u64)->Result<ApplyResult,String>{
  let current=self.configuration_current()?;
  if current.snapshot.preferences.revision!=preferences_revision || current.snapshot.ai.revision!=ai_revision{return Err("CONFIGURATION_CONFLICT".into())}
  let mut preferences=snapshot.preferences.clone();preferences.revision=preferences_revision;preferences.ai_execution_enabled=false;
  let prefs_changed=preferences!=current.snapshot.preferences;
  let ai_changed=current.bound_count!=0 || current.snapshot.ai.services!=snapshot.ai.services;
  let next=|value:u64,changed:bool|if changed{value.checked_add(1).filter(|v|*v<=9_007_199_254_740_991).ok_or("CONFIGURATION_REVISION_INVALID")}else{Ok(value)};
  let preferences_revision_next=next(preferences_revision,prefs_changed)?;let ai_revision_next=next(ai_revision,ai_changed)?;
  let preference_value=serde_json::to_string(&workspace_preferences::StoredPreferencesV4{version:4,feature_review:preferences.feature_review,hide_financial_data:preferences.hide_financial_data,report_currency:preferences.report_currency,ai_execution_enabled:false}).map_err(err)?;
  let pending=crate::ai_service_settings::encode_pending(snapshot.ai.services.clone())?;
  let result=ApplyResult{changed:prefs_changed||ai_changed,preferences_revision:preferences_revision_next,ai_revision:ai_revision_next,ai_execution_enabled:false,unbound_services:snapshot.ai.services.len()};
  let encoded=serde_json::to_string(&ApplyReceipt{version:1,id:id.to_owned(),input_sha256:input_sha256.clone(),result:result.clone()}).map_err(err)?;
  let result=self.ai_settings_database().write(|tx|{
   if let Some(raw)=raw_apply_receipt(tx,id)?{
    let receipt=decode_apply_receipt(id,&raw).map_err(|_|rusqlite::Error::QueryReturnedNoRows)?;
    if receipt.input_sha256!=input_sha256{return Err(rusqlite::Error::QueryReturnedNoRows)}return Ok(receipt.result)
   }
   let count:i64=tx.query_row("SELECT count(*) FROM configuration_apply_receipts",[],|r|r.get(0))?;
   if count>=256{return Err(rusqlite::Error::InvalidQuery)}
   let actual:(i64,String,i64,String,String)=tx.query_row("SELECT p.revision,p.value,a.revision,a.value,b.value FROM workspace_preferences p JOIN ai_service_settings a ON a.id=1 JOIN ai_service_pending_bindings b ON b.id=1 WHERE p.id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
   if actual!=(preferences_revision as i64,current.preferences_value,ai_revision as i64,current.ai_value,current.pending_value){return Err(rusqlite::Error::QueryReturnedNoRows)}
   if prefs_changed && tx.execute("UPDATE workspace_preferences SET revision=?1,value=?2 WHERE id=1 AND revision=?3",rusqlite::params![preferences_revision_next as i64,preference_value,preferences_revision as i64])?!=1{return Err(rusqlite::Error::QueryReturnedNoRows)}
   if ai_changed{
    if tx.execute("UPDATE ai_service_settings SET revision=?1,value='{\"version\":1,\"services\":[]}' WHERE id=1 AND revision=?2",rusqlite::params![ai_revision_next as i64,ai_revision as i64])?!=1{return Err(rusqlite::Error::QueryReturnedNoRows)}
    if tx.execute("UPDATE ai_service_pending_bindings SET value=?1 WHERE id=1",[pending])?!=1{return Err(rusqlite::Error::QueryReturnedNoRows)}
   }
   tx.execute("INSERT INTO configuration_apply_receipts(id,value) VALUES(?1,?2)",rusqlite::params![id,encoded])?;
   Ok(result)
  }).map_err(|failure|if matches!(failure,VaultError::Database(rusqlite::Error::InvalidQuery)){"CONFIGURATION_HISTORY_LIMIT"}else{"CONFIGURATION_CONFLICT"})?;
  Ok(result)
 }
 pub fn configuration_snapshot(&mut self)->Result<Snapshot,String>{
  Ok(self.configuration_current()?.snapshot)
 }
 fn configuration_current(&mut self)->Result<Current,String>{
  // One SELECT owns one SQLite read transaction across all owner rows and revisions.
  let (preference_revision,preferences,ai_revision,ai,pending):(i64,String,i64,String,String)=self.ai_settings_database().read(|cn|
   cn.query_row("SELECT p.revision,CASE WHEN length(CAST(p.value AS BLOB))<=65536 THEN p.value ELSE NULL END,a.revision,CASE WHEN length(CAST(a.value AS BLOB))<=65536 THEN a.value ELSE NULL END,CASE WHEN length(CAST(b.value AS BLOB))<=65536 THEN b.value ELSE NULL END FROM workspace_preferences p JOIN ai_service_settings a ON a.id=1 JOIN ai_service_pending_bindings b ON b.id=1 WHERE p.id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))).map_err(err)?;
  let settings=crate::ai_service_settings::decode(&self.profile().user_id,ai_revision,&ai)?;
  let bound_count=settings.services.len();let definitions=settings.services.iter().map(PortableService::from_bound).chain(crate::ai_service_settings::decode_pending(&pending)?).collect();
  let preference_revision=u64::try_from(preference_revision).ok().filter(|v|*v<=9_007_199_254_740_991).ok_or("CONFIGURATION_PREFERENCES_INVALID")?;
  let result=Snapshot{version:1,authority:self.profile().authority.clone(),principal:self.profile().user_id.clone(),
   preferences:workspace_preferences::decode(&preferences,preference_revision)?,ai:PortableAiSettings{revision:settings.revision,services:definitions}};
  result.validate(self.profile())?;Ok(Current{snapshot:result,preferences_value:preferences,ai_value:ai,pending_value:pending,bound_count})
 }
 pub fn export_configuration_backup(&mut self,destination:&Path)->Result<Export,String>{
  if destination.try_exists().map_err(err)?{return Err("CONFIGURATION_TARGET_EXISTS".into())}
  let snapshot=self.configuration_snapshot()?;let encoded=Zeroizing::new(serde_json::to_string(&snapshot).map_err(err)?);
  if encoded.len()>MAX_SNAPSHOT{return Err("CONFIGURATION_TOO_LARGE".into())}
  let parent=destination.parent().ok_or("CONFIGURATION_TARGET_INVALID")?;
  let (_directory,mut vault)=narrow_vault(parent)?;
  vault.database().write(|tx|tx.execute("INSERT INTO configuration_snapshot VALUES(1,?1)",[encoded.as_str()])).map_err(err)?;
  let (manifest,material)=vault.create_recovery_backup(destination,&policy()).map_err(err)?;
  let file=std::fs::File::open(destination).map_err(err)?;let bytes=file.metadata().map_err(err)?.len();
  if bytes>MAX_PACKAGE{return Err("CONFIGURATION_TOO_LARGE".into())}
  let mut raw=Vec::new();file.take(MAX_PACKAGE+1).read_to_end(&mut raw).map_err(err)?;
  if raw.len() as u64!=bytes{return Err("CONFIGURATION_FILE_CHANGED".into())}
  Ok(Export{manifest,material,bytes,sha256:bytes_hash(&raw),path:destination.to_owned()})
 }
}
fn read_snapshot(db:&EncryptedDatabase,profile:&Profile,signature:&(u32,String))->Result<Snapshot,VaultError>{
 if &db.schema_signature(CATALOG)?!=signature{return Err(VaultError::MigrationMismatch)}
 let length:i64=db.read(|cn|cn.query_row("SELECT length(CAST(value AS BLOB)) FROM configuration_snapshot WHERE id=1",[],|r|r.get(0)))?;
 if length<=0 || length as usize>MAX_SNAPSHOT{return Err(VaultError::InvalidVault)}
 let raw:String=db.read(|cn|cn.query_row("SELECT value FROM configuration_snapshot WHERE id=1",[],|r|r.get(0)))?;
 let raw=Zeroizing::new(raw);let snapshot:Snapshot=serde_json::from_str(&raw).map_err(|_|VaultError::InvalidVault)?;
 snapshot.validate(profile).map_err(|_|VaultError::InvalidVault)?;Ok(snapshot)
}
pub struct VerifiedConfiguration{verified:VerifiedBackup,snapshot:Snapshot,signature:(u32,String)}
impl VerifiedConfiguration{
 pub fn snapshot(&self)->&Snapshot{&self.snapshot}
 pub fn manifest(&self)->&BackupManifest{self.verified.manifest()}
 pub fn confirm<K:KeyRepository>(self,target:&Path,keys:Arc<K>,profile:&Profile)->Result<RecoveredConfiguration<K>,String>{
  self.snapshot.validate(profile)?;
  let expected=self.snapshot.clone();let signature=self.signature.clone();
  let vault=self.verified.restore_to_new(target,keys,|db|{let found=read_snapshot(db,profile,&signature)?;
   if found!=expected{return Err(VaultError::InvalidVault)}Ok(())}).map_err(err)?;
  Ok(RecoveredConfiguration{vault,snapshot:expected})
 }
}
pub fn preflight(path:&Path,material:&RecoveryCode,profile:&Profile,staging:&Path)->Result<VerifiedConfiguration,String>{
 profile.validate()?;
 if !std::fs::symlink_metadata(path).map_err(err)?.file_type().is_file(){return Err("CONFIGURATION_NOT_REGULAR".into())}
 let file=std::fs::File::open(path).map_err(err)?;
 if file.metadata().map_err(err)?.len()>MAX_PACKAGE{return Err("CONFIGURATION_TOO_LARGE".into())}
 let preview=BackupPreview::read_from(&mut file.take(MAX_PACKAGE+1),&policy(),staging).map_err(err)?;
 let verified=preview.verify(material,&policy(),staging).map_err(err)?;
 let (_directory,mut template)=narrow_vault(staging)?;let signature=template.database().schema_signature(CATALOG).map_err(err)?;
 let snapshot=verified.validate_domain(|db|read_snapshot(db,profile,&signature)).map_err(err)?;
 Ok(VerifiedConfiguration{verified,snapshot,signature})
}
/// Exposes audited values only. There is no write API for the recovered vault.
pub struct RecoveredConfiguration<K:KeyRepository>{vault:ManagedVault<K>,snapshot:Snapshot}
impl<K:KeyRepository> RecoveredConfiguration<K>{
 pub fn snapshot(&self)->&Snapshot{&self.snapshot}
 pub fn open(path:&Path,keys:Arc<K>,profile:&Profile,staging:&Path)->Result<Self,String>{
  let (_directory,mut template)=narrow_vault(staging)?;let signature=template.database().schema_signature(CATALOG).map_err(err)?;
  let mut vault=ManagedVault::open(path,keys).map_err(err)?;
  let snapshot=read_snapshot(vault.database(),profile,&signature).map_err(err)?;Ok(Self{vault,snapshot})
 }
 pub fn reread(&mut self,profile:&Profile,staging:&Path)->Result<&Snapshot,String>{
  let (_directory,mut template)=narrow_vault(staging)?;let signature=template.database().schema_signature(CATALOG).map_err(err)?;
  let current=read_snapshot(self.vault.database(),profile,&signature).map_err(err)?;
  if current!=self.snapshot{return Err("CONFIGURATION_RECOVERY_CHANGED".into())}Ok(&self.snapshot)
 }
}
