//! Append-only supplements share the original ordinary Store and immutable cash-source owner.
use crate::ordinary_research::Store;
use nanfeng_core::{cash_quality::CashSnapshot,company_financials::*,research::bytes_hash};
use rusqlite::{params,Connection,TransactionBehavior};
use serde::Serialize;
pub const SCHEMA:&str=include_str!("ordinary_company_financials.sql");
const TABLE:&str="ordinary_financial_supplements";
const MAX_ROWS:usize=10000;
fn err(e:impl std::fmt::Display)->String{e.to_string()}
pub fn supplement_id(d:&FinancialSupplementDraft)->Result<String,String>{
 let mut body=serde_json::to_value(d).map_err(err)?;body.as_object_mut().ok_or("补充财报格式无效")?.remove("id");
 Ok(bytes_hash(&serde_json::to_vec(&serde_json::json!(["ordinary-financial-supplement-v1",body])).map_err(err)?)[..32].into())
}
fn objects(cn:&Connection)->Result<Vec<(String,String,Option<String>)>,String>{
 cn.prepare("SELECT type,name,sql FROM sqlite_schema WHERE tbl_name=?1 ORDER BY type,name").map_err(err)?.query_map([TABLE],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)
}
fn exists(cn:&Connection)->Result<bool,String>{
 let version:i64=cn.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
 let actual=objects(cn)?;
 if actual.is_empty(){return if (1..=5).contains(&version){Ok(false)}else{Err("补充财报版本与结构不一致".into())}}
 let reference=Connection::open_in_memory().map_err(err)?;reference.execute_batch(SCHEMA).map_err(err)?;
 if version!=6||actual!=objects(&reference)?{return Err("补充财报结构或不可变保护不一致".into())}Ok(true)
}
fn decode(cn:&Connection,parents:&[CashSnapshot])->Result<Vec<FinancialSupplement>,String>{
 if !exists(cn)?{return Ok(vec![])}
 let mut statement=cn.prepare("SELECT id,owner,catalog,entity,cash_snapshot_id,previous_id,recorded_ms,supplement_json,supplement_sha256 FROM ordinary_financial_supplements ORDER BY recorded_ms,id LIMIT 10001").map_err(err)?;
 let mut rows=statement.query([]).map_err(err)?;let mut result=vec![];
 while let Some(row)=rows.next().map_err(err)?{
  if result.len()>=MAX_ROWS{return Err("补充财报超过读取上限".into())}
  let raw:Vec<u8>=row.get(7).map_err(err)?;let sha:String=row.get(8).map_err(err)?;
  if raw.len()>16384||bytes_hash(&raw)!=sha{return Err("补充财报摘要不一致或超限".into())}
  let p:FinancialSupplement=serde_json::from_slice(&raw).map_err(err)?;let d=&p.draft;
  let parent=parents.iter().find(|v|v.id==d.cash_snapshot_id).ok_or("补充财报未绑定可核对的原财报快照")?;
  validate_supplement(&p,parent)?;
  let columns:(String,String,String,String,String,Option<String>,i64)=(row.get(0).map_err(err)?,row.get(1).map_err(err)?,row.get(2).map_err(err)?,row.get(3).map_err(err)?,row.get(4).map_err(err)?,row.get(5).map_err(err)?,row.get(6).map_err(err)?);
  if columns!=(d.id.clone(),d.scope.owner.clone(),d.scope.catalog.clone(),d.scope.entity.clone(),d.cash_snapshot_id.clone(),d.previous_id.clone(),p.recorded_ms)||d.id!=supplement_id(d)?{return Err("补充财报索引或确认标识不一致".into())}
  result.push(p);
 }
 validate_supplement_chain(&result)?;
 Ok(result)
}
#[derive(Clone,Debug,Serialize)]
pub struct FinancialCaptureReceipt {pub supplement:FinancialSupplement,pub inserted:bool}
impl Store{
 pub fn financial_supplements(&self)->Result<Vec<FinancialSupplement>,String>{
  Self::check_schema(&self.cn,false)?;decode(&self.cn,&self.cash_snapshots()?)
 }
 pub(crate) fn financial_supplements_from_cash(&self,cash:&Result<Vec<CashSnapshot>,String>)->Result<Vec<FinancialSupplement>,String>{
  Self::check_schema(&self.cn,false)?;decode(&self.cn,cash.as_ref().map_err(Clone::clone)?)
 }
 pub fn check_financial_supplement(&self,d:&FinancialSupplementDraft,now:i64)->Result<(),String>{
  if self.security.kind!="stock"||d.scope!=self.scope||d.id!=supplement_id(d)?{return Err("补充财报证券范围或确认标识不一致".into())}
  let parents=self.cash_snapshots()?;let parent=parents.iter().find(|p|p.id==d.cash_snapshot_id).ok_or("请先归档并核对同份财报快照")?;
  validate_supplement(&FinancialSupplement{draft:d.clone(),recorded_ms:now},parent)
 }
 pub fn capture_financial_supplement(&mut self,d:&FinancialSupplementDraft,authorized:bool,now:i64)->Result<FinancialCaptureReceipt,String>{
  if self.readonly||!authorized{return Err("需要明确确认补充财报，只读资料不能保存".into())}
  self.check_financial_supplement(d,now)?;let parents=self.cash_snapshots()?;
  let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
  let records=decode(&tx,&parents)?;
  if let Some(old)=records.iter().find(|p|p.draft.id==d.id){
   if old.draft!=*d||old.recorded_ms>now{return Err("补充财报标识冲突或系统时间回退".into())}
   return Ok(FinancialCaptureReceipt{supplement:old.clone(),inserted:false})
  }
  if records.len()>=MAX_ROWS{return Err("补充财报已达存储上限".into())}
  let same:Vec<_>=records.iter().filter(|p|p.draft.cash_snapshot_id==d.cash_snapshot_id).collect();
  let tip=same.iter().find(|p|!same.iter().any(|n|n.draft.previous_id.as_ref()==Some(&p.draft.id)));
  if tip.map(|p|&p.draft.id)!=d.previous_id.as_ref()||tip.is_some_and(|p|p.recorded_ms>now){return Err("补充财报已更新，请重新核对上一记录，原选择未覆盖".into())}
  if !exists(&tx)?{tx.execute_batch(SCHEMA).map_err(err)?;tx.pragma_update(None,"user_version",6).map_err(err)?;}
  let point=FinancialSupplement{draft:d.clone(),recorded_ms:now};let raw=serde_json::to_vec(&point).map_err(err)?;
  if raw.len()>16384{return Err("补充财报超过单条上限".into())}
  tx.execute("INSERT INTO ordinary_financial_supplements VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![d.id,d.scope.owner,d.scope.catalog,d.scope.entity,d.cash_snapshot_id,d.previous_id,now,raw,bytes_hash(&raw)]).map_err(err)?;
  let pages:i64=tx.pragma_query_value(None,"page_count",|r|r.get(0)).map_err(err)?;let size:i64=tx.pragma_query_value(None,"page_size",|r|r.get(0)).map_err(err)?;
  if pages.checked_mul(size).is_none_or(|v|v>16*1024*1024){return Err("普通研究资料达到16MiB上限".into())}tx.commit().map_err(err)?;
  Ok(FinancialCaptureReceipt{supplement:point,inserted:true})
 }
}
