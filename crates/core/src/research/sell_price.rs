//! Deterministic raw price comparison; source ownership and replay stay with storage owners.
use serde::{Deserialize,Serialize};
use crate::{decimal::DecimalValue as D,market_intake::Quality,certified_math::RateInterval};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sale{pub trade_id:String,pub catalog:String,pub instrument:String,pub listing:String,pub revision:u32,pub currency:String,pub price:D,pub trade_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point{pub snapshot_id:String,pub catalog:String,pub instrument:String,pub listing:String,pub revision:u32,pub currency:String,pub price:Option<D>,pub effective_ms:Option<i64>,pub target_ms:i64,pub known_ms:i64,pub confirmed_ms:i64,pub max_age_ms:i64,pub offset:i16,pub quality:Quality,pub blocked:bool}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec{pub end_ms:i64,pub known_ms:i64,pub max_gap_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="status",rename_all="snake_case")]
pub enum Rate{Exact{numerator:String,denominator:String,percent:RateInterval},Unavailable{reason:String}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="status",rename_all="snake_case")]
pub enum Comparison{Comparable{arithmetic_difference:Rate,relative_wealth:Rate},NotComparable{reasons:Vec<String>}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Analysis{pub algorithm:String,pub spec:Spec,pub sale:Sale,pub asset_end:Point,pub benchmark_start:Point,pub benchmark_end:Point,pub gaps_ms:[i64;3],pub target_gaps_ms:[i64;3],pub asset_change:Rate,pub benchmark_change:Rate,pub comparison:Comparison,pub input_fingerprint:String}
fn positive(v:D)->bool{crate::certified_math::Rat::decimal(v).sign()>0}
fn currency(v:&str)->bool{v.len()==3&&v.bytes().all(|b|b.is_ascii_uppercase())}
fn rate(v:Result<crate::certified_math::Rat,&'static str>)->Rate{
 use crate::certified_math::Rat;
 match v.and_then(|r|Ok((r.clone(),r.mul(&Rat::int(100))?.interval()?))){Ok((r,percent))=>Rate::Exact{numerator:r.n.to_string(),denominator:r.d.to_string(),percent},Err(reason)=>Rate::Unavailable{reason:reason.into()}}
}
pub fn analyze(sale:&Sale,points:&[Point;3],spec:&Spec)->Result<Analysis,String>{
 use crate::{certified_math::Rat,identity::valid_id};
 let max=253402300799999;
 if [&sale.trade_id,&sale.catalog,&sale.instrument,&sale.listing].iter().any(|v|!valid_id(v))||sale.revision==0||!currency(&sale.currency)||!positive(sale.price)||sale.trade_ms<0||spec.end_ms<=sale.trade_ms||spec.known_ms<spec.end_ms||spec.known_ms>max||spec.max_gap_ms<0||spec.max_gap_ms>max{return Err("卖后成交或共同时间策略无效".into())}
 let mut gaps=[0;3];let mut target_gaps=[0;3];let mut ids=std::collections::BTreeSet::new();
 for (i,p) in points.iter().enumerate(){
  let endpoint=if i==1{sale.trade_ms}else{spec.end_ms};
  let effective=p.effective_ms.ok_or("缺少实际报价时点")?;
  if [&p.snapshot_id,&p.catalog,&p.instrument,&p.listing].iter().any(|v|!valid_id(v))||!ids.insert(&p.snapshot_id)||p.revision==0||!currency(&p.currency)||p.price.is_none_or(|v|!positive(v))||p.blocked||!matches!(p.quality,Quality::DeclaredOfficialRealtime|Quality::DeclaredOfficialDelayed|Quality::Estimate|Quality::LastKnown){return Err("报价身份、价格或质量不可用".into())}
  if effective<0||effective>p.target_ms||p.target_ms>endpoint||p.known_ms<p.target_ms||p.confirmed_ms<p.known_ms||p.confirmed_ms>spec.known_ms||p.max_age_ms!=spec.max_gap_ms||!(-840..=840).contains(&p.offset){return Err("报价目标、知识截止或统一时效策略不一致".into())}
  target_gaps[i]=endpoint-p.target_ms;gaps[i]=endpoint-effective;if gaps[i]>spec.max_gap_ms{return Err("实际报价距共同端点超出允许时间差".into())}
 }
 let a=&points[0];let b=&points[1];let e=&points[2];
 if a.effective_ms.is_none_or(|t|t<=sale.trade_ms){return Err("资产实际期末必须晚于原卖出成交".into())}
 if (&a.catalog,&a.instrument,&a.listing,a.revision,&a.currency)!=(&sale.catalog,&sale.instrument,&sale.listing,sale.revision,&sale.currency){return Err("资产报价不是原规范卖出证券版本或币种".into())}
 if (&b.catalog,&b.instrument,&b.listing,b.revision,&b.currency)!=(&e.catalog,&e.instrument,&e.listing,e.revision,&e.currency){return Err("基准起止证券版本或币种不一致".into())}
 if b.effective_ms>=e.effective_ms{return Err("基准实际期间无效".into())}
 let asset_factor=Rat::decimal(a.price.unwrap()).div(&Rat::decimal(sale.price));let benchmark_factor=Rat::decimal(e.price.unwrap()).div(&Rat::decimal(b.price.unwrap()));
 let asset_change=rate(asset_factor.clone().and_then(|r|r.sub(&Rat::int(1))));let benchmark_change=rate(benchmark_factor.clone().and_then(|r|r.sub(&Rat::int(1))));
 let mut reasons=vec![];if sale.currency!=b.currency{reasons.push("different_currency_without_verified_fx".into())}
 if gaps.iter().any(|g|*g!=0){reasons.push("observation_times_differ_from_common_endpoints".into())}
 let comparison=if reasons.is_empty(){Comparison::Comparable{arithmetic_difference:rate(asset_factor.clone().and_then(|a|benchmark_factor.clone().and_then(|b|a.sub(&b)))),relative_wealth:rate(asset_factor.and_then(|a|benchmark_factor.and_then(|b|a.div(&b)?.sub(&Rat::int(1)))))}}else{Comparison::NotComparable{reasons}};
 Ok(Analysis{algorithm:"sell-raw-price-rational-v1".into(),spec:spec.clone(),sale:sale.clone(),asset_end:a.clone(),benchmark_start:b.clone(),benchmark_end:e.clone(),gaps_ms:gaps,target_gaps_ms:target_gaps,asset_change,benchmark_change,comparison,input_fingerprint:super::fingerprint(&("sell-raw-price-rational-v1",sale,points,spec))})
}
