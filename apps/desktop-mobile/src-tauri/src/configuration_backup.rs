//! Coordinator for the existing private preferences/AI owners, not a second data owner.
use nanfeng_storage::{credentials::{KeyRepository,KeyId},identity_workspace::PrivateWorkspace,
 configuration_backup::{self as storage,Snapshot,VerifiedConfiguration,RecoveredConfiguration},recovery::RecoveryCode};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::{path::{Path,PathBuf},sync::Arc,io::{Read,Write},collections::BTreeSet};
use zeroize::Zeroizing;
use nanfeng_core::research::bytes_hash;
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Request{
 Status,Export{id:String},Reexport{previous:String,id:String,confirmed:bool},ExportStatus{id:String},Prepare{raw:Vec<u8>,material:String},Cancel{token:Option<String>},
 Confirm{token:String,confirmed:bool},Open{workspace:Option<String>},ApplyPrepare{workspace:String},
 ApplyConfirm{token:String,confirmed:bool},ApplyReceipt{id:String},
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportInfo{pub version:u8,pub owner:String,pub id:String,pub backup_id:String,pub bytes:u64,pub sha256:String}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Origin{version:u8,id:String,backup_id:String,package_sha256:String,snapshot_sha256:String}
struct Import{token:String,source:VerifiedConfiguration,sha256:String}
struct Apply{token:String,snapshot:Snapshot,preferences_revision:u64,ai_revision:u64}
#[derive(Default)]pub(crate) struct Runtime{owner:Option<String>,pending:Option<Import>,apply:Option<Apply>,active:Option<String>}
fn id(value:&str)->Result<(),String>{if value.len()==32 && value.bytes().all(|c|c.is_ascii_digit() || (b'a'..=b'f').contains(&c)){Ok(())}else{Err("CONFIGURATION_ID_INVALID".into())}}
fn hash(value:&str)->bool{value.len()==64 && value.bytes().all(|c|c.is_ascii_digit() || (b'a'..=b'f').contains(&c))}
fn io_error(_:impl std::fmt::Display)->String{"CONFIGURATION_LOCAL_FILE_UNAVAILABLE".into()}
fn directory(path:&Path)->Result<bool,String>{match std::fs::symlink_metadata(path){
 Ok(m) if m.file_type().is_dir()=>Ok(true),Ok(_)=>Err("CONFIGURATION_DIRECTORY_INVALID".into()),
 Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(false),Err(e)=>Err(io_error(e))}}
fn owner_directory(parent:&Path,kind:&str,owner:&str,create:bool)->Result<PathBuf,String>{
 let base=parent.join(kind);let present=directory(&base)?;
 if !present && create{std::fs::create_dir(&base).map_err(io_error)?;}
 let path=base.join(owner);
 if present||create {if !directory(&path)? && create{std::fs::create_dir(&path).map_err(io_error)?;}}
 Ok(path)
}
fn read_bounded(path:&Path,max:u64)->Result<Vec<u8>,String>{
 if !std::fs::symlink_metadata(path).map_err(io_error)?.file_type().is_file(){return Err("CONFIGURATION_FILE_INVALID".into())}
 let f=std::fs::File::open(path).map_err(io_error)?;let n=f.metadata().map_err(io_error)?.len();if n>max{return Err("CONFIGURATION_FILE_TOO_LARGE".into())}
 let mut raw=Vec::new();f.take(max+1).read_to_end(&mut raw).map_err(io_error)?;if raw.len() as u64!=n || raw.len() as u64>max{return Err("CONFIGURATION_FILE_CHANGED".into())}Ok(raw)
}
fn publish<T:Serialize>(path:&Path,value:&T)->Result<(),String>{
 let bytes=serde_json::to_vec(value).map_err(io_error)?;if bytes.len()>16384{return Err("CONFIGURATION_RECEIPT_INVALID".into())}
 let mut f=std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(io_error)?;f.write_all(&bytes).map_err(io_error)?;f.sync_all().map_err(io_error)
}
fn entries(path:&Path)->Result<Vec<PathBuf>,String>{
 if !directory(path)?{return Ok(vec![])}
 let mut rows=Vec::new();for entry in std::fs::read_dir(path).map_err(io_error)?{
  if rows.len()>=64{return Err("CONFIGURATION_CATALOG_LIMIT".into())}
  rows.push(entry.map_err(io_error)?.path());
 }rows.sort();Ok(rows)
}
pub(crate) fn export_info(parent:&Path,owner:&str,selected:&str)->Result<Option<ExportInfo>,String>{
 id(selected)?;let state=owner_directory(parent,"configuration-export-state",owner,false)?.join(selected);
 if !directory(&state)?{return Ok(None)}
 let receipt=state.join("receipt.json");match std::fs::symlink_metadata(&receipt){
  Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(io_error(e)),Ok(_)=>{}}
 let info:ExportInfo=serde_json::from_slice(&read_bounded(&receipt,16384)?).map_err(|_|"CONFIGURATION_RECEIPT_INVALID")?;
 id(&info.backup_id)?;
 if info.version!=1 || info.owner!=owner || info.id!=selected || info.bytes==0 || info.bytes>storage::MAX_PACKAGE || !hash(&info.sha256){return Err("CONFIGURATION_RECEIPT_INVALID".into())}
 let raw=read_bounded(&owner_directory(parent,"configuration-backups",owner,false)?.join(format!("{selected}.nfzcfg")),storage::MAX_PACKAGE)?;
 if raw.len() as u64!=info.bytes || bytes_hash(&raw)!=info.sha256{return Err("CONFIGURATION_EXPORT_CHANGED".into())}Ok(Some(info))
}
pub(crate) fn export_path(parent:&Path,owner:&str,selected:&str)->Result<PathBuf,String>{
 export_info(parent,owner,selected)?.ok_or("CONFIGURATION_EXPORT_UNKNOWN")?;
 Ok(owner_directory(parent,"configuration-backups",owner,false)?.join(format!("{selected}.nfzcfg")))
}
fn export_catalog(parent:&Path,owner:&str)->Result<(Vec<ExportInfo>,Vec<String>),String>{
 let state=owner_directory(parent,"configuration-export-state",owner,false)?;let packages=owner_directory(parent,"configuration-backups",owner,false)?;
 let mut completed=Vec::new();let mut unknown=Vec::new();let mut seen=BTreeSet::new();
 for path in entries(&state)?{let name=path.file_name().and_then(|v|v.to_str()).ok_or("CONFIGURATION_CATALOG_INVALID")?;id(name)?;seen.insert(name.to_owned());
  match export_info(parent,owner,name)?{Some(info)=>completed.push(info),None=>unknown.push(name.to_owned())}}
 for path in entries(&packages)?{let name=path.file_name().and_then(|v|v.to_str()).and_then(|v|v.strip_suffix(".nfzcfg")).ok_or("CONFIGURATION_CATALOG_INVALID")?;id(name)?;
  if !std::fs::symlink_metadata(&path).map_err(io_error)?.file_type().is_file(){return Err("CONFIGURATION_FILE_INVALID".into())}
  if !seen.contains(name){unknown.push(name.to_owned())}}
 Ok((completed,unknown))
}
fn recovered<K:KeyRepository>(parent:&Path,owner:&str,selected:&str,keys:Arc<K>,profile:&nanfeng_storage::identity_workspace::Profile)->Result<(Origin,Snapshot),String>{
 id(selected)?;let root=owner_directory(parent,"configuration-recoveries",owner,false)?.join(selected);
 if !directory(&root)?{return Err("CONFIGURATION_RECOVERY_NOT_FOUND".into())}
 let origin:Origin=serde_json::from_slice(&read_bounded(&root.join("configuration-origin.json"),16384)?).map_err(|_|"CONFIGURATION_RECOVERY_UNFINISHED")?;
 id(&origin.backup_id)?;
 if origin.version!=1 || origin.id!=selected || !hash(&origin.package_sha256) || !hash(&origin.snapshot_sha256){return Err("CONFIGURATION_RECOVERY_UNFINISHED".into())}
 let staging=owner_directory(parent,"configuration-staging",owner,true)?;
 let value=RecoveredConfiguration::open(&root,keys,profile,&staging)?;let snapshot=value.snapshot().clone();
 if bytes_hash(&serde_json::to_vec(&snapshot).map_err(io_error)?)!=origin.snapshot_sha256{return Err("CONFIGURATION_RECOVERY_CHANGED".into())}Ok((origin,snapshot))
}
impl Runtime{
 pub(crate) fn clear(&mut self){*self=Self::default()}
 fn adopt(&mut self,owner:&str){if self.owner.as_deref()!=Some(owner){self.clear();self.owner=Some(owner.into());}}
 fn export<K:KeyRepository>(&mut self,workspace:&mut PrivateWorkspace<K>,parent:&Path,selected:String,reviewed_prior:bool)->Result<Value,String>{
  id(&selected)?;let owner=workspace.profile().key();
  if self.pending.is_some()||self.apply.is_some()||self.active.is_some(){return Err("CONFIGURATION_SOURCE_BUSY".into())}
  if !reviewed_prior && !export_catalog(parent,&owner)?.1.is_empty(){return Err("CONFIGURATION_EXPORT_UNKNOWN".into())}
  let state=owner_directory(parent,"configuration-export-state",&owner,true)?.join(&selected);
  std::fs::create_dir(&state).map_err(|_|"CONFIGURATION_EXPORT_ID_ALREADY_USED")?;
  let destination=owner_directory(parent,"configuration-backups",&owner,true)?.join(format!("{selected}.nfzcfg"));
  let exported=workspace.export_configuration_backup(&destination)?;
  let info=ExportInfo{version:1,owner,id:selected,backup_id:exported.manifest.backup_id.to_string(),bytes:exported.bytes,sha256:exported.sha256};
  publish(&state.join("receipt.json"),&info)?;
  Ok(json!({"status":"completed","package_generated":true,"material_required":true,"material_from_live_response":true,"user_material_custody_confirmed":false,"export":info,"material":exported.material.expose().as_str()}))
 }
 fn status<K:KeyRepository>(&self,workspace:&mut PrivateWorkspace<K>,parent:&Path,keys:Arc<K>)->Result<Value,String>{
  let profile=workspace.profile().clone();let owner=profile.key();let current=workspace.configuration_snapshot()?;let bindings=workspace.read_ai_pending_bindings()?;
  let (packages,unknown_exports)=export_catalog(parent,&owner)?;let mut rows=Vec::new();
  let root=owner_directory(parent,"configuration-recoveries",&owner,false)?;
  for path in entries(&root)?{let name=path.file_name().and_then(|v|v.to_str()).ok_or("CONFIGURATION_CATALOG_INVALID")?;
   let (origin,snapshot)=recovered(parent,&owner,name,keys.clone(),&profile)?;rows.push(json!({"origin":origin,"snapshot":snapshot}));}
  let active=self.active.as_ref().map(|active|recovered(parent,&owner,active,keys,&profile).map(|(origin,snapshot)|json!({"origin":origin,"snapshot":snapshot,"readonly":true,"ai_execution_enabled":false,"credential_binding_required":true}))).transpose()?;
  Ok(json!({"current":current,"current_pending_bindings":bindings,"packages":packages,"unknown_exports":unknown_exports,"workspaces":rows,"active":active,"pending":self.pending.is_some(),"apply_pending":self.apply.is_some(),"recovered_execution_enabled":false}))
 }
 pub(crate) fn action<K:KeyRepository>(&mut self,workspace:&mut PrivateWorkspace<K>,parent:&Path,keys:Arc<K>,request:Request)->Result<Value,String>{
  let profile=workspace.profile().clone();let owner=profile.key();self.adopt(&owner);
  match request{
   Request::Status=>self.status(workspace,parent,keys),
   Request::Export{id:selected}=>self.export(workspace,parent,selected,false),
   Request::Reexport{previous,id:selected,confirmed}=>{
    if !confirmed{return Err("CONFIGURATION_CONFIRMATION_REQUIRED".into())}id(&previous)?;id(&selected)?;
    if previous==selected{return Err("CONFIGURATION_EXPORT_ID_ALREADY_USED".into())}
    let state=owner_directory(parent,"configuration-export-state",&owner,false)?.join(&previous);
    if !directory(&state)?{return Err("CONFIGURATION_PRIOR_EXPORT_NOT_FOUND".into())}
    // Read any published receipt strictly; a missing receipt stays explicitly unknown.
    let known=export_info(parent,&owner,&previous)?.is_some();
    let mut result=self.export(workspace,parent,selected,true)?;
    result["previous_id"]=json!(previous);result["prior_package_generated_verified"]=json!(known);
    result["prior_material_recovered"]=json!(false);result["fresh_package_from_current_source"]=json!(true);result["previous_artifacts_preserved"]=json!(true);Ok(result)
   },
   Request::ExportStatus{id:selected}=>{
    id(&selected)?;let attempted=directory(&owner_directory(parent,"configuration-export-state",&owner,false)?.join(&selected))?;
    let info=export_info(parent,&owner,&selected)?;Ok(json!({"status":if info.is_some(){"completed"}else if attempted{"unknown"}else{"empty"},"id":selected,"package_generated":info.is_some(),"material_available":false,"material_required":true,"user_material_custody_confirmed":false,"export":info}))
   },
   Request::Prepare{raw,material}=>{
    self.pending=None;self.apply=None;self.active=None;
    let material=Zeroizing::new(material);
    if raw.is_empty()||raw.len() as u64>storage::MAX_PACKAGE||material.len()>512{return Err("CONFIGURATION_INPUT_TOO_LARGE".into())}
    let code=RecoveryCode::parse(&material).map_err(|_|"CONFIGURATION_MATERIAL_INVALID")?;
    let staging=owner_directory(parent,"configuration-staging",&owner,true)?;
    let mut file=tempfile::Builder::new().prefix("configuration-input-").tempfile_in(&staging).map_err(io_error)?;
    file.write_all(&raw).map_err(io_error)?;file.as_file_mut().sync_all().map_err(io_error)?;
    let source=storage::preflight(file.path(),&code,&profile,&staging)?;
    let token=KeyId::generate().map_err(io_error)?.to_string();let sha256=bytes_hash(&raw);
    let result=json!({"preview":{"token":token,"source":source.snapshot(),"current":workspace.configuration_snapshot()?,"package_sha256":sha256,"ai_execution_enabled":false,"credential_binding_required":true}});
    self.pending=Some(Import{token,source,sha256});Ok(result)
   },
   Request::Cancel{token}=>{
    if let Some(token)=token.as_deref(){if self.pending.as_ref().map(|v|v.token.as_str()).or(self.apply.as_ref().map(|v|v.token.as_str()))!=Some(token){return Err("CONFIGURATION_TOKEN_MISMATCH".into())}}
    self.pending=None;self.apply=None;self.status(workspace,parent,keys)
   },
   Request::Confirm{token,confirmed}=>{
    if !confirmed{return Err("CONFIGURATION_CONFIRMATION_REQUIRED".into())}
    if self.pending.as_ref().map(|p|p.token.as_str())!=Some(token.as_str()){return Err("CONFIGURATION_TOKEN_MISMATCH".into())}
    let pending=self.pending.take().ok_or("CONFIGURATION_PREVIEW_REQUIRED")?;
    let origin=Origin{version:1,id:token.clone(),backup_id:pending.source.manifest().backup_id.to_string(),package_sha256:pending.sha256,snapshot_sha256:bytes_hash(&serde_json::to_vec(pending.source.snapshot()).map_err(io_error)?)};
    let target=owner_directory(parent,"configuration-recoveries",&owner,true)?.join(&token);
    drop(pending.source.confirm(&target,keys.clone(),&profile)?);publish(&target.join("configuration-origin.json"),&origin)?;
    self.active=Some(token);self.status(workspace,parent,keys)
   },
   Request::Open{workspace:selected}=>{
    self.pending=None;self.apply=None;self.active=None;
    if let Some(selected)=selected{recovered(parent,&owner,&selected,keys.clone(),&profile)?;self.active=Some(selected)}
    self.status(workspace,parent,keys)
   },
   Request::ApplyPrepare{workspace:selected}=>{
    self.pending=None;self.apply=None;
    if workspace.read_ai_connection_receipts()?.iter().any(|r|matches!(r.status,nanfeng_storage::ai_service_settings::ConnectionStatus::ResultUnknown|nanfeng_storage::ai_service_settings::ConnectionStatus::TimeoutUnknown)){return Err("CONFIGURATION_AI_RESULT_UNKNOWN".into())}
    let (_,snapshot)=recovered(parent,&owner,&selected,keys,&profile)?;let current=workspace.configuration_snapshot()?;
    let token=KeyId::generate().map_err(io_error)?.to_string();let result=json!({"apply_preview":{"token":token,"source":snapshot,"current":current,"ai_execution_enabled":false,"credential_binding_required":true}});
    self.apply=Some(Apply{token,snapshot,preferences_revision:current.preferences.revision,ai_revision:current.ai.revision});Ok(result)
   },
   Request::ApplyConfirm{token,confirmed}=>{
    if !confirmed{return Err("CONFIGURATION_CONFIRMATION_REQUIRED".into())}
    if self.apply.as_ref().map(|p|p.token.as_str())!=Some(token.as_str()){return Err("CONFIGURATION_TOKEN_MISMATCH".into())}
    if workspace.read_ai_connection_receipts()?.iter().any(|r|matches!(r.status,nanfeng_storage::ai_service_settings::ConnectionStatus::ResultUnknown|nanfeng_storage::ai_service_settings::ConnectionStatus::TimeoutUnknown)){return Err("CONFIGURATION_AI_RESULT_UNKNOWN".into())}
    let pending=self.apply.take().ok_or("CONFIGURATION_PREVIEW_REQUIRED")?;
    let result=workspace.apply_configuration_snapshot_with_receipt(&token,&pending.snapshot,pending.preferences_revision,pending.ai_revision,true)?;
    Ok(json!({"apply_receipt":{"id":token,"status":"completed","result":result},"current":workspace.configuration_snapshot()?}))
   },
   Request::ApplyReceipt{id:selected}=>{
    id(&selected)?;let result=workspace.configuration_apply_receipt(&selected)?;
    Ok(json!({"apply_receipt":{"id":selected,"status":if result.is_some(){"completed"}else{"unknown"},"result":result},"current":workspace.configuration_snapshot()?,"historical_receipt_not_current_state":true}))
   },
  }
 }
}
#[cfg(test)]
#[path="configuration_backup_contract.rs"]
mod contract;
