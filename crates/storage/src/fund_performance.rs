//! Derived fund profits over exactly the submitted, replay-verified summary prefix.
use crate::{credentials::KeyRepository,financial_summary::{self,Report},ledger_workflow::Ledger};
use nanfeng_core::{decimal::DecimalValue as D,fund_position_projection::FundPositionProjectionResult as P};
use serde::{Deserialize,Serialize};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Period {pub from_ms:i64,pub to_ms:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PeriodBasis {pub from_fingerprint:String,pub to_fingerprint:String,pub from_cumulative:D,pub to_cumulative:D}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Basis {
 pub market_value:D,pub book_cost:D,pub realized:D,pub cash_dividends:D,
 pub pending_distribution:D,pub reinvestment_income:Option<D>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Row {
 pub group_id:String,pub currency:Option<String>,pub projection_fingerprint:Option<String>,
 pub nav_date_ms:Option<i64>,pub held:Option<D>,pub cumulative:Option<D>,
 pub converted_held:Option<nanfeng_core::fx_reporting::Conversion>,
 pub converted_cumulative:Option<nanfeng_core::fx_reporting::Conversion>,
 pub basis:Option<Basis>,
 pub latest:Option<D>,pub latest_period:Option<Period>,pub latest_issue:Option<String>,
 pub latest_basis:Option<PeriodBasis>,
 pub converted_latest:Option<nanfeng_core::fx_reporting::Conversion>,
 pub issues:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Performance {
 pub version:String,pub summary_fingerprint:String,pub currency:String,pub at_ms:i64,pub known_ms:i64,
 pub held:Option<D>,pub cumulative:Option<D>,pub latest:Option<D>,pub latest_issue:String,pub rows:Vec<Row>,
 pub latest_period:Option<Period>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct OrderSource {
 pub order:nanfeng_core::fund_orders::FundOrder,
 pub confirmations:Vec<nanfeng_core::fund_orders::FundOrderConfirmation>,
 #[serde(default)]pub terminations:Vec<nanfeng_core::fund_orders::FundOrderTermination>,
 pub lifecycle:String,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct OrderPage {
 pub summary_fingerprint:String,pub group_id:String,pub at_ms:i64,pub known_ms:i64,
 pub offset:u32,pub total:u32,pub next_offset:Option<u32>,pub rows:Vec<OrderSource>,
}
/// Request-local, fully replay-verified order sources. Pages share the exact
/// identity, cutoff and prefix; the book never survives a public read request.
pub(crate) struct OrderSourceBook {
 summary_fingerprint:String,at_ms:i64,known_ms:i64,
 groups:std::collections::BTreeMap<String,Vec<OrderSource>>,
}
impl OrderSourceBook {
 pub(crate) fn page(&self,group_id:&str,offset:u32)->Result<OrderPage,String>{
  let sources=self.groups.get(group_id).ok_or("该基金不在本次统计范围")?;
  let total=u32::try_from(sources.len()).map_err(|_|"基金来源数量超出读取范围")?;
  if offset>total{return Err("基金订单来源分页越界".into());}
  let rows=sources.iter().skip(offset as usize).take(20).cloned().collect::<Vec<_>>();
  let end=offset+rows.len() as u32;
  Ok(OrderPage{summary_fingerprint:self.summary_fingerprint.clone(),group_id:group_id.into(),at_ms:self.at_ms,known_ms:self.known_ms,offset,total,next_offset:if end<total{Some(end)}else{None},rows})
 }
}
impl<K:KeyRepository> Ledger<K>{
 pub fn fund_profit_order_sources(&mut self,summary:&Report,group_id:&str,offset:u32)->Result<OrderPage,String>{
  self.fund_profit_order_source_book(summary)?.page(group_id,offset)
 }
 pub(crate) fn fund_profit_order_source_book(&mut self,summary:&Report)->Result<OrderSourceBook,String>{
  let db=self.vault.database();
  let replay=financial_summary::compute(db,&self.owner,&summary.query,&summary.cursor)?;
  if serde_json::to_vec(&replay).map_err(|e|e.to_string())?!=serde_json::to_vec(summary).map_err(|e|e.to_string())?{return Err("基金订单与当前身份的估值来源不一致".into());}
  let scope=summary.query.fund_scope.as_ref().ok_or("基金来源缺少明确统计范围")?;
  let prefix=summary.cursor.funds.as_ref().ok_or("基金来源前缀缺失")?;
  let groups=crate::fund_portfolio::order_source_book(db,&self.owner,&scope.id,prefix,summary.query.at_ms,summary.query.known_ms,scope.nav_max_age_ms,&summary.cursor.cash)?;
  Ok(OrderSourceBook{summary_fingerprint:summary.fingerprint.clone(),at_ms:summary.query.at_ms,known_ms:summary.query.known_ms,groups})
 }
 pub fn fund_performance(&mut self,summary:&Report)->Result<Performance,String>{
  let db=self.vault.database();
  let replay=financial_summary::compute(db,&self.owner,&summary.query,&summary.cursor)?;
  if serde_json::to_vec(&replay).map_err(|e|e.to_string())?!=serde_json::to_vec(summary).map_err(|e|e.to_string())?{
   return Err("基金收益与当前身份的估值来源不一致".into());
  }
  let mut performance=current(db,&self.owner,summary)?;
  add_latest(db,&self.owner,summary,&mut performance)?;
  Ok(performance)
 }
}
pub(crate) fn current(db:&crate::vault::EncryptedDatabase,owner:&str,summary:&Report)->Result<Performance,String>{
  let scope=summary.query.fund_scope.as_ref().ok_or("基金收益缺少明确统计范围")?;
  let portfolio=summary.fund_portfolio.as_ref().ok_or("基金估值尚未读取")?;
  let prefix=summary.cursor.funds.as_ref().ok_or("基金来源前缀缺失")?;
  let (mut income_portfolio,positions)=crate::fund_portfolio::evaluate_with_positions(db,owner,&scope.id,prefix,summary.query.at_ms,summary.query.known_ms,scope.nav_max_age_ms,&summary.cursor.cash)?;
  let reinvestment_incomes=if prefix.distribution_entitlements.is_some(){
   crate::fund_distribution_entitlements::apply_with_income(db,owner,prefix,summary.query.at_ms,summary.query.known_ms,&mut income_portfolio)?
  }else{std::collections::BTreeMap::new()};
  let fx=financial_summary::fx_inputs(db,owner,&summary.cursor)?;
  let zero="0".parse::<D>().map_err(|e|e.to_string())?;
  let mut rows=vec![];
  for value in &portfolio.rows{
   let mut row=Row{group_id:value.group.id.clone(),currency:value.currency.clone(),projection_fingerprint:None,
    nav_date_ms:match &value.nav{nanfeng_core::fund_nav::FundNavResolution::Official{nav_date_ms,..}=>Some(*nav_date_ms),_=>None},
    held:None,cumulative:None,converted_held:None,converted_cumulative:None,basis:None,latest:None,latest_period:None,latest_issue:Some("previous_nav_missing".into()),latest_basis:None,converted_latest:None,issues:vec![]};
   let position=positions.get(&value.group.id).ok_or("基金成本投影未匹配精确统计范围")?;
   if !value.issues.is_empty(){row.issues.push("valuation_incomplete".into());}
   // A fully redeemed, replay-verified zero position needs no new price. Old
   // statement reconciliation and cash settlement gaps remain visible, but do
   // not erase independently confirmed realized proceeds or dividend rights.
   let closed_exact=value.value==Some(zero)&&value.confirmed_shares==Some(zero)&&matches!(&position.projection,P::Ready{projection}if projection.confirmed_shares==zero&&projection.book_cost==zero);
   let amount=if value.issues.is_empty()||closed_exact{value.value}else{None};
   if position.currency_conflict{row.issues.push("projection_currency_mismatch".into());}
   else if let (Some(amount),Some(currency),P::Ready{projection})=(amount,value.currency.as_ref(),&position.projection){
    if projection.owner!=owner||projection.account!=value.group.account||projection.catalog!=value.group.catalog||projection.fund!=value.group.fund||Some(projection.confirmed_shares)!=value.confirmed_shares{
     return Err("基金成本、份额与估值身份不一致".into());
    }
    row.projection_fingerprint=Some(projection.input_fingerprint.clone());
    let pending=value.pending_distribution.as_ref().map(|p|p.amount).unwrap_or(zero);
    let reinvestment_income=if prefix.distribution_entitlements.is_some(){reinvestment_incomes.get(&value.group.id).copied()}else if position.has_reinvestment{None}else{Some(zero)};
    if reinvestment_income.is_none(){row.issues.push("reinvestment_income_not_reconciled".into());}
    let profits=amount.checked_sub_exact(pending).and_then(|market|{
     row.basis=Some(Basis{market_value:market,book_cost:projection.book_cost,realized:projection.realized_pnl,cash_dividends:projection.cash_dividend_entitlement,pending_distribution:pending,reinvestment_income});
     let income=match reinvestment_income{Some(reinvested)=>Some(projection.cash_dividend_entitlement.checked_add_exact(pending)?.checked_add_exact(reinvested)?),None=>None};
     nanfeng_core::fund_performance::calculate(market,projection.book_cost,projection.realized_pnl,income)
    });
    match profits{
     Ok(profits)=>{
      row.held=profits.held;row.cumulative=profits.cumulative;
      row.converted_held=profits.held.map(|v|financial_summary::conversion(&fx,owner,currency,v,&summary.query));
      row.converted_cumulative=profits.cumulative.map(|v|financial_summary::conversion(&fx,owner,currency,v,&summary.query));
      if row.converted_held.as_ref().is_some_and(|v|v.amount.is_none())||row.converted_cumulative.as_ref().is_some_and(|v|v.amount.is_none()){row.issues.push("profit_fx_unavailable".into());}
     },
     Err(_)=>row.issues.push("profit_numeric_limit".into()),
    }
   }else{row.issues.push("cost_projection_unavailable".into());}
   rows.push(row);
  }
  let total=|cumulative:bool|->Option<D>{
   if rows.is_empty(){return None;}
   let values=rows.iter().map(|r|if cumulative{r.converted_cumulative.as_ref()?.amount}else{r.converted_held.as_ref()?.amount}).collect::<Option<Vec<_>>>()?;
   D::checked_sum_exact(&values).ok()
  };
  Ok(Performance{version:"fund-profit-components-v2".into(),summary_fingerprint:summary.fingerprint.clone(),currency:summary.query.currency.clone(),at_ms:summary.query.at_ms,known_ms:summary.query.known_ms,
   held:total(false),cumulative:total(true),latest:None,latest_issue:"period_comparison_not_read".into(),latest_period:None,rows})
}
fn add_latest(db:&crate::vault::EncryptedDatabase,owner:&str,summary:&Report,performance:&mut Performance)->Result<(),String>{
 let prefix=summary.cursor.funds.as_ref().ok_or("基金期间缺来源前缀")?;
 let portfolio=summary.fund_portfolio.as_ref().ok_or("基金期间缺统计范围")?;
 let periods=crate::fund_portfolio::latest_periods(db,owner,prefix,portfolio,summary.query.at_ms,summary.query.known_ms)?;
 let mut endpoints=std::collections::BTreeMap::new();
 for &(from,to) in periods.values(){for at in [from,to]{
  endpoints.entry(at).or_insert_with(||{
   let mut query=summary.query.clone();query.at_ms=at;
   let report=financial_summary::compute(db,owner,&query,&summary.cursor)?;
   current(db,owner,&report)
  });
 }}
 let fx=financial_summary::fx_inputs(db,owner,&summary.cursor)?;
 for row in &mut performance.rows{
  let Some(&(from,to))=periods.get(&row.group_id)else{continue};
  row.latest_period=Some(Period{from_ms:from,to_ms:to});
  let endpoint=|at|endpoints.get(&at).and_then(|p:&Result<Performance,String>|p.as_ref().ok()).and_then(|p|p.rows.iter().find(|r|r.group_id==row.group_id&&r.currency==row.currency&&r.nav_date_ms==Some(at)).and_then(|r|r.cumulative).map(|v|(v,p.summary_fingerprint.clone())));
  let (Some((before,from_fingerprint)),Some((after,to_fingerprint)))=(endpoint(from),endpoint(to))else{row.latest_issue=Some("period_sources_incomplete".into());continue};
  match after.checked_sub_exact(before){
   Ok(value)=>{row.latest=Some(value);row.latest_issue=None;row.latest_basis=Some(PeriodBasis{from_fingerprint,to_fingerprint,from_cumulative:before,to_cumulative:after});row.converted_latest=row.currency.as_ref().map(|currency|financial_summary::conversion(&fx,owner,currency,value,&summary.query));},
   Err(_)=>row.latest_issue=Some("profit_numeric_limit".into()),
  }
 }
 let Some(first)=performance.rows.first().and_then(|r|r.latest_period.clone())else{performance.latest_issue="previous_nav_missing".into();return Ok(())};
 if performance.rows.iter().any(|r|r.latest_period.as_ref()!=Some(&first)){performance.latest_issue="latest_dates_differ".into();return Ok(())}
 performance.latest_period=Some(first);
 if performance.rows.iter().any(|r|r.latest.is_none()){performance.latest_issue="period_sources_incomplete".into();return Ok(())}
 let values=performance.rows.iter().map(|r|r.converted_latest.as_ref().and_then(|v|v.amount)).collect::<Option<Vec<_>>>();
 match values{
  Some(values)=>match D::checked_sum_exact(&values){Ok(value)=>{performance.latest=Some(value);performance.latest_issue.clear();},Err(_)=>performance.latest_issue="profit_numeric_limit".into()},
  None=>performance.latest_issue="period_fx_unavailable".into(),
 }
 Ok(())
}
