//! Namespace-scoped immutable rule versions. No network, asset vault, evaluation or notifications.
use nanfeng_core::monitoring_rules::{Draft,validate};
use rusqlite::{Connection,OpenFlags,TransactionBehavior,OptionalExtension,params};
use serde::{Serialize,Deserialize};
use std::path::{Path,PathBuf};
use sha2::{Digest,Sha256};
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Version {pub revision:u32,pub saved_ms:i64,pub draft:Draft}
pub struct Store;
const SCHEMA:&str="CREATE TABLE rule_metadata(singleton INTEGER PRIMARY KEY CHECK(singleton=1),version INTEGER NOT NULL,owner TEXT NOT NULL);CREATE TABLE rule_versions(revision INTEGER PRIMARY KEY,id TEXT NOT NULL UNIQUE,base_revision INTEGER NOT NULL,saved_ms INTEGER NOT NULL,body TEXT NOT NULL);CREATE TRIGGER immutable_rules_update BEFORE UPDATE ON rule_versions BEGIN SELECT RAISE(ABORT,'immutable');END;CREATE TRIGGER immutable_rules_delete BEFORE DELETE ON rule_versions BEGIN SELECT RAISE(ABORT,'immutable');END;";
fn err(e:impl std::fmt::Display)->String{format!("指标规则资料读取或保存失败：{e}")}
impl Store{
 pub(crate) fn file_name(namespace:&str)->Result<String,String>{
  if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("指标规则范围无效".into())}
  Ok(format!("{:x}.sqlite3",Sha256::digest(format!("monitoring-rules-v1:{namespace}"))))
 }
 fn path(root:&Path,namespace:&str)->Result<PathBuf,String>{
  if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("指标规则范围无效".into())}
  if root.try_exists().map_err(err)?&&std::fs::symlink_metadata(root).map_err(err)?.file_type().is_symlink(){return Err("指标规则目录不能是符号链接".into())}
  let name=Self::file_name(namespace)?;
  let path=root.join(name);if path.try_exists().map_err(err)? {let m=std::fs::symlink_metadata(&path).map_err(err)?;if !m.is_file()||m.file_type().is_symlink()||m.len()>4*1024*1024{return Err("指标规则文件不可用".into())}}
  Ok(path)
 }
 fn check(cn:&Connection,owner:&str)->Result<(),String>{
  fn objects(cn:&Connection)->Result<Vec<(String,String,String)>,String>{let mut q=cn.prepare("SELECT type,name,sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' ORDER BY type,name").map_err(err)?;let result=q.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;Ok(result)}
  let reference=Connection::open_in_memory().map_err(err)?;reference.execute_batch(SCHEMA).map_err(err)?;
  if objects(cn)?!=objects(&reference)?{return Err("指标规则结构不符".into())}
  let stored:(i64,String)=cn.query_row("SELECT version,owner FROM rule_metadata WHERE singleton=1",[],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
  let count:u32=cn.query_row("SELECT count(*) FROM rule_metadata",[],|r|r.get(0)).map_err(err)?;
  if stored!=(1,owner.to_owned())||count!=1{return Err("指标规则来源范围不一致".into())}Ok(())
 }
 fn decode(row:&rusqlite::Row<'_>)->rusqlite::Result<Version>{
  let revision:u32=row.get(0)?;let id:String=row.get(1)?;let base:u32=row.get(2)?;let saved_ms:i64=row.get(3)?;let raw:String=row.get(4)?;
  let draft:Draft=serde_json::from_str(&raw).map_err(|e|rusqlite::Error::FromSqlConversionFailure(4,rusqlite::types::Type::Text,Box::new(e)))?;
  if draft.id!=id||draft.base_revision!=base||base.checked_add(1)!=Some(revision)||saved_ms<=0||validate(&draft).is_err(){return Err(rusqlite::Error::InvalidQuery)}
  Ok(Version{revision,saved_ms,draft})
 }
 pub(crate) fn all_versions(root:&Path,namespace:&str)->Result<Vec<Version>,String>{
  let path=Self::path(root,namespace)?;if !path.try_exists().map_err(err)?{return Ok(vec![])}
  let cn=Connection::open_with_flags(&path,OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
  Self::check(&cn,path.file_stem().and_then(|v|v.to_str()).ok_or("规则文件名无效")?)?;
  let integrity:String=cn.query_row("PRAGMA integrity_check",[],|r|r.get(0)).map_err(err)?;if integrity!="ok"{return Err("指标规则文件完整性检查失败".into())}
  let mut q=cn.prepare("SELECT revision,id,base_revision,saved_ms,body FROM rule_versions ORDER BY revision LIMIT 1001").map_err(err)?;
  let rows=q.query_map([],Self::decode).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
  if rows.len()>1000||rows.iter().enumerate().any(|(i,v)|v.revision as usize!=i+1){return Err("指标规则版本链不完整".into())}Ok(rows)
 }
 pub fn history(root:&Path,namespace:&str)->Result<Vec<Version>,String>{let mut rows=Self::all_versions(root,namespace)?;rows.reverse();rows.truncate(50);Ok(rows)}
 pub(crate) fn snapshot(root:&Path,namespace:&str,destination:&Path)->Result<bool,String>{
  let source=Self::path(root,namespace)?;if !source.try_exists().map_err(err)?{return Ok(false)}
  let before=Self::all_versions(root,namespace)?;let target=destination.join(Self::file_name(namespace)?);
  if target.try_exists().map_err(err)?{return Err("规则快照目标已存在，未覆盖".into())}
  let cn=Connection::open_with_flags(&source,OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
  cn.execute("VACUUM INTO ?1",[target.to_str().ok_or("规则快照路径无效")?]).map_err(err)?;drop(cn);
  if Self::all_versions(destination,namespace)?!=before||Self::all_versions(root,namespace)?!=before{return Err("规则来源在快照期间变化，未发布备份".into())}Ok(true)
 }
 pub fn lookup(root:&Path,namespace:&str,id:&str)->Result<Option<Version>,String>{
  if id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()){return Err("规则编号无效".into())}
  let path=Self::path(root,namespace)?;if !path.try_exists().map_err(err)?{return Ok(None)}
  let cn=Connection::open_with_flags(&path,OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
  Self::check(&cn,path.file_stem().and_then(|v|v.to_str()).ok_or("规则文件名无效")?)?;
  cn.query_row("SELECT revision,id,base_revision,saved_ms,body FROM rule_versions WHERE id=?1",[id],Self::decode).optional().map_err(err)
 }
 pub fn save(root:&Path,namespace:&str,draft:Draft,confirmed:bool,now:i64)->Result<Version,String>{
  validate(&draft)?;if !confirmed||now<=0{return Err("请核对并明确确认此规则版本".into())}
  let path=Self::path(root,namespace)?;if !path.try_exists().map_err(err)?&&draft.base_revision!=0{return Err("尚无规则版本，请先重读".into())}std::fs::create_dir_all(root).map_err(err)?;
  let owner=path.file_stem().and_then(|v|v.to_str()).ok_or("规则文件名无效")?.to_owned();
  let mut cn=Connection::open(path).map_err(err)?;cn.busy_timeout(std::time::Duration::from_secs(3)).map_err(err)?;
  let tx=cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
  let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='rule_versions' AND type='table')",[],|r|r.get(0)).map_err(err)?;
  if !exists{let count:u32=tx.query_row("SELECT count(*) FROM sqlite_schema",[],|r|r.get(0)).map_err(err)?;if count!=0{return Err("指标规则文件结构不符".into())}tx.execute_batch(SCHEMA).map_err(err)?;tx.execute("INSERT INTO rule_metadata VALUES(1,1,?1)",[&owner]).map_err(err)?;}
  Self::check(&tx,&owner)?;
  let old=tx.query_row("SELECT revision,id,base_revision,saved_ms,body FROM rule_versions WHERE id=?1",[&draft.id],Self::decode).optional().map_err(err)?;
  if let Some(old)=old{if old.draft!=draft{return Err("同一保存编号的规则内容已变化".into())}return Ok(old)}
  let latest:u32=tx.query_row("SELECT coalesce(max(revision),0) FROM rule_versions",[],|r|r.get(0)).map_err(err)?;
  if draft.base_revision!=latest{return Err("规则已有更新，请保留输入并重读后核对".into())}if latest>=1000{return Err("规则历史已达当前上限，请保留已有记录".into())}
  let version=Version{revision:latest+1,saved_ms:now,draft};
  tx.execute("INSERT INTO rule_versions VALUES(?1,?2,?3,?4,?5)",params![version.revision,version.draft.id,version.draft.base_revision,now,serde_json::to_string(&version.draft).map_err(err)?]).map_err(err)?;tx.commit().map_err(err)?;Ok(version)
 }
}
