//! Read-only account analytics. Money is calculated here, never in a UI adapter.
use crate::{broker_flex_statement::StandardMonth,decimal::DecimalValue as D};
use serde::{Serialize,Deserialize};
use std::collections::BTreeSet;
pub mod funds;
pub mod activity;
pub mod principal;
pub mod allocation;
pub mod risk;
pub mod performance;
pub mod benchmarks;
pub mod calendar;
pub mod fund_series;
mod period_rate;
pub mod drawdown;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PrincipalReturn {pub principal:Option<D>,pub net_profit:Option<D>,pub rate:Option<crate::certified_math::RateInterval>,pub issue:Option<String>}
/// Lifetime cumulative return. Date windows are deliberately not an input.
pub fn principal_return(net_profit:Option<D>,principal:Option<D>)->PrincipalReturn{
 let mut out=PrincipalReturn{principal,net_profit,rate:None,issue:None};
 let Some(principal)=principal.filter(|v|v.is_positive()) else{out.issue=Some("当前账户本金缺失或非正，请核对本金来源".into());return out};
 let Some(profit)=net_profit else{out.issue=Some("累计净收益来源尚未完整".into());return out};
 match crate::certified_math::Rat::decimal(profit).div(&crate::certified_math::Rat::decimal(principal)).and_then(|r|r.interval()){
  Ok(rate)=>out.rate=Some(rate),Err(_)=>out.issue=Some("本金收益率超出精确计算范围".into()),
 }
 out
}
/// One source-date exposure observation, distinct from a historical position series.
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Exposure {
 pub account:String,pub currency:String,pub source:String,pub source_date:String,
 pub securities_value:Option<D>,pub net_assets:Option<D>,pub cash:Option<D>,pub financing:Option<D>,
 pub rate:Option<crate::certified_math::RateInterval>,pub issue:Option<String>,
}
pub fn exposure(account:&str,currency:&str,source:&str,source_date:&str,securities_value:Option<D>,net_assets:Option<D>,cash:Option<D>,financing:Option<D>)->Exposure{
 let mut out=Exposure{account:account.into(),currency:currency.into(),source:source.into(),source_date:source_date.into(),securities_value,net_assets,cash,financing,rate:None,issue:None};
 match (securities_value,net_assets){
  (Some(securities),Some(net)) if net.is_positive()=>match crate::certified_math::Rat::decimal(securities).div(&crate::certified_math::Rat::decimal(net)).and_then(|r|r.interval()){
   Ok(rate)=>out.rate=Some(rate),Err(_)=>out.issue=Some("仓位超出精确计算范围".into()),
  },
  (_,Some(net)) if !net.is_positive()=>out.issue=Some("净资产非正，仓位百分比不适用".into()),
  _=>out.issue=Some("缺少同日同币种证券市值或净资产".into()),
 }
 out
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct SecurityProfit {
 pub conid:String,pub symbol:String,pub name:String,pub currency:String,pub category:String,
 pub closed:bool,pub profit:Option<D>,pub realized:Option<D>,pub unrealized_change:Option<D>,
 pub dividends:D,pub fees:D,pub taxes:D,pub value:Option<D>,pub quantity:Option<D>,
 pub capital:Option<D>,pub purchases:D,pub rate:Option<D>,
 pub issues:Vec<String>,pub records:Vec<serde_json::Value>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct BrokerPeriod {pub account:String,pub period:String,pub rows:Vec<SecurityProfit>}
pub fn broker_period(current:&StandardMonth,opening:Option<&StandardMonth>)->Result<BrokerPeriod,String>{
 if opening.is_some_and(|o|o.account!=current.account||o.broker!=current.broker){return Err("账户范围不一致".into())}
 for source in std::iter::once(current).chain(opening){
  if source.positions.iter().any(|p|p.account!=current.account)||source.trades.iter().any(|t|t.account!=current.account)||source.dividends.iter().chain(&source.fees).chain(&source.cash_flows).any(|c|c.account!=current.account){return Err("账户来源行归属不一致".into())}
 }
 let previous=opening.filter(|o|next_month(&o.period).as_deref()==Some(&current.period));
 let mut identities=BTreeSet::new();
 for p in current.positions.iter().chain(previous.into_iter().flat_map(|o|o.positions.iter())){identities.insert((p.conid.clone(),p.currency.clone()));}
 for t in &current.trades{identities.insert((t.conid.clone(),t.currency.clone()));}
 for c in current.dividends.iter().chain(&current.fees).chain(&current.cash_flows){if let Some(id)=&c.conid{identities.insert((id.clone(),c.money.currency.clone()));}}
 let zero=d("0");let mut rows=vec![];
 for (conid,currency) in identities {
  let a=previous.and_then(|o|o.positions.iter().find(|p|p.conid==conid&&p.currency==currency));
  let b=current.positions.iter().find(|p|p.conid==conid&&p.currency==currency);
  let trades:Vec<_>=current.trades.iter().filter(|t|t.conid==conid&&t.currency==currency).collect();
  let symbol=b.or(a).map(|p|p.symbol.clone()).or_else(||trades.first().map(|t|t.symbol.clone())).unwrap_or_else(||conid.clone());
  let mut row=SecurityProfit{conid:conid.clone(),symbol:symbol.clone(),name:b.or(a).and_then(|p|p.description.clone()).unwrap_or(symbol),currency:currency.clone(),category:"STK".into(),closed:b.is_none_or(|p|p.quantity==zero),profit:None,realized:None,unrealized_change:None,dividends:zero,fees:zero,taxes:zero,value:b.map(|p|p.position_value).or(Some(zero)),quantity:b.map(|p|p.quantity).or(Some(zero)),capital:previous.map(|_|a.map(|p|p.position_value).unwrap_or(zero)),purchases:zero,rate:None,issues:vec![],records:vec![]};
  if previous.is_none(){row.issues.push("缺少相邻期初持仓".into())}
  if a.into_iter().chain(b).any(|p|p.quantity.decimal()<zero.decimal()||p.multiplier!=d("1")){row.issues.push("空头或乘数持仓需对应收益模型".into())}
  let mut net_trade=zero;let mut quantity=a.map(|p|p.quantity).unwrap_or(zero);
  for t in trades {
   row.records.push(serde_json::json!({"kind":"trade","source":t}));
   if t.account!=current.account||t.commission.currency!=currency{row.issues.push("成交账户或费用币种待核对".into());continue}
   if t.side!="BUY"&&t.side!="SELL"{row.issues.push("成交方向待核对".into());continue}
   let q=if t.side=="SELL"{D::from_decimal(-t.quantity.decimal().abs())}else{D::from_decimal(t.quantity.decimal().abs())};
   quantity=add(quantity,q)?;
   let gross=q.checked_mul_exact(t.price).map_err(err)?;
   if t.side=="BUY"{row.purchases=add(row.purchases,gross)?;}
   net_trade=add(sub(net_trade,gross)?,sub(t.commission.amount,t.taxes)?)?;
   row.fees=sub(row.fees,t.commission.amount)?;row.taxes=add(row.taxes,t.taxes)?;
  }
  let mut cash_net=zero;
  for c in current.dividends.iter().chain(&current.fees).chain(&current.cash_flows) {
   if c.conid.as_deref()!=Some(&conid)||c.money.currency!=currency{continue}
   if c.account!=current.account{return Err("现金来源账户不一致".into())}
   let is_div=current.dividends.iter().any(|x|x.stable_id==c.stable_id);
   let is_fee=current.fees.iter().any(|x|x.stable_id==c.stable_id);
   let is_tax=matches!(c.source_type.as_str(),"Withholding Tax"|"Other Withholding Taxes");
   if !is_div&&!is_fee&&!is_tax{continue} // external deposits never become income
   row.records.push(serde_json::json!({"kind":if is_div{"dividend"}else if is_tax{"tax"}else{"fee"},"source":c}));
   cash_net=add(cash_net,c.money.amount)?;
   if is_div {row.dividends=add(row.dividends,c.money.amount)?}else if is_tax{row.taxes=sub(row.taxes,c.money.amount)?}else{row.fees=sub(row.fees,c.money.amount)?}
  }
  if previous.is_some()&&quantity!=b.map(|p|p.quantity).unwrap_or(zero){row.issues.push("期间持仓与成交未衔接".into())}
  if current.corporate_actions.iter().any(|c|c.conid==conid){row.issues.push("公司行为成本变动待核对".into())}
  if current.unsupported_positions.iter().any(|p|p.conid==conid)||previous.is_some_and(|o|o.unsupported_positions.iter().any(|p|p.conid==conid))||current.unsupported_trades.iter().any(|t|t.conid==conid){row.issues.push("存在未支持资产来源".into())}
  if row.issues.is_empty(){
   let av=a.map(|p|p.position_value).unwrap_or(zero);let bv=b.map(|p|p.position_value).unwrap_or(zero);
   row.profit=Some(add(add(sub(bv,av)?,net_trade)?,cash_net)?);
   let ac=a.map(|p|p.cost_basis_money).unwrap_or(Some(zero));let bc=b.map(|p|p.cost_basis_money).unwrap_or(Some(zero));
   if let (Some(ac),Some(bc))=(ac,bc){row.realized=Some(add(net_trade,sub(bc,ac)?)?);row.unrealized_change=Some(sub(sub(bv,bc)?,sub(av,ac)?)?)}
  }
  row.rate=profit_rate(&row)?;
  rows.push(row);
 }
 Ok(BrokerPeriod{account:current.account.clone(),period:current.period.clone(),rows})
}
/// Holding-period profit divided by opening market value plus gross purchases.
/// This is a simple security capital return, distinct from account TWR/MWR.
fn profit_rate(row:&SecurityProfit)->Result<Option<D>,String>{
 security_capital_rate(row.profit,row.capital,row.purchases)
}
/// Shared simple capital return; rounding and denominator stay identical to broker reports.
pub fn security_capital_rate(profit:Option<D>,capital:Option<D>,purchases:D)->Result<Option<D>,String>{
 let Some(capital)=capital else{return Ok(None)};let basis=add(capital,purchases)?;
 profit.filter(|_|basis.is_positive()).map(|p|p.decimal().checked_div(basis.decimal()).map(|r|D::from_decimal(r.round_dp(12))).ok_or_else(||"收益率超出计算范围".into())).transpose()
}
pub fn combine_periods(periods:&[BrokerPeriod])->Result<Vec<SecurityProfit>,String>{
 let mut all:std::collections::BTreeMap<(String,String),SecurityProfit>=std::collections::BTreeMap::new();
 for period in periods {
  for row in &period.rows {
   let key=(row.conid.clone(),row.currency.clone());
   if let Some(old)=all.get_mut(&key){
    old.profit=match(old.profit,row.profit){(Some(a),Some(b))=>Some(add(a,b)?),_=>None};
    old.realized=match(old.realized,row.realized){(Some(a),Some(b))=>Some(add(a,b)?),_=>None};
    old.unrealized_change=match(old.unrealized_change,row.unrealized_change){(Some(a),Some(b))=>Some(add(a,b)?),_=>None};
    old.dividends=add(old.dividends,row.dividends)?;old.fees=add(old.fees,row.fees)?;old.taxes=add(old.taxes,row.taxes)?;old.purchases=add(old.purchases,row.purchases)?;
    old.closed=row.closed;old.value=row.value;old.quantity=row.quantity;old.name=row.name.clone();old.symbol=row.symbol.clone();
    old.issues.extend(row.issues.clone());old.issues.sort();old.issues.dedup();old.records.extend(row.records.clone());old.rate=profit_rate(old)?;
   }else{all.insert(key,row.clone());}
  }
 }
 let gap=periods.windows(2).any(|p|next_month(&p[0].period).as_deref()!=Some(&p[1].period));
 for row in all.values_mut(){if gap{row.profit=None;row.realized=None;row.unrealized_change=None;row.rate=None;row.issues.push("所选期间存在月报缺口".into())}}
 Ok(all.into_values().collect())
}
fn err(_:impl std::fmt::Debug)->String{"金额超出精确计算范围".into()}
fn d(s:&str)->D{s.parse().expect("static decimal")}
fn add(a:D,b:D)->Result<D,String>{a.checked_add_exact(b).map_err(err)}
fn sub(a:D,b:D)->Result<D,String>{a.checked_sub_exact(b).map_err(err)}
fn next_month(s:&str)->Option<String>{let (y,m)=s.split_once('-')?;let mut y:u32=y.parse().ok()?;let mut m:u32=m.parse().ok()?;if !(1..=12).contains(&m){return None}m+=1;if m==13{y+=1;m=1}Some(format!("{y:04}-{m:02}"))}
