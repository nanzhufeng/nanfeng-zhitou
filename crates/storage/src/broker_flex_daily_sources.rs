use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Preview{pub source:String,#[serde(skip_serializing)]pub report:nanfeng_core::broker_flex_daily::Report,pub summary:Summary}
impl<K:KeyRepository> Ledger<K>{
 pub(crate) fn flex_daily_stamp(&self)->String{nanfeng_core::research::bytes_hash(format!("broker-flex-daily-source-v1:{}:{}",self.owner,self.vault.source_identity()).as_bytes())}
pub fn broker_flex_daily_preview(&mut self,_account:&str,_broker:&str,_name:&str,_raw:&[u8])->Result<Preview,String>{self.broker_month_source_identity()?;if !self.broker_archive_account_available(_account,_broker)?||_name.len()>200||_name.contains(['\0','/','\\'])||!_name.to_lowercase().ends_with(".xml"){return Err("多日Flex来源账户或文件名无效".into())}let report=nanfeng_core::broker_flex_daily::inspect(_raw,_broker)?;if report.account!=_broker{return Err("多日Flex原件账户不匹配".into())}let summary=Summary::from_report(&report);Ok(Preview{source:self.flex_daily_stamp(),report,summary})}}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]pub struct Archive{pub id:String,pub account:String,pub broker_account:String,pub from_date:String,pub to_date:String,pub version:u32,pub sha256:String,pub name:String,pub archived_ms:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Sources{pub source:String,pub records:Vec<Archive>}

use rusqlite::{params,OptionalExtension};
pub const SCHEMA:&str="CREATE TABLE broker_flex_daily_raw(owner TEXT NOT NULL,sha256 TEXT NOT NULL,bytes BLOB NOT NULL,PRIMARY KEY(owner,sha256)); CREATE TABLE broker_flex_daily_sources(owner TEXT NOT NULL,id TEXT NOT NULL,account TEXT NOT NULL,broker_account TEXT NOT NULL,from_date TEXT NOT NULL,to_date TEXT NOT NULL,version INTEGER NOT NULL,sha256 TEXT NOT NULL,metadata TEXT NOT NULL,PRIMARY KEY(owner,id),UNIQUE(owner,account,broker_account,from_date,to_date,version));";
fn bad()->String{"多日Flex原件档案完整性校验未通过".into()}
impl<K:KeyRepository> Ledger<K>{
 pub fn broker_flex_daily_archive(&mut self,source:&str,sha:&str,account:&str,broker:&str,name:&str,raw:&[u8],confirmed:bool,now:i64)->Result<Archive,String>{
  if !confirmed||now<=0{return Err("多日Flex来源须本人明确确认".into())}
  let preview=self.broker_flex_daily_preview(account,broker,name,raw)?;if source!=preview.source||sha!=preview.report.sha256{return Err("多日Flex来源或身份已变化".into())}
  let r=preview.report;let from=&r.days[0].date;let to=&r.days.last().unwrap().date;
  let id=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&self.owner,account,broker,from,to,sha)).map_err(|_|bad())?);
  if let Some(old)=self.flex_daily_metadata(&id)?{self.broker_flex_daily_raw(&id)?;return Ok(old)}
  let owner=self.owner.clone();let result=self.vault.database().write(|tx|{
   let existing:Option<Vec<u8>>=tx.query_row("SELECT bytes FROM broker_flex_daily_raw WHERE owner=?1 AND sha256=?2",params![owner,sha],|row|row.get(0)).optional()?;
   if let Some(bytes)=existing{if bytes.as_slice()!=raw{return Err(rusqlite::Error::InvalidQuery)}}else{tx.execute("INSERT INTO broker_flex_daily_raw VALUES(?1,?2,?3)",params![owner,sha,raw])?;}
   let version:u32=tx.query_row("SELECT COALESCE(MAX(version),0)+1 FROM broker_flex_daily_sources WHERE owner=?1 AND account=?2 AND broker_account=?3 AND from_date=?4 AND to_date=?5",params![owner,account,broker,from,to],|row|row.get(0))?;
   let a=Archive{id:id.clone(),account:account.into(),broker_account:broker.into(),from_date:from.clone(),to_date:to.clone(),version,sha256:sha.into(),name:name.into(),archived_ms:now};let encoded=serde_json::to_string(&a).map_err(|_|rusqlite::Error::InvalidQuery)?;
   tx.execute("INSERT INTO broker_flex_daily_sources VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![owner,id,account,broker,from,to,version,sha,encoded])?;Ok(a)
  }).map_err(|_|"多日Flex原件保存结果未核实，请读取同一Hash核对")?;
  if self.flex_daily_metadata(&id)?.as_ref()!=Some(&result){return Err(bad())}Ok(result)
 }
 fn flex_daily_metadata(&mut self,id:&str)->Result<Option<Archive>,String>{
  let row:Option<(String,String,String,String,String,u32,String)>=self.vault.database().read(|db|db.query_row("SELECT metadata,account,broker_account,from_date,to_date,version,sha256 FROM broker_flex_daily_sources WHERE owner=?1 AND id=?2",params![self.owner,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).optional()).map_err(|_|bad())?;
  row.map(|(raw,account,broker,from,to,version,sha)|{let a:Archive=serde_json::from_str(&raw).map_err(|_|bad())?;let expected=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&self.owner,&account,&broker,&from,&to,&sha)).map_err(|_|bad())?);if a.id!=id||id!=expected||a.account!=account||a.broker_account!=broker||a.from_date!=from||a.to_date!=to||a.version!=version||version==0||a.sha256!=sha||a.archived_ms<=0{return Err(bad())}Ok(a)}).transpose()
 }
 pub fn broker_flex_daily_sources(&mut self)->Result<Sources,String>{
  self.broker_month_read_identity()?;
  let ids:Vec<String>=self.vault.database().read(|db|{let mut q=db.prepare("SELECT id FROM broker_flex_daily_sources WHERE owner=?1 ORDER BY to_date DESC,from_date ASC,version DESC,id DESC LIMIT 1201")?;q.query_map(params![self.owner],|row|row.get(0))?.collect()}).map_err(|_|bad())?;
  if ids.len()>1200{return Err("多日Flex来源超过读取范围".into())}let accounts=self.accounts()?;let mut records=vec![];for id in ids{let a=self.flex_daily_metadata(&id)?.ok_or_else(bad)?;if !self.broker_archive_account_matches(&a.account,&a.broker_account)&&!accounts.iter().any(|v|v.id==a.account){return Err(bad())}records.push(a)}Ok(Sources{source:self.flex_daily_stamp(),records})
 }
 pub fn broker_flex_daily_raw(&mut self,id:&str)->Result<zeroize::Zeroizing<Vec<u8>>,String>{
  self.broker_month_read_identity()?;let a=self.flex_daily_metadata(id)?.ok_or_else(bad)?;if !self.broker_archive_account_matches(&a.account,&a.broker_account)&&!self.accounts()?.iter().any(|v|v.id==a.account){return Err(bad())}
  let raw:Vec<u8>=self.vault.database().read(|db|db.query_row("SELECT bytes FROM broker_flex_daily_raw WHERE owner=?1 AND sha256=?2",params![self.owner,a.sha256],|row|row.get(0))).map_err(|_|bad())?;let raw=zeroize::Zeroizing::new(raw);
  if raw.len()>nanfeng_core::broker_flex_daily::MAX_BYTES||nanfeng_core::research::bytes_hash(&raw)!=a.sha256{return Err(bad())}Ok(raw)
 }
 pub fn broker_flex_daily_report(&mut self,id:&str)->Result<nanfeng_core::broker_flex_daily::Report,String>{
  let raw=self.broker_flex_daily_raw(id)?;let a=self.flex_daily_metadata(id)?.ok_or_else(bad)?;let report=nanfeng_core::broker_flex_daily::inspect(&raw,&a.broker_account)?;
  if report.sha256!=a.sha256||report.account!=a.broker_account||report.days.first().map(|p|&p.date)!=Some(&a.from_date)||report.days.last().map(|p|&p.date)!=Some(&a.to_date){return Err(bad())}Ok(report)
 }
}

