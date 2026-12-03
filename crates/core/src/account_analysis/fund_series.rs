//! Daily, common-date NAV series for explicitly unchanged, confirmed fund units.
//! Formal orders use their own ledger adapter; screenshots never invent orders.
use serde::{Serialize,Deserialize};
use std::collections::BTreeMap;
use crate::{decimal::DecimalValue as D,portfolio_returns::scoped::Input};
use super::{funds::{Observation,NavHistory},performance::{Performance,Segment},calendar::{Calendar,PrincipalObservation},PrincipalReturn};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Series{#[serde(skip)]pub segments:Vec<Segment>,pub performance:Performance,pub calendar:Calendar,pub principal_return:PrincipalReturn,pub principal_dates:Vec<String>,pub issues:Vec<String>}
fn at(s:&str)->Result<i64,String>{let d=s.parse::<jiff::civil::Date>().map_err(|_|"基金日期无效")?;Ok(d.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"基金日期无效")?.timestamp().as_millisecond())}
fn money_add(a:D,b:D)->Result<D,String>{a.checked_add_exact(b).map_err(|_|"基金序列金额超出精确范围".into())}
fn money_sub(a:D,b:D)->Result<D,String>{a.checked_sub_exact(b).map_err(|_|"基金序列金额超出精确范围".into())}
pub fn calculate(accounts:&[String],observations:&[Observation],histories:&BTreeMap<String,NavHistory>,principal:&[PrincipalObservation],from:Option<&str>,to:Option<&str>)->Result<Series,String>{
 let mut view=calculate_window(accounts,observations,histories,principal,from,to)?;
 if from.is_some()||to.is_some(){let latest=calculate_window(accounts,observations,histories,principal,None,None)?;view.principal_return=latest.principal_return;view.principal_dates=latest.principal_dates;}
 Ok(view)
}
fn calculate_window(accounts:&[String],observations:&[Observation],histories:&BTreeMap<String,NavHistory>,principal:&[PrincipalObservation],from:Option<&str>,to:Option<&str>)->Result<Series,String>{
 let mut selected=accounts.to_vec();selected.sort();selected.dedup();
 if selected.is_empty()||selected.len()!=accounts.len()||selected.len()>32||observations.iter().any(|o|!selected.contains(&o.account)){return Err("基金序列账户范围不一致".into())}
 for d in [from,to].into_iter().flatten(){at(d)?;}if matches!((from,to),(Some(a),Some(b))if a>b){return Err("基金日期范围倒置".into())}
 let account=selected.join(":");let zero:D="0".parse().unwrap();
 let mut result=Series{segments:vec![],performance:super::performance::calculate(&account,"CNY",&[])?,calendar:super::calendar::build(&account,"CNY",&[],&[])?,principal_return:super::principal_return(None,None),principal_dates:vec![],issues:vec![]};
 let mut sources=vec![];
 for id in &selected{
  let source=observations.iter().filter(|o|&o.account==id&&to.is_none_or(|to|o.snapshot.as_of.as_str()<=to)).max_by_key(|o|(&o.snapshot.as_of,o.collected,&o.id));
  let Some(source) = source else {
   let label = observations.iter().find(|o| &o.account == id).map(|o| o.snapshot.channel.as_str());
   result.issues.push(match label {
    Some(label) => format!("{label}：所选日期前缺少已核对的持仓"),
    None => "有渠道缺少已核对的持仓".into(),
   });
   continue;
  };
  let snapshot = &source.snapshot;
  let mut gaps = vec![];
  if !snapshot.unchanged { gaps.push("缺少持仓未变的确认"); }
  if snapshot.unallocated.is_some_and(|v| v != zero) { gaps.push("持仓金额尚未分配完整"); }
  if snapshot.rows.is_empty() { gaps.push("缺少持仓明细"); }
  if snapshot.rows.iter().any(|r| r.shares.is_none()) { gaps.push("缺少已确认的基金份额"); }
  if gaps.is_empty() {
   sources.push(source.clone());
  } else {
   result.issues.push(format!("{}（{}）：{}", snapshot.channel, snapshot.as_of, gaps.join("、")));
  }
 }
 let checked = super::funds::analyze(&sources, histories, None, to)?;
 for source in &sources {
  if checked.iter().any(|r| r.account == source.account && (!r.issues.is_empty() || r.value.is_none())) {
   result.issues.push(format!("{}（{}）：净值、份额或分红调整待核对", source.snapshot.channel, source.snapshot.as_of));
  }
 }
 if !result.issues.is_empty() {
  result.issues.dedup();
  return Ok(result);
 }
 if principal.iter().any(|p|!selected.contains(&p.account)||p.currency!="CNY"||p.source.is_empty()||p.at_ms<0||!p.principal.is_positive()) {return Err("基金本金来源范围无效".into())}
 let start=sources.iter().map(|s|s.snapshot.as_of.as_str()).max().unwrap();
 let mut common:Option<std::collections::BTreeSet<String>>=None;
 for source in &sources{for holding in &source.snapshot.rows{
  let Some(history)=histories.get(&holding.code)else{result.issues.push("基金正式净值尚未取得".into());return Ok(result)};
  let dates=history.points.iter().filter(|p|p.date.as_str()>=start&&to.is_none_or(|to|p.date.as_str()<=to)).map(|p|p.date.clone()).collect::<std::collections::BTreeSet<_>>();
  common=Some(match common{None=>dates,Some(old)=>old.intersection(&dates).cloned().collect()});
 }}
 let dates=common.unwrap_or_default().into_iter().collect::<Vec<_>>();
 if dates.len()<2{result.issues.push("至少需要两个所有所选基金均有正式净值的来源日期".into());return Ok(result)}
 if dates.len()>1201{return Err("基金收益序列超过本次读取范围，请缩小时间区间".into())}
 let mut values=vec![];let mut principal_points=vec![];
 for date in &dates{
  let stamp=at(date)?;let mut total=zero;let mut capital=Some(zero);let mut profit=Some(zero);
  for source in &sources{
   let mut channel_value=zero;
   for holding in &source.snapshot.rows{
    let nav=histories[&holding.code].points.iter().find(|p|&p.date==date).ok_or("基金净值日期未衔接")?.nav;
    channel_value=money_add(channel_value,holding.shares.unwrap().checked_mul_exact(nav).map_err(|_|"基金估值超出精确范围")?)?;
   }
   total=money_add(total,channel_value)?;
   let base=principal.iter().find(|p|p.account==source.account&&p.source==source.id&&Some(p.at_ms)==at(&source.snapshot.as_of).ok());
   if let Some(base)=base{capital=capital.map(|v|money_add(v,base.principal)).transpose()?;profit=profit.map(|v|money_add(v,money_add(base.net_profit,money_sub(channel_value,source.snapshot.total)?)?)).transpose()?;}else{capital=None;profit=None;}
  }
  if let(Some(principal),Some(net_profit))=(capital,profit){principal_points.push(PrincipalObservation{account:account.clone(),currency:"CNY".into(),at_ms:stamp,principal,net_profit,source:sources.iter().map(|s|s.id.as_str()).collect::<Vec<_>>().join(":" )})}
  values.push((stamp,total,date));
 }
 let mut full=vec![];
 for pair in values.windows(2){full.push(Segment{account:account.clone(),currency:"CNY".into(),source:format!("{}:{}",sources.iter().map(|s|s.id.as_str()).collect::<Vec<_>>().join(":"),pair[1].2),input:Input{from_ms:pair[0].0,to_ms:pair[1].0,opening:Some(pair[0].1),closing:Some(pair[1].1),flows:vec![],points:vec![],reviewed:true,approximate_requested:false,issues:vec![],fee_tax_proofs:vec![]}})}
 result.calendar=super::calendar::build_nav_dates(&account,"CNY",&full,&principal_points)?;
 let selected_segments=full.iter().filter(|s|from.is_none_or(|f|s.input.to_ms>=at(f).unwrap_or(i64::MAX))).cloned().collect::<Vec<_>>();
 result.performance=super::performance::calculate(&account,"CNY",&selected_segments)?;result.segments=selected_segments.clone();
 for point in &mut result.performance.points{if let Some(p)=principal_points.iter().find(|p|p.at_ms==point.at_ms){point.principal_return=Some(super::principal_return(Some(p.net_profit),Some(p.principal)))}}
 result.calendar.stage=super::calendar::build_nav_dates(&account,"CNY",&selected_segments,&principal_points)?.stage;
 for cell in result.calendar.days.iter_mut().chain(&mut result.calendar.weeks).chain(&mut result.calendar.months).chain(&mut result.calendar.years).chain(&mut result.calendar.stage){
  let label=|ms:i64|->Result<String,String>{Ok(jiff::Timestamp::from_millisecond(ms).map_err(|_|"净值日期无效")?.to_zoned(jiff::tz::TimeZone::UTC).date().to_string())};
  let opening=label(cell.from_ms-86_400_000)?;let closing=label(cell.to_ms)?;
  for source in &sources{for holding in &source.snapshot.rows{
   let history=&histories[&holding.code];let a=history.points.iter().find(|p|p.date==opening).ok_or("基金期初净值未衔接")?;let b=history.points.iter().find(|p|p.date==closing).ok_or("基金期末净值未衔接")?;
   let shares=holding.shares.unwrap();let value=|nav:D|shares.checked_mul_exact(nav).map_err(|_|"基金贡献金额超过精确范围".to_owned());let beginning=value(a.nav)?;let profit=money_sub(value(b.nav)?,beginning)?;
   let rate=if beginning.is_positive(){profit.decimal().checked_div(beginning.decimal()).map(|r|D::from_decimal(r.round_dp(12)))}else{None};
   cell.contributions.push(super::calendar::Contribution{reporting_profit:None,id:format!("{}:{}",source.account,holding.code),symbol:holding.code.clone(),name:holding.name.clone(),currency:"CNY".into(),profit:Some(profit),rate,closed:false});
  }}
 }
 if let Some(last)=principal_points.last(){result.principal_return=super::principal_return(Some(last.net_profit),Some(last.principal));result.principal_dates=vec![dates.last().unwrap().clone()]}
 if from.is_some_and(|from|from<=dates[0].as_str()){result.issues.push("起点日之前缺少估值，曲线从首个可核对净值之后计算".into())}
 Ok(result)
}
