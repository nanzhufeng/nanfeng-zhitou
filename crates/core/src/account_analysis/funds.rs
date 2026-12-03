use crate::decimal::DecimalValue as D;
use serde::{Serialize,Deserialize};
use std::collections::BTreeMap;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Observation {pub account:String,pub id:String,pub sha256:String,#[serde(default)]pub collected:i64,pub snapshot:Snapshot}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Snapshot {pub version:String,pub channel:String,#[serde(rename="asOf")]pub as_of:String,pub unchanged:bool,pub rows:Vec<Holding>,pub total:D,pub unallocated:Option<D>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Holding {pub code:String,pub name:String,pub amount:D,#[serde(rename="navDate")]pub nav_date:String,pub shares:Option<D>,pub nav:Option<D>,pub held:Option<D>,pub cumulative:Option<D>,#[serde(rename="cumulativeCapital")]pub capital:Option<D>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct NavPoint {pub date:String,pub nav:D,pub event:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct NavHistory {pub code:String,pub points:Vec<NavPoint>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ReportingProfit {pub source:String,pub conversion:crate::fx_reporting::Conversion}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct FundProfit {
 #[serde(default,skip_serializing_if="Option::is_none")]pub reporting_profit:Option<ReportingProfit>,
 #[serde(default)]pub profit_date:Option<String>,pub conid:String,pub account:String,pub channel:String,pub symbol:String,pub name:String,pub category:String,pub currency:String,pub closed:bool,
 pub profit:Option<D>,pub realized:Option<D>,pub unrealized_change:Option<D>,pub dividends:Option<D>,pub fees:Option<D>,pub taxes:Option<D>,pub value:Option<D>,pub quantity:Option<D>,pub rate:Option<D>,pub issues:Vec<String>,pub records:Vec<serde_json::Value>,
}
pub fn analyze(observations:&[Observation],histories:&BTreeMap<String,NavHistory>,from:Option<&str>,to:Option<&str>)->Result<Vec<FundProfit>,String>{
 for date in [from,to].into_iter().flatten(){valid_date(date)?}
 if matches!((from,to),(Some(a),Some(b)) if a>b){return Err("日期范围倒置".into())}
 if observations.len()>128||histories.len()>256{return Err("基金分析来源超出本次范围".into())}
 for (code,h) in histories {
  if &h.code!=code||h.points.len()>20000{return Err("净值身份或数量无效".into())}
  let mut previous="";for point in &h.points{valid_date(&point.date)?;if point.date.as_str()<=previous||!point.nav.is_positive(){return Err("净值日期或金额无效".into())}previous=&point.date;}
 }
 let zero=super::d("0");let mut channels:BTreeMap<&str,Vec<&Observation>>=BTreeMap::new();
 for s in observations {
  valid_date(&s.snapshot.as_of)?;
  if s.snapshot.version!="fund-assets-screenshot-v1"||s.account.is_empty()||s.snapshot.rows.len()>100{return Err("基金截图来源无效".into())}
  let mut total=s.snapshot.unallocated.unwrap_or(zero);for row in &s.snapshot.rows{total=super::add(total,row.amount)?;if row.shares.is_some_and(|v|v.decimal()<zero.decimal()){return Err("基金份额不能为负".into())}}
  if total!=s.snapshot.total{return Err("基金截图总额与逐项不一致".into())}
  if to.is_none_or(|d|s.snapshot.as_of.as_str()<=d){channels.entry(&s.account).or_default().push(s);}
 }
 let mut result=vec![];
 for (account,mut sources) in channels {
  sources.sort_by(|a,b|a.snapshot.as_of.cmp(&b.snapshot.as_of).then(a.collected.cmp(&b.collected)).then(a.id.cmp(&b.id)));
  let latest=sources.last().unwrap();let mut identities=BTreeMap::new();
  for source in &sources {let mut ids=std::collections::BTreeSet::new();for row in &source.snapshot.rows{valid_date(&row.nav_date)?;if row.code.len()!=6||!row.code.bytes().all(|b|b.is_ascii_digit())||!ids.insert(&row.code)||row.amount.decimal()<zero.decimal(){return Err("基金代码、金额或重复身份无效".into())}identities.insert(row.code.clone(),(*source,row));}}
  for (code,(source,row)) in identities {
   let closed=!latest.snapshot.rows.iter().any(|r|r.code==code);
   let mut r=FundProfit{reporting_profit:None,profit_date:None,conid:format!("{account}:{code}"),account:account.into(),channel:source.snapshot.channel.clone(),symbol:code.clone(),name:row.name.clone(),category:"FUND".into(),currency:"CNY".into(),closed,profit:None,realized:None,unrealized_change:None,dividends:None,fees:None,taxes:None,value:None,quantity:row.shares,rate:None,issues:vec![],records:sources.iter().filter_map(|s|s.snapshot.rows.iter().find(|x|x.code==code).map(|holding|serde_json::json!({"kind":"fund_observation","source":{"date_time_text":s.snapshot.as_of,"description":s.snapshot.channel,"quantity":holding.shares,"money":{"currency":"CNY","amount":holding.amount},"original_id":s.id,"sha256":s.sha256}}))).collect()};
   if closed{r.issues.push("已赎回基金保留历史来源；赎回后的累计收益需确认记录".into());result.push(r);continue}
   let h=histories.get(&code);let base=h.and_then(|h|h.points.iter().find(|p|p.date==row.nav_date));let end=h.and_then(|h|h.points.iter().rev().find(|p|to.is_none_or(|d|p.date.as_str()<=d)));
   if !source.snapshot.unchanged{r.issues.push("期间持仓发生变动，请核对最新交易或截图".into())}
   if let (Some(base),Some(end))=(base,end){
    if from.is_some_and(|start|end.date.as_str()<start){r.issues.push("最新披露净值早于所选区间".into())}
    if base.date>end.date||row.nav.is_some_and(|n|n!=base.nav){r.issues.push("截图净值与披露来源不一致".into())}
    if h.unwrap().points.iter().any(|p|p.date>base.date&&p.date<=end.date&&!p.event.trim().is_empty()){r.issues.push("期间存在分红或份额调整，请核对确认记录".into())}
    let value_at=|nav:D|->Result<D,String>{if let Some(shares)=row.shares{shares.checked_mul_exact(nav).map_err(super::err)}else{row.amount.decimal().checked_mul(nav.decimal()).and_then(|n|n.checked_div(base.nav.decimal())).map(|n|D::from_decimal(n.round_dp(8))).ok_or_else(||"基金估值超出计算范围".into())}};
    if row.shares.is_some(){let delta=super::sub(value_at(base.nav)?,row.amount)?;if delta.decimal().abs()>super::d("0.02").decimal(){r.issues.push("截图份额、净值与金额不一致".into())}}
    if r.issues.is_empty(){
     let value=value_at(end.nav)?;r.value=Some(value);r.profit_date=Some(end.date.clone());let delta=super::sub(value,row.amount)?;
     if let Some(start)=from {
      if start<base.date.as_str(){r.issues.push("区间开始早于已确认持仓来源".into())}
      else if let Some(start_point)=h.unwrap().points.iter().rev().find(|p|p.date.as_str()<start).or_else(||h.unwrap().points.iter().find(|p|p.date.as_str()==start)){let opening=value_at(start_point.nav)?;r.profit=Some(super::sub(value,opening)?);if opening.is_positive(){r.rate=ratio(r.profit.unwrap(),opening)?}}
     }else{r.profit=row.cumulative.map(|v|super::add(v,delta)).transpose()?;if let (Some(p),Some(c))=(r.profit,row.capital.filter(|c|c.is_positive())){r.rate=ratio(p,c)?}}
    }
   }else{
    // An actual screenshot observation remains readable without a quote response.
    if from.is_none()&&to.is_none_or(|d|d>=row.nav_date.as_str()){r.value=Some(row.amount);r.profit_date=Some(row.nav_date.clone());r.profit=row.cumulative;if let(Some(p),Some(c))=(r.profit,row.capital.filter(|c|c.is_positive())){r.rate=ratio(p,c)?}}
    r.issues.push("最新净值未完整取得，保留原截图日期结果".into());
   }
   result.push(r);
  }
 }
 Ok(result)
}
fn ratio(a:D,b:D)->Result<Option<D>,String>{a.decimal().checked_div(b.decimal()).map(|r|Some(D::from_decimal(r.round_dp(12)))).ok_or_else(||"收益率超出范围".into())}
fn valid_date(s:&str)->Result<(),String>{if s.len()==10&&s.parse::<jiff::civil::Date>().is_ok(){Ok(())}else{Err("基金日期无效".into())}}
