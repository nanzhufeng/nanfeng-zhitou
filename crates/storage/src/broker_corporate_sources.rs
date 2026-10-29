//! Flex is evidence only. Human-reviewed terms use the original corporate source
//! archive and original application owner; no trade/cash event or new projection.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger};
use nanfeng_core::{corporate_action_sources as source, corporate_actions::{CorporateActionKind,CorporateActionState,CorporateActionTerms},decimal::DecimalValue,research::fingerprint};
use serde::{Deserialize,Serialize};
pub const SOURCE:&str="ibkr-flex-corporate-source-v1";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
 pub raw_id:String,pub raw_sha256:String,pub parser_version:String,pub parsed_sha256:String,
 pub stable_id:String,pub account:String,pub listing:String,pub conid:String,
 pub offset_minutes:i32,pub order:u32,pub ratio_numerator:DecimalValue,pub ratio_denominator:DecimalValue,
 pub terms_reviewed:bool,pub evidence:String,
 #[serde(default,skip_serializing_if="Option::is_none")] pub group_id:Option<String>,
 #[serde(default,skip_serializing_if="Vec::is_empty")] pub source_leg_ids:Vec<String>,
 #[serde(default,skip_serializing_if="Option::is_none")] pub successor_listing:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")] pub successor_conid:Option<String>,
}
impl<K:KeyRepository> Ledger<K>{
 pub(crate) fn broker_corporate_input(&mut self,input:&source::Input,now:i64)->Result<source::Input,String>{
  self.financial_writable()?;
  let review:Review=serde_json::from_str(&input.reason).map_err(|_|"BROKER_CORPORATE_REVIEW_INVALID")?;
  if !review.terms_reviewed||review.evidence.trim().is_empty()||review.evidence.len()>160||review.evidence.chars().any(char::is_control)||!review.ratio_numerator.is_positive()||!review.ratio_denominator.is_positive(){return Err("BROKER_CORPORATE_TERMS_REQUIRED".into())}
  self.broker_economic_latest(&review.raw_id)?;
  let parsed=self.broker_economic_current(&review.raw_id)?;
  if review.raw_sha256!=parsed.raw_sha256||review.parser_version!=parsed.parser_version||review.parsed_sha256!=parsed.parsed_sha256{return Err("BROKER_CORPORATE_SOURCE_CHANGED".into())}
  let row=parsed.source.corporate_actions.iter().find(|r|r.stable_id==review.stable_id).ok_or("BROKER_CORPORATE_RECORD_MISSING")?;
  // FS/RS are official IBKR Type codes. Related Quantity is not a split ratio.
  let kind=match row.source_type.as_str(){"FS"=>CorporateActionKind::Split,"RS"=>CorporateActionKind::ReverseSplit,"SD"=>CorporateActionKind::StockDividend,"SO"=>CorporateActionKind::SpinOff,_=>return Err("BROKER_CORPORATE_TYPE_UNSUPPORTED".into())};
  let successor=if kind==CorporateActionKind::SpinOff{let listing=review.successor_listing.as_deref().ok_or("BROKER_CORPORATE_SO_SUCCESSOR_REQUIRED")?;let conid=review.successor_conid.as_deref().ok_or("BROKER_CORPORATE_SO_SUCCESSOR_REQUIRED")?;let (s,_)=self.terminal_security(listing)?;if conid==row.conid||conid.is_empty()||s.kind!=nanfeng_core::securities::InstrumentKind::Stock||s.symbol==row.symbol||s.currency!=row.currency||listing==review.listing{return Err("BROKER_CORPORATE_SO_SUCCESSOR_MISMATCH".into())}Some(s)}else{if review.successor_listing.is_some()||review.successor_conid.is_some(){return Err("BROKER_CORPORATE_SO_TERMS_ON_OTHER_KIND".into())}None};
  // Multiple source legs/transaction IDs do not prove independent issuer actions.
  // Require a separate audited group protocol rather than apply each leg twice.
  let related:Vec<_>=parsed.source.corporate_actions.iter().filter(|other|other.report_date==row.report_date&&if kind==CorporateActionKind::SpinOff{other.source_type=="SO"&&(other.conid==row.conid||Some(other.conid.as_str())==review.successor_conid.as_deref())}else{(other.conid==row.conid||other.symbol==row.symbol)&&matches!(other.source_type.as_str(),"FS"|"RS"|"SD")}).collect();
  let explicit_group=review.group_id.is_some()||!review.source_leg_ids.is_empty();
  if kind==CorporateActionKind::SpinOff&&(!explicit_group||!related.iter().any(|r|Some(r.conid.as_str())==review.successor_conid.as_deref())){return Err("BROKER_CORPORATE_SO_LEGS_REQUIRED".into())}
  if related.len()>1&&!explicit_group{return Err("BROKER_CORPORATE_MULTI_LEG_REVIEW_REQUIRED".into())}
  if explicit_group{
   let group=review.group_id.as_deref().ok_or("BROKER_CORPORATE_GROUP_ID_REQUIRED")?;
   if group.is_empty()||group.len()>96||!group.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.')){return Err("BROKER_CORPORATE_GROUP_ID_INVALID".into())}
   let mut expected:Vec<_>=related.iter().map(|r|r.stable_id.clone()).collect();expected.sort();
   if expected.len()>32||review.source_leg_ids!=expected{return Err("BROKER_CORPORATE_GROUP_LEGS_MISMATCH".into())}
   let zero:DecimalValue="0".parse().map_err(|_|"BROKER_CORPORATE_ZERO")?;
   if related.iter().any(|r|r.account!=row.account||(!(r.conid==row.conid&&r.symbol==row.symbol)&&!successor.as_ref().is_some_and(|s|Some(r.conid.as_str())==review.successor_conid.as_deref()&&r.symbol==s.symbol))||r.currency!=row.currency||r.asset_category!=row.asset_category||r.source_type!=row.source_type||r.date_time_text!=row.date_time_text||r.quantity.is_none()||[r.amount,r.proceeds,r.value].iter().any(|v|v.is_some_and(|x|x!=zero))){return Err("BROKER_CORPORATE_GROUP_MAPPING_MISMATCH".into())}
  }
  let direction=review.ratio_numerator.checked_sub_exact(review.ratio_denominator).map_err(|_|"BROKER_CORPORATE_RATIO_INVALID")?;
  if (matches!(kind,CorporateActionKind::Split|CorporateActionKind::StockDividend)&&!direction.is_positive())||(kind==CorporateActionKind::ReverseSplit&&!review.ratio_denominator.checked_sub_exact(review.ratio_numerator).map_err(|_|"BROKER_CORPORATE_RATIO_INVALID")?.is_positive()){return Err("BROKER_CORPORATE_RATIO_DIRECTION".into())}
  let effective=nanfeng_core::broker_cash_time::utc_ms(&row.date_time_text,review.offset_minutes)?;
  let account=self.account(&review.account)?;let (security,_)=self.terminal_security(&review.listing)?;
  if review.listing!=input.listing||row.account!=parsed.source.account||row.conid!=review.conid||row.symbol!=security.symbol||row.currency!=security.currency||row.currency!=account.currency||row.asset_category!="STK"||security.kind!=nanfeng_core::securities::InstrumentKind::Stock||security.from_ms>effective||effective<=account.opening_ms||effective>now{return Err("BROKER_CORPORATE_MAPPING_MISMATCH".into())}
  self.ensure_activity_cash_mapping(&row.account,&row.currency,&review.account)?;
  if self.activity_cash_mapping(&row.account,&row.currency)?.as_deref()!=Some(review.account.as_str()){return Err("BROKER_CORPORATE_CONFIRMED_ACCOUNT_MAPPING_REQUIRED".into())}
  // This supported lane excludes related cash/ambiguous quantities; it never
  // converts a corporate action into a normal buy/sell or cash calibration.
  let zero:DecimalValue="0".parse().map_err(|_|"BROKER_CORPORATE_ZERO")?;
  if row.quantity.is_none()||[row.amount,row.proceeds,row.value].iter().any(|v|v.is_some_and(|x|x!=zero)){return Err("BROKER_CORPORATE_COMPLEX_VALUES_UNSUPPORTED".into())}
  if successor.as_ref().is_some_and(|s|s.from_ms>effective||s.instrument==security.instrument||s.catalog!=security.catalog){return Err("BROKER_CORPORATE_SO_SUCCESSOR_MISMATCH".into())}
  let terms=CorporateActionTerms{ratio_numerator:Some(review.ratio_numerator),ratio_denominator:Some(review.ratio_denominator),cash_per_unit:None,cash_in_lieu_per_fractional_successor_unit:None,successor_instrument:successor.map(|s|s.instrument),successors:vec![]};
  let event_key=review.group_id.as_ref().map(|id|format!("reviewed:{id}")).unwrap_or_else(||row.stable_id.clone());
  let event=source::Event{event_key,kind,state:CorporateActionState::Pending,terms,effective_ms:effective,order:review.order,date_basis:source::DateBasis::CorporateEffective,payment_ms:None,cash_currency:None};
  Ok(source::Input{listing:review.listing.clone(),source:SOURCE.into(),source_namespace:format!("ibkr-corporate:{}",&fingerprint(&row.account)[..32]),version:format!("{}:{}",review.raw_id,&review.parsed_sha256[..32]),from_ms:effective,to_ms:effective,coverage:source::Coverage::Partial,raw:serde_json::to_vec(&source::File{events:vec![event]}).map_err(|_|"BROKER_CORPORATE_SERIALIZATION")?,reason:serde_json::to_string(&review).map_err(|_|"BROKER_CORPORATE_SERIALIZATION")?})
 }
 pub(crate) fn broker_corporate_validate(&mut self,body:&source::Body,account:Option<&str>,now:i64)->Result<(),String>{
  if body.input.source!=SOURCE{return Ok(())}
  if body.context.owner!=self.owner{return Err("BROKER_CORPORATE_OWNER_MISMATCH".into())}
  let expected=self.broker_corporate_input(&body.input,now)?;
  if body.input!=expected{return Err("BROKER_CORPORATE_BINDING_MISMATCH".into())}
  let review:Review=serde_json::from_str(&body.input.reason).map_err(|_|"BROKER_CORPORATE_REVIEW_INVALID")?;
  if account.is_some_and(|a|a!=review.account){return Err("BROKER_CORPORATE_ACCOUNT_MISMATCH".into())}
  if account.is_some(){
   let ids:Vec<String>=self.vault.database().read(|cn|cn.prepare("SELECT id FROM corporate_action_applications WHERE owner=?1 AND account=?2 AND catalog=?3 AND instrument=?4")?.query_map(rusqlite::params![self.owner,review.account,body.context.catalog,body.context.instrument],|r|r.get(0))?.collect()).map_err(|e|e.to_string())?;
   for id in ids{
    if let Some(record)=crate::action_application::read_applied_record(self.vault.database(),&self.owner,&id).map_err(|e|e.to_string())?{
     if let nanfeng_core::action_application::ActionRecordBody::Apply{candidate,..}=&record.body{
      if candidate.request.scope.listing==review.listing&&candidate.observations.iter().any(|o|o.source==SOURCE&&o.effective_ms==body.events[0].event.effective_ms){return Err(format!("BROKER_CORPORATE_ALREADY_APPLIED:{id}"))}
     }
    }
   }
  }
  Ok(())
 }
}
