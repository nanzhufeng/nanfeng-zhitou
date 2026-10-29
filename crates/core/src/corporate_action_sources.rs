//! Source-file metadata and extraction; corporate_actions remains the normalized fact owner.
use serde::{Serialize,Deserialize};
use crate::corporate_actions::{CorporateActionKind,CorporateActionState,CorporateActionTerms,CorporateActionObservation};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Coverage{Complete,Partial,Unknown}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum DateBasis{ExEntitlement,CorporateEffective,Unknown}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input{pub listing:String,pub source:String,pub source_namespace:String,pub version:String,pub from_ms:i64,pub to_ms:i64,pub coverage:Coverage,pub raw:Vec<u8>,pub reason:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Context{pub id:String,pub owner:String,pub catalog:String,pub instrument:String,pub listing:String,pub revision:u32,pub currency:String,pub received_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event{pub event_key:String,pub kind:CorporateActionKind,pub state:CorporateActionState,pub terms:CorporateActionTerms,pub effective_ms:i64,pub order:u32,pub date_basis:DateBasis,#[serde(default)] pub payment_ms:Option<i64>,#[serde(default)] pub cash_currency:Option<String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File{pub events:Vec<Event>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Extracted{pub economic_key:String,pub position:u32,pub event:Event,pub observation:Option<CorporateActionObservation>,pub issues:Vec<String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Body{pub algorithm:String,pub context:Context,pub input:Input,pub raw_sha256:String,pub events:Vec<Extracted>}
fn text(v:&str,max:usize)->bool{!v.trim().is_empty()&&v.trim()==v&&v.len()<=max&&!v.chars().any(char::is_control)}
// Human prose keeps its existing bound. Complete structured provenance is a
// separately bounded JSON object; do not truncate fields or relax source checks.
fn reason(v:&str)->bool{text(v,1000)||(text(v,4096)&&serde_json::from_str::<serde_json::Value>(v).is_ok_and(|value|value.is_object()))}
fn currency(v:&str)->bool{v.len()==3&&v.bytes().all(|b|b.is_ascii_uppercase())}
pub fn prepare(context:&Context,input:&Input)->Result<Body,String>{
 use crate::{identity::valid_id,research::{fingerprint,bytes_hash}};
 if [&context.id,&context.owner,&context.catalog,&context.instrument,&context.listing].iter().any(|v|!valid_id(v))||context.listing!=input.listing||context.revision==0||!currency(&context.currency)||!(0..=253402300799999).contains(&context.received_ms)||input.from_ms<0||input.to_ms<input.from_ms||input.to_ms>context.received_ms||!text(&input.source,128)||!text(&input.source_namespace,128)||!text(&input.version,128)||!reason(&input.reason)||input.raw.is_empty()||input.raw.len()>1_048_576{return Err("公司行为档案身份、期间或来源无效".into())}
 let file:File=serde_json::from_slice(&input.raw).map_err(|_|"公司行为档案JSON格式无效")?;
 if file.events.len()>256{return Err("单份公司行为档案最多256事件".into())}
 let mut keys=std::collections::BTreeSet::new();let mut orders=std::collections::BTreeSet::new();let mut events=vec![];
 for (position,event) in file.events.into_iter().enumerate(){
  if !text(&event.event_key,128)||!keys.insert(event.event_key.clone())||!orders.insert((event.effective_ms,event.order))||event.effective_ms<input.from_ms||event.effective_ms>input.to_ms||event.payment_ms.is_some_and(|t|t<0||t>253402300799999)||event.cash_currency.as_ref().is_some_and(|c|!currency(c)){return Err("公司行为事件键、显式顺序或日期无效".into())}
  let economic_key=fingerprint(&("corporate-economic-event-v1",&context.catalog,&context.listing,&input.source_namespace,&event.event_key));
  let raw=serde_json::to_vec(&event).map_err(|e|e.to_string())?;
  let observation=CorporateActionObservation{id:fingerprint(&("corporate-source-observation-v1",&context.id,&economic_key))[..32].into(),catalog:context.catalog.clone(),instrument:context.instrument.clone(),listing:context.listing.clone(),listing_revision:context.revision,kind:event.kind,terms:event.terms.clone(),state:event.state,effective_ms:event.effective_ms,recorded_ms:context.received_ms,source:input.source.clone(),semantic_version:input.version.clone(),raw};
  observation.validate().map_err(|e|e.to_string())?;
  let mut issues=vec![];let mut normalizable=true;
  if event.terms.cash_per_unit.is_some(){
   if event.cash_currency.as_ref()!=Some(&context.currency){normalizable=false;issues.push("cash_currency_unknown_or_not_representable_by_canonical_terms".into())}
   if event.payment_ms.is_none(){issues.push("payment_time_unknown".into())}
   if event.payment_ms.is_some_and(|t|t<event.effective_ms){issues.push("payment_before_entitlement".into())}
   if event.date_basis!=DateBasis::ExEntitlement{issues.push("cash_entitlement_date_basis_unknown".into())}
  }else if event.date_basis!=DateBasis::CorporateEffective{issues.push("corporate_effective_date_basis_unknown".into())}
  events.push(Extracted{economic_key,position:position as u32,event,observation:normalizable.then_some(observation),issues});
 }
 Ok(Body{algorithm:"corporate-action-source-json-event-index-v1".into(),context:context.clone(),input:input.clone(),raw_sha256:bytes_hash(&input.raw),events})
}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum RelationStatus{Single,Repeated,Conflicting}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Relation{pub economic_key:String,pub status:RelationStatus,pub source_set_ids:Vec<String>}
#[derive(Clone,Debug)]
pub struct CheckedSet{context:Context,source_namespace:String,coverage:Coverage,from_ms:i64,to_ms:i64,events:Vec<(String,Event)>}
pub fn check(body:&Body)->Result<CheckedSet,String>{if prepare(&body.context,&body.input)?!=*body{return Err("公司行为原文集合重放不一致".into())}Ok(CheckedSet{context:body.context.clone(),source_namespace:body.input.source_namespace.clone(),coverage:body.input.coverage.clone(),from_ms:body.input.from_ms,to_ms:body.input.to_ms,events:body.events.iter().map(|e|(e.economic_key.clone(),e.event.clone())).collect()})}
pub fn relations(sets:&[Body])->Result<Vec<Relation>,String>{relations_checked(&sets.iter().map(check).collect::<Result<Vec<_>,_>>()?)}
/// Checked metadata permits storage to audit each raw archive and release its payload before relationship analysis.
pub fn relations_checked(sets:&[CheckedSet])->Result<Vec<Relation>,String>{
 let mut ids=std::collections::BTreeSet::new();let mut groups:std::collections::BTreeMap<String,Vec<(&CheckedSet,&Event)>>=std::collections::BTreeMap::new();
 for s in sets{if sets.first().is_some_and(|a|a.context.owner!=s.context.owner)||!ids.insert(&s.context.id){return Err("公司行为集合身份或档案ID重复".into())}for (key,event) in &s.events{groups.entry(key.clone()).or_default().push((s,event));}}
 Ok(groups.into_iter().map(|(economic_key,items)|{
  let first=items[0].1;let mut conflicting=items.iter().any(|(_,e)|*e!=first);
  let mut source_set_ids:std::collections::BTreeSet<_>=items.iter().map(|(s,_)|s.context.id.clone()).collect();
  for (source,event) in &items{for other in sets{
   if other.coverage==Coverage::Complete&&other.context.catalog==source.context.catalog&&other.context.listing==source.context.listing&&other.source_namespace==source.source_namespace&&other.from_ms<=event.effective_ms&&other.to_ms>=event.effective_ms&&!other.events.iter().any(|(key,_)|*key==economic_key){conflicting=true;source_set_ids.insert(other.context.id.clone());}
  }}
  let status=if conflicting{RelationStatus::Conflicting}else if items.len()>1{RelationStatus::Repeated}else{RelationStatus::Single};Relation{economic_key,status,source_set_ids:source_set_ids.into_iter().collect()}
 }).collect())
}
