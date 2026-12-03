//! Disclosed diluted EPS and cash per-share history. Never derive EPS from earnings/shares.
use super::*;
use crate::cash_quality::{CashHistory,CashQuery,CashWindow,PeriodKind};
use rust_decimal::Decimal;
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpsHistoryPoint {pub period_end:String,pub result:Option<FinancialRead>,pub value:Option<DecimalValue>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ComparisonMode {Indexed,Separate,Unavailable}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpsComparisonPoint {pub period_end:String,pub gap_before:bool,pub eps_index:Option<DecimalValue>,pub cash_index:Option<DecimalValue>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpsComparison {pub years:u8,pub from:String,pub accounting:Option<EpsAccounting>,pub mode:ComparisonMode,pub base_end:Option<String>,pub points:Vec<EpsComparisonPoint>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpsHistory {pub algorithm:String,pub points:Vec<EpsHistoryPoint>,pub ranges:Vec<EpsComparison>}
fn accounting(p:&EpsHistoryPoint)->Option<EpsAccounting>{p.result.as_ref()?.supplement.as_ref()?.draft.eps.as_ref().map(|e|e.accounting)}
fn index(value:DecimalValue,base:DecimalValue)->Result<DecimalValue,String>{value.decimal().checked_div(base.decimal()).and_then(|v|v.checked_mul(Decimal::from(100))).map(|v|DecimalValue::from_decimal(v.round_dp(8))).ok_or("同基期对照超出计算范围".into())}
/// `cash` is the same core history just read for `q`, not an independent frontend history.
pub fn read_eps_history(parents:&[CashSnapshot],supplements:&[FinancialSupplement],q:&CashQuery,cash:&CashHistory)->Result<EpsHistory,String>{
 if cash.to!=q.period_end||cash.points.len()>64||cash.points.iter().any(|p|p.outcome.series!=q.series||p.outcome.window!=q.window){return Err("每股历史与现金读取口径不一致".into())}
 let mut points=Vec::new();
 for p in &cash.points{
  let result=if q.window==CashWindow::Ttm{None}else{Some(read_disclosed_financials(parents,supplements,&FinancialQuery{series:q.series.clone(),kind:if q.window==CashWindow::Annual{PeriodKind::Annual}else{PeriodKind::IndependentQuarter},period_end:p.outcome.period_end.clone(),as_of_ms:q.as_of_ms,known_ms:q.known_ms})?)};
  let value=result.as_ref().filter(|r|r.status==FinancialReadStatus::Available).and_then(|r|r.supplement.as_ref()).and_then(|s|s.draft.values.get(&FinancialField::DilutedEps).zip(s.draft.eps.as_ref())).map(|(v,b)|if b.unit==EpsUnit::HundredthsCurrencyPerShare{v.decimal().checked_div(Decimal::from(100)).filter(|n|n.checked_mul(Decimal::from(100))==Some(v.decimal())).map(DecimalValue::from_decimal).ok_or("每股单位转换超出精度范围")}else{Ok(*v)}).transpose()?;
  points.push(EpsHistoryPoint{period_end:p.outcome.period_end.clone(),result,value});
 }
 let mut ranges=Vec::new();
 for (years,from) in [(3,&cash.three_year_from),(5,&cash.from)]{
  let selected:Vec<_>=points.iter().zip(&cash.points).filter(|(p,_)|p.period_end>*from).collect();
  let basis=selected.iter().rev().find_map(|(p,_)|p.value.and_then(|_|accounting(p)));
  let pair=|(p,c):&(&EpsHistoryPoint,&crate::cash_quality::CashHistoryPoint)|p.value.filter(|_|accounting(p)==basis&&q.series.income_comparable).zip(c.outcome.values.as_ref().and_then(|v|v.per_share.value));
  let base=selected.iter().find_map(|p|pair(p).map(|values|(p.0.period_end.clone(),values)));
  let mode=match base.as_ref(){None=>ComparisonMode::Unavailable,Some((_,(eps,fcf)))if eps.is_positive()&&fcf.is_positive()=>ComparisonMode::Indexed,_=>ComparisonMode::Separate};
  let mut compared=Vec::new();let mut previous_usable=false;
  for row in selected{
   let values=pair(&row);let usable=values.is_some();
   let (eps_index,cash_index)=if mode==ComparisonMode::Indexed{match(values,base.as_ref()){(Some((eps,fcf)),Some((_,(eb,cb))))=>(Some(index(eps,*eb)?),Some(index(fcf,*cb)?)),_=>(None,None)}}else{(None,None)};
   let gap_before=!compared.is_empty()&&(row.1.gap_before||!previous_usable||!usable);previous_usable=usable;
   compared.push(EpsComparisonPoint{period_end:row.0.period_end.clone(),gap_before,eps_index,cash_index});
  }
  ranges.push(EpsComparison{years,from:from.clone(),accounting:basis,mode,base_end:base.map(|b|b.0),points:compared});
 }
 Ok(EpsHistory{algorithm:"disclosed-eps-history-v1".into(),points,ranges})
}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialHistoryPoint {pub period_end:String,pub gap_before:bool,pub result:FinancialRead}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialHistory {pub from:String,pub three_year_from:String,pub to:String,pub points:Vec<FinancialHistoryPoint>}
/// Financial history has no cash applicability or near-zero parameter. Never synthesize TTM/YTD history.
pub fn read_financial_history(parents:&[CashSnapshot],supplements:&[FinancialSupplement],q:&FinancialQuery)->Result<Option<FinancialHistory>,String>{
 let selected=read_disclosed_financials(parents,supplements,q)?;
 if q.kind==PeriodKind::YearToDate{return Ok(None)}
 let from=crate::cash_quality::years_before(&q.period_end,5).map_err(|e|e.to_string())?;
 let three_year_from=crate::cash_quality::years_before(&q.period_end,3).map_err(|e|e.to_string())?;
 let mut ends:BTreeSet<String>=parents.iter().filter(|p|p.series==q.series&&p.period.kind==q.kind&&p.period.end>from&&p.period.end<=q.period_end&&p.observed_ms<=q.as_of_ms&&p.recorded_ms<=q.known_ms).map(|p|p.period.end.clone()).collect();ends.insert(q.period_end.clone());
 if ends.len()>64{return Err("财报历史超过读取上限".into())}
 let mut points:Vec<FinancialHistoryPoint>=Vec::new();
 for end in ends{
  let result=if end==q.period_end{selected.clone()}else{let mut at=q.clone();at.period_end=end.clone();read_disclosed_financials(parents,supplements,&at)?};
  let usable=|r:&FinancialRead|r.gross_margin.as_ref().is_some_and(|g|g.status==super::gross_margin::GrossMarginStatus::Available);
  let gap_before=points.last().is_some_and(|previous|!usable(&previous.result)||!usable(&result)||result.snapshot.as_ref().is_none_or(|p|crate::cash_quality::date(&p.period.start)!=crate::cash_quality::date(&previous.period_end).map(|d|d+1)));
  points.push(FinancialHistoryPoint{period_end:end,gap_before,result});
 }
 Ok(Some(FinancialHistory{from,three_year_from,to:q.period_end.clone(),points}))
}
