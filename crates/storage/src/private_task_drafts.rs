//! Local encrypted UI checkpoints. They never execute a research or AI command.
use crate::{credentials::KeyRepository,identity_workspace::Profile,managed::ManagedVault,vault::Migration};
use serde::{Deserialize,Serialize};
use serde_json::Value;
use rusqlite::{params,OptionalExtension};
use std::collections::BTreeSet;
use std::{path::Path,sync::Arc};

const SCHEMA:&str="CREATE TABLE private_task_owner(owner TEXT PRIMARY KEY); CREATE TABLE private_task_drafts(scope TEXT PRIMARY KEY, revision INTEGER NOT NULL CHECK(revision>0), snapshot TEXT);";
const ECONOMIC_SCHEMA:&str="CREATE TABLE private_economic_pending(owner TEXT PRIMARY KEY,revision INTEGER NOT NULL CHECK(revision>0),pending TEXT);";
#[path="private_valuation_drafts.rs"]
mod valuation;
pub use valuation::{ValuationScope,ValuationSnapshot,ValuationReceipt};
#[path="private_question_drafts.rs"]
mod question;
pub use question::{QuestionScope,QuestionSnapshot,QuestionInput,QuestionReceipt};
pub struct TaskDrafts<K:KeyRepository>{vault:ManagedVault<K>,owner:String}
impl<K:KeyRepository> TaskDrafts<K>{
 pub fn open(parent:&Path,keys:Arc<K>,profile:&Profile)->Result<Self,String>{
  profile.validate()?;let root=parent.join(profile.key()).join("task-drafts-v1");
  let created=!root.try_exists().map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  let mut vault=if created{ManagedVault::create(&root,keys)}else{ManagedVault::open(&root,keys)}.map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  if !valid_id(&profile.user_id){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
  // Owner binding and first schema commit are atomic. The interpolated value
  // is constrained above to exactly 32 lowercase hexadecimal characters.
  let schema=format!("{SCHEMA} INSERT INTO private_task_owner(owner) VALUES('{}');",profile.user_id);
  vault.database().migrate(&[Migration{version:1,name:"encrypted private task checkpoints",sql:&schema},Migration{version:2,name:"typed economic pending checkpoint",sql:ECONOMIC_SCHEMA},Migration{version:3,name:"typed valuation pending checkpoint",sql:valuation::SCHEMA},Migration{version:4,name:"typed question recovery checkpoint",sql:question::SCHEMA}]).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  let owners:Vec<String>=vault.database().read(|cn|cn.prepare("SELECT owner FROM private_task_owner")?.query_map([],|r|r.get(0))?.collect()).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  if owners!=vec![profile.user_id.clone()]{return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
  Ok(Self{vault,owner:profile.user_id.clone()})
 }
 pub fn request(&mut self,request:Request)->Result<Receipt,String>{action(self,request)}
 pub fn request_economic(&mut self,request:Request)->Result<EconomicPendingReceipt,String>{
  let save=match request{Request::ReadEconomicPending=>None,Request::SaveEconomicPending{expected_revision,pending}=>Some((expected_revision,pending)),_=>return Err("PRIVATE_DRAFT_PURPOSE_MISMATCH".into())};
  if let Some((expected,pending))=save{
   if expected>=9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}
   let raw=pending.as_ref().map(|p|checked_economic(&self.owner,p)).transpose()?;
   let changed=self.vault.database().write(|tx|Ok(if expected==0{tx.execute("INSERT INTO private_economic_pending(owner,revision,pending) VALUES(?1,1,?2) ON CONFLICT(owner) DO NOTHING",params![self.owner,raw])?}else{tx.execute("UPDATE private_economic_pending SET revision=revision+1,pending=?1 WHERE owner=?2 AND revision=?3",params![raw,self.owner,expected as i64])?})).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
   if changed!=1{return Err("PRIVATE_DRAFT_CONFLICT".into())}
  }
  let row:Option<(i64,Option<String>)>=self.vault.database().read(|cn|cn.query_row("SELECT revision,pending FROM private_economic_pending WHERE owner=?1",params![self.owner],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  let (revision,pending)=match row{None=>(0,None),Some((revision,raw))=>{let revision=u64::try_from(revision).map_err(|_|"PRIVATE_DRAFT_REVISION_INVALID")?;if revision==0||revision>9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID")?}let pending:Option<Value>=raw.map(|s|serde_json::from_str(&s)).transpose().map_err(|_|"PRIVATE_DRAFT_PENDING_INVALID")?;if let Some(p)=&pending{checked_economic(&self.owner,p)?;}(revision,pending)}};
  Ok(EconomicPendingReceipt{owner:self.owner.clone(),revision,pending})
 }
 pub fn draft_refs(&mut self)->Result<Vec<DraftRef>,String>{
  let rows:Vec<(String,i64,String)>=self.vault.database().read(|cn|cn.prepare("SELECT scope,revision,snapshot FROM private_task_drafts WHERE snapshot IS NOT NULL ORDER BY scope LIMIT 65")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?.collect()).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  if rows.len()>64{return Err("PRIVATE_DRAFT_INDEX_TOO_LARGE".into())}
  rows.into_iter().map(|(key,revision,raw)|{
   let scope:Scope=serde_json::from_str(&key).map_err(|_|"PRIVATE_DRAFT_INVALID")?;
   if checked_scope(&scope,&self.owner)?!=key{return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
   let snapshot:Snapshot=serde_json::from_str(&raw).map_err(|_|"PRIVATE_DRAFT_INVALID")?;checked_snapshot(&scope,&snapshot)?;
   let revision=u64::try_from(revision).map_err(|_|"PRIVATE_DRAFT_INVALID")?;
   if revision==0||revision>9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}
   Ok(DraftRef{scope,revision,title:snapshot.input["title"].as_str().ok_or("PRIVATE_DRAFT_INVALID")?.into(),pending:snapshot.pending_fact.is_some()})
  }).collect()
 }
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct DraftRef{pub scope:Scope,pub revision:u64,pub title:String,pub pending:bool}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Scope {pub owner:String,pub catalog:String,pub entity:String,pub thesis_id:String,pub branch:String}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {pub version:u32,pub input:Value,pub pending_fact:Option<Value>}
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Request {ReadQuestion{scope:QuestionScope},SaveQuestion{scope:QuestionScope,expected_revision:u64,snapshot:Option<QuestionSnapshot>},Read{scope:Scope},Save{scope:Scope,expected_revision:u64,snapshot:Option<Snapshot>},ReadValuation{scope:ValuationScope},SaveValuation{scope:ValuationScope,expected_revision:u64,snapshot:Option<ValuationSnapshot>},ReadEconomicPending,SaveEconomicPending{expected_revision:u64,pending:Option<Value>}}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomicPendingReceipt{pub owner:String,pub revision:u64,pub pending:Option<Value>}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct EconomicPending{owner:String,source:String,preview:crate::broker_economic_events::Preview}
fn checked_economic(owner:&str,pending:&Value)->Result<String,String>{
 let typed:EconomicPending=serde_json::from_value(pending.clone()).map_err(|_|"PRIVATE_DRAFT_PENDING_INVALID")?;
 let hash=|s:&str|s.len()==64&&s.bytes().all(|c|c.is_ascii_hexdigit()&&!c.is_ascii_uppercase());
 if typed.owner!=owner||!valid_id(&typed.preview.token)||!hash(&typed.source)||!matches!(typed.preview.provenance.kind,crate::broker_economic_events::Kind::Fee|crate::broker_economic_events::Kind::PaymentInLieu|crate::broker_economic_events::Kind::Interest|crate::broker_economic_events::Kind::CapitalFlow|crate::broker_economic_events::Kind::Transfer)||!hash(&typed.preview.provenance.raw_id)||!hash(&typed.preview.provenance.raw_sha256)||!valid_id(&typed.preview.provenance.mapping.account){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
 if matches!(typed.preview.provenance.kind,crate::broker_economic_events::Kind::CapitalFlow|crate::broker_economic_events::Kind::Transfer){let p=&typed.preview.provenance;let expected=if p.kind==crate::broker_economic_events::Kind::CapitalFlow{"Deposits/Withdrawals"}else{"Internal Transfers"};if p.record.source_type!=expected||!matches!(p.mapping.boundary,nanfeng_core::cash_analysis::FlowKind::Internal|nanfeng_core::cash_analysis::FlowKind::External){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}}
 if typed.preview.provenance.kind==crate::broker_economic_events::Kind::Interest{let p=&typed.preview.provenance;if !matches!(p.record.source_type.as_str(),"Broker Interest Paid"|"Broker Interest Received"|"Bond Interest Paid"|"Bond Interest Received")||p.mapping.boundary!=nanfeng_core::cash_analysis::FlowKind::Internal{return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}}
 if typed.preview.provenance.kind==crate::broker_economic_events::Kind::PaymentInLieu{let p=&typed.preview.provenance;if p.record.source_type!="Payment In Lieu Of Dividends"||p.mapping.boundary!=nanfeng_core::cash_analysis::FlowKind::Internal||p.record.conid.is_none()||!p.mapping.security.as_ref().is_some_and(|s|p.record.symbol.as_deref()==Some(s.symbol.as_str())&&p.record.money.currency==s.currency){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}}
 if let Some(proof)=&typed.preview.order_review{if proof.owner!=owner||proof.provenance!=typed.preview.provenance{return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}}
 if serde_json::to_value(&typed).map_err(|_|"PRIVATE_DRAFT_PENDING_INVALID")?!=*pending{return Err("PRIVATE_DRAFT_PENDING_INVALID".into())}
 let raw=serde_json::to_string(&typed).map_err(|_|"PRIVATE_DRAFT_PENDING_INVALID")?;if raw.len()>262144{return Err("PRIVATE_DRAFT_TOO_LARGE".into())}Ok(raw)
}
#[derive(Debug,Serialize,Deserialize,PartialEq)]
pub struct Receipt {pub scope:Scope,pub revision:u64,pub snapshot:Option<Snapshot>}
fn valid_id(s:&str)->bool{s.len()==32&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn checked_scope(scope:&Scope,owner:&str)->Result<String,String>{
 if scope.owner!=owner||![&scope.owner,&scope.catalog,&scope.entity,&scope.thesis_id].into_iter().all(|s|valid_id(s))
  ||scope.branch.trim()!=scope.branch||scope.branch.is_empty()||scope.branch.len()>64||scope.branch.contains('\0'){return Err("PRIVATE_DRAFT_SCOPE_MISMATCH".into())}
 serde_json::to_string(scope).map_err(|_|"PRIVATE_DRAFT_INVALID".into())
}
fn checked_snapshot(scope:&Scope,snapshot:&Snapshot)->Result<String,String>{
 if snapshot.version!=1{return Err("PRIVATE_DRAFT_VERSION_UNSUPPORTED".into())}
 let input=snapshot.input.as_object().ok_or("PRIVATE_DRAFT_INVALID")?;
 let fields=["title","body","timeHorizon","valueDrivers","assumptions","risks","invalidationConditions","catalysts","monitoringMetrics"];
 if input.len()!=fields.len()+1||fields.iter().any(|k|!input.get(*k).is_some_and(|v|v.as_str().is_some_and(|s|s.len()<=32768&&!s.contains('\0')))){return Err("PRIVATE_DRAFT_INVALID".into())}
 let links=input.get("links").and_then(Value::as_array).ok_or("PRIVATE_DRAFT_INVALID")?;let mut ids=BTreeSet::new();
 if links.len()>256||links.iter().any(|v|v.as_object().is_none_or(|o|o.len()!=2)||!v.get("id").and_then(Value::as_str).is_some_and(|id|valid_id(id)&&ids.insert(id))||!v.get("stance").and_then(Value::as_str).is_some_and(|s|["support","counter","neutral"].contains(&s))){return Err("PRIVATE_DRAFT_INVALID".into())}
 if let Some(pending)=&snapshot.pending_fact {
  let typed=serde_json::from_value::<nanfeng_core::research::ResearchFact>(pending.clone()).map_err(|_|"PRIVATE_DRAFT_PENDING_INVALID")?;
  if serde_json::to_value(typed).map_err(|_|"PRIVATE_DRAFT_PENDING_INVALID")?!=*pending{return Err("PRIVATE_DRAFT_PENDING_INVALID".into())}
  let fact=pending.get("fact").ok_or("PRIVATE_DRAFT_PENDING_INVALID")?;
  if pending.get("kind").and_then(Value::as_str)!=Some("candidate")||fact.get("scope")!=Some(&serde_json::json!({"owner":scope.owner,"catalog":scope.catalog,"entity":scope.entity}))||fact.get("thesis_id").and_then(Value::as_str)!=Some(&scope.thesis_id)||fact.get("branch").and_then(Value::as_str)!=Some(&scope.branch){return Err("PRIVATE_DRAFT_PENDING_INVALID".into())}
 }
 let raw=serde_json::to_string(snapshot).map_err(|_|"PRIVATE_DRAFT_INVALID")?;
 if raw.len()>262144{return Err("PRIVATE_DRAFT_TOO_LARGE".into())}Ok(raw)
}
fn action<K:KeyRepository>(workspace:&mut TaskDrafts<K>,request:Request)->Result<Receipt,String>{
 let owner=workspace.owner.clone();
 let(scope,save)=match request{Request::Read{scope}=>(scope,None),Request::Save{scope,expected_revision,snapshot}=>(scope,Some((expected_revision,snapshot))),_=>return Err("PRIVATE_DRAFT_PURPOSE_MISMATCH".into())};
 let key=checked_scope(&scope,&owner)?;
 let db=workspace.vault.database();
 if let Some((expected,snapshot))=save {
  if expected>=9_007_199_254_740_991{return Err("PRIVATE_DRAFT_REVISION_INVALID".into())}
  let raw=snapshot.as_ref().map(|s|checked_snapshot(&scope,s)).transpose()?;
  let changed=db.write(|tx|{
   let count=if expected==0{tx.execute("INSERT INTO private_task_drafts(scope,revision,snapshot) VALUES(?1,1,?2) ON CONFLICT(scope) DO NOTHING",params![key,raw])?}
   else{tx.execute("UPDATE private_task_drafts SET revision=revision+1,snapshot=?1 WHERE scope=?2 AND revision=?3",params![raw,key,expected as i64])?};Ok(count)
  }).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
  if changed!=1{return Err("PRIVATE_DRAFT_CONFLICT".into())}
 }
 let row:Option<(i64,Option<String>)>=db.read(|cn|cn.query_row("SELECT revision,snapshot FROM private_task_drafts WHERE scope=?1",params![key],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(|_|"PRIVATE_DRAFT_STORAGE_FAILED")?;
 let (revision,snapshot)=match row{None=>(0,None),Some((revision,raw))=>{
  let revision=u64::try_from(revision).map_err(|_|"PRIVATE_DRAFT_INVALID")?;
  if revision>9_007_199_254_740_991{return Err("PRIVATE_DRAFT_INVALID".into())}
  let snapshot:Option<Snapshot>=raw.map(|raw|serde_json::from_str(&raw)).transpose().map_err(|_|"PRIVATE_DRAFT_INVALID")?;
  if let Some(s)=&snapshot{checked_snapshot(&scope,s)?;}(revision,snapshot)
 }};
 Ok(Receipt{scope,revision,snapshot})
}
