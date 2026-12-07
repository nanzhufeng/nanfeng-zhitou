use serde::{Serialize,Deserialize};
use crate::{certified_math::RateInterval,account_analysis::{performance::Performance,calendar::Calendar}};
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct RatePoint{pub at_ms:i64,pub twr:Option<RateInterval>,pub mwr:Option<RateInterval>,pub daily_twr:Option<RateInterval>,pub daily_mwr:Option<RateInterval>,#[serde(default,skip_serializing_if="Option::is_none")]pub original_mwr_cumulative:Option<RateInterval>,pub twr_original:super::Point,pub mwr_original:Option<super::Point>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Series{#[serde(default,skip_serializing_if="Option::is_none")]pub flex_amounts:Option<crate::broker_flex_daily::amounts::Amounts>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub recent_flex_amounts:Vec<crate::broker_flex_daily::amounts::Amounts>,pub origin_date:String,pub twr_sha256:String,pub mwr_sha256:Option<String>,pub basis:String,pub points:Vec<RatePoint>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Projection{pub performance:Performance,pub calendar:Calendar}

use crate::{decimal::DecimalValue as D,certified_math::{Rat,RateInterval as Rate},account_analysis::{performance,calendar},strict_returns::StrictTwrStatus};
fn stamp(s:&str)->Result<i64,String>{Ok(s.parse::<jiff::civil::Date>().map_err(|_|"日源日期无效")?.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"日源日期无效")?.timestamp().as_millisecond())}
fn percent(value:Option<D>)->Option<Rate>{let v=value?;Rat::decimal(v).div(&Rat::int(100)).and_then(|r|r.interval()).ok()}
fn period(report:&super::Report,start:usize,end:usize)->Option<Rate>{
 if start==end{return percent(report.points[end].daily_percent)}
 let last=report.points[end].cumulative_percent?;
 if start==0{return percent(Some(last))}
 let previous=report.points[start-1].cumulative_percent?;
 let numerator=Rat::decimal(last).div(&Rat::int(100)).ok()?.add(&Rat::int(1)).ok()?;
 let denominator=Rat::decimal(previous).div(&Rat::int(100)).ok()?.add(&Rat::int(1)).ok()?;
 if denominator.n<=0{return None}numerator.div(&denominator).and_then(|v|v.sub(&Rat::int(1))).and_then(|v|v.interval()).ok()
}
fn bucket(at:i64,kind:u8)->Result<(String,i64,i64),String>{
 let d=jiff::Timestamp::from_millisecond(at).map_err(|_|"日源日期无效")?.to_zoned(jiff::tz::TimeZone::UTC).date();
 Ok(match kind{0=>(d.to_string(),at,at),1=>{let from=at-i64::from(d.weekday().to_monday_zero_offset())*86400000;(jiff::Timestamp::from_millisecond(from).unwrap().to_zoned(jiff::tz::TimeZone::UTC).date().to_string(),from,from+6*86400000)},2=>(format!("{:04}-{:02}",d.year(),d.month()),stamp(&d.first_of_month().to_string())?,stamp(&d.last_of_month().to_string())?),_=>(d.year().to_string(),stamp(&format!("{}-01-01",d.year()))?,stamp(&format!("{}-12-31",d.year()))?)})
}
fn cell(twr:&super::Report,mwr:Option<&super::Report>,ids:&[usize],key:String,bounds:(i64,i64))->Result<calendar::Cell,String>{
 let a=*ids.first().ok_or("日源为空")?;let b=*ids.last().unwrap();let from=stamp(&twr.points[a].date)?;let to=stamp(&twr.points[b].date)?;
 let rate=period(twr,a,b);let money_rate=mwr.and_then(|r|if a==b{percent(r.points[b].daily_percent)}else if a==0{percent(r.points[b].cumulative_percent)}else{None});
 Ok(calendar::Cell{fx_split:None,key,bucket_from_ms:bounds.0,bucket_to_ms:bounds.1,from_ms:from,to_ms:to,profit:None,source_profit_display:None,twr:rate,mwr:money_rate,principal:None,source_dates:ids.iter().map(|i|stamp(&twr.points[*i].date)).collect::<Result<_,_>>()?,partial:from!=bounds.0||to!=bounds.1,issues:vec!["券商来源收益率；金额盈亏缺少完整资金流与费用依据".into()],contributions:vec![]})
}
/// Project exact source dates into the existing consumers. The certified fields stay unavailable.
pub fn project(twr:&super::Report,mwr:Option<&super::Report>,from:Option<&str>,to:Option<&str>)->Result<Projection,String>{
 if twr.version!=super::VERSION||twr.measure!="TWR"||twr.points.is_empty()||twr.authenticity_verified{return Err("日源TWR版本或口径无效".into())}
 for v in [from,to].into_iter().flatten(){stamp(v)?;}if from.zip(to).is_some_and(|(a,b)|a>b){return Err("起始日期晚于结束日期".into())}
 if let Some(r)=mwr{if r.version!=super::VERSION||r.measure!="MWR"||r.authenticity_verified||r.account!=twr.account||r.currency!=twr.currency||r.points.len()!=twr.points.len()||r.points.iter().zip(&twr.points).any(|(a,b)|a.date!=b.date||a.nav!=b.nav){return Err("TWR与MWR账户、币种、净值或日期范围不一致".into())}}
 let ids=twr.points.iter().enumerate().filter(|(_,p)|from.is_none_or(|v|p.date.as_str()>=v)&&to.is_none_or(|v|p.date.as_str()<=v)).map(|(i,_)|i).collect::<Vec<_>>();
 let mut performance=performance::calculate(&twr.account,&twr.currency,&[])?;let mut calendar=calendar::build(&twr.account,&twr.currency,&[],&[])?;
 performance.from_ms=ids.first().map(|i|stamp(&twr.points[*i].date)).transpose()?;
 let exact_day=ids.len()==1&&from==Some(twr.points[ids[0]].date.as_str())&&to.is_none_or(|end|Some(end)==from);
 let mut series=Series{flex_amounts:None,recent_flex_amounts:vec![],origin_date:twr.points[0].date.clone(),twr_sha256:twr.sha256.clone(),mwr_sha256:mwr.map(|r|r.sha256.clone()),basis:"券商日源；TWR子区间按累计端点换算，MWR采用原报起点累计或确切单日来源".into(),points:vec![]};
 for i in &ids{let p=&twr.points[*i];let at=stamp(&p.date)?;let first=ids[0];let selected_twr=if first==0{percent(p.cumulative_percent)}else{period(twr,first,*i)};
  series.points.push(RatePoint{at_ms:at,twr:selected_twr,mwr:if exact_day{mwr.and_then(|r|percent(r.points[*i].daily_percent))}else if first==0{mwr.and_then(|r|percent(r.points[*i].cumulative_percent))}else{None},daily_twr:percent(p.daily_percent),daily_mwr:mwr.and_then(|r|percent(r.points[*i].daily_percent)),original_mwr_cumulative:mwr.and_then(|r|percent(r.points[*i].cumulative_percent)),twr_original:p.clone(),mwr_original:mwr.map(|r|r.points[*i].clone())});
  performance.points.push(performance::Point{at_ms:at,source:format!("{}:{}",twr.sha256,p.date),net_assets:Some(p.nav),profit:None,source_profit_display:None,twr:StrictTwrStatus::NotAvailable{reason:"券商来源收益率独立保留，未作本软件算法认证".into()},mwr_annualized:crate::strict_xirr::solve(&[]),mwr_period:None,mwr_period_issue:Some("券商MWR独立保留，非本软件XIRR计算".into()),principal_return:None,external_flows:vec![],issues:vec![]});
 }
 for kind in 0..4{let mut groups:std::collections::BTreeMap<(String,i64,i64),Vec<usize>>=std::collections::BTreeMap::new();for i in &ids{groups.entry(bucket(stamp(&twr.points[*i].date)?,kind)?).or_default().push(*i)}let cells=groups.into_iter().map(|((key,a,b),group)|cell(twr,mwr,&group,key,(a,b))).collect::<Result<Vec<_>,String>>()?;match kind{0=>calendar.days=cells,1=>calendar.weeks=cells,2=>calendar.months=cells,_=>calendar.years=cells}}
 if let(Some(first),Some(last))=(ids.first(),ids.last()){calendar.stage.push(cell(twr,mwr,&ids,"阶段".into(),(stamp(&twr.points[*first].date)?,stamp(&twr.points[*last].date)?))?)}
 performance.reported_daily=Some(series);Ok(Projection{performance,calendar})
}
