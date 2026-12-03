//! Read-only monthly activity evidence; never creates trades or cash events.
use serde::{Serialize,Deserialize};
pub mod history;
pub mod instruments;
use crate::decimal::DecimalValue as D;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Source {pub line:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct NavRow {pub opening:D,pub closing:D,pub change:D,pub source:Source}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Position {pub symbol:String,pub currency:String,pub quantity:D,pub multiplier:D,pub cost_price:D,pub cost_basis:D,pub close_price:D,pub value:D,pub unrealized_profit:D,pub source:Source}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct StockProfit {pub symbol:String,pub prior_quantity:D,pub current_quantity:D,pub position_profit:D,pub transaction_profit:D,pub commission:D,pub other:D,pub total_profit:D,pub source:Source}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Report {#[serde(default)]pub instrument_information:Option<instruments::Information>,pub parser_version:String,pub source_sha256:String,pub period:String,pub account_as_printed:String,pub currency:String,pub nav:std::collections::BTreeMap<String,NavRow>,pub reported_twr_percent:D,pub reported_twr_percent_text:String,pub positions:Vec<Position>,pub stock_profit:Vec<StockProfit>,pub account_binding_required:bool,pub authenticity_verified:bool,pub daily_nav_available:bool,pub issues:Vec<String>,#[serde(default)]pub source_history:Option<history::History>}

fn number(value:&str)->Option<D>{
 let unsigned=value.strip_prefix('-').unwrap_or(value);let integer=unsigned.split('.').next()?;
 if integer.contains(','){let parts:Vec<_>=integer.split(',').collect();if parts[0].is_empty()||parts[0].len()>3||parts.iter().skip(1).any(|p|p.len()!=3){return None}}
 if !unsigned.bytes().all(|b|b.is_ascii_digit()||b==b','||b==b'.'){return None}value.replace(',',"").parse().ok()
}
fn symbol(value:&str)->bool{value.len()<=32&&value.bytes().any(|b|b.is_ascii_uppercase())&&value.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b".-/".contains(&b))}
fn fail()->String{"BROKER_ACTIVITY_PDF_SOURCE_UNSUPPORTED_OR_INCOMPLETE".into()}
/// Produces source evidence only. Masked account suffixes are never promoted to
/// a full broker identity, and printed monthly TWR is never relabeled daily TWR.
pub fn inspect(raw:&[u8],period:&str)->Result<Report,String>{
 let frozen=crate::broker_pdf::inspect(raw,"UNBOUND_LOCAL",period)?;
 if frozen.text.is_empty()||frozen.recognized_period.as_deref()!=Some(period)||!frozen.template_matched{return Err(fail())}
 let tokens:Vec<_>=frozen.text.lines().enumerate().filter_map(|(i,t)|{let t=t.trim();(!t.is_empty()).then_some((i+1,t))}).collect();
 let nav_start=tokens.iter().position(|(_,t)|*t=="Net Asset Value").ok_or_else(fail)?;
 let account=tokens[..nav_start].windows(2).filter(|w|w[0].1=="Account").map(|w|w[1].1).collect::<Vec<_>>();
 if account.len()!=1||account[0].len()>64||!account[0].bytes().all(|b|b.is_ascii_alphanumeric()||b==b'*'){return Err(fail())}
 let currencies=tokens[..nav_start].windows(2).filter(|w|w[0].1=="Base Currency").map(|w|w[1].1).collect::<Vec<_>>();
 if currencies.len()!=1||currencies[0].len()!=3||!currencies[0].bytes().all(|b|b.is_ascii_uppercase()){return Err(fail())}
 let nav_end=tokens.iter().position(|(_,t)|*t=="Change in NAV").ok_or_else(fail)?;
 let mut nav=std::collections::BTreeMap::new();let mut twr=None;let mut twr_text=None;
 for i in nav_start..nav_end{
  let (line,label)=tokens[i];
  if label=="Time Weighted Rate of Return"{let value=tokens.get(i+1).and_then(|(_,t)|t.strip_suffix('%')).and_then(number).ok_or_else(fail)?;if twr.replace(value).is_some(){return Err(fail())}twr_text=Some(tokens[i+1].1.to_owned());}
  if ["Cash","Stock","Interest Accruals","Dividend Accruals","Total"].contains(&label){
   if label=="Total"&&tokens.get(i+1).is_some_and(|(_,t)|["Long","Change"].contains(t)){continue}
   let values=tokens.get(i+1..i+6).and_then(|s|s.iter().map(|(_,t)|number(t)).collect::<Option<Vec<_>>>()).ok_or_else(fail)?;
   if nav.insert(label.to_owned(),NavRow{opening:values[0],closing:values[3],change:values[4],source:Source{line}}).is_some(){return Err(fail())}
  }
 }
 if !nav.contains_key("Total"){return Err(fail())}
 let mut result=Report{instrument_information:Some(instruments::read(&frozen)),parser_version:"ibkr-activity-monthly-evidence-v1".into(),source_history:Some(history::read(&frozen)),source_sha256:frozen.sha256,period:period.into(),account_as_printed:account[0].into(),currency:currencies[0].into(),nav,reported_twr_percent:twr.ok_or_else(fail)?,reported_twr_percent_text:twr_text.ok_or_else(fail)?,positions:vec![],stock_profit:vec![],account_binding_required:true,authenticity_verified:false,daily_nav_available:false,issues:vec!["月度账单未提供每日净资产序列，不能插值为每日收益".into(),"报表收益率按原打印精度保留，非独立日级收益认证".into()]};
 let mut table="";let mut stocks=false;let mut currency="";
 for i in nav_end..tokens.len(){
  let (line,t)=tokens[i];
  match t{
   "Mark-to-Market Performance Summary"=>{if table!="mtm"{stocks=false}table="mtm";continue},
   "Open Positions"=>{if table!="positions"{currency="";stocks=false}table="positions";continue},
   "Cash Report"|"Realized & Unrealized Performance Summary"|"Forex Balances"|"Trades"|"Financial Instrument Information"|"Interest Accruals"|"Withholding Tax"|"Dividends"|"Codes"|"Notes/Legal Notes"=>{table="";stocks=false;continue},
   "Stocks"=>{stocks=true;continue},"Forex"=>{stocks=false;continue},_=>{}
  }
  if !stocks{continue}
  if table=="positions"&&t.len()==3&&t.bytes().all(|b|b.is_ascii_uppercase())&&tokens.get(i+1).is_some_and(|(_,v)|number(v).is_none()){currency=t;continue}
  if !symbol(t){continue}
  if table=="mtm"{
   let Some(values)=tokens.get(i+1..i+10).and_then(|s|s.iter().enumerate().map(|(j,(_,t))|if (j==2||j==3)&&*t=="--"{Some(None)}else{number(t).map(Some)}).collect::<Option<Vec<_>>>())else{if tokens.get(i+1).is_some_and(|(_,v)|number(v).is_some()){return Err(fail())}continue};
   let get=|i:usize|values[i].ok_or_else(fail);
   result.stock_profit.push(StockProfit{symbol:t.into(),prior_quantity:get(0)?,current_quantity:get(1)?,position_profit:get(4)?,transaction_profit:get(5)?,commission:get(6)?,other:get(7)?,total_profit:get(8)?,source:Source{line}});
  }else if table=="positions"&&tokens.get(i+1).is_some_and(|(_,v)|number(v).is_some()){
   let values=tokens.get(i+1..i+8).and_then(|s|s.iter().map(|(_,t)|number(t)).collect::<Option<Vec<_>>>()).ok_or_else(fail)?;
   if currency.is_empty(){return Err(fail())}
   result.positions.push(Position{symbol:t.into(),currency:currency.into(),quantity:values[0],multiplier:values[1],cost_price:values[2],cost_basis:values[3],close_price:values[4],value:values[5],unrealized_profit:values[6],source:Source{line}});
  }
 }
 let mut seen=std::collections::BTreeSet::new();if result.positions.iter().any(|p|!seen.insert((&p.symbol,&p.currency))){return Err(fail())}
 let mut seen=std::collections::BTreeSet::new();if result.stock_profit.iter().any(|p|!seen.insert(&p.symbol)){return Err(fail())}
 for row in result.nav.values(){if row.closing.checked_sub_exact(row.opening).ok()!=Some(row.change){result.issues.push("原打印资产变化与期末减期初存在精度差异，未调整原值".into());break}}
 Ok(result)
}

