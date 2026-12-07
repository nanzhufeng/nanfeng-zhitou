//! Source-date calendar projections. Absence never means a zero return.
use crate::{decimal::DecimalValue as D,certified_math::RateInterval};
use serde::{Serialize,Deserialize};
use super::performance::Segment;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PrincipalObservation{pub account:String,pub currency:String,pub at_ms:i64,pub principal:D,pub net_profit:D,pub source:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Contribution{#[serde(default,skip_serializing_if="Option::is_none")]pub reporting_profit:Option<super::funds::ReportingProfit>,pub id:String,pub symbol:String,pub name:String,pub currency:String,pub profit:Option<D>,pub rate:Option<D>,pub closed:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Cell{#[serde(default,skip_serializing_if="Option::is_none")]pub fx_split:Option<crate::account_fx_split::Report>,pub key:String,pub bucket_from_ms:i64,pub bucket_to_ms:i64,pub from_ms:i64,pub to_ms:i64,pub profit:Option<D>,#[serde(default,skip_serializing_if="Option::is_none")]pub source_profit_display:Option<D>,pub twr:Option<RateInterval>,pub mwr:Option<RateInterval>,pub principal:Option<RateInterval>,pub source_dates:Vec<i64>,pub partial:bool,pub issues:Vec<String>,pub contributions:Vec<Contribution>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum DayStatus {Closed,NotDisclosed,Missing}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct DayEvidence {pub id:String,pub account:String,pub group_id:String,pub date_ms:i64,pub status:DayStatus,pub source:String,pub evidence_fingerprint:String,pub published_ms:i64,pub collected_ms:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct OrderEvent{pub id:String,pub order_id:String,pub group_id:String,pub account:String,pub channel:String,pub symbol:String,pub currency:String,pub kind:String,pub lifecycle:String,pub date_role:String,pub at_ms:i64,pub order_date_ms:i64,pub confirmation_date_ms:Option<i64>,pub nav_date_ms:Option<i64>,pub disclosure_date_ms:Option<i64>,pub collected_ms:Option<i64>,pub evidence_fingerprint:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Calendar{#[serde(default)]pub day_evidence:Vec<DayEvidence>,#[serde(default)]pub events:Vec<OrderEvent>,pub account:String,pub currency:String,pub days:Vec<Cell>,pub weeks:Vec<Cell>,pub months:Vec<Cell>,pub years:Vec<Cell>,pub stage:Vec<Cell>}
const DAY:i64=86_400_000;
fn date(at:i64)->Result<jiff::civil::Date,String>{Ok(jiff::Timestamp::from_millisecond(at).map_err(|_|"收益日期无效")?.to_zoned(jiff::tz::TimeZone::UTC).date())}
fn stamp(d:jiff::civil::Date)->Result<i64,String>{Ok(d.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"收益日期无效")?.timestamp().as_millisecond())}
pub(crate) fn boundary(at:i64,kind:u8)->Result<(String,i64,i64),String>{
 let d=date(at)?;
 Ok(match kind{
  0=>(d.to_string(),at,at),
  1=>{let start=at-i64::from(d.weekday().to_monday_zero_offset())*DAY;(date(start)?.to_string(),start,start+6*DAY)},
  2=>(format!("{:04}-{:02}",d.year(),d.month()),stamp(d.first_of_month())?,stamp(d.last_of_month())?),
  _=>{let first=jiff::civil::Date::new(d.year(),1,1).map_err(|_|"收益年份无效")?;let last=jiff::civil::Date::new(d.year(),12,31).map_err(|_|"收益年份无效")?;(d.year().to_string(),stamp(first)?,stamp(last)?)},
 })
}
fn cell(account:&str,currency:&str,key:String,bounds:(i64,i64),segments:&[Segment],principal:&[PrincipalObservation])->Result<Cell,String>{
 let from=segments.first().ok_or("收益来源为空")?.input.from_ms+DAY;let to=segments.last().unwrap().input.to_ms;
 let point=super::performance::summarize(account,currency,segments)?.ok_or("收益来源为空")?;
 let twr=match point.twr{crate::strict_returns::StrictTwrStatus::Certified{interval,..}=>Some(interval),_=>None};
 let observation=principal.iter().find(|p|p.at_ms==to);
 let principal=observation.and_then(|p|super::principal_return(Some(p.net_profit),Some(p.principal)).rate);
 Ok(Cell{fx_split:None,key,bucket_from_ms:bounds.0,bucket_to_ms:bounds.1,from_ms:from,to_ms:to,profit:point.profit,source_profit_display:None,twr,mwr:point.mwr_period,principal,source_dates:segments.iter().map(|s|s.input.to_ms).collect(),partial:from!=bounds.0||to!=bounds.1,issues:point.issues,contributions:vec![]})
}
pub fn build(account:&str,currency:&str,segments:&[Segment],principal:&[PrincipalObservation])->Result<Calendar,String>{
 build_dates(account,currency,segments,principal,false)
}
/// Fund valuations belong to the actual NAV date. A multi-day observation retains
/// its full valuation interval and partial flag; it is never labelled a true zero.
pub fn build_nav_dates(account:&str,currency:&str,segments:&[Segment],principal:&[PrincipalObservation])->Result<Calendar,String>{
 build_dates(account,currency,segments,principal,true)
}
fn build_dates(account:&str,currency:&str,segments:&[Segment],principal:&[PrincipalObservation],nav_dates:bool)->Result<Calendar,String>{
 if principal.len()>10000||principal.iter().any(|p|p.account!=account||p.currency!=currency||p.source.is_empty()||p.at_ms<0||p.at_ms%DAY!=0)||principal.iter().map(|p|p.at_ms).collect::<std::collections::BTreeSet<_>>().len()!=principal.len(){return Err("日历本金来源账户、币种或日期不一致".into())}
 // Validate global identity/order; a gap is retained in aggregate results.
 super::performance::summarize(account,currency,segments)?;
 let mut result=Calendar{day_evidence:vec![],events:vec![],account:account.into(),currency:currency.into(),days:vec![],weeks:vec![],months:vec![],years:vec![],stage:vec![]};
 for kind in 0..4{
  let mut groups:std::collections::BTreeMap<(String,i64,i64),Vec<Segment>>=std::collections::BTreeMap::new();
  for segment in segments{
   let from=segment.input.from_ms.checked_add(DAY).ok_or("收益日期无效")?;let to=segment.input.to_ms;
   if from>to||from%DAY!=0||to%DAY!=0{return Err("日历只接收可核对的来源日期区间".into())}
   let a=boundary(if nav_dates{to}else{from},kind)?;let b=boundary(to,kind)?;
   if a==b{groups.entry(a).or_default().push(segment.clone());}
  }
  let cells=groups.into_iter().map(|((key,from,to),segments)|cell(account,currency,key,(from,to),&segments,principal)).collect::<Result<Vec<_>,String>>()?;
  match kind{0=>result.days=cells,1=>result.weeks=cells,2=>result.months=cells,_=>result.years=cells}
 }
 if let (Some(first),Some(last))=(segments.first(),segments.last()){result.stage.push(cell(account,currency,"阶段".into(),(first.input.from_ms+DAY,last.input.to_ms),segments,principal)?)}
 Ok(result)
}
