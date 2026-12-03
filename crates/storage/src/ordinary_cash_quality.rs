//! Immutable public company financial snapshots, owned by the original ordinary research Store.
use crate::ordinary_research::Store;
use nanfeng_core::{cash_quality::*,decimal::DecimalValue as D,research::{bytes_hash,ResearchFact,ResearchScope}};
use rusqlite::{params,Connection,TransactionBehavior};
use serde::{Deserialize,Serialize};
pub const SCHEMA:&str=include_str!("ordinary_cash_quality.sql");
const TABLE:&str="ordinary_cash_snapshots";
const MAX_ROWS:usize=10000;
const MAX_BYTES:usize=16384;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureDraft{
 pub id:String,pub series:CashSeries,pub period:CashPeriod,pub amount_scale:UnitScale,pub share_scale:UnitScale,
 pub operating:Option<D>,pub cash_capex:Option<D>,pub diluted_shares:Option<D>,pub share_compensation:Option<D>,
 pub net_income:Option<D>,pub revenue:Option<D>,pub source_record:String,pub document_sha256:String,
 pub observed_ms:i64,pub published_ms:Option<i64>,pub quality:SourceQuality,
}
impl CaptureDraft{
 fn at(&self,recorded_ms:i64)->CashSnapshot{CashSnapshot{id:self.id.clone(),series:self.series.clone(),period:self.period.clone(),amount_scale:self.amount_scale,share_scale:self.share_scale,operating:self.operating,cash_capex:self.cash_capex,diluted_shares:self.diluted_shares,share_compensation:self.share_compensation,net_income:self.net_income,revenue:self.revenue,source_record:self.source_record.clone(),document_sha256:self.document_sha256.clone(),observed_ms:self.observed_ms,published_ms:self.published_ms,recorded_ms,quality:self.quality}}
}
#[derive(Clone,Debug,Serialize)]
pub struct CaptureReceipt{pub snapshot:CashSnapshot,pub inserted:bool}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
pub fn capture_draft_id(draft:&CaptureDraft)->Result<String,String>{
 let mut body=serde_json::to_value(draft).map_err(err)?;body.as_object_mut().ok_or("财报快照格式无效")?.remove("id");
 Ok(bytes_hash(&serde_json::to_vec(&serde_json::json!(["ordinary-cash-capture-v1",body])).map_err(err)?)[..32].into())
}
fn objects(cn:&Connection)->Result<Vec<(String,String,Option<String>)>,String>{
 cn.prepare("SELECT type,name,sql FROM sqlite_schema WHERE tbl_name=?1 ORDER BY type,name").map_err(err)?.query_map([TABLE],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)
}
fn table_state(cn:&Connection)->Result<bool,String>{
 let version:i64=cn.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
 let exists:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",[TABLE],|r|r.get(0)).map_err(err)?;
 if !exists{return if matches!(version,1..=4){Ok(false)}else{Err("财报快照版本与表不一致".into())}}
 let reference=Connection::open_in_memory().map_err(err)?;reference.execute_batch(SCHEMA).map_err(err)?;
 if !matches!(version,5|6)||objects(cn)?!=objects(&reference)?{return Err("财报快照结构或不可变保护不一致".into())}Ok(true)
}
fn decode(cn:&Connection,id:Option<&str>)->Result<Vec<CashSnapshot>,String>{
 let sql=if id.is_some(){"SELECT id,owner,catalog,entity,source_record,observed_ms,recorded_ms,snapshot_json,snapshot_sha256 FROM ordinary_cash_snapshots WHERE id=?1"}else{"SELECT id,owner,catalog,entity,source_record,observed_ms,recorded_ms,snapshot_json,snapshot_sha256 FROM ordinary_cash_snapshots ORDER BY observed_ms,recorded_ms,id LIMIT 10001"};
 let mut statement=cn.prepare(sql).map_err(err)?;let mut rows=if let Some(id)=id{statement.query([id])}else{statement.query([])}.map_err(err)?;let mut result=vec![];
 while let Some(row)=rows.next().map_err(err)?{
  if result.len()>=MAX_ROWS{return Err("财报快照超过读取上限".into())}
  let raw:Vec<u8>=row.get(7).map_err(err)?;let sha:String=row.get(8).map_err(err)?;
  if raw.len()>MAX_BYTES||bytes_hash(&raw)!=sha{return Err("财报快照摘要不一致或超限".into())}
  let p:CashSnapshot=serde_json::from_slice(&raw).map_err(err)?;validate_cash_snapshot(&p).map_err(err)?;
  let columns:(String,String,String,String,String,i64,i64)=(row.get(0).map_err(err)?,row.get(1).map_err(err)?,row.get(2).map_err(err)?,row.get(3).map_err(err)?,row.get(4).map_err(err)?,row.get(5).map_err(err)?,row.get(6).map_err(err)?);
  if columns!=(p.id.clone(),p.series.scope.owner.clone(),p.series.scope.catalog.clone(),p.series.scope.entity.clone(),p.source_record.clone(),p.observed_ms,p.recorded_ms){return Err("财报快照索引与原记录不一致".into())}
  result.push(p);
 }
 Ok(result)
}
fn source(facts:&[ResearchFact],point:&CashSnapshot,scope:&ResearchScope)->Result<(),String>{
 if &point.series.scope!=scope||!facts.iter().any(|fact|matches!(fact,ResearchFact::Original(o) if o.id==point.source_record&&o.scope==*scope&&o.document_sha256==point.document_sha256&&o.collected_ms<=point.recorded_ms)){return Err("财报快照未绑定同证券已归档原件或摘要不一致".into())}Ok(())
}
impl Store{
 pub fn check_cash_capture(&self,draft:&CaptureDraft,now:i64)->Result<(),String>{
  if self.security.kind!="stock"{return Err("基金不适用公司现金质量".into())}
  let point=draft.at(now);validate_cash_snapshot(&point).map_err(err)?;
  if draft.id!=capture_draft_id(draft)?{return Err("财报快照确认标识与内容不一致".into())}
  source(&self.facts()?,&point,&self.scope)
 }
 pub fn cash_snapshots(&self)->Result<Vec<CashSnapshot>,String>{
  self.cash_snapshots_with_facts(None)
 }
 pub(crate) fn cash_snapshots_with_facts(&self,snapshot:Option<&Result<Vec<nanfeng_core::research::ResearchFact>,String>>)->Result<Vec<CashSnapshot>,String>{
  Self::check_schema(&self.cn,false)?;if !table_state(&self.cn)?{return Ok(vec![])}
  let result=decode(&self.cn,None)?;let facts=self.read_facts(snapshot)?;
  for p in &result{if self.security.kind!="stock"{return Err("基金不适用公司现金质量".into())}source(&facts,p,&self.scope)?;}
  Ok(result)
 }
 pub fn capture_cash(&mut self,draft:&CaptureDraft,authorized:bool,now:i64)->Result<CaptureReceipt,String>{
  if self.readonly||!authorized{return Err("需要明确确认普通公司财报快照，只读来源不能保存".into())}
  self.check_cash_capture(draft,now)?;Self::check_schema(&self.cn,false)?;let point=draft.at(now);
  let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
  if !table_state(&tx)?{tx.execute_batch(SCHEMA).map_err(err)?;tx.pragma_update(None,"user_version",5).map_err(err)?;}
  if let Some(existing)=decode(&tx,Some(&point.id))?.into_iter().next(){
   if existing.recorded_ms>now||existing!=draft.at(existing.recorded_ms){return Err("财报快照标识冲突或系统时间回退，原内容保留".into())}
   return Ok(CaptureReceipt{snapshot:existing,inserted:false})
  }
  let count:i64=tx.query_row("SELECT count(*) FROM ordinary_cash_snapshots",[],|r|r.get(0)).map_err(err)?;
  if count>=MAX_ROWS as i64{return Err("财报快照已达存储上限".into())}
  let raw=serde_json::to_vec(&point).map_err(err)?;if raw.len()>MAX_BYTES{return Err("财报快照超过单条上限".into())}
  tx.execute("INSERT INTO ordinary_cash_snapshots VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![point.id,point.series.scope.owner,point.series.scope.catalog,point.series.scope.entity,point.source_record,point.observed_ms,point.recorded_ms,raw,bytes_hash(&raw)]).map_err(err)?;
  let pages:i64=tx.pragma_query_value(None,"page_count",|r|r.get(0)).map_err(err)?;let page_size:i64=tx.pragma_query_value(None,"page_size",|r|r.get(0)).map_err(err)?;
  if pages.checked_mul(page_size).is_none_or(|v|v>16*1024*1024){return Err("普通研究资料达到16MiB上限".into())}tx.commit().map_err(err)?;
  Ok(CaptureReceipt{snapshot:point,inserted:true})
 }
 pub fn cash_quality(&self,query:&CashQuery)->Result<CashOutcome,String>{
  if query.series.scope!=self.scope||self.security.kind!="stock"{return Err("现金质量查询证券范围或类型不一致".into())}
  calculate_cash_quality(&self.cash_snapshots()?,query).map_err(err)
 }
}