impl<K:KeyRepository> Ledger<K>{
 pub fn broker_flex_daily_allocation(&mut self,id:&str,source:&str,date:&str)->Result<nanfeng_core::account_analysis::allocation::Allocation,String>{
 self.broker_month_read_identity()?;if source!=self.flex_daily_stamp(){return Err("多日Flex来源或身份已变化".into())}let report=self.broker_flex_daily_report(id)?;let a=self.flex_daily_metadata(id)?.ok_or_else(bad)?;nanfeng_core::broker_flex_daily::allocation::calculate(&a.account,&report,date)
 }
}

#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Summary{pub sha256:String,pub account:String,pub from_date:String,pub to_date:String,pub days:usize,pub executions:usize,pub cash_records:usize,pub position_records:usize}
impl Summary{pub fn from_report(r:&nanfeng_core::broker_flex_daily::Report)->Self{let rows=r.days.iter().flat_map(|d|&d.rows);Self{sha256:r.sha256.clone(),account:r.account.clone(),from_date:r.days[0].date.clone(),to_date:r.days.last().unwrap().date.clone(),days:r.days.len(),executions:rows.clone().filter(|r|r.section=="Trades"&&r.kind=="Trade"&&r.attributes.get("levelOfDetail").is_some_and(|s|s=="EXECUTION")).count(),cash_records:rows.clone().filter(|r|r.section=="CashTransactions"&&r.kind=="CashTransaction").count(),position_records:rows.filter(|r|r.section=="OpenPositions"&&r.kind=="OpenPosition").count()}}}

