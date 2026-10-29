//! Reviewed broker security-dividend source, original entitlement and cash owner.
//! Source-first posting uses the original Journal and atomic association; no terms are inferred.
use crate::{broker_economic_events::{Mapping,Provenance},dividend_cash_receipts};
use nanfeng_core::decimal::DecimalValue;
use serde::{Serialize,Deserialize};
use crate::{broker_economic_events::{self,Kind},events};
use nanfeng_core::{research::fingerprint,events::Evidence};
use rusqlite::OptionalExtension;
pub(crate) const SOURCE:&str="ibkr-flex-dividend-receipt-v1";
pub(crate) fn source_key(provenance:&Provenance)->String{format!("ibkr-flex:{}",provenance.record.stable_id)}
pub(crate) fn token(draft:&Draft,provenance:&Provenance,association:&dividend_cash_receipts::Receipt)->String{
 fingerprint(&(draft,provenance,&association.request,&association.application_id,&association.cash_root,&association.entitlement_fingerprint,association.dividend_income_confirmed,&association.evidence))
}
/// Interpret only source-first cash evidence carrying the exact security-dividend
/// receipt; never relabel it as a manual cash fact or arbitrary income reference.
pub(crate) fn return_interpretation(evidence:&Evidence)->Result<Option<(Option<bool>,String)>,String>{
 if evidence.source!=SOURCE{return Ok(None)}
 if evidence.version==crate::broker_dividend_corrections::VERSION{return crate::broker_dividend_corrections::interpretation(evidence)}
 if evidence.version=="v2-cash-legs"{return crate::broker_dividend_legs::interpretation(evidence)}
 let r:Receipt=serde_json::from_slice(&evidence.raw).map_err(|_|"BROKER_DIVIDEND_CASH_EVIDENCE_INVALID")?;
 let scope=&r.association.request.scope;let security=r.draft.mapping.security.as_ref().ok_or("BROKER_DIVIDEND_CASH_EVIDENCE_INVALID")?;
 if evidence.version!="v1"||evidence.natural_key!=source_key(&r.provenance)||r.draft.cash_mode!=Some(CashMode::FirstSourceCash)||!r.draft.cash_root.is_empty()||!r.draft.financial_values_reviewed||r.draft.raw_id!=r.provenance.raw_id||r.draft.stable_id!=r.provenance.record.stable_id||r.token!=token(&r.draft,&r.provenance,&r.association)||!r.association.dividend_income_confirmed||r.association.application_id!=r.draft.application_id||scope.context.account!=r.draft.mapping.account||scope.context.currency!=r.provenance.record.money.currency||scope.catalog!=security.catalog||scope.instrument!=security.instrument||scope.listing!=security.listing||scope.listing_revision!=security.revision||r.provenance.mapping!=r.draft.mapping||r.provenance.kind!=Kind::Dividend||r.provenance.record.source_type!="Dividends"||r.draft.net!=r.provenance.record.money.amount||nanfeng_core::broker_cash_time::utc_ms(&r.provenance.record.date_time_text,r.draft.mapping.offset_minutes)?!=r.provenance.effective_ms{return Err("BROKER_DIVIDEND_CASH_EVIDENCE_INVALID".into())}
 Ok(Some((Some(false),r.token)))
}
/// Public read-boundary verifier for a source-first immutable cash record.
/// A valid receipt cannot authorize another owner, cash root, amount or date.
pub fn matches_cash_record(record:&nanfeng_core::events::RecordedEvent,owner:&str,account:&str,currency:&str,amount:DecimalValue,effective_ms:i64,proof:&str)->bool{
 if record.event.evidence.source==SOURCE&&record.event.evidence.version==crate::broker_dividend_corrections::VERSION{return crate::broker_dividend_corrections::matches_cash(record,owner,account,currency,amount,effective_ms,proof)}
 if record.event.evidence.source==SOURCE&&record.event.evidence.version=="v2-cash-legs"{return crate::broker_dividend_legs::matches_cash(record,owner,account,currency,amount,effective_ms,proof)}
 let Ok(Some((Some(false),expected)))=return_interpretation(&record.event.evidence) else{return false};
 let Ok(receipt)=serde_json::from_slice::<Receipt>(&record.event.evidence.raw) else{return false};
 let Some(fact)=record.event.action.fact() else{return false};let context=&receipt.association.request.scope.context;
 expected==proof&&record.revision==1&&record.event.id==record.root&&record.root==receipt.association.cash_root&&record.root_source==SOURCE&&record.root_key==source_key(&receipt.provenance)&&record.recorded_ms==receipt.association.recorded_ms&&context.owner==owner&&context.account==account&&context.currency==currency&&fact.currency==currency&&fact.amount==amount&&amount==receipt.draft.net&&fact.effective_ms==effective_ms&&effective_ms==receipt.provenance.effective_ms&&matches!(record.event.action,nanfeng_core::events::Action::Record{..})
}
pub(crate) fn income_kind(evidence:&Evidence)->Result<Option<Kind>,String>{
 if evidence.version=="v2-cash-legs"{crate::broker_dividend_legs::income_kind(evidence)}else{Ok(Some(Kind::Dividend))}
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum CashMode {ExistingCash,FirstSourceCash,CorrectionOfPaidReceipt{receipt_token:String}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum CashLegRole {GrossDividend,WithholdingTax}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashLegDraft {pub stable_id:String,pub role:CashLegRole}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashLeg {pub role:CashLegRole,pub provenance:Provenance,pub cash_root:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
 pub raw_id:String,pub stable_id:String,pub mapping:Mapping,pub application_id:String,pub cash_root:String,
 pub business_ms:i64,pub ex_entitlement_ms:i64,pub gross:DecimalValue,pub tax:DecimalValue,pub net:DecimalValue,
 pub financial_values_reviewed:bool,
 #[serde(default,skip_serializing_if="Option::is_none")]
 pub cash_mode:Option<CashMode>,
 #[serde(default,skip_serializing_if="Vec::is_empty")]
 pub cash_legs:Vec<CashLegDraft>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {pub token:String,pub draft:Draft,pub provenance:Provenance,pub association:dividend_cash_receipts::Preview,pub expires_ms:i64,#[serde(default,skip_serializing_if="Vec::is_empty")]pub cash_legs:Vec<CashLeg>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {pub token:String,pub draft:Draft,pub provenance:Provenance,pub association:dividend_cash_receipts::Receipt,#[serde(default,skip_serializing_if="Vec::is_empty")]pub cash_legs:Vec<CashLeg>}
impl<K:crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K> {
 pub fn prepare_broker_dividend(&mut self,draft:Draft,now:i64)->Result<Preview,String>{
  self.financial_writable()?;self.pending_broker_dividend=None;self.pending_dividend_receipt=None;
  if matches!(draft.cash_mode,Some(CashMode::CorrectionOfPaidReceipt{..})){return self.prepare_broker_dividend_correction(draft,now)}
  if !draft.cash_legs.is_empty(){return self.prepare_broker_dividend_legs(draft,now)}
  if !draft.financial_values_reviewed||draft.mapping.evidence.trim().is_empty()||draft.mapping.evidence.len()>2048||draft.mapping.evidence.chars().any(char::is_control){return Err("BROKER_DIVIDEND_EXPLICIT_FINANCIAL_REVIEW_REQUIRED".into())}
  broker_economic_events::validate_boundary(&Kind::Dividend,&draft.mapping.boundary)?;
  self.broker_economic_latest(&draft.raw_id)?;let parsed=self.broker_economic_current(&draft.raw_id)?;
  let record=broker_economic_events::source_record(&parsed,&Kind::Dividend,&draft.stable_id)?;
  if record.source_type!="Dividends"{return Err("BROKER_DIVIDEND_PAYMENT_IN_LIEU_REQUIRES_SEPARATE_REVIEW".into())}
  let effective_ms=nanfeng_core::broker_cash_time::utc_ms(&record.date_time_text,draft.mapping.offset_minutes)?;
  let account=self.account(&draft.mapping.account)?;
  let security=draft.mapping.security.as_ref().ok_or("BROKER_DIVIDEND_SECURITY_MAPPING_REQUIRED")?;
  if record.conid.is_none()||record.symbol.as_deref()!=Some(security.symbol.as_str())||!self.securities()?.iter().any(|s|s==security&&s.from_ms<=effective_ms){return Err("BROKER_DIVIDEND_SECURITY_MAPPING_INVALID".into())}
  if record.money.currency!=account.currency||record.money.amount!=draft.net||effective_ms<=account.opening_ms||effective_ms>draft.business_ms||draft.business_ms>now{return Err("BROKER_DIVIDEND_SOURCE_NET_CURRENCY_TIME_MISMATCH".into())}
  self.ensure_activity_cash_mapping(&record.account,&record.money.currency,&draft.mapping.account)?;
  let provenance=Provenance{raw_id:parsed.raw_id,raw_sha256:parsed.raw_sha256,parser_version:parsed.parser_version,kind:Kind::Dividend,record,mapping:draft.mapping.clone(),effective_ms};
  let prior=self.vault.database().read_domain(|cn|->Result<bool,crate::events::JournalError>{let rows=events::source_bindings(cn)?;Ok(rows.iter().any(|b|b.context.owner==self.owner&&b.source==SOURCE&&b.natural_key==source_key(&provenance)))}).map_err(|e|e.to_string())?;
  if prior{return Err("BROKER_DIVIDEND_SOURCE_ALREADY_ASSOCIATED".into())}
  let posted:Option<(String,String)>=self.vault.database().read(|cn|cn.query_row("SELECT id,account FROM cash_events WHERE owner=?1 AND source=?2 AND natural_key=?3 AND revision=1",rusqlite::params![self.owner,broker_economic_events::SOURCE,source_key(&provenance)],|row|Ok((row.get(0)?,row.get(1)?))).optional()).map_err(|e|e.to_string())?;
  if let Some((id,account))=posted {
   if id!=draft.cash_root||account!=draft.mapping.account{return Err("BROKER_DIVIDEND_SOURCE_ALREADY_POSTED_TO_OTHER_CASH".into())}
   let existing=self.broker_economic_receipt(&id)?.ok_or("BROKER_DIVIDEND_PRIOR_CASH_SOURCE_MISSING")?;
   if existing.provenance.record!=provenance.record{return Err("BROKER_DIVIDEND_PRIOR_SOURCE_REVISION_REVIEW_REQUIRED".into())}
  }
  let before=self.vault.database().read(crate::action_application::FinancialPrefix::capture).map_err(|e|e.to_string())?;
  let view=self.dividend_receipt_view(&draft.mapping.account,draft.business_ms,now)?;
  let choice=view.choices.iter().find(|c|c.entitlement.application_id==draft.application_id).ok_or("BROKER_DIVIDEND_ENTITLEMENT_MISSING")?;
  let scope=&choice.request.scope;
  if scope.catalog!=security.catalog||scope.instrument!=security.instrument||scope.listing!=security.listing||scope.listing_revision!=security.revision{return Err("BROKER_DIVIDEND_ENTITLEMENT_SECURITY_MISMATCH".into())}
  let entitlement=&choice.entitlement;
  if !entitlement.due||entitlement.cash_booked||entitlement.gross!=draft.gross||entitlement.tax!=draft.tax||entitlement.net!=draft.net{return Err("BROKER_DIVIDEND_ENTITLEMENT_GROSS_TAX_NET_MISMATCH".into())}
  let application=crate::action_application::read_applied_record(self.vault.database(),&self.owner,&draft.application_id).map_err(|e|e.to_string())?.ok_or("BROKER_DIVIDEND_ENTITLEMENT_MISSING")?;
  match application.body{nanfeng_core::action_application::ActionRecordBody::Apply{candidate,..} if candidate.details.entitlement_ms==draft.ex_entitlement_ms=>{},_=>return Err("BROKER_DIVIDEND_EX_ENTITLEMENT_DATE_MISMATCH".into())}
  let association=if draft.cash_mode==Some(CashMode::FirstSourceCash) {
   if !draft.cash_root.is_empty(){return Err("BROKER_DIVIDEND_FIRST_SOURCE_MUST_NOT_SELECT_EXISTING_CASH".into())}
   if choice.cash.iter().any(|cash|cash.effective_ms==effective_ms){return Err("BROKER_DIVIDEND_EXISTING_CASH_REVIEW_REQUIRED".into())}
   let order_context=self.context(&account);
   if !self.vault.database().read_domain(|cn|broker_economic_events::cash_order_compatible(cn,&order_context,effective_ms,now,&broker_economic_events::cash_order_domain(&provenance.record))).map_err(|e|e.to_string())?{return Err("BROKER_CASH_ORDER_DOMAIN_REVIEW_REQUIRED".into())}
   let cash_root=crate::credentials::KeyId::generate().map_err(|e|e.to_string())?.to_string();
   let receipt=dividend_cash_receipts::Receipt{request:choice.request.clone(),application_id:draft.application_id.clone(),cash_root,cash_roots:vec![],entitlement_fingerprint:fingerprint(entitlement),dividend_income_confirmed:true,recorded_ms:now,evidence:draft.mapping.evidence.clone()};
   let prefix=self.vault.database().read(crate::action_application::FinancialPrefix::capture).map_err(|e|e.to_string())?;
   if prefix!=before{return Err("BROKER_DIVIDEND_PREVIEW_SOURCE_CHANGED".into())}
   dividend_cash_receipts::Preview{token:dividend_cash_receipts::receipt_token(&receipt),receipt,prefix}
  }else{
   if !choice.cash.iter().any(|cash|cash.root==draft.cash_root&&cash.effective_ms==effective_ms){return Err("BROKER_DIVIDEND_EXISTING_SOURCE_CASH_REQUIRED".into())}
   self.prepare_dividend_receipt(dividend_cash_receipts::Draft{account:draft.mapping.account.clone(),business_ms:draft.business_ms,application_id:draft.application_id.clone(),cash_root:draft.cash_root.clone(),evidence:draft.mapping.evidence.clone()},now)?
  };
  let preview=Preview{token:token(&draft,&provenance,&association.receipt),draft,provenance,association,expires_ms:now.checked_add(300000).ok_or("BROKER_DIVIDEND_TIME_INVALID")?,cash_legs:vec![]};
  self.pending_broker_dividend=Some(Box::new(preview.clone()));Ok(preview)
 }
 pub fn cancel_broker_dividend(&mut self,value:&str)->Result<(),String>{
  self.financial_writable()?;let preview=self.pending_broker_dividend.as_ref().filter(|p|p.token==value).ok_or("BROKER_DIVIDEND_PREVIEW_MISSING")?;
  if self.pending_dividend_receipt.as_ref().is_some_and(|p|p.token==preview.association.token){self.pending_dividend_receipt=None;}
  self.pending_broker_dividend=None;Ok(())
 }
 pub fn finish_broker_dividend(&mut self,value:&str,confirmed:bool,now:i64)->Result<Option<Receipt>,String>{
  self.financial_writable()?;if !confirmed{return Ok(None)}if let Some(receipt)=self.read_broker_dividend(value)?{return Ok(Some(receipt))}
  let preview=self.pending_broker_dividend.as_ref().filter(|p|p.token==value).cloned().ok_or("BROKER_DIVIDEND_PREVIEW_MISSING")?;
  if matches!(preview.draft.cash_mode,Some(CashMode::CorrectionOfPaidReceipt{..})){return self.finish_broker_dividend_correction(*preview,now)}
  if !preview.cash_legs.is_empty(){return self.finish_broker_dividend_legs(preview,now)}
  if now<preview.association.receipt.recorded_ms||now>preview.expires_ms||preview.draft.cash_mode!=Some(CashMode::FirstSourceCash)&&!self.pending_dividend_receipt.as_ref().is_some_and(|p|p.token==preview.association.token){return Err("BROKER_DIVIDEND_PREVIEW_STALE".into())}
  self.broker_economic_latest(&preview.provenance.raw_id)?;let parsed=self.broker_economic_current(&preview.provenance.raw_id)?;
  if parsed.raw_sha256!=preview.provenance.raw_sha256||parsed.parser_version!=preview.provenance.parser_version||broker_economic_events::source_record(&parsed,&Kind::Dividend,&preview.provenance.record.stable_id)?!=preview.provenance.record{return Err("BROKER_DIVIDEND_SOURCE_CHANGED_REVIEW_REQUIRED".into())}
  let mut association=preview.association.receipt.clone();association.recorded_ms=now;
  let receipt=Receipt{token:value.into(),draft:preview.draft.clone(),provenance:preview.provenance.clone(),association,cash_legs:vec![]};
  let key=source_key(&receipt.provenance);let binding=events::CashSourceBinding{context:receipt.association.request.scope.context.clone(),source:SOURCE.into(),natural_key:key.clone(),event_id:receipt.association.cash_root.clone(),evidence:Evidence{source:SOURCE.into(),natural_key:key,version:"v1".into(),raw:serde_json::to_vec(&receipt).map_err(|e|e.to_string())?},recorded_ms:now};
  let posting=if receipt.draft.cash_mode==Some(CashMode::FirstSourceCash) {
   let order=self.vault.database().read(|cn|cn.query_row("SELECT COALESCE(MAX(business_order),0) FROM cash_heads WHERE owner=?1 AND account=?2 AND effective_ms=?3",rusqlite::params![self.owner,receipt.draft.mapping.account,receipt.provenance.effective_ms],|r|r.get::<_,i64>(0))).map_err(|e|e.to_string())?;
   let order=u32::try_from(order.checked_add(1).ok_or("BROKER_DIVIDEND_ORDER_INVALID")?).map_err(|e|e.to_string())?;
   Some(nanfeng_core::events::Command{context:receipt.association.request.scope.context.clone(),id:receipt.association.cash_root.clone(),events:vec![nanfeng_core::events::NewEvent{id:receipt.association.cash_root.clone(),evidence:Evidence{source:SOURCE.into(),natural_key:source_key(&receipt.provenance),version:"v1".into(),raw:serde_json::to_vec(&receipt).map_err(|e|e.to_string())?},action:nanfeng_core::events::Action::Record{fact:nanfeng_core::events::CashFact{amount:receipt.draft.net,currency:receipt.provenance.record.money.currency.clone(),effective_ms:receipt.provenance.effective_ms,order,order_domain:broker_economic_events::cash_order_domain(&receipt.provenance.record)}}}]})
  }else{None};
  dividend_cash_receipts::bind_checked_with_source_posting(self.vault.database(),&receipt.association,&self.owner,Some(&preview.association.prefix),Some(&binding),posting.as_ref()).map_err(|e|e.to_string())?;
  self.pending_broker_dividend=None;self.pending_dividend_receipt=None;Ok(Some(receipt))
 }
 pub fn read_broker_dividend(&mut self,value:&str)->Result<Option<Receipt>,String>{
  if value.len()!=64||!value.bytes().all(|b|b.is_ascii_hexdigit()){return Err("BROKER_DIVIDEND_TOKEN_INVALID".into())}
  let bindings=self.vault.database().read_domain(|cn|events::source_bindings(cn)).map_err(|e|e.to_string())?;
  for binding in bindings.into_iter().filter(|b|b.context.owner==self.owner&&b.source==SOURCE){
   let receipt:Receipt=serde_json::from_slice(&binding.evidence.raw).map_err(crate::parser_feedback::readback).map_err(|e|e.to_string())?;if receipt.token!=value{continue}
   if matches!(receipt.draft.cash_mode,Some(CashMode::CorrectionOfPaidReceipt{..})){return self.read_broker_dividend_correction(receipt,&binding).map(Some)}
   if !receipt.cash_legs.is_empty(){return self.read_broker_dividend_legs(receipt)}
   if token(&receipt.draft,&receipt.provenance,&receipt.association)!=value||binding.context!=receipt.association.request.scope.context||binding.event_id!=receipt.association.cash_root||binding.natural_key!=source_key(&receipt.provenance)||binding.recorded_ms!=receipt.association.recorded_ms||receipt.provenance.mapping!=receipt.draft.mapping||receipt.provenance.record.money.amount!=receipt.draft.net{return Err("BROKER_DIVIDEND_RECEIPT_INVALID".into())}
   let parsed=self.broker_month_parsed(&receipt.provenance.raw_id,&receipt.provenance.parser_version)?.ok_or("BROKER_DIVIDEND_RECEIPT_SOURCE_MISSING")?;
   if parsed.raw_sha256!=receipt.provenance.raw_sha256||broker_economic_events::source_record(&parsed,&Kind::Dividend,&receipt.provenance.record.stable_id)?!=receipt.provenance.record{return Err("BROKER_DIVIDEND_RECEIPT_SOURCE_CHANGED".into())}
   let original=self.read_dividend_receipt(&dividend_cash_receipts::receipt_token(&receipt.association))?.ok_or("BROKER_DIVIDEND_ORIGINAL_ENTITLEMENT_RECEIPT_MISSING")?;
   if original.receipt!=receipt.association{return Err("BROKER_DIVIDEND_ORIGINAL_ENTITLEMENT_RECEIPT_CHANGED".into())}
   if receipt.draft.cash_mode==Some(CashMode::FirstSourceCash){
    let journal=self.source(&receipt.draft.mapping.account)?.0;
    let posted=journal.records().iter().find(|r|r.root==receipt.association.cash_root&&r.revision==1).ok_or("BROKER_DIVIDEND_FIRST_SOURCE_CASH_MISSING")?;
    let fact=posted.event.action.fact().ok_or("BROKER_DIVIDEND_FIRST_SOURCE_CASH_CHANGED")?;
    if !receipt.draft.cash_root.is_empty()||posted.recorded_ms!=receipt.association.recorded_ms||posted.event.id!=receipt.association.cash_root||posted.event.evidence.source!=SOURCE||posted.event.evidence.natural_key!=source_key(&receipt.provenance)||posted.event.evidence.version!="v1"||serde_json::from_slice::<Receipt>(&posted.event.evidence.raw).map_err(|e|e.to_string())?!=receipt||fact.amount!=receipt.draft.net||fact.currency!=receipt.provenance.record.money.currency||fact.effective_ms!=receipt.provenance.effective_ms{return Err("BROKER_DIVIDEND_FIRST_SOURCE_CASH_CHANGED".into())}
   }
   return Ok(Some(receipt))
  }Ok(None)
 }
}
