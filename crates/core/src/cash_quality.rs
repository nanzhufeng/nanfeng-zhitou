//! Source-bound company cash research. No provider, private ledger, persistence or investment rating.
use crate::{decimal::DecimalValue as D,identity::valid_id,research::ResearchScope};
use num_bigint::BigInt;
use rust_decimal::Decimal;
use serde::{Deserialize,Serialize};
use std::collections::BTreeMap;
pub mod growth;

pub const ALGORITHM:&str="cash-quality-v1";
pub const DISPLAY_SCALE:u32=8;
const MAX_MS:i64=253402300799999;

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashSeries{
 pub scope:ResearchScope,pub currency:String,pub accounting_basis:String,pub share_basis:String,
 pub fiscal_definition:String,pub provider:String,pub income_comparable:bool,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum PeriodKind{Annual,IndependentQuarter,YearToDate}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashPeriod{pub start:String,pub end:String,pub fiscal_year:String,pub kind:PeriodKind}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum UnitScale{Units,Thousands,Millions,Billions}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum SourceQuality{Available,Missing,Stale,Conflict,Unavailable}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashSnapshot{
 pub id:String,pub series:CashSeries,pub period:CashPeriod,pub amount_scale:UnitScale,pub share_scale:UnitScale,
 pub operating:Option<D>,pub cash_capex:Option<D>,pub diluted_shares:Option<D>,pub share_compensation:Option<D>,
 pub net_income:Option<D>,pub revenue:Option<D>,pub source_record:String,pub document_sha256:String,
 pub observed_ms:i64,pub published_ms:Option<i64>,pub recorded_ms:i64,pub quality:SourceQuality,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum CashWindow{Annual,Quarter,Ttm}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Applicability{Applicable,Unknown,Financial,Reit,OtherUnsupported}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashQuery{
 pub series:CashSeries,pub window:CashWindow,pub period_end:String,pub as_of_ms:i64,pub known_ms:i64,
 /// Positive absolute threshold in normalized reporting-currency units. Never a rating threshold.
 pub near_zero:D,pub applicability:Applicability,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum OutcomeStatus{Ready,Partial,Missing,InsufficientHistory,Stale,SourceConflict,NotApplicable,ApplicabilityUnknown}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum MetricState{Available,Missing,NonPositiveDenominator,NearZeroDenominator,NotComparable}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashMetric{pub value:Option<D>,pub state:MetricState}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashValues{
 /// All amounts are normalized to currency units; shares are normalized to single shares.
 pub operating:Option<D>,pub cash_capex:Option<D>,pub free_cash:Option<D>,pub diluted_shares:Option<D>,
 pub share_compensation:Option<D>,pub net_income:Option<D>,pub revenue:Option<D>,pub per_share:CashMetric,
 pub sbc_to_fcf_percent:CashMetric,pub cfo_to_income:CashMetric,pub fcf_to_income:CashMetric,pub capex_to_revenue_percent:CashMetric,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashOutcome{
 pub algorithm:String,pub series:CashSeries,pub window:CashWindow,pub status:OutcomeStatus,
 pub period_start:Option<String>,pub period_end:String,pub days:u16,pub inputs:Vec<CashSnapshot>,pub values:Option<CashValues>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashHistoryPoint{pub gap_before:bool,pub outcome:CashOutcome}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashHistory{pub algorithm:String,pub from:String,pub three_year_from:String,pub to:String,pub points:Vec<CashHistoryPoint>}

pub(crate) fn years_before(end:&str,years:i32)->Result<String,CashError>{
 let year=end[..4].parse::<i32>().map_err(|_|CashError::InvalidQuery)?-years;
 if year<1970{return Ok("1970-01-01".into())}
 let candidate=format!("{year}{}",&end[4..]);
 if date(&candidate).is_some(){Ok(candidate)}else if end.ends_with("02-29"){Ok(format!("{year}-02-28"))}else{Err(CashError::InvalidQuery)}
}
/// Actual report endpoints only. Missing periods break the line; no interpolation,
/// no consensus EPS, and each point uses the same PIT and single-period engine.
pub fn read_cash_history(snapshots:&[CashSnapshot],q:&CashQuery)->Result<CashHistory,CashError>{
 let selected=calculate_cash_quality(snapshots,q)?;
 let from=years_before(&q.period_end,5)?;let three_year_from=years_before(&q.period_end,3)?;
 let kind=if q.window==CashWindow::Annual{PeriodKind::Annual}else{PeriodKind::IndependentQuarter};
 let mut ends:std::collections::BTreeSet<String>=snapshots.iter().filter(|p|p.series==q.series&&p.period.kind==kind&&p.period.end>from&&p.period.end<=q.period_end&&p.observed_ms<=q.as_of_ms&&p.recorded_ms<=q.known_ms).map(|p|p.period.end.clone()).collect();
 ends.insert(q.period_end.clone());if ends.len()>64{return Err(CashError::TooManySnapshots)}
 let mut points=Vec::<CashHistoryPoint>::new();
 for end in ends{
  let outcome=if end==q.period_end{selected.clone()}else{let mut at=q.clone();at.period_end=end;calculate_cash_quality(snapshots,&at)?};
  let usable=|o:&CashOutcome|o.values.as_ref().is_some_and(|v|v.per_share.state==MetricState::Available);
  let gap_before=points.last().is_some_and(|previous|{
   let latest=outcome.inputs.last();
   !usable(&previous.outcome)||!usable(&outcome)||latest.is_none_or(|p|date(&p.period.start)!=date(&previous.outcome.period_end).map(|d|d+1))
  });
  points.push(CashHistoryPoint{gap_before,outcome});
 }
 Ok(CashHistory{algorithm:ALGORITHM.into(),from,three_year_from,to:q.period_end.clone(),points})
}
#[derive(Clone,Debug,PartialEq,Eq,thiserror::Error)]
pub enum CashError{
 #[error("现金质量查询口径或时点无效")]InvalidQuery,
 #[error("财报快照期间、数值、来源或时点无效")]InvalidSnapshot,
 #[error("同一财报快照记录号对应不同内容")]ConflictingRecord,
 #[error("财报快照超过读取上限")]TooManySnapshots,
 #[error("现金质量十进制运算超限")]Arithmetic,
}
fn text(s:&str,max:usize)->bool{!s.trim().is_empty()&&s.len()<=max&&!s.chars().any(char::is_control)}
fn time(ms:i64)->bool{(0..=MAX_MS).contains(&ms)}
pub(crate) fn date(s:&str)->Option<i64>{
 if s.len()!=10{return None}let parsed=s.parse::<jiff::civil::Date>().ok()?;
 if parsed.year()<1970||parsed.to_string()!=s{return None}
 Some(format!("{s}T00:00:00Z").parse::<jiff::Timestamp>().ok()?.as_millisecond()/86400000)
}
fn days(p:&CashPeriod)->Option<u16>{u16::try_from(date(&p.end)?.checked_sub(date(&p.start)?)?.checked_add(1)?).ok()}
fn valid_series(s:&CashSeries)->bool{
 valid_id(&s.scope.owner)&&valid_id(&s.scope.catalog)&&valid_id(&s.scope.entity)
 &&s.currency.len()==3&&s.currency.bytes().all(|b|b.is_ascii_uppercase())
 &&text(&s.accounting_basis,256)&&text(&s.share_basis,256)&&text(&s.fiscal_definition,256)&&text(&s.provider,128)
}
pub fn validate_cash_snapshot(p:&CashSnapshot)->Result<(),CashError>{
 let duration=days(&p.period).ok_or(CashError::InvalidSnapshot)?;
 let duration_ok=match p.period.kind{PeriodKind::Annual=>(350..=380).contains(&duration),PeriodKind::IndependentQuarter=>(70..=110).contains(&duration),PeriodKind::YearToDate=>(1..=380).contains(&duration)};
 if !valid_id(&p.id)||!valid_series(&p.series)||!duration_ok||!text(&p.period.fiscal_year,64)
 ||!valid_id(&p.source_record)||p.document_sha256.len()!=64||!p.document_sha256.bytes().all(|b|b.is_ascii_hexdigit())
 ||!time(p.observed_ms)||!time(p.recorded_ms)||p.observed_ms>p.recorded_ms
 ||p.published_ms.is_some_and(|v|!time(v)||v>p.observed_ms)
 ||date(&p.period.end).is_none_or(|d|d*86400000>p.observed_ms)
 ||p.cash_capex.is_some_and(|v|v.decimal()<Decimal::ZERO)||p.diluted_shares.is_some_and(|v|!v.is_positive()){
  return Err(CashError::InvalidSnapshot)
 }
 Ok(())
}
fn dec(n:i64)->D{D::from_decimal(Decimal::from(n))}
fn factor(s:UnitScale)->D{dec(match s{UnitScale::Units=>1,UnitScale::Thousands=>1000,UnitScale::Millions=>1000000,UnitScale::Billions=>1000000000})}
fn mul(a:D,b:D)->Result<D,CashError>{a.checked_mul_lossless(b).map_err(|_|CashError::Arithmetic)}
fn sum(v:&[D])->Result<D,CashError>{D::checked_sum_exact(v).map_err(|_|CashError::Arithmetic)}
/// Exact integer ratio, rounded once to eight fractional places, halfway away from zero.
fn ratio(a:D,b:D,percent:bool)->Result<D,CashError>{
 let a=a.decimal();let b=b.decimal();if b<=Decimal::ZERO{return Err(CashError::Arithmetic)}
 let power=|n:u32|BigInt::from(10).pow(n);
 let n=BigInt::from(a.mantissa())*power(b.scale()+DISPLAY_SCALE)*BigInt::from(if percent{100}else{1});
 let denominator=BigInt::from(b.mantissa())*power(a.scale());
 let mut coefficient=&n/&denominator;let rem=&n%&denominator;let abs=if rem<BigInt::from(0){-rem}else{rem};
 if abs*BigInt::from(2)>=denominator{coefficient+=if n<BigInt::from(0){-1}else{1};}
 let mut scale=DISPLAY_SCALE;while scale>0&&&coefficient%BigInt::from(10)==BigInt::from(0){coefficient/=BigInt::from(10);scale-=1;}
 let mantissa=coefficient.to_string().parse::<i128>().map_err(|_|CashError::Arithmetic)?;
 Decimal::try_from_i128_with_scale(mantissa,scale).map(D::from_decimal).map_err(|_|CashError::Arithmetic)
}
fn absent(state:MetricState)->CashMetric{CashMetric{value:None,state}}
fn metric(n:Option<D>,d:Option<D>,near_zero:D,percent:bool,comparable:bool)->Result<CashMetric,CashError>{
 if !comparable{return Ok(absent(MetricState::NotComparable))}
 let (Some(n),Some(d))=(n,d)else{return Ok(absent(MetricState::Missing))};
 if !d.is_positive(){return Ok(absent(MetricState::NonPositiveDenominator))}
 if d.decimal()<=near_zero.decimal(){return Ok(absent(MetricState::NearZeroDenominator))}
 Ok(CashMetric{value:Some(ratio(n,d,percent)?),state:MetricState::Available})
}
fn total(rows:&[CashSnapshot],field:fn(&CashSnapshot)->Option<D>)->Result<Option<D>,CashError>{
 let values=rows.iter().map(|p|field(p).map(|v|mul(v,factor(p.amount_scale))).transpose()).collect::<Result<Option<Vec<_>>,_>>()?;
 values.map(|v|sum(&v)).transpose()
}
/// Shared source eligibility, independent of cash-ratio applicability and arithmetic.
pub(crate) fn eligible_cash_periods<'a>(snapshots:&'a [CashSnapshot],series:&CashSeries,kind:PeriodKind,period_end:&str,as_of_ms:i64,known_ms:i64)->Result<BTreeMap<&'a str,Vec<&'a CashSnapshot>>,CashError>{
 if !valid_series(series)||!time(as_of_ms)||!time(known_ms)||date(period_end).is_none_or(|d|d*86400000>as_of_ms){return Err(CashError::InvalidQuery)}
 if snapshots.len()>10000{return Err(CashError::TooManySnapshots)}
 let mut unique=BTreeMap::<&str,&CashSnapshot>::new();
 for p in snapshots{validate_cash_snapshot(p)?;if unique.insert(&p.id,p).is_some_and(|old|old!=p){return Err(CashError::ConflictingRecord)}}
 let mut periods=BTreeMap::<&str,Vec<&CashSnapshot>>::new();
 for p in unique.values().copied().filter(|p|&p.series==series&&p.period.kind==kind&&p.period.end.as_str()<=period_end&&p.observed_ms<=as_of_ms&&p.recorded_ms<=known_ms){
  let candidates=periods.entry(p.period.end.as_str()).or_default();
  match candidates.first().map(|old|p.observed_ms.cmp(&old.observed_ms)){Some(std::cmp::Ordering::Less)=>{},Some(std::cmp::Ordering::Equal)=>candidates.push(p),_=>{candidates.clear();candidates.push(p);}}
 }
 Ok(periods)
}
pub fn calculate_cash_quality(snapshots:&[CashSnapshot],q:&CashQuery)->Result<CashOutcome,CashError>{
 if !q.near_zero.is_positive(){return Err(CashError::InvalidQuery)}
 let kind=if q.window==CashWindow::Annual{PeriodKind::Annual}else{PeriodKind::IndependentQuarter};
 let periods=eligible_cash_periods(snapshots,&q.series,kind,&q.period_end,q.as_of_ms,q.known_ms)?;
 let mut out=CashOutcome{algorithm:ALGORITHM.into(),series:q.series.clone(),window:q.window,status:OutcomeStatus::Missing,period_start:None,period_end:q.period_end.clone(),days:0,inputs:vec![],values:None};
 match q.applicability{Applicability::Unknown=>{out.status=OutcomeStatus::ApplicabilityUnknown;return Ok(out)},Applicability::Applicable=>{},_=>{out.status=OutcomeStatus::NotApplicable;return Ok(out)}}
 let count=if q.window==CashWindow::Ttm{4}else{1};
 let selected:Vec<_>=periods.into_iter().rev().take(count).collect();
 if selected.len()!=count||selected.first().is_none_or(|(end,_)|*end!=q.period_end){out.status=if q.window==CashWindow::Ttm{OutcomeStatus::InsufficientHistory}else{OutcomeStatus::Missing};return Ok(out)}
 if selected.iter().any(|(_,v)|v.len()!=1){out.status=OutcomeStatus::SourceConflict;return Ok(out)}
 out.inputs=selected.iter().rev().map(|(_,v)|v[0].clone()).collect();
 out.period_start=Some(out.inputs[0].period.start.clone());out.days=out.inputs.iter().map(|p|days(&p.period).expect("validated period")).sum();
 if q.window==CashWindow::Ttm&&(!(350..=380).contains(&out.days)||out.inputs.windows(2).any(|p|date(&p[0].period.end).unwrap()+1!=date(&p[1].period.start).unwrap())){out.status=OutcomeStatus::InsufficientHistory;return Ok(out)}
 if out.inputs.iter().any(|p|p.quality!=SourceQuality::Available){
  out.status=if out.inputs.iter().any(|p|p.quality==SourceQuality::Conflict){OutcomeStatus::SourceConflict}else if out.inputs.iter().any(|p|p.quality==SourceQuality::Stale){OutcomeStatus::Stale}else{OutcomeStatus::Missing};return Ok(out)
 }
 let operating=total(&out.inputs,|p|p.operating)?;let capex=total(&out.inputs,|p|p.cash_capex)?;
 let free_cash=match (operating,capex){(Some(a),Some(b))=>Some(a.checked_sub_exact(b).map_err(|_|CashError::Arithmetic)?),_=>None};
 let sbc=total(&out.inputs,|p|p.share_compensation)?;let income=total(&out.inputs,|p|p.net_income)?;let revenue=total(&out.inputs,|p|p.revenue)?;
 let weighted=out.inputs.iter().map(|p|p.diluted_shares.map(|v|mul(mul(v,factor(p.share_scale))?,dec(i64::from(days(&p.period).unwrap())))).transpose()).collect::<Result<Option<Vec<_>>,_>>()?.map(|v|sum(&v)).transpose()?;
 let shares=weighted.map(|v|ratio(v,dec(i64::from(out.days)),false)).transpose()?;
 let per_share=match (free_cash,weighted){(Some(f),Some(w))=>CashMetric{value:Some(ratio(mul(f,dec(i64::from(out.days)))?,w,false)?),state:MetricState::Available},_=>absent(MetricState::Missing)};
 out.status=if [operating,capex,shares,sbc,income,revenue].iter().all(Option::is_some)&&q.series.income_comparable{OutcomeStatus::Ready}else{OutcomeStatus::Partial};
 out.values=Some(CashValues{operating,cash_capex:capex,free_cash,diluted_shares:shares,share_compensation:sbc,net_income:income,revenue,per_share,sbc_to_fcf_percent:metric(sbc,free_cash,q.near_zero,true,true)?,cfo_to_income:metric(operating,income,q.near_zero,false,q.series.income_comparable)?,fcf_to_income:metric(free_cash,income,q.near_zero,false,q.series.income_comparable)?,capex_to_revenue_percent:metric(capex,revenue,q.near_zero,true,true)?});
 Ok(out)
}
