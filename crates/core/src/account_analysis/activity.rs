//! Source-reported monthly MTM. Never constructs Flex, trades or daily NAV.
use crate::{broker_activity_pdf::Report,decimal::DecimalValue as D};
use serde::{Serialize,Deserialize};
use super::performance::Segment;
use crate::broker_activity_pdf::instruments::{self,Contract};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Month {pub raw_id:String,pub raw_sha256:String,pub report:Report}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Profit {
 pub conid:String,pub symbol:String,pub name:String,pub currency:String,pub category:String,
 pub profit_basis:String,pub closed:bool,pub profit:Option<D>,pub realized:Option<D>,pub unrealized_change:Option<D>,
 pub dividends:Option<D>,pub fees:Option<D>,pub taxes:Option<D>,pub value:Option<D>,pub quantity:Option<D>,
 pub capital:Option<D>,pub purchases:Option<D>,pub rate:Option<D>,pub issues:Vec<String>,pub records:Vec<serde_json::Value>,
 #[serde(default)]pub activity_instruments:Vec<Contract>,
 #[serde(default)]pub activity_trade_sources:Vec<crate::broker_activity_pdf::history::Trade>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub flex_history:Option<crate::broker_flex_daily::history::Security>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Projection {pub allocation:Option<super::allocation::Allocation>,pub rows:Vec<Profit>,pub activity_history:Vec<Month>,pub from_date:Option<String>,pub to_date:Option<String>,pub issues:Vec<String>}
fn bounds(period:&str)->Result<(jiff::civil::Date,jiff::civil::Date),String>{
 let first=format!("{period}-01").parse::<jiff::civil::Date>().map_err(|_|"月报日期无效")?;
 Ok((first,first.last_of_month()))
}
fn day(value:&str)->Result<jiff::civil::Date,String>{if value.len()!=10{return Err("日期范围无效".into())}value.parse::<jiff::civil::Date>().map_err(|_|"日期范围无效".into())}
pub fn project(account:&str,months:&[Month],from:Option<&str>,to:Option<&str>)->Result<Projection,String>{
 if account.is_empty()||months.len()>1200{return Err("月报账户或数量无效".into())}
 let from=from.map(day).transpose()?;let to=to.map(day).transpose()?;
 if matches!((from,to),(Some(a),Some(b)) if a>b){return Err("起始日期不能晚于结束日期".into())}
 let mut seen=std::collections::BTreeSet::new();let mut last=None;let mut history=vec![];
 for m in months{
  let (a,b)=bounds(&m.report.period)?;
  if m.raw_id.is_empty()||!seen.insert(&m.raw_id)||m.raw_sha256!=m.report.source_sha256||last.is_some_and(|p|a<=p)||!m.report.nav.contains_key("Total")||m.report.daily_nav_available||m.report.authenticity_verified{return Err("月报来源身份或顺序无效".into())}
  if let Some(h)=&m.report.source_history{if h.version!="ibkr-activity-history-evidence-v1"||h.trades.iter().any(|t|t.source.sha256!=m.raw_sha256)||h.cash.iter().any(|c|c.source.sha256!=m.raw_sha256)||h.unreadable.iter().any(|r|r.source.sha256!=m.raw_sha256){return Err("月报历史来源指纹不一致".into())}}
  if let Some(info)=&m.report.instrument_information{if info.version!="ibkr-activity-instrument-evidence-v1"||info.rows.iter().any(|c|c.source.sha256!=m.raw_sha256)||info.unreadable.iter().any(|c|c.source.sha256!=m.raw_sha256){return Err("月报合约来源指纹不一致".into())}}
  last=Some(a);if from.is_none_or(|v|a>=v)&&to.is_none_or(|v|b<=v){history.push(m.clone())}
 }
 let mut issues=vec!["月报未提供每日净资产及完整同日资金流，日收益、资金加权和本金收益待补来源".into()];
 let gap=history.windows(2).any(|pair|bounds(&pair[0].report.period).ok().and_then(|(_,b)|b.tomorrow().ok())!=bounds(&pair[1].report.period).ok().map(|(a,_)|a));
 if gap{issues.push("所选期间存在月报缺口，累计期间盈亏不合计".into())}
 let mut rows:std::collections::BTreeMap<String,Profit>=std::collections::BTreeMap::new();
 let mut final_keys=std::collections::BTreeSet::new();
 for month in &history{
  final_keys.clear();
  let report=&month.report;
  for p in &report.stock_profit{
   // MTM has no multiplier/Conid cell: only a unique printed symbol may link.
   let unique_mtm=report.stock_profit.iter().filter(|r|r.symbol==p.symbol).count()==1;
   let contract=unique_mtm.then(||instruments::unique(report.instrument_information.as_ref(),&p.symbol,None)).flatten();
   let key=contract.map(|c|format!("activity:contract:{}",serde_json::json!([c.conid,c.multiplier,c.security_id,c.instrument_type]))).unwrap_or_else(||format!("activity:source:{}:{}:{}",month.raw_id,month.raw_sha256,p.source.line));
   final_keys.insert(key.clone());
   let position=contract.and_then(|c|{let mut matches=report.positions.iter().filter(|h|h.symbol==p.symbol&&h.multiplier==c.multiplier);let first=matches.next()?;matches.next().is_none().then_some(first)});
   let row=rows.entry(key.clone()).or_insert_with(||Profit{conid:key,symbol:p.symbol.clone(),name:p.symbol.clone(),currency:report.currency.clone(),category:contract.map(instruments::category).unwrap_or("SECURITY").into(),profit_basis:"reported_mtm".into(),closed:false,profit:Some("0".parse().unwrap()),realized:None,unrealized_change:None,dividends:None,fees:Some("0".parse().unwrap()),taxes:None,value:None,quantity:None,capital:None,purchases:None,rate:None,issues:vec!["月度按市值计价（MTM），不是逐笔已实现盈亏；分红及税款未完整归属".into()],records:vec![],activity_instruments:vec![],activity_trade_sources:vec![],flex_history:None});
   if row.currency!=report.currency{return Err("月报基准币种变化，不能直接合计".into())}
   row.symbol=p.symbol.clone();
   if let Some(c)=contract{row.activity_instruments.push(c.clone())}else if row.activity_instruments.is_empty()&&row.issues.len()==1{row.issues.push("原报合约身份缺失或有歧义，仅保留本月来源，不按代码跨月合并".into())}
   // A printed trade remains source evidence; exact currency/symbol only, no cash-name inference.
   if unique_mtm&&report.instrument_information.as_ref().is_none_or(|i|i.rows.iter().filter(|c|c.symbol==p.symbol).count()<=1){if let Some(h)=&report.source_history{row.activity_trade_sources.extend(h.trades.iter().filter(|t|t.category=="Stocks"&&t.symbol==p.symbol&&t.currency==row.currency).cloned());}}
   row.profit=Some(row.profit.unwrap().checked_add_exact(p.total_profit).map_err(|_|"月度盈亏超出精确计算范围")?);
   row.fees=Some(row.fees.unwrap().checked_sub_exact(p.commission).map_err(|_|"月度佣金超出精确计算范围")?);
   row.closed=p.current_quantity.to_string()=="0";row.quantity=Some(p.current_quantity);
   row.value=position.filter(|h|h.currency==report.currency).map(|h|h.value);
   row.records.push(serde_json::json!({"kind":"broker_monthly_mtm","source":{"report_date":bounds(&report.period)?.1.to_string(),"period":report.period,"position_profit":p.position_profit,"transaction_profit":p.transaction_profit,"commission":p.commission,"other":p.other,"money":p.total_profit,"source_line":p.source.line,"source_sha256":month.raw_sha256}}));
  }
 }
 // Absence of the exact source contract cannot inherit another contract's value
 // or serve as proof that the old holding was sold.
 for (key,row) in &mut rows{if !final_keys.contains(key){row.value=None;row.quantity=None;row.issues.push("所选期末未找到同一合约的持仓依据".into())}}
 if gap{for row in rows.values_mut(){row.profit=None;row.issues.push("所选期间存在月报缺口".into())}}
 let actual_from=history.first().map(|m|bounds(&m.report.period).map(|(a,_)|a.to_string())).transpose()?;
 let actual_to=history.last().map(|m|bounds(&m.report.period).map(|(_,b)|b.to_string())).transpose()?;
 if from.is_some_and(|v|actual_from.as_deref()!=Some(v.to_string().as_str()))||to.is_some_and(|v|actual_to.as_deref()!=Some(v.to_string().as_str())){issues.push("当前来源仅支持完整自然月；所选首尾缺少日级估值".into())}
 let allocation=history.last().map(|m|super::allocation::activity::calculate(account,&m.report)).transpose()?;
 Ok(Projection{allocation,rows:rows.into_values().collect(),activity_history:history,from_date:actual_from,to_date:actual_to,issues})
}
pub fn segments(account:&str,months:&[Month])->Result<Vec<Segment>,String>{
 months.iter().map(|m|{let (from,to)=bounds(&m.report.period)?;let stamp=|d:jiff::civil::Date|d.to_zoned(jiff::tz::TimeZone::UTC).unwrap().timestamp().as_millisecond();let nav=m.report.nav.get("Total").ok_or("月报缺少净资产")?;
  Ok(Segment{account:account.into(),currency:m.report.currency.clone(),source:m.raw_id.clone(),input:crate::portfolio_returns::scoped::Input{from_ms:stamp(from)-86_400_000,to_ms:stamp(to),opening:Some(nav.opening),closing:Some(nav.closing),flows:vec![],points:vec![],reviewed:false,approximate_requested:false,issues:vec!["月度净资产含资金流；缺少完整资金流与每日估值，不推算收益".into()],fee_tax_proofs:vec![]}})
 }).collect()
}
