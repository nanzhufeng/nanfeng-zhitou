//! Source-bound reported fields. No inferred EPS, currency conversion or statement summation.
use crate::{cash_quality::{validate_cash_snapshot,CashSnapshot},decimal::DecimalValue,identity::valid_id,research::ResearchScope};
use serde::{Deserialize,Serialize};
pub mod history;
pub mod gross_margin;
pub mod operating_margin;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum FinancialField {
 TotalAssets,TotalLiabilities,TotalEquity,CurrentAssets,CurrentLiabilities,CashEquivalents,TotalDebt,
 CostOfRevenue,GrossProfit,OperatingIncome,IncomeTax,InvestingCashFlow,FinancingCashFlow,BasicEps,DilutedEps,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum EpsAccounting {Reported,Adjusted}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum EpsUnit {CurrencyPerShare,HundredthsCurrencyPerShare}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpsBasis {pub accounting:EpsAccounting,pub unit:EpsUnit}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialSupplementDraft {
 pub id:String,pub scope:ResearchScope,pub cash_snapshot_id:String,pub previous_id:Option<String>,
 pub values:BTreeMap<FinancialField,DecimalValue>,pub eps:Option<EpsBasis>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialSupplement {pub draft:FinancialSupplementDraft,pub recorded_ms:i64}

pub fn validate_supplement(point:&FinancialSupplement,parent:&CashSnapshot)->Result<(),String>{
 validate_cash_snapshot(parent).map_err(|e|e.to_string())?;
 let d=&point.draft;
 let has_eps=d.values.contains_key(&FinancialField::BasicEps)||d.values.contains_key(&FinancialField::DilutedEps);
 if !valid_id(&d.id)||d.scope!=parent.series.scope||d.cash_snapshot_id!=parent.id||d.values.is_empty()
  ||d.previous_id.as_ref().is_some_and(|id|!valid_id(id)||id==&d.id)
  ||has_eps!=d.eps.is_some()||point.recorded_ms<parent.recorded_ms||point.recorded_ms>253402300799999 {
  return Err("补充财报的来源、时间、字段或每股盈利口径无效".into())
 }
 Ok(())
}

/// One canonical owner for correction topology, shared by storage audits and historical reads.
pub fn validate_supplement_chain(points:&[FinancialSupplement])->Result<(),String>{
 if points.len()>10000{return Err("补充财报超过读取上限".into())}
 let mut all=BTreeMap::new();let mut groups:BTreeMap<&str,Vec<&FinancialSupplement>>=BTreeMap::new();
 for p in points{if all.insert(p.draft.id.as_str(),p).is_some(){return Err("补充财报记录标识重复".into())}groups.entry(&p.draft.cash_snapshot_id).or_default().push(p);}
 for group in groups.values(){
  let mut children=BTreeMap::new();
  for p in group{
   if children.insert(p.draft.previous_id.as_deref(),*p).is_some(){return Err("补充财报更正链存在分叉".into())}
   if let Some(id)=p.draft.previous_id.as_deref(){let prior=all.get(id).filter(|v|v.draft.cash_snapshot_id==p.draft.cash_snapshot_id&&v.draft.scope==p.draft.scope).ok_or("补充财报缺少同来源的上一记录")?;if p.recorded_ms<prior.recorded_ms{return Err("补充财报更正时间回退".into())}}
  }
  let mut next=None;let mut count=0;
  while let Some(p)=children.get(&next){count+=1;if count>group.len(){return Err("补充财报更正链循环".into())}next=Some(p.draft.id.as_str());}
  if count!=group.len(){return Err("补充财报更正链不完整".into())}
 }
 Ok(())
}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialQuery {pub series:crate::cash_quality::CashSeries,pub kind:crate::cash_quality::PeriodKind,pub period_end:String,pub as_of_ms:i64,pub known_ms:i64}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum FinancialReadStatus {Available,NoSource,SourceConflict,SourceUnavailable,NoSupplement}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialRead {pub algorithm:String,pub status:FinancialReadStatus,pub snapshot:Option<CashSnapshot>,pub supplement:Option<FinancialSupplement>,#[serde(default,skip_serializing_if="Option::is_none")] pub gross_margin:Option<gross_margin::GrossMargin>,#[serde(default,skip_serializing_if="Option::is_none")] pub operating_margin:Option<operating_margin::OperatingMargin>}

pub fn read_disclosed_financials(parents:&[CashSnapshot],points:&[FinancialSupplement],q:&FinancialQuery)->Result<FinancialRead,String>{
 use crate::cash_quality::SourceQuality;
 let periods=crate::cash_quality::eligible_cash_periods(parents,&q.series,q.kind,&q.period_end,q.as_of_ms,q.known_ms).map_err(|e|e.to_string())?;
 for p in points{let parent=parents.iter().find(|v|v.id==p.draft.cash_snapshot_id).ok_or("补充财报未绑定可核对的原财报快照")?;validate_supplement(p,parent)?;}
 validate_supplement_chain(points)?;
 let mut out=FinancialRead{algorithm:"company-financials-v1".into(),status:FinancialReadStatus::NoSource,snapshot:None,supplement:None,gross_margin:None,operating_margin:None};
 let Some(candidates)=periods.get(q.period_end.as_str())else{return Ok(out)};
 if candidates.len()!=1{out.status=FinancialReadStatus::SourceConflict;return Ok(out)}
 let parent=candidates[0];out.snapshot=Some(parent.clone());
 if parent.quality!=SourceQuality::Available{out.status=if parent.quality==SourceQuality::Conflict{FinancialReadStatus::SourceConflict}else{FinancialReadStatus::SourceUnavailable};return Ok(out)}
 let known:Vec<_>=points.iter().filter(|p|p.draft.cash_snapshot_id==parent.id&&p.recorded_ms<=q.known_ms).collect();
 if known.is_empty(){out.status=FinancialReadStatus::NoSupplement;return Ok(out)}
 let previous:BTreeSet<_>=known.iter().filter_map(|p|p.draft.previous_id.as_deref()).collect();
 let latest:Vec<_>=known.into_iter().filter(|p|!previous.contains(p.draft.id.as_str())).collect();
 if latest.len()!=1{return Err("知识时点对应的补充财报版本不唯一".into())}
 out.status=FinancialReadStatus::Available;out.supplement=Some(latest[0].clone());out.gross_margin=Some(gross_margin::read_gross_margin(parent,latest[0]));out.operating_margin=Some(operating_margin::read_operating_margin(parent,latest[0]));Ok(out)
}
