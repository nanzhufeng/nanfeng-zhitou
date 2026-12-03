//! Plain ordinary-data snapshots. This module never opens identity/asset vaults or credentials.
use serde::{Deserialize,Serialize};
use std::{path::{Path,PathBuf},collections::{BTreeMap,BTreeSet},io::{Read,Write}};
use crate::ordinary_research::{Store,Security};
use nanfeng_core::research::bytes_hash;
use rusqlite::Connection;
const MAX_PACKAGE:usize=64*1024*1024;
const MAX_DATABASE:usize=16*1024*1024;
const MAX_RECEIPT:usize=1024*1024;
fn err(e:impl std::fmt::Display)->String{e.to_string()}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct WatchEntry {pub id:String,pub symbol:String,pub name:String,pub venue:String,pub currency:String,pub kind:String,pub changed_ms:i64}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Watchlist {pub version:u32,pub revision:u64,pub entries:Vec<WatchEntry>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,Default)]
#[serde(deny_unknown_fields)]
pub struct Summary {pub securities:usize,pub watchlist_entries:usize,pub research_facts:usize,pub questions:usize,pub valuation_facts:usize,pub decisions:usize,pub watch_facts:usize,pub handling:usize,pub table_rows:BTreeMap<String,u64>,
 #[serde(default,skip_serializing_if="not_included")] pub market_included:bool,
 #[serde(default,skip_serializing_if="zero")] pub market_insights:usize,
 #[serde(default,skip_serializing_if="zero")] pub market_reviews:usize,
 #[serde(default,skip_serializing_if="zero")] pub market_original_links:usize,
 #[serde(default,skip_serializing_if="not_included")] pub monitoring_included:bool,
 #[serde(default,skip_serializing_if="zero")] pub monitoring_versions:usize}
fn not_included(value:&bool)->bool{!*value}
fn zero(value:&usize)->bool{*value==0}
#[derive(Clone,Debug,Serialize)]
pub struct Export {pub id:String,pub namespace:String,pub bytes:u64,pub sha256:String,pub package_path:String,pub summary:Summary}
impl WatchEntry {fn security(&self)->Security{Security{id:self.id.clone(),symbol:self.symbol.clone(),name:self.name.clone(),venue:self.venue.clone(),currency:self.currency.clone(),kind:self.kind.clone()}}}
impl Watchlist {
 pub fn validate(&self)->Result<(),String>{
  if self.version!=1||self.revision>9_007_199_254_740_991||self.entries.len()>500{return Err("普通自选版本、修订或数量无法核实".into())}
  let mut ids=BTreeSet::new();for e in &self.entries{e.security().validate()?;if e.changed_ms<=0||e.changed_ms>9_007_199_254_740_991||!ids.insert(&e.id){return Err("普通自选时间或证券重复".into())}}Ok(())
 }
}
#[derive(Clone,Serialize,Deserialize)] #[serde(deny_unknown_fields)]
struct Snapshot {security:Security,raw:Vec<u8>,sha256:String,schema_sha256:String}
#[derive(Clone,Serialize,Deserialize)] #[serde(deny_unknown_fields)]
struct Body {version:u32,id:String,namespace:String,created_ms:i64,watchlist:Watchlist,snapshots:Vec<Snapshot>,#[serde(default,skip_serializing_if="Option::is_none")] market:Option<MarketSnapshot>,#[serde(default,skip_serializing_if="Option::is_none")] monitoring:Option<MarketSnapshot>}
#[derive(Clone,Serialize,Deserialize)] #[serde(deny_unknown_fields)]
struct MarketSnapshot {raw:Vec<u8>,sha256:String,schema_sha256:String}
#[derive(Serialize,Deserialize)] #[serde(deny_unknown_fields)]
struct Envelope {body:Body,sha256:String}
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
struct Schema {kind:String,name:String,table:String,sql:Option<String>}
fn schema(cn:&Connection)->Result<Vec<Schema>,String>{
 cn.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name").map_err(err)?.query_map([],|r|Ok(Schema{kind:r.get(0)?,name:r.get(1)?,table:r.get(2)?,sql:r.get(3)?})).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)
}
fn template()->Result<Vec<Schema>,String>{schema(&Store::schema_reference()?)}
fn without_tables(full:&[Schema],tables:&[&str])->Vec<Schema>{full.iter().filter(|v|!tables.contains(&v.table.as_str())).cloned().collect()}
fn compatible_research_schema(actual:&[Schema],full:&[Schema],version:u32)->bool{
 let attribution:Vec<_>=actual.iter().filter(|v|v.table=="ordinary_attribution_snapshots").collect();
 if !attribution.is_empty()&&(version<7||attribution!=full.iter().filter(|v|v.table=="ordinary_attribution_snapshots").collect::<Vec<_>>()){return false}
 let actual=without_tables(actual,&["ordinary_attribution_snapshots"]);
 let full=without_tables(full,&["ordinary_attribution_snapshots"]);
 let actual=actual.as_slice();let full=full.as_slice();

 let revisions:Vec<_>=actual.iter().filter(|v|v.table=="research_question_revisions").collect();
 if !revisions.is_empty()&&revisions!=full.iter().filter(|v|v.table=="research_question_revisions").collect::<Vec<_>>(){return false}
 let actual=without_tables(actual,&["research_question_revisions"]);let full=without_tables(full,&["research_question_revisions"]);let actual=actual.as_slice();let full=full.as_slice();
 let ai:Vec<_>=actual.iter().filter(|v|v.table=="ai_workflow_facts").collect();
 if !ai.is_empty()&&ai!=full.iter().filter(|v|v.table=="ai_workflow_facts").collect::<Vec<_>>(){return false}
 // AI facts are optional: reads never add the table to older sources.
 let actual=without_tables(actual,&["ai_workflow_facts"]);let full=without_tables(full,&["ai_workflow_facts"]);let actual=actual.as_slice();let full=full.as_slice();
 let financial:Vec<_>=actual.iter().filter(|v|v.table=="ordinary_financial_supplements").collect();
 if !financial.is_empty()&&(version<6||financial!=full.iter().filter(|v|v.table=="ordinary_financial_supplements").collect::<Vec<_>>()){return false}
 let actual=without_tables(actual,&["ordinary_financial_supplements"]);let full=without_tables(full,&["ordinary_financial_supplements"]);let actual=actual.as_slice();let full=full.as_slice();
 let before_cash=without_tables(full,&["ordinary_cash_snapshots"]);
 let prior=without_tables(&before_cash,&["ordinary_estimate_snapshots"]);
 let legacy=without_tables(&prior,&["investment_reviews"]);
 actual==prior||actual==legacy||version>=4&&actual==before_cash
  ||matches!(version,5|6|7)&&(actual==full||actual==without_tables(full,&["ordinary_estimate_snapshots"]))
}
fn audit(s:&mut Store,now:i64)->Result<Summary,String>{
 let integrity:String=s.cn.query_row("PRAGMA integrity_check",[],|r|r.get(0)).map_err(err)?;if integrity!="ok"{return Err("普通资料数据库完整性检查失败".into())}
 if s.cn.prepare("PRAGMA foreign_key_check").map_err(err)?.query([]).map_err(err)?.next().map_err(err)?.is_some(){return Err("普通资料外键来源损坏".into())}
 let research=s.facts()?;
 let questions=crate::research::questions::list_with_book(&s.cn,&s.scope,&s.book).map_err(err)?;
 let selected=crate::identity_valuation::Selection{catalog:s.scope.catalog.clone(),entity:s.scope.entity.clone()};
 s.valuation_view(&selected,now)?;
 let valuation=crate::valuation::validated_facts_with_book(&s.cn,&s.scope,&s.book).map_err(err)?;
 for v in &valuation{if let nanfeng_core::valuation::ValuationFact::Observation(o)=v{s.ordinary_observation_scope(o,now)?;}}
 let watch=s.ordinary_watch_view()?;let decisions=s.ordinary_decision_history()?;
 // Public review archives are audited by their canonical owner too; a row count is not proof.
 s.ordinary_review_history()?;
 s.ordinary_ai_view()?;
 s.estimate_snapshots()?;
 s.attribution_snapshots()?;
 s.cash_snapshots()?;
  s.financial_supplements()?;
 let mut table_rows=BTreeMap::new();for item in schema(&s.cn)?.iter().filter(|v|v.kind=="table"){
  let n:i64=s.cn.query_row(&format!("SELECT count(*) FROM \"{}\"",item.name.replace('"',"\"\"")),[],|r|r.get(0)).map_err(err)?;table_rows.insert(item.name.clone(),u64::try_from(n).map_err(|_|"普通资料计数无效")?);
 }
 if table_rows.get("investment_execution_links").copied().unwrap_or(0)!=0{return Err("普通包不得包含私人金融执行关联".into())}
 Ok(Summary{securities:1,watchlist_entries:0,research_facts:research.len(),questions:questions.len(),valuation_facts:valuation.len(),decisions:decisions.len(),watch_facts:watch.facts.len(),handling:watch.handling.len(),table_rows,..Default::default()})
}
fn add(total:&mut Summary,value:Summary){total.securities+=value.securities;total.research_facts+=value.research_facts;total.questions+=value.questions;total.valuation_facts+=value.valuation_facts;total.decisions+=value.decisions;total.watch_facts+=value.watch_facts;total.handling+=value.handling;for(k,v)in value.table_rows{*total.table_rows.entry(k).or_default()+=v;}}
fn regular(path:&Path)->Result<(),String>{if !std::fs::symlink_metadata(path).map_err(err)?.file_type().is_file(){return Err("普通包来源不是普通文件".into())}Ok(())}
fn bounded_read(path:&Path,limit:usize)->Result<Vec<u8>,String>{
 regular(path)?;let file=std::fs::File::open(path).map_err(err)?;let expected=file.metadata().map_err(err)?.len();if expected>limit as u64{return Err("普通文件超过读取上限，未加载内容".into())}
 let mut raw=Vec::new();file.take(limit as u64+1).read_to_end(&mut raw).map_err(err)?;if raw.len()>limit||raw.len() as u64!=expected{return Err("普通文件超限或读取期间长度变化".into())}Ok(raw)
}
fn package_path(parent:&Path,namespace:&str,id:&str)->Result<PathBuf,String>{if !nanfeng_core::identity::valid_id(id){return Err("普通备份标识无效".into())}Ok(parent.join(Store::owner_key(namespace)?).join(format!("{id}.nfzpublic")))}
fn parse(raw:&[u8],namespace:&str)->Result<Body,String>{
 if raw.is_empty()||raw.len()>MAX_PACKAGE{return Err("普通包超过64MiB或为空".into())}
 Store::owner_key(namespace)?;let packet:Envelope=serde_json::from_slice(raw).map_err(|_|"普通包格式无效")?;
 if !matches!((packet.body.version,packet.body.market.is_some(),packet.body.monitoring.is_some()),(1,false,false)|(2,true,false)|(3,true,true)|(4|5|6|7,false,false)|(4|5|6|7,true,false)|(4|5|6|7,true,true))||packet.body.namespace!=namespace||!nanfeng_core::identity::valid_id(&packet.body.id)||packet.body.created_ms<=0||packet.body.snapshots.len()>500{return Err("普通包版本、范围或标识不符".into())}
 if bytes_hash(&serde_json::to_vec(&packet.body).map_err(err)?)!=packet.sha256{return Err("普通包内容摘要不一致".into())}
 packet.body.watchlist.validate()?;let mut ids=BTreeSet::new();let mut size=0;
 for s in &packet.body.snapshots{s.security.validate()?;size+=s.raw.len();if s.raw.is_empty()||s.raw.len()>MAX_DATABASE||size>MAX_PACKAGE||!ids.insert(&s.security.id)||bytes_hash(&s.raw)!=s.sha256{return Err("普通包数据库重复、过大或字节摘要不符".into())}}
 for s in [&packet.body.market,&packet.body.monitoring].into_iter().flatten(){size+=s.raw.len();if s.raw.len()>MAX_DATABASE||size>MAX_PACKAGE||bytes_hash(&s.raw)!=s.sha256||s.raw.is_empty()&&s.schema_sha256!=bytes_hash(&[]){return Err("普通资料快照超限或摘要不一致".into())}}

 Ok(packet.body)
}
fn staged_summary(dir:&Path,body:&Body,now:i64)->Result<Summary,String>{
 let mut total=Summary{watchlist_entries:body.watchlist.entries.len(),..Default::default()};
 for snapshot in &body.snapshots{
  let file=dir.join(Store::file_name(&body.namespace,&snapshot.security)?);regular(&file)?;
  let expected=template()?;let bare=Connection::open_with_flags(&file,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
  let actual=schema(&bare)?;
  // Preserve v1 archives produced before the canonical public-review adapter;
  // allow only that exact prior template, never arbitrary missing/extra objects.
  if !compatible_research_schema(&actual,&expected,body.version)||bytes_hash(&serde_json::to_vec(&actual).map_err(err)?)!=snapshot.schema_sha256{return Err("普通恢复结构与原领域版本不一致，未查询外部内容".into())}drop(bare);
  let mut store=Store::open_readonly(dir,&body.namespace,&snapshot.security)?;
  add(&mut total,audit(&mut store,now)?);
 }
 if let Some(snapshot)=&body.market{
  total.market_included=true;
  let path=dir.join(format!("{}.sqlite3",Store::owner_key(&body.namespace)?));
  if snapshot.raw.is_empty(){if path.try_exists().map_err(err)?{return Err("普通观察空范围与恢复文件不一致".into())}}
  else{
   if bounded_read(&path,MAX_DATABASE)?!=snapshot.raw{return Err("普通观察恢复字节与原包不一致".into())}
   let rows=crate::ordinary_market::Store::read_linked(dir,dir,&body.namespace)?;
   total.market_insights=rows.insights.len();total.market_reviews=rows.reviews.len();total.market_original_links=rows.original_links.len();
   let cn=Connection::open_with_flags(path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
   let actual=schema(&cn)?;if bytes_hash(&serde_json::to_vec(&actual).map_err(err)?)!=snapshot.schema_sha256{return Err("普通观察恢复结构与原快照不一致".into())}
   for item in actual.iter().filter(|item|item.kind=="table") {let n:i64=cn.query_row(&format!("SELECT count(*) FROM \"{}\"",item.name.replace('"',"\"\"")),[],|r|r.get(0)).map_err(err)?;total.table_rows.insert(format!("market.{}",item.name),u64::try_from(n).map_err(err)?);}
  }
 }
 if let Some(snapshot)=&body.monitoring{
  total.monitoring_included=true;
  let path=dir.join(crate::monitoring_rules::Store::file_name(&body.namespace)?);
  if snapshot.raw.is_empty(){if path.try_exists().map_err(err)?{return Err("指标规则空范围与恢复文件不一致".into())}}
  else{
   if bounded_read(&path,MAX_DATABASE)?!=snapshot.raw{return Err("指标规则恢复字节与原包不一致".into())}
   total.monitoring_versions=crate::monitoring_rules::Store::all_versions(dir,&body.namespace)?.len();
   let cn=Connection::open_with_flags(path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
   let actual=schema(&cn)?;if bytes_hash(&serde_json::to_vec(&actual).map_err(err)?)!=snapshot.schema_sha256{return Err("指标规则恢复结构与原快照不一致".into())}
   total.table_rows.insert("monitoring.rule_versions".into(),total.monitoring_versions as u64);total.table_rows.insert("monitoring.rule_metadata".into(),1);
  }
 }
 Ok(total)
}
pub fn export_with_monitoring(root:&Path,market:&Path,monitoring:&Path,namespace:&str,watchlist:&Watchlist,packages:&Path,id:&str,now:i64)->Result<Export,String>{export_inner(root,Some(market),Some(monitoring),namespace,watchlist,packages,id,now)}
pub fn export_with_market(root:&Path,market:&Path,namespace:&str,watchlist:&Watchlist,packages:&Path,id:&str,now:i64)->Result<Export,String>{
 export_inner(root,Some(market),None,namespace,watchlist,packages,id,now)
}
pub fn export(root:&Path,namespace:&str,watchlist:&Watchlist,packages:&Path,id:&str,now:i64)->Result<Export,String>{
 export_inner(root,None,None,namespace,watchlist,packages,id,now)
}
fn export_inner(root:&Path,market:Option<&Path>,monitoring:Option<&Path>,namespace:&str,watchlist:&Watchlist,packages:&Path,id:&str,now:i64)->Result<Export,String>{
 watchlist.validate()?;if now<=0{return Err("普通备份时间无效".into())}let destination=package_path(packages,namespace,id)?;
 if destination.try_exists().map_err(err)?{return Err("已有普通备份，先读取原回执；不重复创建或覆盖".into())}
 std::fs::create_dir_all(packages).map_err(err)?;let stage=tempfile::Builder::new().prefix("ordinary-export-").tempdir_in(packages).map_err(err)?;
 let securities=Store::securities_readonly(root,namespace)?;let mut snapshots=Vec::new();let mut size=0;let mut estimates_included=false;let mut cash_included=false;let mut financial_included=false;let mut attribution_included=false;let mut total=Summary{watchlist_entries:watchlist.entries.len(),..Default::default()};
 for security in securities{
  let source=Store::open_readonly(root,namespace,&security)?;let expected=template()?;
  let pages:i64=source.cn.pragma_query_value(None,"page_count",|r|r.get(0)).map_err(err)?;let page_size:i64=source.cn.pragma_query_value(None,"page_size",|r|r.get(0)).map_err(err)?;
  if pages.checked_mul(page_size).filter(|v|*v>=0&&*v<=MAX_DATABASE as i64).is_none(){return Err("普通来源数据库超过16MiB快照上限".into())}
  if schema(&source.cn)?.iter().any(|s|!expected.contains(s)){return Err("普通来源含非公开领域结构，不导出身份或凭据".into())}
  let target=stage.path().join(Store::file_name(namespace,&security)?);
  source.cn.execute("VACUUM main INTO ?1",[target.to_string_lossy().as_ref()]).map_err(err)?;drop(source);
  // Initialize only the independent snapshot. Pure reads never create missing
  // domain tables; the original source above remains open in read-only mode.
  let mut snapshot=Store::open(stage.path(),namespace,&security)?;
  snapshot.valuation_schema()?;snapshot.decision_schema()?;snapshot.ordinary_watch_schema()?;snapshot.ordinary_review_schema()?;
  let summary=audit(&mut snapshot,now)?;estimates_included|=summary.table_rows.contains_key("ordinary_estimate_snapshots");cash_included|=summary.table_rows.contains_key("ordinary_cash_snapshots");attribution_included|=summary.table_rows.contains_key("ordinary_attribution_snapshots");financial_included|=summary.table_rows.contains_key("ordinary_financial_supplements");add(&mut total,summary);
  let actual=schema(&snapshot.cn)?;if !compatible_research_schema(&actual,&expected,7){return Err("普通快照含未知结构".into())}drop(snapshot);
  let raw=bounded_read(&target,MAX_DATABASE)?;size+=raw.len();if size>MAX_PACKAGE{return Err("普通资料超过当前快照上限，原资料保留".into())}
  snapshots.push(Snapshot{security,sha256:bytes_hash(&raw),raw,schema_sha256:bytes_hash(&serde_json::to_vec(&actual).map_err(err)?)});
 }
 let market=if let Some(source)=market{
  let exists=crate::ordinary_market::Store::snapshot(source,root,namespace,stage.path())?;
  let path=stage.path().join(format!("{}.sqlite3",Store::owner_key(namespace)?));
  let(raw,schema_sha256)=if exists{let raw=bounded_read(&path,MAX_DATABASE)?;let cn=Connection::open_with_flags(&path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;(raw,bytes_hash(&serde_json::to_vec(&schema(&cn)?).map_err(err)?))}else{(vec![],bytes_hash(&[]))};
  if size+raw.len()>MAX_PACKAGE{return Err("普通资料及观察超过当前快照上限".into())}Some(MarketSnapshot{sha256:bytes_hash(&raw),raw,schema_sha256})
 }else{None};
 let monitoring=if let Some(source)=monitoring{
  if market.is_none(){return Err("指标规则备份缺少普通观察范围标记".into())}
  let exists=crate::monitoring_rules::Store::snapshot(source,namespace,stage.path())?;
  let path=stage.path().join(crate::monitoring_rules::Store::file_name(namespace)?);
  let(raw,schema_sha256)=if exists{let raw=bounded_read(&path,MAX_DATABASE)?;let cn=Connection::open_with_flags(&path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;(raw,bytes_hash(&serde_json::to_vec(&schema(&cn)?).map_err(err)?))}else{(vec![],bytes_hash(&[]))};
  Some(MarketSnapshot{sha256:bytes_hash(&raw),raw,schema_sha256})
 }else{None};
 let body=Body{version:if attribution_included{7}else if financial_included{6}else if cash_included{5}else if estimates_included{4}else if monitoring.is_some(){3}else if market.is_some(){2}else{1},id:id.into(),namespace:namespace.into(),created_ms:now,watchlist:watchlist.clone(),snapshots,market,monitoring};
 if body.market.is_some(){total=staged_summary(stage.path(),&body,now)?;}
 let sha256=bytes_hash(&serde_json::to_vec(&body).map_err(err)?);
 let raw=serde_json::to_vec(&Envelope{body,sha256}).map_err(err)?;if raw.len()>MAX_PACKAGE{return Err("普通备份包超过64MiB，原资料保留".into())}
 std::fs::create_dir_all(destination.parent().unwrap()).map_err(err)?;let mut out=std::fs::OpenOptions::new().write(true).create_new(true).open(&destination).map_err(err)?;out.write_all(&raw).map_err(err)?;out.sync_all().map_err(err)?;
 Ok(Export{id:id.into(),namespace:namespace.into(),bytes:raw.len() as u64,sha256:bytes_hash(&raw),package_path:destination.display().to_string(),summary:total})
}
pub fn exported(packages:&Path,namespace:&str,id:&str,now:i64)->Result<Export,String>{
 let path=package_path(packages,namespace,id)?;regular(&path)?;if std::fs::metadata(&path).map_err(err)?.len()>MAX_PACKAGE as u64{return Err("普通包超过64MiB".into())}
 let raw=bounded_read(&path,MAX_PACKAGE)?;let body=parse(&raw,namespace)?;if body.id!=id{return Err("普通目录与包标识不符".into())}
 let temp=tempfile::Builder::new().prefix("ordinary-status-").tempdir_in(packages).map_err(err)?;write_snapshots(temp.path(),&body)?;let summary=staged_summary(temp.path(),&body,now)?;
 Ok(Export{id:id.into(),namespace:namespace.into(),bytes:raw.len() as u64,sha256:bytes_hash(&raw),package_path:path.display().to_string(),summary})
}
fn write_snapshots(dir:&Path,body:&Body)->Result<(),String>{
 for s in &body.snapshots{let mut f=std::fs::OpenOptions::new().create_new(true).write(true).open(dir.join(Store::file_name(&body.namespace,&s.security)?)).map_err(err)?;f.write_all(&s.raw).map_err(err)?;f.sync_all().map_err(err)?;}
 for (snapshot,name) in [(&body.market,format!("{}.sqlite3",Store::owner_key(&body.namespace)?)),(&body.monitoring,crate::monitoring_rules::Store::file_name(&body.namespace)?) ]{
  if let Some(s)=snapshot{if !s.raw.is_empty(){let mut f=std::fs::OpenOptions::new().create_new(true).write(true).open(dir.join(name)).map_err(err)?;f.write_all(&s.raw).map_err(err)?;f.sync_all().map_err(err)?;}}
 }Ok(())
}
pub fn packages(parent:&Path,namespace:&str,now:i64)->Result<Vec<Export>,String>{
 let folder=parent.join(Store::owner_key(namespace)?);if !folder.try_exists().map_err(err)?{return Ok(vec![])}
 if std::fs::symlink_metadata(&folder).map_err(err)?.file_type().is_symlink()||!folder.is_dir(){return Err("普通备份目录无法核实".into())}
 let mut ids=Vec::new();for entry in std::fs::read_dir(&folder).map_err(err)?{
  let entry=entry.map_err(err)?;let name=entry.file_name().into_string().map_err(|_|"普通备份名称无法核实")?;
  let id=name.strip_suffix(".nfzpublic").filter(|id|nanfeng_core::identity::valid_id(id)).ok_or("普通备份目录含未知条目")?;
  ids.push(id.to_owned());if ids.len()>64{return Err("普通备份目录超过64份核对上限".into())}
 }
 ids.sort();ids.into_iter().map(|id|exported(parent,namespace,&id,now)).collect()
}
#[derive(Clone,Serialize,Deserialize)] #[serde(deny_unknown_fields)]
pub struct Workspace {pub id:String,pub namespace:String,pub package_id:String,pub package_sha256:String,pub created_ms:i64,pub watchlist:Watchlist,pub summary:Summary}
#[derive(Serialize)] pub struct Preview {pub token:String,pub namespace:String,pub package_id:String,pub bytes:usize,pub sha256:String,pub summary:Summary,pub target_new_directory:bool}
pub struct Pending {stage:tempfile::TempDir,parent:PathBuf,workspace:Workspace,raw:Vec<u8>}
pub fn prepare(parent:&Path,namespace:&str,raw:&[u8],now:i64)->Result<(Pending,Preview),String>{
 let body=parse(raw,namespace)?;std::fs::create_dir_all(parent).map_err(err)?;let stage=tempfile::Builder::new().prefix("ordinary-preview-").tempdir_in(parent).map_err(err)?;
 write_snapshots(stage.path(),&body)?;let summary=staged_summary(stage.path(),&body,now)?;let token=crate::credentials::KeyId::generate().map_err(err)?.to_string();
 let workspace=Workspace{id:token.clone(),namespace:namespace.into(),package_id:body.id.clone(),package_sha256:bytes_hash(raw),created_ms:now,watchlist:body.watchlist.clone(),summary:summary.clone()};
 let preview=Preview{token,namespace:namespace.into(),package_id:body.id,bytes:raw.len(),sha256:bytes_hash(raw),summary,target_new_directory:true};
 Ok((Pending{stage,parent:parent.to_owned(),workspace,raw:raw.to_vec()},preview))
}
impl Pending{
 pub fn matches(&self,token:&str,namespace:&str)->bool{token==self.workspace.id&&namespace==self.workspace.namespace}
 pub fn confirm(self,token:&str,namespace:&str)->Result<Workspace,String>{
  if token!=self.workspace.id||namespace!=self.workspace.namespace{return Err("普通恢复预览已变化或跨范围".into())}
  let target=self.parent.join(Store::owner_key(namespace)?).join(token);if target.try_exists().map_err(err)?{return Err("普通恢复目录已存在，不覆盖".into())}
  std::fs::create_dir_all(target.parent().unwrap()).map_err(err)?;
  // Atomic directory creation claims a new target on Windows and Android; rename cannot replace a racing empty directory.
  std::fs::create_dir(&target).map_err(|_|"普通恢复目标已存在或无法创建，未覆盖")?;
  let publish=(||->Result<(),String>{
   for e in std::fs::read_dir(self.stage.path()).map_err(err)?{
    let e=e.map_err(err)?;if !e.file_type().map_err(err)?.is_file(){return Err("普通恢复暂存存在未知目录".into())}
    let raw=bounded_read(&e.path(),MAX_DATABASE)?;let mut out=std::fs::OpenOptions::new().create_new(true).write(true).open(target.join(e.file_name())).map_err(err)?;out.write_all(&raw).map_err(err)?;out.sync_all().map_err(err)?;
   }
   let mut package=std::fs::OpenOptions::new().create_new(true).write(true).open(target.join("package.nfzpublic")).map_err(err)?;package.write_all(&self.raw).map_err(err)?;package.sync_all().map_err(err)?;
   let raw=serde_json::to_vec(&self.workspace).map_err(err)?;if raw.len()>MAX_RECEIPT{return Err("普通恢复回执超过上限".into())}
   // The final receipt is the publication marker. Interrupted candidates retain their directory and are never returned as complete.
   let mut receipt=std::fs::OpenOptions::new().create_new(true).write(true).open(target.join("receipt.json")).map_err(err)?;receipt.write_all(&raw).map_err(err)?;receipt.sync_all().map_err(err)?;Ok(())
  })();publish.map_err(|_|"普通恢复发布未完成；候选保留，当前源库未改，请核对原回执")?;Ok(self.workspace)
 }
}
pub fn open(parent:&Path,namespace:&str,id:&str,now:i64)->Result<(Workspace,PathBuf),String>{
 if !nanfeng_core::identity::valid_id(id){return Err("普通恢复标识无效".into())}let root=parent.join(Store::owner_key(namespace)?).join(id);
 if !std::fs::symlink_metadata(&root).map_err(err)?.file_type().is_dir(){return Err("普通恢复目录无效".into())}
 regular(&root.join("receipt.json"))?;regular(&root.join("package.nfzpublic"))?;
 let receipt:Workspace=serde_json::from_slice(&bounded_read(&root.join("receipt.json"),MAX_RECEIPT)?).map_err(err)?;
 let raw=bounded_read(&root.join("package.nfzpublic"),MAX_PACKAGE)?;let body=parse(&raw,namespace)?;
 for s in &body.snapshots{if bounded_read(&root.join(Store::file_name(namespace,&s.security)?),MAX_DATABASE)?!=s.raw{return Err("普通恢复库字节与原包不一致".into())}}
 if receipt.id!=id||receipt.namespace!=namespace||receipt.package_id!=body.id||receipt.package_sha256!=bytes_hash(&raw)||receipt.watchlist!=body.watchlist||receipt.summary!=staged_summary(&root,&body,now)?{return Err("普通恢复回执与完整来源不一致".into())}
 Ok((receipt,root))
}
pub fn list(parent:&Path,namespace:&str,now:i64)->Result<Vec<Workspace>,String>{
 let root=parent.join(Store::owner_key(namespace)?);if !root.try_exists().map_err(err)?{return Ok(vec![])}let mut result=Vec::new();
 for e in std::fs::read_dir(&root).map_err(err)?{let e=e.map_err(err)?;let name=e.file_name().to_string_lossy().into_owned();if !nanfeng_core::identity::valid_id(&name){continue}if result.len()>=32||!e.file_type().map_err(err)?.is_dir(){return Err("普通恢复目录超限或类型无效".into())}result.push(open(parent,namespace,&name,now)?.0);}
 result.sort_by(|a,b|a.created_ms.cmp(&b.created_ms).then(a.id.cmp(&b.id)));Ok(result)
}

#[cfg(test)] mod tests {
 #[test]fn monitoring_versions_roundtrip_preserves_current_and_old_packages(){
  use crate::monitoring_rules::Store as Rules;use nanfeng_core::monitoring_rules::{Draft,defaults};
  let t=tempfile::tempdir().unwrap();let source=t.path().join("research");let market=t.path().join("market");let rules=t.path().join("rules");let packages=t.path().join("packages");let recoveries=t.path().join("recoveries");let watch=populated(&source);
  let mut draft=Draft{id:"c".repeat(32),base_revision:0,rules:defaults(),reason:"核对规则备份".into()};draft.rules[7].values[0]=Some("16".into());Rules::save(&rules,"guest",draft.clone(),true,20).unwrap();
  let file=rules.join(Rules::file_name("guest").unwrap());let original=std::fs::read(&file).unwrap();let e=export_with_monitoring(&source,&market,&rules,"guest",&watch,&packages,&"a".repeat(32),21).unwrap();assert!(e.summary.monitoring_included);assert_eq!(e.summary.monitoring_versions,1);assert_eq!(std::fs::read(&file).unwrap(),original);
  let raw=std::fs::read(&e.package_path).unwrap();let body=parse(&raw,"guest").unwrap();assert_eq!(body.version,3);let expected=body.monitoring.unwrap().raw;
  let(p,v)=prepare(&recoveries,"guest",&raw,22).unwrap();let w=p.confirm(&v.token,"guest").unwrap();let(_,path)=open(&recoveries,"guest",&w.id,23).unwrap();assert_eq!(std::fs::read(path.join(Rules::file_name("guest").unwrap())).unwrap(),expected);assert_eq!(Rules::history(&path,"guest").unwrap()[0].draft,draft);
  draft.id="d".repeat(32);draft.base_revision=1;draft.reason="当前来源独立修改".into();draft.rules[7].values[0]=Some("17".into());Rules::save(&rules,"guest",draft,true,24).unwrap();assert_eq!(Rules::history(&path,"guest").unwrap()[0].draft.rules[7].values[0],Some("16".into()));assert!(open(&recoveries,"guest",&w.id,25).is_ok());
  let legacy=export_with_market(&source,&market,"guest",&watch,&packages,&"b".repeat(32),26).unwrap();let old=parse(&std::fs::read(legacy.package_path).unwrap(),"guest").unwrap();assert_eq!(old.version,2);assert!(old.monitoring.is_none());assert!(!legacy.summary.monitoring_included);
  let recovered=path.join(Rules::file_name("guest").unwrap());std::fs::write(recovered,b"damaged").unwrap();assert!(open(&recoveries,"guest",&w.id,27).is_err());
 }
 #[test]fn monitoring_snapshot_keeps_versions_older_than_visible_fifty(){
  use crate::monitoring_rules::Store as Rules;use nanfeng_core::monitoring_rules::{Draft,defaults};
  let t=tempfile::tempdir().unwrap();let source=t.path().join("research");let market=t.path().join("market");let rules=t.path().join("rules");let packages=t.path().join("packages");let recoveries=t.path().join("recoveries");let watch=Watchlist{version:1,revision:0,entries:vec![]};
  for i in 0..52{Rules::save(&rules,"guest",Draft{id:format!("{:032x}",i+1),base_revision:i,rules:defaults(),reason:format!("规则版本{}",i+1)},true,10+i as i64).unwrap();}
  assert_eq!(Rules::history(&rules,"guest").unwrap().len(),50);let e=export_with_monitoring(&source,&market,&rules,"guest",&watch,&packages,&"a".repeat(32),100).unwrap();assert_eq!(e.summary.monitoring_versions,52);let raw=std::fs::read(e.package_path).unwrap();let(p,v)=prepare(&recoveries,"guest",&raw,101).unwrap();let w=p.confirm(&v.token,"guest").unwrap();let(_,path)=open(&recoveries,"guest",&w.id,102).unwrap();assert_eq!(Rules::all_versions(&path,"guest").unwrap().len(),52);assert_eq!(Rules::lookup(&path,"guest",&format!("{:032x}",1)).unwrap().unwrap().revision,1);
 }
 #[test]fn monitoring_known_empty_is_distinct_from_legacy_missing_and_bad_source_is_rejected(){
  let t=tempfile::tempdir().unwrap();let rules=t.path().join("rules");let watch=Watchlist{version:1,revision:0,entries:vec![]};let e=export_with_monitoring(&t.path().join("research"),&t.path().join("market"),&rules,"guest",&watch,&t.path().join("packages"),&"a".repeat(32),10).unwrap();assert!(e.summary.monitoring_included);assert_eq!(e.summary.monitoring_versions,0);assert!(!rules.exists());let raw=std::fs::read(e.package_path).unwrap();let(p,v)=prepare(&t.path().join("recovered"),"guest",&raw,11).unwrap();let w=p.confirm(&v.token,"guest").unwrap();let(_,path)=open(&t.path().join("recovered"),"guest",&w.id,12).unwrap();assert!(crate::monitoring_rules::Store::history(&path,"guest").unwrap().is_empty());
  std::fs::create_dir_all(&rules).unwrap();std::fs::write(rules.join(crate::monitoring_rules::Store::file_name("guest").unwrap()),b"corrupt").unwrap();assert!(export_with_monitoring(&t.path().join("research"),&t.path().join("market"),&rules,"guest",&watch,&t.path().join("packages"),&"b".repeat(32),13).is_err());
 }
 #[test]fn ordinary_backup_restores_observations_and_scoped_original_links_without_changing_sources(){
  use nanfeng_core::market_insights::{Draft,OriginalLinkDraft};
  use crate::ordinary_market::Store as Market;
  let temp=tempfile::tempdir().unwrap();let research=temp.path().join("research");let market=temp.path().join("market");let packages=temp.path().join("packages");let recoveries=temp.path().join("recoveries");
  let watch=populated(&research);let mut store=Store::open(&research,"guest",&security()).unwrap();
  let text=b"Independent original for restored observation".to_vec();
  let original=OriginalReport{id:"8".repeat(32),scope:store.scope.clone(),canonical_source:SourceReference::Url("https://example.com/restored-observation".into()),published_ms:1,collected_ms:2,document_sha256:bytes_hash(&text),document:text,archive_extraction:None};
  store.save(&ResearchFact::Original(original.clone()),true,20).unwrap();drop(store);
  let observation=Market::save(&market,"guest",Draft{id:"3".repeat(32),title:"Synthetic observation in backup".into(),source_url:"https://example.com/restored-observation".into(),published_ms:Some(1),observed_ms:3,viewpoint:"Human synthetic hypothesis".into(),confidence_pct:Some(0),catalog:None,instrument:None,theme:None,supporting:String::new(),opposing:String::new(),potential_impact:String::new()},true,21).unwrap();
  let link=Market::link_original(&market,&research,"guest",OriginalLinkDraft{id:"4".repeat(32),insight_id:observation.draft.id.clone(),original_id:original.id.clone()},security(),nanfeng_core::research::fingerprint(&original),true,22).unwrap();
  let market_file=std::fs::read_dir(&market).unwrap().next().unwrap().unwrap().path();let research_file=std::fs::read_dir(&research).unwrap().next().unwrap().unwrap().path();
  let before_market=std::fs::read(&market_file).unwrap();let before_research=std::fs::read(&research_file).unwrap();
  let exported=export_with_market(&research,&market,"guest",&watch,&packages,&"a".repeat(32),30).unwrap();
  let summary=serde_json::to_value(&exported.summary).unwrap();assert_eq!(summary["market_included"],true);assert_eq!(summary["market_insights"],1);assert_eq!(summary["market_original_links"],1);
  let raw=std::fs::read(exported.package_path).unwrap();let(p,preview)=prepare(&recoveries,"guest",&raw,31).unwrap();assert_eq!(preview.summary,exported.summary);let workspace=p.confirm(&preview.token,"guest").unwrap();
  let(_,restored)=open(&recoveries,"guest",&workspace.id,32).unwrap();let snapshot=Market::read_linked(&restored,&restored,"guest").unwrap();assert_eq!(snapshot.insights,vec![observation]);assert_eq!(snapshot.original_links,vec![link]);
  assert_eq!(std::fs::read(market_file).unwrap(),before_market);assert_eq!(std::fs::read(research_file).unwrap(),before_research);
  let mut invalid=parse(&raw,"guest").unwrap();invalid.snapshots.clear();let digest=bytes_hash(&serde_json::to_vec(&invalid).unwrap());let forged=serde_json::to_vec(&Envelope{body:invalid,sha256:digest}).unwrap();
  let rejected=temp.path().join("invalid-link-source");assert!(prepare(&rejected,"guest",&forged,33).is_err());assert_eq!(std::fs::read_dir(rejected).unwrap().count(),0,"dangling original link must not publish a recovery");
  let restored_market=restored.join(format!("{}.sqlite3",Store::owner_key("guest").unwrap()));let mut changed=std::fs::read(&restored_market).unwrap();changed.push(0);std::fs::write(restored_market,changed).unwrap();
  assert!(open(&recoveries,"guest",&workspace.id,34).is_err(),"tampered restored market cannot be adopted as the package snapshot");
 }
 #[test]fn ordinary_v2_empty_market_is_included_without_creating_source_directories(){
  let temp=tempfile::tempdir().unwrap();let research=temp.path().join("missing-research");let market=temp.path().join("missing-market");let watch=Watchlist{version:1,revision:0,entries:vec![]};
  let e=export_with_market(&research,&market,"guest",&watch,&temp.path().join("packages"),&"a".repeat(32),10).unwrap();
  assert!(!research.exists()&&!market.exists());assert!(e.summary.market_included);assert_eq!(e.summary.market_insights,0);
  let raw=std::fs::read(e.package_path).unwrap();let body=parse(&raw,"guest").unwrap();assert_eq!(body.version,2);assert!(body.market.as_ref().unwrap().raw.is_empty());
  let parent=temp.path().join("recovered");let(p,v)=prepare(&parent,"guest",&raw,11).unwrap();let w=p.confirm(&v.token,"guest").unwrap();let(_,path)=open(&parent,"guest",&w.id,12).unwrap();
  assert!(crate::ordinary_market::Store::read_linked(&path,&path,"guest").unwrap().insights.is_empty());assert!(!path.join(format!("{}.sqlite3",Store::owner_key("guest").unwrap())).exists());
 }
 use super::*;
 use crate::ordinary_research::{Store,Security};
 use nanfeng_core::research::{ResearchFact,OriginalReport,SourceReference,bytes_hash};
 fn security()->Security{Security{id:"US:SNAP:USD:stock".into(),symbol:"SNAP".into(),name:"Isolated ordinary source".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
 fn populated(root:&Path)->Watchlist{
  let mut s=Store::open(root,"guest",&security()).unwrap();let scope=s.scope.clone();
  s.save(&ResearchFact::Original(OriginalReport{id:"7".repeat(32),scope,canonical_source:SourceReference::Archive("original.txt".into()),published_ms:1,collected_ms:2,document:b"original-public-content".to_vec(),document_sha256:bytes_hash(b"original-public-content"),archive_extraction:None}),true,10).unwrap();
  s.research_question_save(&crate::research::questions::Draft{id:"b".repeat(32),scope:s.scope.clone(),body:"Question whose original source must survive".into(),source_fact_id:Some("7".repeat(32)),created_ms:11},true,11).unwrap();
  s.research_question_revision_save(&crate::research::questions::Revision{id:"c".repeat(32),scope:s.scope.clone(),question_id:"b".repeat(32),previous_id:"b".repeat(32),body:"Revised sourced question".into(),answer:"Evidence remains incomplete".into(),action:"Read next source".into(),action_status:crate::research::questions::ActionStatus::Planned,reason:"Clarify source".into(),created_ms:11},true,11).unwrap();
  Watchlist{version:1,revision:5,entries:vec![WatchEntry{id:security().id,symbol:"SNAP".into(),name:security().name,venue:"US".into(),currency:"USD".into(),kind:"stock".into(),changed_ms:3}]}
 }
 #[test] fn ordinary_snapshot_is_complete_and_does_not_write_the_source(){
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");let watch=populated(&root);
  let path:PathBuf=std::fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();let before=std::fs::read(&path).unwrap();
  let result=export(&root,"guest",&watch,&temp.path().join("packages"),&"a".repeat(32),11).expect("normal nonempty ordinary backup must be available");
  assert!(result.bytes>0);assert_eq!(result.summary.research_facts,1);assert_eq!(result.summary.watchlist_entries,1);assert_eq!(std::fs::read(path).unwrap(),before);
  assert_eq!(result.summary.questions,1);
 }
 #[test] fn ordinary_pre_review_template_backup_remains_readable(){
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");let watch=populated(&root);let packages=temp.path().join("packages");
  let result=export(&root,"guest",&watch,&packages,&"e".repeat(32),100).unwrap();
  let raw=std::fs::read(result.package_path).unwrap();let mut body=parse(&raw,"guest").unwrap();
  let snapshot=&mut body.snapshots[0];let fixture=temp.path().join("legacy-fixture.sqlite3");std::fs::write(&fixture,&snapshot.raw).unwrap();
  let cn=Connection::open(&fixture).unwrap();cn.execute_batch("DROP TABLE investment_reviews").unwrap();
  snapshot.schema_sha256=bytes_hash(&serde_json::to_vec(&schema(&cn).unwrap()).unwrap());drop(cn);
  snapshot.raw=std::fs::read(fixture).unwrap();snapshot.sha256=bytes_hash(&snapshot.raw);
  let envelope=Envelope{sha256:bytes_hash(&serde_json::to_vec(&body).unwrap()),body};
  let old=serde_json::to_vec(&envelope).unwrap();let parent=temp.path().join("restores");
  let(pending,preview)=prepare(&parent,"guest",&old,101).unwrap();assert_eq!(preview.summary.research_facts,1);
  let workspace=pending.confirm(&preview.token,"guest").unwrap();
  let restored=parent.join(Store::owner_key("guest").unwrap()).join(workspace.id);
  assert!(Store::open_readonly(&restored,"guest",&security()).unwrap().ordinary_review_history().unwrap().is_empty());
 }
 #[test] fn ordinary_cancel_publish_readonly_and_reopen_preserve_full_originals_and_scope(){
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");let watch=populated(&root);let packages=temp.path().join("packages");let recovered=temp.path().join("recovered");
  let original=Store::open_readonly(&root,"guest",&security()).unwrap();let facts=serde_json::to_vec(&original.facts().unwrap()).unwrap();let questions=serde_json::to_vec(&crate::research::questions::list_with_book(&original.cn,&original.scope,&original.book).unwrap()).unwrap();drop(original);
  let e=export(&root,"guest",&watch,&packages,&"a".repeat(32),12).unwrap();let raw=std::fs::read(&e.package_path).unwrap();
  let(p,preview)=prepare(&recovered,"guest",&raw,13).unwrap();assert_eq!(preview.summary,e.summary);assert!(preview.target_new_directory);drop(p);assert!(list(&recovered,"guest",13).unwrap().is_empty());assert_eq!(std::fs::read_dir(&recovered).unwrap().count(),0);
  assert!(prepare(&recovered,"account:someone-else",&raw,13).is_err());
  let(p,preview)=prepare(&recovered,"guest",&raw,13).unwrap();let workspace=p.confirm(&preview.token,"guest").unwrap();assert_eq!(workspace.watchlist,watch);let(w,dir)=open(&recovered,"guest",&workspace.id,14).unwrap();assert_eq!(w.summary,e.summary);
  let mut restored=Store::open_readonly(&dir,"guest",&security()).unwrap();assert_eq!(serde_json::to_vec(&restored.facts().unwrap()).unwrap(),facts);assert_eq!(serde_json::to_vec(&crate::research::questions::list_with_book(&restored.cn,&restored.scope,&restored.book).unwrap()).unwrap(),questions);assert!(restored.ordinary_watch_view().unwrap().facts.is_empty());
  let new=ResearchFact::Original(OriginalReport{id:"8".repeat(32),scope:restored.scope.clone(),canonical_source:SourceReference::Archive("rejected.txt".into()),published_ms:1,collected_ms:2,document:b"must-not-be-written".to_vec(),document_sha256:bytes_hash(b"must-not-be-written"),archive_extraction:None});
  assert!(restored.save(&new,true,15).is_err());assert_eq!(serde_json::to_vec(&restored.facts().unwrap()).unwrap(),facts);drop(restored);
  assert_eq!(std::fs::read(&e.package_path).unwrap(),raw);assert_eq!(list(&recovered,"guest",16).unwrap().len(),1);assert!(list(&recovered,"account:someone-else",16).unwrap().is_empty());assert!(export(&root,"guest",&watch,&packages,&"a".repeat(32),16).is_err());assert_eq!(exported(&packages,"guest",&e.id,16).unwrap().sha256,e.sha256);
 }
 #[test] fn ordinary_empty_is_explicit_and_wrong_version_or_corruption_never_publishes(){
  let temp=tempfile::tempdir().unwrap();let watch=Watchlist{version:1,revision:0,entries:vec![]};let e=export(&temp.path().join("absent-source"),"guest",&watch,&temp.path().join("packages"),&"c".repeat(32),10).unwrap();assert_eq!(e.summary,Summary::default());
  let raw=std::fs::read(&e.package_path).unwrap();let recovered=temp.path().join("recovered");let(p,v)=prepare(&recovered,"guest",&raw,11).unwrap();let w=p.confirm(&v.token,"guest").unwrap();assert_eq!(open(&recovered,"guest",&w.id,12).unwrap().0.summary,Summary::default());
  let mut tampered=raw.clone();let last=tampered.len()-1;tampered[last]=b'x';assert!(prepare(&recovered,"guest",&tampered,12).is_err());
  let mut packet:Envelope=serde_json::from_slice(&raw).unwrap();packet.body.version=9;packet.sha256=bytes_hash(&serde_json::to_vec(&packet.body).unwrap());assert!(prepare(&recovered,"guest",&serde_json::to_vec(&packet).unwrap(),12).is_err());assert_eq!(list(&recovered,"guest",12).unwrap().len(),1);
 }
 #[test] fn ordinary_private_schema_and_cross_scope_forgery_are_rejected(){
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");let watch=populated(&root);let packages=temp.path().join("packages");let e=export(&root,"guest",&watch,&packages,&"d".repeat(32),12).unwrap();
  let mut packet:Envelope=serde_json::from_slice(&std::fs::read(&e.package_path).unwrap()).unwrap();packet.body.namespace="account:someone-else".into();packet.sha256=bytes_hash(&serde_json::to_vec(&packet.body).unwrap());assert!(prepare(&temp.path().join("recovered"),"account:someone-else",&serde_json::to_vec(&packet).unwrap(),13).is_err());
  let s=Store::open(&root,"guest",&security()).unwrap();s.cn.execute_batch("CREATE TABLE credentials(token TEXT)").unwrap();drop(s);assert!(export(&root,"guest",&watch,&packages,&"e".repeat(32),14).is_err());assert!(!package_path(&packages,"guest",&"e".repeat(32)).unwrap().exists());
 }
 #[test] fn ordinary_existing_target_and_replayed_confirmation_are_never_overwritten(){
  let temp=tempfile::tempdir().unwrap();let watch=populated(&temp.path().join("source"));let e=export(&temp.path().join("source"),"guest",&watch,&temp.path().join("packages"),&"f".repeat(32),12).unwrap();let raw=std::fs::read(e.package_path).unwrap();let parent=temp.path().join("recovered");
  let(p,v)=prepare(&parent,"guest",&raw,13).unwrap();let collision=parent.join(Store::owner_key("guest").unwrap()).join(&v.token);std::fs::create_dir_all(&collision).unwrap();std::fs::write(collision.join("keep.txt"),b"existing-target").unwrap();assert!(p.confirm(&v.token,"guest").is_err());assert_eq!(std::fs::read(collision.join("keep.txt")).unwrap(),b"existing-target");assert!(!collision.join("receipt.json").exists());assert!(list(&parent,"guest",14).is_err());
  let(p,new)=prepare(&parent,"guest",&raw,14).unwrap();assert_ne!(new.token,v.token);assert!(p.confirm(&v.token,"guest").is_err());assert!(!parent.join(Store::owner_key("guest").unwrap()).join(new.token).exists());assert_eq!(std::fs::read(collision.join("keep.txt")).unwrap(),b"existing-target");
 }
 #[test] fn ordinary_oversized_files_are_rejected_before_loading_their_contents(){
  let temp=tempfile::tempdir().unwrap();let watch=populated(&temp.path().join("source"));let source=temp.path().join("source").join(Store::file_name("guest",&security()).unwrap());std::fs::OpenOptions::new().write(true).open(&source).unwrap().set_len(MAX_DATABASE as u64+1).unwrap();assert!(export(&temp.path().join("source"),"guest",&watch,&temp.path().join("packages"),&"a".repeat(32),12).unwrap_err().contains("16MiB"));
  let empty=Watchlist{version:1,revision:0,entries:vec![]};let e=export(&temp.path().join("none"),"guest",&empty,&temp.path().join("small-packages"),&"b".repeat(32),12).unwrap();let raw=std::fs::read(&e.package_path).unwrap();let parent=temp.path().join("recovered");let(p,v)=prepare(&parent,"guest",&raw,13).unwrap();let w=p.confirm(&v.token,"guest").unwrap();let root=parent.join(Store::owner_key("guest").unwrap()).join(&w.id);
  std::fs::OpenOptions::new().write(true).open(root.join("receipt.json")).unwrap().set_len(MAX_RECEIPT as u64+1).unwrap();assert!(open(&parent,"guest",&w.id,14).err().unwrap().contains("读取上限"));
  std::fs::OpenOptions::new().write(true).open(&e.package_path).unwrap().set_len(MAX_PACKAGE as u64+1).unwrap();assert!(exported(&temp.path().join("small-packages"),"guest",&e.id,14).unwrap_err().contains("64MiB"));
 }
 #[test] fn ordinary_external_metadata_view_is_rejected_before_any_content_query(){
  let temp=tempfile::tempdir().unwrap();let root=temp.path().join("source");let watch=populated(&root);let path=root.join(Store::file_name("guest",&security()).unwrap());
  let cn=Connection::open(&path).unwrap();cn.execute_batch("DROP TABLE ordinary_research_metadata;CREATE VIEW ordinary_research_metadata AS SELECT * FROM deliberately_absent_reference").unwrap();let schemas=schema(&cn).unwrap();drop(cn);
  assert!(Store::open_readonly(&root,"guest",&security()).err().unwrap().contains("未查询外部内容"));
  let raw=std::fs::read(&path).unwrap();let body=Body{version:1,id:"a".repeat(32),namespace:"guest".into(),created_ms:12,watchlist:watch,market:None,monitoring:None,snapshots:vec![Snapshot{security:security(),sha256:bytes_hash(&raw),raw,schema_sha256:bytes_hash(&serde_json::to_vec(&schemas).unwrap())}]};let hash=bytes_hash(&serde_json::to_vec(&body).unwrap());let packet=serde_json::to_vec(&Envelope{body,sha256:hash}).unwrap();let parent=temp.path().join("recovered");
  assert!(prepare(&parent,"guest",&packet,13).err().unwrap().contains("未查询外部内容"));assert_eq!(std::fs::read_dir(parent).unwrap().count(),0);
 }
}
