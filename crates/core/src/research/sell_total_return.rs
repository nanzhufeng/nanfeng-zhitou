//! Source-backed hypothetical total returns; never applies events to a ledger.
use serde::{Deserialize,Serialize};
use crate::{corporate_action_sources as sources,fx_reporting::{FxInputs,Conversion},research::sell_price::{Point,Sale,Rate}};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Anchor { Sale{value:Sale,recorded_ms:i64}, Quote{value:Point} }
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Mode { CashHeld, ReinvestAfterPayment }
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {pub body:Box<sources::Body>,pub confirmed_ms:i64,pub relations:Vec<sources::Relation>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reinvestment {pub economic_key:String,pub quote:Point,pub order:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxChoice {pub base:String,pub quote:String,pub at_ms:i64,pub path:Vec<String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {pub owner:String,pub start:Anchor,pub end:Point,pub known_ms:i64,pub report_currency:String,pub mode:Mode,pub endpoint_prices_after_actions:bool,pub source:Source,pub reinvestments:Vec<Reinvestment>,pub fx:Box<FxInputs>,pub fx_choices:Vec<FxChoice>,pub max_fx_age_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Fraction {pub numerator:String,pub denominator:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Cash {pub economic_key:String,pub currency:String,pub amount:Fraction,pub payment_ms:i64,pub paid:bool,pub report_value:Fraction}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Step {pub economic_key:String,pub at_ms:i64,pub order:u32,pub kind:String,pub units_before:Fraction,pub units_after:Fraction,pub amount:Option<Fraction>,pub currency:Option<String>,pub quote_id:Option<String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="status",rename_all="snake_case")]
pub enum Outcome {Exact{initial_value:Fraction,terminal_value:Fraction,end_units:Fraction,cash:Vec<Cash>,rate:Rate,steps:Vec<Step>},Unavailable{reason:String}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct FxUse {pub purpose:String,pub conversion:Conversion}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Analysis {pub algorithm:String,pub source_id:String,pub request_fingerprint:String,pub result:Outcome,pub fx_uses:Vec<FxUse>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="status",rename_all="snake_case")]
pub enum ComparisonOutcome {Exact{rate_difference:Fraction,relative_wealth_ratio:Fraction},Unavailable{reason:String}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Comparison {pub algorithm:String,pub result:ComparisonOutcome}
use crate::certified_math::Rat;
use std::collections::{BTreeMap,BTreeSet};
const VERSION:&str="sell-total-return-rational-v1";
const COMPARISON_VERSION:&str="sell-total-return-comparison-v1";
const MAX:i64=253402300799999;
impl From<&Rat> for Fraction{fn from(r:&Rat)->Self{Self{numerator:r.n.to_string(),denominator:r.d.to_string()}}}
fn anchor_time(r:&Request)->i64{match &r.start{Anchor::Sale{value,..}=>value.trade_ms,Anchor::Quote{value}=>value.effective_ms.unwrap_or(-1)}}
fn exact_values(a:&Analysis)->Option<(&Fraction,&Fraction)>{match &a.result{Outcome::Exact{initial_value,terminal_value,..}=>Some((initial_value,terminal_value)),Outcome::Unavailable{..}=>None}}
fn fraction_rat(v:&Fraction)->Result<Rat,String>{let n=v.numerator.parse().map_err(|_|"frozen_fraction_invalid")?;let d=v.denominator.parse().map_err(|_|"frozen_fraction_invalid")?;Rat::new(n,d).map_err(|e|e.into())}
fn iso(v:&str)->bool{crate::accounts::valid_currency_code(v)}
fn point(p:&Point,known:i64)->Result<(),String>{
 use crate::{identity::valid_id,market_intake::Quality};
 if [&p.snapshot_id,&p.catalog,&p.instrument,&p.listing].iter().any(|id|!valid_id(id))||p.revision==0||!iso(&p.currency)||p.price.is_none_or(|v|Rat::decimal(v).sign()<=0)||p.blocked||!matches!(p.quality,Quality::DeclaredOfficialRealtime|Quality::DeclaredOfficialDelayed|Quality::Estimate|Quality::LastKnown){return Err("price_identity_or_quality_unavailable".into())}
 let at=p.effective_ms.ok_or("price_effective_time_missing")?;
 if at<0||at>p.target_ms||p.target_ms>p.known_ms||p.known_ms>p.confirmed_ms||p.confirmed_ms>known||p.max_age_ms<0||p.target_ms-at>p.max_age_ms||!(-840..=840).contains(&p.offset){return Err("price_time_or_age_invalid".into())}Ok(())
}
fn fx_factor(r:&Request,base:&str,quote:&str,at:i64,purpose:String,used:&mut BTreeSet<usize>,uses:&mut Vec<FxUse>)->Result<Rat,String>{
 use crate::fx_reporting::{self,ConversionRequest,ConversionStatus,ExplicitFxPath};
 let request=ConversionRequest{owner:r.owner.clone(),base:base.into(),quote:quote.into(),amount:"1".parse().unwrap(),at_ms:at,known_ms:r.known_ms,max_age_ms:r.max_fx_age_ms};
 let c=if base==quote{fx_reporting::convert(&r.fx,&request)}else{
  let (index,choice)=r.fx_choices.iter().enumerate().find(|(_,c)|c.base==base&&c.quote==quote&&c.at_ms==at).ok_or("explicit_fx_choice_missing")?;used.insert(index);
  if choice.path==[base.to_string(),quote.to_string()]{fx_reporting::convert(&r.fx,&request)}else{fx_reporting::convert_path(&r.fx,&request,&ExplicitFxPath{currencies:choice.path.clone()})}
 };
 uses.push(FxUse{purpose,conversion:c.clone()});
 match c.status{
  ConversionStatus::NativeCurrency=>Ok(Rat::int(1)),
  ConversionStatus::Direct=>Ok(Rat::decimal(c.rate.ok_or("fx_rate_missing")?)),
  ConversionStatus::ExplicitPath=>{let mut factor=Rat::int(1);for leg in &c.legs{factor=factor.mul(&Rat::decimal(leg.rate))?;}Ok(factor)},
  ConversionStatus::NotAvailable=>Err(c.issue.unwrap_or_else(||"fx_unavailable".into()))
 }
}
struct Receipt{key:String,currency:String,amount:Rat,payment:i64}
fn timeline(r:&Request,uses:&mut Vec<FxUse>)->Result<Outcome,String>{
 use crate::{identity::valid_id,corporate_actions::{CorporateActionKind as Kind,CorporateActionState},corporate_action_sources::{DateBasis,Coverage,RelationStatus}};
 if !valid_id(&r.owner)||!iso(&r.report_currency)||!(0..=MAX).contains(&r.known_ms)||!(0..=MAX).contains(&r.max_fx_age_ms)||r.reinvestments.len()>256||r.fx_choices.len()>1024{return Err("invalid_total_return_policy".into())}
 if !r.endpoint_prices_after_actions{return Err("endpoint_price_action_basis_unknown".into())}
 point(&r.end,r.known_ms)?;let end=r.end.effective_ms.unwrap();
 let (catalog,instrument,listing,revision,currency,price,start)=match &r.start{
  Anchor::Sale{value:s,recorded_ms}=>{
   if [&s.trade_id,&s.catalog,&s.instrument,&s.listing].iter().any(|id|!valid_id(id))||s.revision==0||!iso(&s.currency)||Rat::decimal(s.price).sign()<=0||s.trade_ms<0||*recorded_ms<s.trade_ms||*recorded_ms>r.known_ms{return Err("sale_anchor_invalid".into())}
   (&s.catalog,&s.instrument,&s.listing,s.revision,&s.currency,s.price,s.trade_ms)
  },
  Anchor::Quote{value:p}=>{point(p,r.known_ms)?;(&p.catalog,&p.instrument,&p.listing,p.revision,&p.currency,p.price.unwrap(),p.effective_ms.unwrap())}
 };
 if end<=start||(&r.end.catalog,&r.end.instrument,&r.end.listing,r.end.revision,&r.end.currency)!=(catalog,instrument,listing,revision,currency){return Err("endpoint_identity_or_period_invalid".into())}
 let source=&r.source.body;let c=&source.context;
 if (&c.owner,&c.catalog,&c.instrument,&c.listing,c.revision,&c.currency)!=(&r.owner,catalog,instrument,listing,revision,currency)||c.received_ms>r.source.confirmed_ms||r.source.confirmed_ms>r.known_ms{return Err("corporate_source_identity_or_knowledge_invalid".into())}
 if source.input.coverage!=Coverage::Complete||source.input.from_ms>start||source.input.to_ms<end{return Err("corporate_coverage_not_complete".into())}
 if r.source.relations.iter().any(|rel|rel.status==RelationStatus::Conflicting&&rel.source_set_ids.contains(&c.id)){return Err("corporate_source_conflict".into())}
 let events:Vec<_>=source.events.iter().filter(|e|e.event.effective_ms>start&&e.event.effective_ms<=end).collect();
 let mut schedule=vec![];let mut positions=BTreeSet::new();let mut reinvest_keys=BTreeSet::new();
 for (index,e) in events.iter().enumerate(){
  if !r.source.relations.iter().any(|rel|rel.economic_key==e.economic_key&&rel.source_set_ids.contains(&c.id)){return Err("corporate_relation_proof_missing".into())}
  if e.event.state!=CorporateActionState::Pending{return Err("corporate_event_unresolved".into())}
  if !positions.insert((e.event.effective_ms,e.event.order)){return Err("event_order_collision".into())}schedule.push((e.event.effective_ms,e.event.order,false,index));
 }
 if r.mode==Mode::CashHeld&&!r.reinvestments.is_empty(){return Err("cash_held_cannot_have_reinvestment_orders".into())}
 for (index,i) in r.reinvestments.iter().enumerate(){
  point(&i.quote,r.known_ms)?;let at=i.quote.effective_ms.unwrap();
  if at<=start||at>end||at!=i.quote.target_ms||(&i.quote.catalog,&i.quote.instrument,&i.quote.listing,i.quote.revision,&i.quote.currency)!=(catalog,instrument,listing,revision,currency){return Err("reinvestment_price_identity_or_time_invalid".into())}
  if !reinvest_keys.insert(&i.economic_key)||!events.iter().any(|e|e.economic_key==i.economic_key)||!positions.insert((at,i.order)){return Err("reinvestment_key_or_order_invalid".into())}schedule.push((at,i.order,true,index));
 }
 let mut fx_keys=BTreeSet::new();for f in &r.fx_choices{if !iso(&f.base)||!iso(&f.quote)||f.base==f.quote||f.at_ms<start||f.at_ms>end||!fx_keys.insert((&f.base,&f.quote,f.at_ms)){return Err("fx_choice_duplicate_or_outside_period".into())}}
 let mut used=BTreeSet::new();let initial=Rat::decimal(price).mul(&fx_factor(r,currency,&r.report_currency,start,"initial_security_value".into(),&mut used,uses)?)?;
 let mut units=Rat::int(1);let mut receipts:BTreeMap<String,Receipt>=BTreeMap::new();let mut steps=vec![];schedule.sort();
 for (at,order,reinvest,index) in schedule{
  let before=Fraction::from(&units);
  if reinvest{
   let i=&r.reinvestments[index];let receipt=receipts.get_mut(&i.economic_key).ok_or("reinvestment_before_entitlement")?;
   if at<receipt.payment{return Err("reinvestment_before_payment".into())}
   let converted=receipt.amount.mul(&fx_factor(r,&receipt.currency,currency,at,format!("reinvestment:{}",receipt.key),&mut used,uses)?)?;
   units=units.add(&converted.div(&Rat::decimal(i.quote.price.unwrap()))?)?;let spent=Fraction::from(&receipt.amount);receipt.amount=Rat::int(0);
   steps.push(Step{economic_key:i.economic_key.clone(),at_ms:at,order,kind:"reinvestment".into(),units_before:before,units_after:Fraction::from(&units),amount:Some(spent),currency:Some(receipt.currency.clone()),quote_id:Some(i.quote.snapshot_id.clone())});
  }else{
   let e=events[index];let event=&e.event;let mut amount=None;let mut cash_currency=None;
   match event.kind{
    Kind::CashDividend|Kind::FundDistribution=>{
     if event.date_basis!=DateBasis::ExEntitlement{return Err("cash_entitlement_date_basis_unknown".into())}
     let payment=event.payment_ms.ok_or("payment_time_unknown")?;if payment<at{return Err("payment_before_entitlement".into())}
     let cash=event.cash_currency.as_ref().ok_or("cash_currency_unknown")?;if !iso(cash){return Err("cash_currency_unknown".into())}
     let value=units.mul(&Rat::decimal(event.terms.cash_per_unit.ok_or("cash_terms_missing")?))?;amount=Some(Fraction::from(&value));cash_currency=Some(cash.clone());
     receipts.insert(e.economic_key.clone(),Receipt{key:e.economic_key.clone(),currency:cash.clone(),amount:value,payment});
    },
    Kind::StockDividend|Kind::Split|Kind::ReverseSplit|Kind::AdrRatio|Kind::FundSplit=>{
     if event.date_basis!=DateBasis::CorporateEffective{return Err("corporate_effective_date_basis_unknown".into())}
     let numerator=event.terms.ratio_numerator.ok_or("split_terms_missing")?;let denominator=event.terms.ratio_denominator.ok_or("split_terms_missing")?;
     if event.kind==Kind::StockDividend&&numerator.decimal()<=denominator.decimal(){return Err("stock_dividend_ratio_invalid".into())}
     if event.kind==Kind::AdrRatio&&numerator==denominator{return Err("adr_ratio_no_change".into())}
     let ratio=Rat::decimal(numerator).div(&Rat::decimal(denominator))?;units=units.mul(&ratio)?;
    },
    _=>return Err("corporate_action_type_not_supported".into())
   }
   steps.push(Step{economic_key:e.economic_key.clone(),at_ms:at,order,kind:serde_json::to_value(event.kind).map_err(|_|"event_kind_invalid")?.as_str().ok_or("event_kind_invalid")?.into(),units_before:before,units_after:Fraction::from(&units),amount,currency:cash_currency,quote_id:None});
  }
 }
 let security_value=units.mul(&Rat::decimal(r.end.price.unwrap()))?.mul(&fx_factor(r,currency,&r.report_currency,end,"terminal_security_value".into(),&mut used,uses)?)?;let mut terminal=security_value;let mut cash=vec![];
 for receipt in receipts.into_values(){
  if receipt.amount.sign()==0{continue}
  let paid=receipt.payment<=end;if r.mode==Mode::ReinvestAfterPayment&&paid{return Err("reinvestment_quote_missing".into())}
  let report=receipt.amount.mul(&fx_factor(r,&receipt.currency,&r.report_currency,end,format!("terminal_entitlement:{}",receipt.key),&mut used,uses)?)?;terminal=terminal.add(&report)?;
  cash.push(Cash{economic_key:receipt.key,currency:receipt.currency,amount:Fraction::from(&receipt.amount),payment_ms:receipt.payment,paid,report_value:Fraction::from(&report)});
 }
 if used.len()!=r.fx_choices.len(){return Err("unused_fx_choice".into())}
 let value=terminal.div(&initial)?.sub(&Rat::int(1))?;let percent=value.mul(&Rat::int(100))?.interval()?;let rate=Rate::Exact{numerator:value.n.to_string(),denominator:value.d.to_string(),percent};
 Ok(Outcome::Exact{initial_value:Fraction::from(&initial),terminal_value:Fraction::from(&terminal),end_units:Fraction::from(&units),cash,rate,steps})
}
pub fn analyze(request:&Request)->Result<Analysis,String>{
  sources::check(&request.source.body)?;
  let mut fx_uses=vec![];let result=timeline(request,&mut fx_uses).unwrap_or_else(|reason|Outcome::Unavailable{reason});
  Ok(Analysis{algorithm:VERSION.into(),source_id:request.source.body.context.id.clone(),request_fingerprint:super::fingerprint(&(VERSION,request)),result,fx_uses})
}
pub fn compare(asset:&Request,asset_analysis:&Analysis,benchmark:&Request,benchmark_analysis:&Analysis)->Comparison{
 let unavailable=|reason:&str|Comparison{algorithm:COMPARISON_VERSION.into(),result:ComparisonOutcome::Unavailable{reason:reason.into()}};
 if anchor_time(asset)!=anchor_time(benchmark){return unavailable("start_time_mismatch")}
 if asset.end.effective_ms!=benchmark.end.effective_ms{return unavailable("end_time_mismatch")}
 if asset.report_currency!=benchmark.report_currency{return unavailable("report_currency_mismatch")}
 let Some((asset_initial,asset_terminal))=exact_values(asset_analysis)else{return unavailable("asset_total_return_unavailable")};
 let Some((benchmark_initial,benchmark_terminal))=exact_values(benchmark_analysis)else{return unavailable("benchmark_total_return_unavailable")};
 let result=(||{let asset_wealth=fraction_rat(asset_terminal)?.div(&fraction_rat(asset_initial)?)?;let benchmark_wealth=fraction_rat(benchmark_terminal)?.div(&fraction_rat(benchmark_initial)?)?;Ok::<_,String>((Fraction::from(&asset_wealth.sub(&benchmark_wealth)?),Fraction::from(&asset_wealth.div(&benchmark_wealth)?)))})();
 match result{Ok((rate_difference,relative_wealth_ratio))=>Comparison{algorithm:COMPARISON_VERSION.into(),result:ComparisonOutcome::Exact{rate_difference,relative_wealth_ratio}},Err(reason)=>unavailable(&reason)}
}