impl<K:KeyRepository> Ledger<K>{
 pub fn broker_flex_daily_analysis(
  &mut self, id: &str, source: &str, pa_id: &str, pa_source: &str,
  from: Option<&str>, to: Option<&str>,
  histories: &[nanfeng_core::account_analysis::benchmarks::RawHistory],
 ) -> Result<crate::account_analysis::activity::Analysis, String> {
  use crate::account_analysis::activity::point_date;
  use nanfeng_core::broker_flex_daily::{allocation, amounts, history, recent};
  self.broker_month_read_identity()?;
  if source != self.flex_daily_stamp() { return Err("多日Flex来源或身份已变化".into()); }
  let archive = self.flex_daily_metadata(id)?.ok_or_else(bad)?;
  let mut analysis = self.broker_daily_account_analysis_with_archive(pa_id, pa_source, from, to, histories, true)?;
  if analysis.local_account != archive.account || analysis.account != archive.broker_account {
   return Err("Flex与每日收益来源账户不一致".into());
  }
  let report = self.broker_flex_daily_report(id)?;
  amounts::apply(&report, &mut analysis.performance, &mut analysis.calendar)?;
  let pa = self.broker_daily_sources()?.records.into_iter().find(|record| record.id == pa_id)
   .ok_or("须选择已明确绑定的每日TWR来源")?;
  let recent_source = recent::read(&report, &analysis.performance.currency, &pa.to_date, from, to)?;
  recent::append(vec![recent_source], &mut analysis.performance, &mut analysis.calendar)?;
  self.attach_flex_principal(&report, &mut analysis.performance);
  let allowed = analysis.performance.points.iter().filter_map(point_date).collect::<std::collections::BTreeSet<_>>();
  // The selected asset version owns only the actual observations in that range.
  analysis.allocation = None;
  analysis.exposure = None;
  if let Some(day) = report.days.iter().rev().find(|day| allowed.contains(&day.date)) {
   let allocation = allocation::calculate(&archive.account, &report, &day.date)?;
   if allocation.currency != analysis.performance.currency { return Err("Flex与每日收益来源币种不一致".into()); }
   analysis.exposure = Some(nanfeng_core::account_analysis::exposure(
    &analysis.account, &allocation.currency, &archive.id, &day.date,
    allocation.holdings, allocation.net_assets, allocation.cash, None,
   ));
   analysis.allocation = Some(allocation);
  }
  analysis.from_date = allowed.first().cloned();
  analysis.to_date = allowed.last().cloned();
  analysis.archive_pending = false;
  let dates = allowed.into_iter().collect::<Vec<_>>();
  analysis.flex_history = Some(history::apply(&report, &analysis.account, &dates, &mut analysis.rows)?);
  Ok(analysis)
 }
}
