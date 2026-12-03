//! Formal-security projections at the existing summary's immutable prefix.
//! Cost, company actions and quotes retain their existing domain owners.
use serde::{Serialize,Deserialize};
use nanfeng_core::{decimal::DecimalValue as D,account_analysis::{funds::FundProfit},security_pnl::{self,Endpoint},trade_executions::TradeExecution};
use std::collections::{BTreeMap,BTreeSet};
use crate::{credentials::KeyRepository,ledger_workflow::Ledger,financial_summary as summary};
const DAY:i64=86400000;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Valuation{pub quote_ms:Option<i64>,pub quote_quality:Option<nanfeng_core::market_intake::Quality>,pub quote_issues:Vec<String>,pub account:String,pub catalog:String,pub instrument:String,pub symbol:String,pub name:String,pub currency:String,pub quantity:Option<D>,pub book_cost:Option<D>,pub value:Option<D>,pub realized:Option<D>,pub unrealized:Option<D>,pub source:String,pub issues:Vec<String>,pub endpoint:Option<Endpoint>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Point{pub at_ms:i64,pub summary_fingerprint:String,pub positions:Vec<Valuation>,pub net_assets:Option<D>,pub issues:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Report{pub version:String,pub accounts:Vec<String>,pub from_ms:i64,pub to_ms:i64,pub rows:Vec<FundProfit>,pub history:Vec<Point>,pub issues:Vec<String>,pub cash:Vec<super::securities_cash::Cash>,pub performance:nanfeng_core::account_analysis::performance::Performance,pub calendar:nanfeng_core::account_analysis::calendar::Calendar,pub allocation:nanfeng_core::account_analysis::allocation::Allocation,pub benchmarks:Vec<nanfeng_core::account_analysis::benchmarks::Comparison>,pub risk:Option<nanfeng_core::account_analysis::risk::Report>,pub scope:Option<crate::fund_portfolio::Scope>,pub principal_source:Option<super::principal_store::Record>,pub principal_return:nanfeng_core::account_analysis::PrincipalReturn,pub principal_dates:Vec<String>,pub from_date:Option<String>,pub to_date:Option<String>}
fn at_date(date:&str,offset:i16)->Result<i64,String>{let d=chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").map_err(|_|"证券日期无效")?;d.and_hms_opt(0,0,0).ok_or("证券日期无效").map(|v|v.and_utc().timestamp_millis()-i64::from(offset)*60000).map_err(str::to_owned)}
type Key=(String,String,String);
pub(super) fn project(db:&crate::vault::EncryptedDatabase,owner:&str,source:&summary::Report,templates:&BTreeMap<Key,TradeExecution>,selected:&BTreeSet<String>)->Result<Point,String>{
 use nanfeng_core::{action_application::{ActionRequest,ActionScope},events::AccountContext,market_intake::Quality};
 let prefix=source.cursor.corporate_actions.as_ref().ok_or("证券分析需要完整持仓来源前缀")?;
 let zero="0".parse::<D>().unwrap();let mut positions=vec![];
 for((account,catalog,instrument),trade)in templates{
  let Some(row)=source.rows.iter().find(|r|&r.account==account)else{return Err("证券账户不在原估值范围".into())};
  let financial=crate::action_application::financial_position_at(db,ActionRequest{scope:ActionScope{context:AccountContext{owner:owner.into(),account:account.clone(),currency:trade.currency.clone()},catalog:catalog.clone(),instrument:instrument.clone(),listing:trade.listing.clone(),listing_revision:trade.listing_revision,unit:"listing_unit".into(),history:None},business_ms:source.query.at_ms,known_ms:source.query.known_ms},prefix).map_err(|_|"证券持仓来源校验失败")?;
  let book=crate::securities::read_book(db,catalog).map_err(|_|"证券身份读取失败")?.snapshot();
  let identity=book.instruments.iter().find(|i|&i.id==instrument).ok_or("证券身份未匹配")?;
  let listing=book.listing_versions.iter().find(|l|l.id==trade.listing&&l.revision==trade.listing_revision).ok_or("上市线来源未匹配")?;
  let mut out=Valuation{quote_ms:None,quote_quality:None,quote_issues:vec![],account:account.clone(),catalog:catalog.clone(),instrument:instrument.clone(),symbol:listing.periods.iter().find(|p|p.from_ms<=source.query.at_ms&&p.to_ms.is_none_or(|to|source.query.at_ms<to)).or_else(||listing.periods.first()).map(|p|p.symbol.clone()).unwrap_or_default(),name:identity.name.clone(),currency:trade.currency.clone(),quantity:None,book_cost:None,value:None,realized:None,unrealized:None,source:String::new(),issues:financial.issue.clone().into_iter().collect(),endpoint:None};
  if financial.action_report.as_ref().is_some_and(|a|a.dividends.iter().any(|d|!d.cash_booked)){out.issues.push("所选估值日期存在尚未关联现金的分红权益".into());}
  if financial.action_report.as_ref().is_some_and(|a|!a.successor_positions.is_empty()||!a.rights_entitlements.is_empty()||!a.merger_cash_receivables.is_empty()){out.issues.push("公司行为含独立权益或后继资产，请先核对其完整归属".into());}
  if let Some(position)=financial.position {
   let quantity=position.settled_quantity.checked_add_exact(position.unsettled_quantity).map_err(|_|"证券份额超过精确范围")?;
   let market=row.markets.iter().find(|m|m.query.catalog==*catalog&&m.instrument.id==*instrument&&m.query.currency==trade.currency);
   out.quote_ms=market.and_then(|m|m.effective_ms);out.quote_quality=market.map(|m|m.quality);out.quote_issues=market.map(|m|m.issues.clone()).unwrap_or_else(||row.issues.clone());
   let post_action_quote_id=row.security_quote_proofs.as_ref().and_then(|p|p.get(&format!("{catalog}:{instrument}"))).cloned();
   let post_action=financial.action_report.as_ref().is_some_and(|a|!a.applied.is_empty());
   let market_ok=market.is_some_and(|m|!m.blocked&&matches!(m.quality,Quality::Estimate|Quality::DeclaredOfficialRealtime|Quality::DeclaredOfficialDelayed))&&(!post_action||post_action_quote_id.is_some());
   let price=market.filter(|_|market_ok).and_then(|m|m.value);
   out.value=if quantity==zero{Some(zero)}else{price.and_then(|p|quantity.checked_mul_lossless(p).ok())};
   out.quantity=Some(quantity);out.book_cost=Some(position.book_cost);out.realized=Some(position.realized_pnl);out.source=position.input_fingerprint.clone();
   out.unrealized=out.value.and_then(|v|v.checked_sub_exact(position.book_cost).ok());
   if out.value.is_none(){out.issues.push("所选日期缺少可核对行情或公司行为后的价格依据".into());}
   out.endpoint=Some(Endpoint{position,price,market_ids:market.filter(|_|market_ok).map(|m|m.selected_ids.clone()).unwrap_or_default(),market_fingerprint:market.filter(|_|market_ok).map(|m|m.input_fingerprint.clone()),post_action_quote_id});
  }
  positions.push(out);
 }
 let mut issues=vec![];let mut values=vec![];
 for row in source.rows.iter().filter(|r|selected.contains(&r.account)){
  issues.extend(row.issues.clone());
  for value in [row.converted_cash.as_ref().and_then(|c|c.amount),row.converted_holdings.as_ref().and_then(|c|c.amount)]{if let Some(v)=value{values.push(v)}else{issues.push(format!("{}的现金或持仓估值缺失",row.label));}}
  if row.term_deposit_principal.is_some_and(|v|v!=zero){if let Some(v)=row.converted_term_deposit_principal.as_ref().and_then(|v|v.amount){values.push(v)}else{issues.push("存款折算来源缺失".into());}}
 }
 if source.fund_portfolio.as_ref().is_some_and(|p|!p.scope.groups.is_empty()){issues.push("此证券范围尚未包含基金平台资产，请在完整基金范围核对组合收益".into());}
 let net_assets=if issues.is_empty(){Some(D::checked_sum_exact(&values).map_err(|_|"账户净资产超过精确范围")?)}else{None};
 Ok(Point{at_ms:source.query.at_ms,summary_fingerprint:source.fingerprint.clone(),positions,net_assets,issues})
}
pub(super) fn trades_at(db:&crate::vault::EncryptedDatabase,owner:&str,source:&summary::Report,selected:&BTreeSet<String>,end:i64)->Result<Vec<TradeExecution>,String>{
 let ids=db.read(|cn|cn.prepare("SELECT id FROM trade_executions WHERE rowid<=?1")?.query_map([source.cursor.trades],|r|r.get::<_,String>(0))?.collect::<Result<BTreeSet<_>,_>>()).map_err(|_|"证券交易前缀读取失败")?;
  let mut trades=vec![];for account in selected{trades.extend(crate::trade_executions::list(db,owner,account).map_err(|_|"证券交易完整性校验失败")?.into_iter().filter(|t|ids.contains(&t.id)&&t.recorded_ms<=source.query.known_ms&&t.trade_ms<=end));}
  if trades.len()>10000{return Err("交易记录超过单次读取范围，请缩短日期范围".into())}
 Ok(trades)
}
pub(super) fn profit_rows(db:&crate::vault::EncryptedDatabase,owner:&str,source:&summary::Report,opening:&Point,closing:&Point,trades:&[TradeExecution],cash:&super::securities_cash::Projection,start:i64,end:i64)->Result<Vec<FundProfit>,String>{
  let mut rows=vec![];let zero="0".parse::<D>().unwrap();let mut comparison_query=source.query.clone();comparison_query.at_ms=end;let comparison_source=if source.query.at_ms==end {source.clone()}else{summary::compute(db,owner,&comparison_query,&source.cursor)?};let comparison_fx=summary::fx_inputs(db,owner,&source.cursor)?;
  for c in &closing.positions{
   let o=opening.positions.iter().find(|o|o.account==c.account&&o.catalog==c.catalog&&o.instrument==c.instrument).ok_or("证券期初身份未匹配")?;
   let mut issues=o.issues.iter().chain(&c.issues).cloned().collect::<Vec<_>>();
   let pnl=security_pnl::calculate(owner,start-1,end,security_pnl::Item{account:c.account.clone(),catalog:c.catalog.clone(),instrument:c.instrument.clone(),currency:c.currency.clone(),opening:o.endpoint.clone(),closing:c.endpoint.clone(),realized_change:None,unrealized_change:None,security_pnl:None,issue:issues.first().cloned()});
   if let Some(issue)=pnl.issue{issues.push(issue)}
   let key=(c.account.clone(),c.catalog.clone(),c.instrument.clone());
   issues.extend(cash.unresolved.get(&c.account).into_iter().flatten().cloned());
   issues.extend(cash.security_issues.get(&key).into_iter().flatten().cloned());
   let allocated=cash.records.iter().filter(|r|r.account==c.account&&r.catalog.as_deref()==Some(c.catalog.as_str())&&r.instrument.as_deref()==Some(c.instrument.as_str())&&r.currency==c.currency).collect::<Vec<_>>();
   let pool=trades.iter().filter(|t|t.account==c.account&&t.catalog==c.catalog&&t.instrument==c.instrument).cloned().collect::<Vec<_>>();let active=nanfeng_core::trade_executions::active_at(&pool,end,source.query.known_ms).map_err(|_|"证券冲销来源校验失败")?;
   let active=active.into_iter().filter(|t|t.trade_ms>=start).collect::<Vec<_>>();
   let sum=|values:Vec<D>|D::checked_sum_exact(&values).map_err(|_|"证券费用超过精确范围");
   let fees=sum(active.iter().map(|t|t.fee).chain(allocated.iter().filter(|r|r.kind=="fee").map(|r|zero.checked_sub_exact(r.amount)).collect::<Result<Vec<_>,_>>().map_err(|_|"证券独立费用超过精确范围")?.into_iter()).collect())?;
   // The original receipt owner has verified these entitlements against the frozen
   // Journal root. Gross/tax are presentation components; profit uses actual cash.
   let net_entitlements=allocated.iter().filter(|r|r.kind=="dividend_net").map(|r|
    serde_json::from_value::<nanfeng_core::action_application::DividendEntitlement>(r.evidence["entitlement"].clone()).map_err(|_|"净分红原权益回执缺失")
   ).collect::<Result<Vec<_>,_>>()?;
   let taxes=sum(active.iter().map(|t|t.tax).chain(allocated.iter().filter(|r|r.kind=="tax").map(|r|zero.checked_sub_exact(r.amount)).collect::<Result<Vec<_>,_>>().map_err(|_|"证券独立税款超过精确范围")?.into_iter()).chain(net_entitlements.iter().map(|e|e.tax)).collect())?;
   let dividends=sum(allocated.iter().filter(|r|r.kind=="dividend").map(|r|r.amount).chain(net_entitlements.iter().map(|e|e.gross)).collect())?;
   let extra=sum(allocated.iter().filter(|r|matches!(r.kind.as_str(),"dividend"|"dividend_net"|"dividend_adjustment"|"tax"|"fee"|"interest"|"payment_in_lieu")).map(|r|r.amount).collect())?;
   let profit=if issues.is_empty(){match pnl.security_pnl.map(|v|v.checked_add_exact(extra)).transpose(){Ok(value)=>value,Err(_)=>{issues.push("证券净收益超过精确范围".into());None}}}else{None};
   let purchases=sum(active.iter().filter(|t|t.side==nanfeng_core::trade_executions::TradeSide::Buy).map(|t|t.quantity.checked_mul_lossless(t.execution_price)).collect::<Result<Vec<_>,_>>().map_err(|_|"证券买入额超过精确范围")?)?;
   let rate=nanfeng_core::account_analysis::security_capital_rate(profit,o.value,purchases)?;
   let mut records:Vec<serde_json::Value>=active.iter().map(|t|serde_json::json!({"kind":"trade","source":{"date_time_text":chrono::DateTime::from_timestamp_millis(t.trade_ms).map(|d|d.to_rfc3339()),"side":if t.side==nanfeng_core::trade_executions::TradeSide::Buy{"BUY"}else{"SELL"},"quantity":t.quantity,"price":t.execution_price,"description":t.source,"fee":t.fee,"tax":t.tax}})).collect();
   records.extend(allocated.iter().map(|r|serde_json::json!({"kind":r.kind,"source":{"date_time_text":chrono::DateTime::from_timestamp_millis(r.at_ms).map(|d|d.to_rfc3339()),"description":match r.kind.as_str(){"dividend"=>"分红现金","dividend_net"=>"净分红现金","dividend_adjustment"=>"原已付分红现金更正","tax"=>"独立税款","fee"=>"独立费用","interest"=>"利息","payment_in_lieu"=>"股息替代款",_=>"现金记录"},"money":{"amount":r.amount,"currency":r.currency},"event_id":r.event.event.id,"evidence":r.evidence}})));
   let category=crate::securities::read_book(db,&c.catalog).map_err(|_|"证券分类读取失败")?.snapshot().instruments.iter().find(|i|i.id==c.instrument).map(|i|match i.kind{nanfeng_core::securities::InstrumentKind::Stock=>"STK",nanfeng_core::securities::InstrumentKind::Etf=>"ETF",nanfeng_core::securities::InstrumentKind::FundUnit=>"UNIT",nanfeng_core::securities::InstrumentKind::Bond=>"BOND",nanfeng_core::securities::InstrumentKind::DepositaryReceipt=>"ADR",nanfeng_core::securities::InstrumentKind::Cash=>"CASH",nanfeng_core::securities::InstrumentKind::Other=>"OTHER"}).unwrap_or("STK").to_owned();
   rows.push(FundProfit{reporting_profit:super::reporting::profit(&comparison_fx,owner,&comparison_source,&c.currency,profit),profit_date:Some(super::fund_ledger::date(end)),conid:format!("{}:{}:{}",c.account,c.catalog,c.instrument),account:c.account.clone(),channel:source.rows.iter().find(|r|r.account==c.account).map(|r|r.label.clone()).unwrap_or_default(),symbol:c.symbol.clone(),name:c.name.clone(),category,currency:c.currency.clone(),closed:c.quantity==Some(zero),profit,realized:pnl.realized_change,unrealized_change:pnl.unrealized_change,dividends:Some(dividends),fees:Some(fees),taxes:Some(taxes),value:c.value,quantity:c.quantity,rate,issues,records});
  }
 Ok(rows)
}
pub(super) fn mixed_rows(db:&crate::vault::EncryptedDatabase,owner:&str,source:&summary::Report,accounts:&BTreeSet<String>,requested_start:Option<i64>,end:i64)->Result<Vec<FundProfit>,String>{
 let trades=trades_at(db,owner,source,accounts,end)?;
 if trades.is_empty(){return Ok(vec![])}
 let local=i64::from(source.query.market_offset)*60000;
 let start=requested_start.unwrap_or((trades.iter().map(|t|t.trade_ms).min().unwrap()+local).div_euclid(DAY)*DAY-local);
 let mut templates=BTreeMap::new();for t in &trades{templates.entry((t.account.clone(),t.catalog.clone(),t.instrument.clone())).or_insert_with(||t.clone());}
 let cash=super::securities_cash::read(db,owner,source,&templates,accounts,start,end)?;
 let point=|at:i64|{let mut query=source.query.clone();query.at_ms=at;let report=summary::compute(db,owner,&query,&source.cursor)?;project(db,owner,&report,&templates,accounts)};
 profit_rows(db,owner,source,&point(start-1)?,&point(end)?,&trades,&cash,start,end)
}
impl<K:KeyRepository> Ledger<K>{
 pub fn ledger_security_account_analysis(&mut self,source:&summary::Report,accounts:&[String],from:&str,to:&str)->Result<Report,String>{
  self.ledger_security_account_analysis_with_benchmarks(source,accounts,from,to,&[])
 }
 pub fn ledger_security_account_analysis_with_benchmarks(&mut self,source:&summary::Report,accounts:&[String],from:&str,to:&str,histories:&[nanfeng_core::account_analysis::benchmarks::RawHistory])->Result<Report,String>{
  super::benchmarks::validate(histories)?;
  self.broker_month_read_identity()?;
  let replay=summary::compute(self.vault.database(),&self.owner,&source.query,&source.cursor)?;
  if serde_json::to_vec(&replay).map_err(|e|e.to_string())?!=serde_json::to_vec(source).map_err(|e|e.to_string())?{return Err("证券分析与原估值来源不一致".into())}
  let selected=accounts.iter().cloned().collect::<BTreeSet<_>>();
  if selected.is_empty()||selected.len()!=accounts.len()||selected.len()>32||selected.iter().any(|a|!source.rows.iter().any(|r|&r.account==a)){return Err("证券账户范围不一致".into())}
  let requested_start=if from.is_empty(){None}else{Some(at_date(from,source.query.market_offset)?)};let end=(at_date(to,source.query.market_offset)?+DAY-1).min(source.query.at_ms);
  let trades=trades_at(self.vault.database(),&self.owner,source,&selected,end)?;
  let earliest=trades.iter().map(|t|t.trade_ms).min().unwrap_or(end);let local=i64::from(source.query.market_offset)*60000;
  let start=requested_start.unwrap_or((earliest+local)/DAY*DAY-local);
  if start<=0||start>end{return Err("证券日期区间无效或晚于原估值截止".into())}
  let mut templates=BTreeMap::new();let mut dates=BTreeSet::from([end]);
  let bucket_end=|at:i64|((at+i64::from(source.query.market_offset)*60000)/DAY)*DAY-i64::from(source.query.market_offset)*60000+DAY-1;
  for t in &trades{templates.entry((t.account.clone(),t.catalog.clone(),t.instrument.clone())).or_insert_with(||t.clone());let at=bucket_end(t.trade_ms);if at>=start&&at<=end{dates.insert(at);}}
  let market_ids=self.vault.database().read(|cn|cn.prepare("SELECT id FROM market_intake_facts WHERE owner=?1 AND kind='input' AND seq<=?2 AND recorded_ms<=?3 ORDER BY seq LIMIT 10001")?.query_map(rusqlite::params![self.owner,source.cursor.market,source.query.known_ms],|r|r.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()).map_err(|_|"证券行情前缀读取失败")?;
  if market_ids.len()>10000{return Err("行情记录超过单次读取范围".into())}
  for id in market_ids{let m=crate::market_intake::load_input(self.vault.database(),&id).map_err(|_|"证券行情来源校验失败")?;if !templates.values().any(|t|t.catalog==m.request.catalog&&t.listing==m.request.listing){continue}if let Some(nanfeng_core::market_intake::Observation::Quote(q))=m.observation{let at=bucket_end(q.effective_ms);if at>=start&&at<=end{dates.insert(at);}}}
  if dates.len()>1200||dates.len().saturating_mul(templates.len())>20000{return Err("证券历史超过单次读取范围，请缩短日期或账户范围".into())}
  let cash=super::securities_cash::read(self.vault.database(),&self.owner,source,&templates,&selected,start,end)?;
  for record in &cash.records {let at=bucket_end(record.at_ms);if at>=start&&at<=end{dates.insert(at);}}
  let mut point=|at:i64|{let mut query=source.query.clone();query.at_ms=at;let s=summary::compute(self.vault.database(),&self.owner,&query,&source.cursor)?;project(self.vault.database(),&self.owner,&s,&templates,&selected)};
  let opening=point(start-1)?;let history=dates.into_iter().map(point).collect::<Result<Vec<_>,String>>()?;let closing=history.last().ok_or("证券历史来源为空")?;
  let rows=profit_rows(self.vault.database(),&self.owner,source,&opening,closing,&trades,&cash,start,end)?;
  let (mut performance,mut calendar,segments)=super::securities_history::series(self.vault.database(),&self.owner,source,&selected,&opening,&history,&cash.records)?;
  let allocation=super::securities_history::allocation(self.vault.database(),&self.owner,source,&selected,closing)?;
  let mut benchmarks=super::benchmarks::read(&performance.account,&performance.currency,&segments,histories)?;
  let scope=source.fund_portfolio.as_ref().filter(|p|p.scope.groups.is_empty()&&p.scope.cash_accounts.iter().cloned().collect::<BTreeSet<_>>()==selected).map(|p|p.scope.clone());
  let mut principal_source=None;let mut principal_return=nanfeng_core::account_analysis::principal_return(None,None);let mut principal_dates=vec![];
  if let Some(scope)=&scope {if let Some((record,basis))=super::principal_store::read(self.vault.database(),&self.owner,scope,&performance.currency,source.query.known_ms)? {
   let mut observations=vec![];
   for p in &mut performance.points {if let (Some(net),Ok(capital))=(p.net_assets,basis.principal_at(p.at_ms)){let profit=net.checked_sub_exact(capital).map_err(|_|"证券本金回报超过精确范围")?;p.principal_return=Some(nanfeng_core::account_analysis::principal_return(Some(profit),Some(capital)));observations.push(nanfeng_core::account_analysis::calendar::PrincipalObservation{account:performance.account.clone(),currency:performance.currency.clone(),at_ms:p.at_ms,principal:capital,net_profit:profit,source:format!("{}:{}",p.source,record.id)});}}
   if let Some(last)=observations.last(){principal_return=nanfeng_core::account_analysis::principal_return(Some(last.net_profit),Some(last.principal));principal_dates.push(super::fund_ledger::date(last.at_ms));}
   for cell in calendar.days.iter_mut().chain(&mut calendar.weeks).chain(&mut calendar.months).chain(&mut calendar.years).chain(&mut calendar.stage){cell.principal=observations.iter().find(|o|o.at_ms==cell.to_ms).and_then(|o|nanfeng_core::account_analysis::principal_return(Some(o.net_profit),Some(o.principal)).rate);}
   super::benchmarks::add_principal(&mut benchmarks,histories,&basis,&observations);principal_source=Some(record);
  }}
  let risk=Some(super::risk::read(&performance.account,&performance.currency,&performance,&benchmarks));
  Ok(Report{version:"ledger-security-analysis-v1".into(),accounts:selected.into_iter().collect(),from_ms:start,to_ms:end,rows,history,issues:vec![],cash:cash.records,performance,calendar,allocation,benchmarks,risk,scope,principal_source,principal_return,principal_dates,from_date:Some(super::fund_ledger::date(start+local)),to_date:Some(super::fund_ledger::date(end+local))})
 }
}
