//! Human-confirmed Flex economic facts in the existing immutable cash event owner.
//! Raw/parsed archives remain source evidence, not a second financial ledger.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use serde::{Serialize,Deserialize};
use nanfeng_core::{broker_flex_cash::CashRecord,cash_analysis::FlowKind};
use nanfeng_core::events::{Action,CashFact,Command,Evidence,NewEvent,RecordedEvent};
use rusqlite::{params,OptionalExtension};
use sha2::{Digest,Sha256};
pub(crate) const SOURCE:&str="ibkr-flex-economic-event-v1";
const REVIEWED_VERSION:&str="v2-reviewed-order";
const REVIEW_SOURCE:&str="ibkr-flex-cash-order-review-v1";
fn legacy_review_domain(value:&str)->bool{matches!(value,SOURCE|crate::broker_dividend_receipts::SOURCE)}
fn err(value:impl std::fmt::Display)->String{value.to_string()}
fn natural_key(record:&CashRecord)->String{format!("ibkr-flex:{}",record.stable_id)}
// Both broker cash writers allocate the next reviewed Journal order. The order
// namespace therefore follows the exact external account, not the UI entry.
// Legacy records and their frozen evidence retain their original domain.
pub(crate) fn cash_order_domain(record:&CashRecord)->String{format!("ibkr-flex-cash-v1:{:x}",Sha256::digest(record.account.as_bytes()))}
pub(crate) fn cash_order_compatible(cn:&rusqlite::Connection,context:&nanfeng_core::events::AccountContext,effective_ms:i64,known_ms:i64,domain:&str)->Result<bool,crate::events::JournalError>{
 let journal=crate::events::load(cn,context)?;
 Ok(journal.active_at(known_ms)?.iter().all(|r|r.event.action.fact().is_none_or(|f|f.effective_ms!=effective_ms||f.order_domain==domain)))
}
// A cash source is occupied across both original writers, regardless of Raw
// version or destination account. Source aliases also cover existing-cash review.
pub(crate) fn cash_source_claimed(cn:&rusqlite::Connection,owner:&str,key:&str)->Result<bool,crate::events::JournalError>{
 let posted:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM cash_events WHERE owner=?1 AND source IN (?2,?3) AND natural_key=?4 AND revision=1)",params![owner,SOURCE,crate::broker_dividend_receipts::SOURCE,key],|r|r.get(0))?;
 if posted{return Ok(true)}
 Ok(crate::events::source_bindings(cn)?.iter().any(|b|b.context.owner==owner&&matches!(b.source.as_str(),SOURCE|crate::broker_dividend_receipts::SOURCE)&&b.natural_key==key))
}
pub(crate) fn source_record(parsed:&crate::broker_months::ParsedMonth,kind:&Kind,id:&str)->Result<CashRecord,String>{
 let rows=match kind{Kind::CapitalFlow|Kind::Transfer|Kind::Tax=>&parsed.source.cash_flows,Kind::Dividend|Kind::PaymentInLieu=>&parsed.source.dividends,Kind::Fee=>&parsed.source.fees,Kind::Interest=>&parsed.source.interest};
 let record=rows.iter().find(|r|r.stable_id==id).ok_or("BROKER_ECONOMIC_SOURCE_RECORD_MISSING")?.clone();
 let valid=match kind{Kind::CapitalFlow=>record.source_type=="Deposits/Withdrawals",Kind::Transfer=>record.source_type=="Internal Transfers",Kind::Tax=>matches!(record.source_type.as_str(),"Withholding Tax"|"Other Withholding Taxes"),Kind::Dividend=>matches!(record.source_type.as_str(),"Dividends"|"Payment In Lieu Of Dividends"),Kind::PaymentInLieu=>record.source_type=="Payment In Lieu Of Dividends",Kind::Fee=>matches!(record.source_type.as_str(),"Other Fees"|"Advisor Fees"|"Client Fees"|"Fees"),Kind::Interest=>matches!(record.source_type.as_str(),"Broker Interest Paid"|"Broker Interest Received"|"Bond Interest Paid"|"Bond Interest Received")};
 if !valid{return Err("BROKER_ECONOMIC_KIND_MISMATCH".into())}Ok(record)
}
pub(crate) fn validate_boundary(kind:&Kind,boundary:&FlowKind)->Result<(),String>{if !matches!(kind,Kind::CapitalFlow|Kind::Transfer)&&*boundary!=FlowKind::Internal{return Err("BROKER_ECONOMIC_INCOME_EXPENSE_NOT_EXTERNAL_CAPITAL".into())}Ok(())}
pub(crate) fn return_interpretation(evidence:&Evidence)->Result<Option<(Option<bool>,String)>,String>{
 if evidence.source!=SOURCE{return crate::broker_dividend_receipts::return_interpretation(evidence)}
 let (p,_)=decode(evidence)?;
 validate_boundary(&p.kind,&p.mapping.boundary)?;
 if p.kind==Kind::PaymentInLieu&&(!p.mapping.security.as_ref().is_some_and(|s|p.record.symbol.as_deref()==Some(s.symbol.as_str())&&p.record.money.currency==s.currency)||p.record.source_type!="Payment In Lieu Of Dividends"||p.record.conid.is_none()){return Err("BROKER_PAYMENT_IN_LIEU_EVIDENCE_INVALID".into())}
 if evidence.natural_key!=natural_key(&p.record)||p.raw_sha256.len()!=64||!p.raw_sha256.bytes().all(|b|b.is_ascii_hexdigit())||nanfeng_core::broker_cash_time::utc_ms(&p.record.date_time_text,p.mapping.offset_minutes)?!=p.effective_ms{return Err("BROKER_ECONOMIC_EVIDENCE_INVALID".into())}
 // Capital/transfer declarations describe the reviewed account boundary. An
 // arbitrary later portfolio scope must still resolve its own transfer boundary.
 let boundary=if matches!(p.kind,Kind::CapitalFlow|Kind::Transfer){None}else{Some(false)};
 Ok(Some((boundary,format!("broker-economic:{}:{}",p.raw_id,p.record.stable_id))))
}
pub(crate) fn income_kind(evidence:&Evidence)->Result<Option<Kind>,String>{
 if return_interpretation(evidence)?.is_none(){return Ok(None)}
 if evidence.source==crate::broker_dividend_receipts::SOURCE{return crate::broker_dividend_receipts::income_kind(evidence)}
 let (p,_)=decode(evidence)?;
 Ok(if matches!(p.kind,Kind::CapitalFlow|Kind::Transfer){None}else{Some(p.kind)})
}
// Read-only presentation classification from the original archived source and immutable cash fact.
// No inference from cash sign, description, issuer entitlement or tax treatment.
pub(crate) fn payment_in_lieu_income(db:&crate::vault::EncryptedDatabase,owner:&str,account:&str,recorded:&RecordedEvent)->Result<bool,String>{
 let evidence=&recorded.event.evidence;
 if evidence.source!=SOURCE||income_kind(evidence)?!=Some(Kind::PaymentInLieu){return Ok(false)}
 let (p,_)=decode(evidence)?;
 let parsed=crate::broker_months::load_parsed(db,owner,&p.raw_id,&p.parser_version)?.ok_or("BROKER_ECONOMIC_RECEIPT_SOURCE_MISSING")?;
 let fact=recorded.event.action.fact().ok_or("BROKER_ECONOMIC_RECEIPT_INTEGRITY")?;
 if parsed.raw_sha256!=p.raw_sha256||source_record(&parsed,&p.kind,&p.record.stable_id)?!=p.record||p.mapping.account!=account||fact.currency!=p.record.money.currency||fact.amount!=p.record.money.amount||fact.effective_ms!=p.effective_ms||recorded.root_source!=SOURCE||recorded.root_key!=natural_key(&p.record){return Err("BROKER_ECONOMIC_RECEIPT_INTEGRITY".into())}
 Ok(true)
}
/// Derive a canonical security anchor only from the original reviewed cash source.
/// Reading a later Raw never substitutes its mapping into this frozen record.
pub(crate) fn payment_in_lieu_security(db:&crate::vault::EncryptedDatabase,owner:&str,account:&str,recorded:&RecordedEvent)->Result<Option<nanfeng_core::security_attribution::SecurityIncomeSource>,String>{
 if !payment_in_lieu_income(db,owner,account,recorded)?{return Ok(None)}
 let (p,_)=decode(&recorded.event.evidence)?;
 let security=p.mapping.security.as_ref().ok_or("BROKER_PAYMENT_IN_LIEU_SECURITY_MAPPING_INVALID")?;
 Ok(Some(nanfeng_core::security_attribution::SecurityIncomeSource{catalog:security.catalog.clone(),instrument:security.instrument.clone(),listing:security.listing.clone(),listing_revision:security.revision,symbol:security.symbol.clone(),raw_id:p.raw_id,raw_sha256:p.raw_sha256,stable_id:p.record.stable_id}))
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Kind{CapitalFlow,Transfer,Tax,Dividend,PaymentInLieu,Fee,Interest}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping{pub account:String,pub offset_minutes:i32,pub boundary:FlowKind,pub security:Option<crate::ledger_workflow::SecurityInfo>,pub evidence:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance{pub raw_id:String,pub raw_sha256:String,pub parser_version:String,pub kind:Kind,pub record:CashRecord,pub mapping:Mapping,pub effective_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashOrderReviewPreview{pub token:String,pub provenance:Provenance,pub same_clock_events:Vec<RecordedEvent>,pub cash_prefix:String,pub order_domain:String,pub reason:String,pub prepared_ms:i64,pub expires_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashOrderReviewProof{pub review_token:String,pub owner:String,pub provenance:Provenance,pub same_clock_bindings:Vec<ReviewedCashBinding>,pub cash_prefix:String,pub financial_prefix:String,pub source_bindings_prefix:String,pub order_domain:String,pub reason:String,pub prepared_ms:i64,pub confirmed_ms:i64,pub expires_ms:i64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedCashBinding{pub event_id:String,pub seq:i64,pub payload_sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewedEvidence{provenance:Provenance,order_review:CashOrderReviewProof}
#[derive(Clone)]pub(crate) struct PendingOrderReview{preview:CashOrderReviewPreview,basis:String,source_bindings_prefix:String,approved:Option<CashOrderReviewProof>}
fn prefix_hash(records:&[RecordedEvent])->Result<String,String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(records).map_err(err)?)))}
fn bindings(records:&[RecordedEvent])->Result<Vec<ReviewedCashBinding>,String>{records.iter().map(|r|Ok(ReviewedCashBinding{event_id:r.event.id.clone(),seq:r.seq,payload_sha256:format!("{:x}",Sha256::digest(serde_json::to_vec(r).map_err(err)?))})).collect()}
fn source_bindings_prefix(cn:&rusqlite::Connection,context:&nanfeng_core::events::AccountContext)->Result<String,crate::events::JournalError>{
 let rows:Vec<_>=crate::events::source_bindings(cn)?.into_iter().filter(|b|b.context==*context).collect();
 let bytes=serde_json::to_vec(&rows).map_err(|_|crate::events::JournalError::CommandConflict)?;Ok(format!("{:x}",Sha256::digest(bytes)))
}
fn validate_review_prefix(cn:&rusqlite::Connection,context:&nanfeng_core::events::AccountContext,p:&Provenance,proof:&CashOrderReviewProof,now:i64)->Result<(),crate::events::JournalError>{
 let conflict=||crate::events::JournalError::CommandConflict;
 if proof.owner!=context.owner||proof.provenance!=*p||p.mapping.account!=context.account||!legacy_review_domain(&proof.order_domain)||now<proof.confirmed_ms||now>proof.expires_ms{return Err(conflict())}
 let stored:String=cn.query_row("SELECT metadata FROM broker_month_raw WHERE owner=?1 AND id=?2",params![context.owner,p.raw_id],|r|r.get(0))?;
 let meta:crate::broker_months::RawMetadata=serde_json::from_str(&stored).map_err(|_|conflict())?;
 let (latest,sha):(u32,String)=cn.query_row("SELECT (SELECT MAX(version) FROM broker_month_raw WHERE owner=?1 AND account=?2 AND period=?3),sha256 FROM broker_month_raw WHERE owner=?1 AND id=?4",params![context.owner,meta.account,meta.period,p.raw_id],|r|Ok((r.get(0)?,r.get(1)?)))?;
 if meta.id!=p.raw_id||meta.account!=p.record.account||meta.sha256!=p.raw_sha256||sha!=p.raw_sha256||latest!=meta.version||source_bindings_prefix(cn,context)?!=proof.source_bindings_prefix{return Err(conflict())}
 let journal=crate::events::load(cn,context)?;let records=journal.records();
 let trades=crate::trade_executions::validated_list(cn,&context.owner,&context.account).map_err(|_|conflict())?;
 let financial=format!("{:x}",Sha256::digest(serde_json::to_vec(&(records,trades)).map_err(|_|conflict())?));
 let rows:Vec<_>=journal.active_at(now)?.into_iter().filter(|r|r.event.action.fact().is_some_and(|f|f.effective_ms==p.effective_ms)).cloned().collect();
 if financial!=proof.financial_prefix||prefix_hash(records).map_err(|_|conflict())?!=proof.cash_prefix||bindings(&rows).map_err(|_|conflict())?!=proof.same_clock_bindings{return Err(conflict())}
 Ok(())
}
pub(crate) fn decode(evidence:&Evidence)->Result<(Provenance,Option<CashOrderReviewProof>),String>{
 match evidence.version.as_str(){"v1"=>Ok((serde_json::from_slice(&evidence.raw).map_err(err)?,None)),REVIEWED_VERSION=>{let saved:ReviewedEvidence=serde_json::from_slice(&evidence.raw).map_err(err)?;let p=&saved.order_review;
  if p.provenance!=saved.provenance||p.owner.is_empty()||p.review_token.parse::<crate::credentials::KeyId>().is_err()||p.reason.trim().is_empty()||p.reason.len()>2048||p.reason.chars().any(char::is_control)||!legacy_review_domain(&p.order_domain)||[&p.cash_prefix,&p.financial_prefix,&p.source_bindings_prefix].into_iter().any(|s|s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit()))||p.same_clock_bindings.is_empty()||p.same_clock_bindings.len()>64||p.prepared_ms<p.provenance.effective_ms||p.prepared_ms.checked_add(300000)!=Some(p.expires_ms)||p.confirmed_ms<p.prepared_ms||p.confirmed_ms>p.expires_ms{return Err("BROKER_CASH_ORDER_REVIEW_EVIDENCE_INVALID".into())}
  Ok((saved.provenance,Some(saved.order_review)))},_=>Err("BROKER_ECONOMIC_EVIDENCE_INVALID".into())}
}
pub(crate) fn validate_reviewed_journal(cn:&rusqlite::Connection,context:&nanfeng_core::events::AccountContext,journal:&nanfeng_core::events::Journal)->Result<(),crate::events::JournalError>{
 let conflict=||crate::events::JournalError::CommandConflict;
 let reviewed:Vec<_>=journal.records().iter().filter(|r|r.event.evidence.source==SOURCE&&r.event.evidence.version==REVIEWED_VERSION).collect();
 if reviewed.is_empty(){return Ok(())}let witnesses=crate::events::source_bindings(cn)?;
 for recorded in reviewed{let (p,proof)=decode(&recorded.event.evidence).map_err(|_|conflict())?;let proof=proof.ok_or_else(conflict)?;
  let prior:Vec<_>=journal.records().iter().filter(|r|r.seq<recorded.seq).cloned().collect();let prefix=nanfeng_core::events::Journal::from_records(context.clone(),prior.clone())?;
  // Historical trade membership is bounded by its immutable recorded time,
  // not by execution time. Ambiguous/backdated additions fail this proof;
  // they never redefine an earlier approved financial prefix.
  let historical_trades:Vec<_>=crate::trade_executions::validated_list(cn,&context.owner,&context.account)?.into_iter().filter(|t|t.recorded_ms<=proof.prepared_ms).collect();
  let financial=format!("{:x}",Sha256::digest(serde_json::to_vec(&(prefix.records(),historical_trades)).map_err(|_|conflict())?));
  // Rebuild the source aliases independently of the proof and its witness.
  // Only bindings of the pre-review cash prefix, already recorded when the
  // review was prepared, belong to it. This excludes this review's own witness
  // even when confirmation uses the same timestamp, and later normal aliases.
  let prior_ids:std::collections::HashSet<_>=prior.iter().map(|r|r.event.id.as_str()).collect();
  let historical_bindings:Vec<_>=witnesses.iter().filter(|b|b.context==*context&&b.recorded_ms<=proof.prepared_ms&&prior_ids.contains(b.event_id.as_str())).collect();
  let source_prefix=format!("{:x}",Sha256::digest(serde_json::to_vec(&historical_bindings).map_err(|_|conflict())?));
  if source_prefix!=proof.source_bindings_prefix{return Err(conflict())}
  let active:Vec<_>=prefix.active_at(proof.confirmed_ms)?.into_iter().filter(|r|r.event.action.fact().is_some_and(|f|f.effective_ms==p.effective_ms)).cloned().collect();
  if proof.owner!=context.owner||p.mapping.account!=context.account||p.record.money.currency!=context.currency||financial!=proof.financial_prefix||proof.cash_prefix!=prefix_hash(&prior).map_err(|_|conflict())?||bindings(&active).map_err(|_|conflict())?!=proof.same_clock_bindings||recorded.recorded_ms<proof.confirmed_ms||recorded.recorded_ms>proof.expires_ms||recorded.event.action.fact().is_none_or(|f|f.order_domain!=proof.order_domain){return Err(conflict())}
  let witness=witnesses.iter().find(|b|b.context==*context&&b.source==REVIEW_SOURCE&&b.natural_key==proof.review_token&&b.event_id==recorded.event.id).ok_or_else(conflict)?;
  if witness.recorded_ms!=recorded.recorded_ms||witness.evidence.source!=REVIEW_SOURCE||witness.evidence.version!="v1"||witness.evidence.natural_key!=proof.review_token||witness.evidence.raw!=serde_json::to_vec(&proof).map_err(|_|conflict())?{return Err(conflict())}
 }
 Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Preview{pub token:String,pub provenance:Provenance,pub before_cash:nanfeng_core::decimal::DecimalValue,pub projected_cash:nanfeng_core::decimal::DecimalValue,#[serde(default,skip_serializing_if="Option::is_none")] pub order_review:Option<CashOrderReviewProof>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Receipt{pub event_id:String,pub provenance:Provenance,#[serde(default,skip_serializing_if="Option::is_none")] pub order_review:Option<CashOrderReviewProof>}
#[derive(Clone)]pub(crate) struct Pending{pub preview:Preview,pub basis:String,pub expires_ms:i64}
impl<K:KeyRepository> Ledger<K>{
 pub fn broker_cash_order_review_prepare(&mut self,raw_id:&str,kind:Kind,stable_id:&str,mapping:Mapping,reason:String,now:i64)->Result<CashOrderReviewPreview,String>{
  self.financial_writable()?;self.pending_broker_cash_order_review=None;self.pending_broker_economic=None;
  if reason.trim().is_empty()||reason.len()>2048||reason.chars().any(char::is_control){return Err("BROKER_CASH_ORDER_REVIEW_REASON_REQUIRED".into())}
  let provenance=self.broker_economic_provenance(raw_id,kind,stable_id,mapping,now)?;let local=self.account(&provenance.mapping.account)?;let context=self.context(&local);
  let journal=self.vault.database().read_domain(|cn|crate::events::load(cn,&context)).map_err(err)?;
  let rows:Vec<RecordedEvent>=journal.active_at(now).map_err(err)?.into_iter().filter(|r|r.event.action.fact().is_some_and(|f|f.effective_ms==provenance.effective_ms)).cloned().collect();
  if rows.is_empty()||rows.len()>64{return Err("BROKER_CASH_ORDER_REVIEW_COMPLETE_SET_REQUIRED".into())}
  let domain=rows[0].event.action.fact().ok_or("BROKER_CASH_ORDER_REVIEW_LEGACY_SCOPE_REQUIRED")?.order_domain.clone();
  if !legacy_review_domain(&domain){return Err("BROKER_CASH_ORDER_REVIEW_LEGACY_SCOPE_REQUIRED".into())}
  for row in &rows{let old=if row.event.evidence.source==SOURCE{
    let old=decode(&row.event.evidence)?.0;let receipt=self.broker_economic_receipt(&row.event.id)?.ok_or("BROKER_CASH_ORDER_REVIEW_RECEIPT_INVALID")?;
    if receipt.provenance!=old{return Err("BROKER_CASH_ORDER_REVIEW_RECEIPT_INVALID".into())}old
   }else if row.event.evidence.source==crate::broker_dividend_receipts::SOURCE{
    let receipt:crate::broker_dividend_receipts::Receipt=serde_json::from_slice(&row.event.evidence.raw).map_err(err)?;
    if self.read_broker_dividend(&receipt.token)?!=Some(receipt.clone()){return Err("BROKER_CASH_ORDER_REVIEW_RECEIPT_INVALID".into())}
    let old=if receipt.cash_legs.is_empty(){receipt.provenance.clone()}else{receipt.cash_legs.iter().find(|l|l.cash_root==row.root).ok_or("BROKER_CASH_ORDER_REVIEW_RECEIPT_INVALID")?.provenance.clone()};
    if !crate::broker_dividend_receipts::matches_cash_record(row,&self.owner,&provenance.mapping.account,&old.record.money.currency,old.record.money.amount,old.effective_ms,&receipt.token){return Err("BROKER_CASH_ORDER_REVIEW_RECEIPT_INVALID".into())}old
   }else{return Err("BROKER_CASH_ORDER_REVIEW_LEGACY_SCOPE_REQUIRED".into())};
   if row.event.action.fact().is_none_or(|f|f.order_domain!=domain)||old.mapping.account!=provenance.mapping.account||old.record.account!=provenance.record.account||old.record.money.currency!=provenance.record.money.currency||old.effective_ms!=provenance.effective_ms{return Err("BROKER_CASH_ORDER_REVIEW_LEGACY_SCOPE_REQUIRED".into())}
   return_interpretation(&row.event.evidence)?;
  }
  let preview=CashOrderReviewPreview{token:crate::credentials::KeyId::generate().map_err(err)?.to_string(),provenance,same_clock_events:rows,cash_prefix:prefix_hash(journal.records())?,order_domain:domain,reason,prepared_ms:now,expires_ms:now.checked_add(300000).ok_or("BROKER_ECONOMIC_TIME_INVALID")?};
  let basis=self.basis(&preview.provenance.mapping.account)?;let source_bindings_prefix=self.vault.database().read_domain(|cn|source_bindings_prefix(cn,&context)).map_err(err)?;
  self.pending_broker_cash_order_review=Some(Box::new(PendingOrderReview{preview:preview.clone(),basis,source_bindings_prefix,approved:None}));Ok(preview)
 }
 pub fn broker_cash_order_review_finish(&mut self,token:&str,publish:bool,confirmed:bool,now:i64)->Result<Option<CashOrderReviewProof>,String>{
  self.financial_writable()?;let pending=self.pending_broker_cash_order_review.as_ref().filter(|p|p.preview.token==token).cloned().ok_or("BROKER_CASH_ORDER_REVIEW_MISSING")?;
  if !publish{self.pending_broker_cash_order_review=None;return Ok(None)}if !confirmed{return Err("BROKER_CASH_ORDER_REVIEW_HUMAN_CONFIRMATION_REQUIRED".into())}
  let review=&pending.preview;if now<review.prepared_ms||now>review.expires_ms||self.basis(&review.provenance.mapping.account)?!=pending.basis{return Err("BROKER_CASH_ORDER_REVIEW_STALE".into())}
  let p=self.broker_economic_provenance(&review.provenance.raw_id,review.provenance.kind.clone(),&review.provenance.record.stable_id,review.provenance.mapping.clone(),now)?;if p!=review.provenance{return Err("BROKER_CASH_ORDER_REVIEW_SOURCE_CHANGED".into())}
  let proof=CashOrderReviewProof{review_token:token.into(),owner:self.owner.clone(),provenance:p,same_clock_bindings:bindings(&review.same_clock_events)?,cash_prefix:review.cash_prefix.clone(),financial_prefix:pending.basis.clone(),source_bindings_prefix:pending.source_bindings_prefix.clone(),order_domain:review.order_domain.clone(),reason:review.reason.clone(),prepared_ms:review.prepared_ms,confirmed_ms:now,expires_ms:review.expires_ms};
  self.pending_broker_cash_order_review.as_mut().ok_or("BROKER_CASH_ORDER_REVIEW_MISSING")?.approved=Some(proof.clone());Ok(Some(proof))
 }
 pub fn broker_economic_reviewed_preview(&mut self,raw_id:&str,kind:Kind,stable_id:&str,mapping:Mapping,review_token:&str,now:i64)->Result<Preview,String>{
  self.financial_writable()?;let pending=self.pending_broker_cash_order_review.take().filter(|p|p.preview.token==review_token).ok_or("BROKER_CASH_ORDER_REVIEW_MISSING")?;let proof=pending.approved.ok_or("BROKER_CASH_ORDER_REVIEW_HUMAN_CONFIRMATION_REQUIRED")?;
  if now<proof.confirmed_ms||now>proof.expires_ms||self.basis(&mapping.account)?!=pending.basis{return Err("BROKER_CASH_ORDER_REVIEW_STALE".into())}
  let p=self.broker_economic_provenance(raw_id,kind,stable_id,mapping,now)?;if p!=proof.provenance{return Err("BROKER_CASH_ORDER_REVIEW_SOURCE_CHANGED".into())}
  let preview=self.broker_economic_build_preview(p,Some(proof),now)?;self.pending_broker_cash_order_review=None;Ok(preview)
 }
 pub(crate) fn broker_economic_current(&mut self,raw_id:&str)->Result<crate::broker_months::ParsedMonth,String>{self.broker_month_current_parsed(raw_id)?.ok_or_else(||"BROKER_ECONOMIC_READ_OR_REBUILD_SOURCE_FIRST".into())}
 pub(crate) fn broker_economic_latest(&mut self,raw_id:&str)->Result<(),String>{
  let meta=self.broker_month_metadata(raw_id)?.ok_or("BROKER_ECONOMIC_RAW_MISSING")?;
  let latest:u32=self.vault.database().read(|cn|cn.query_row("SELECT MAX(version) FROM broker_month_raw WHERE owner=?1 AND account=?2 AND period=?3",params![self.owner,meta.account,meta.period],|r|r.get(0))).map_err(err)?;
  if meta.version!=latest{return Err("BROKER_ECONOMIC_SOURCE_REVISION_REVIEW_REQUIRED".into())}Ok(())
 }
 pub fn broker_economic_preview(&mut self,raw_id:&str,kind:Kind,stable_id:&str,mapping:Mapping,now:i64)->Result<Preview,String>{
  self.financial_writable()?;self.pending_broker_economic=None;self.pending_broker_cash_order_review=None;
  let provenance=self.broker_economic_provenance(raw_id,kind,stable_id,mapping,now)?;self.broker_economic_build_preview(provenance,None,now)
 }
 fn broker_economic_provenance(&mut self,raw_id:&str,kind:Kind,stable_id:&str,mapping:Mapping,now:i64)->Result<Provenance,String>{
  self.financial_writable()?;self.broker_economic_latest(raw_id)?;
  if mapping.evidence.trim().is_empty()||mapping.evidence.len()>2048||mapping.evidence.chars().any(char::is_control){return Err("BROKER_ECONOMIC_MAPPING_REQUIRED".into())}
  validate_boundary(&kind,&mapping.boundary)?;let parsed=self.broker_economic_current(raw_id)?;let record=source_record(&parsed,&kind,stable_id)?;let local=self.account(&mapping.account)?;
  let effective_ms=nanfeng_core::broker_cash_time::utc_ms(&record.date_time_text,mapping.offset_minutes)?;
  if record.money.currency!=local.currency||effective_ms<=local.opening_ms||effective_ms>now{return Err("BROKER_ECONOMIC_ACCOUNT_CURRENCY_TIME_MISMATCH".into())}
  self.ensure_activity_cash_mapping(&record.account,&record.money.currency,&mapping.account)?;
  match (&record.conid,&mapping.security){(Some(_),Some(security))=>{if !self.securities()?.iter().any(|s|s==security&&s.from_ms<=effective_ms){return Err("BROKER_ECONOMIC_SECURITY_MAPPING_INVALID".into())}},(None,None)=>{},_=>return Err("BROKER_ECONOMIC_SECURITY_MAPPING_REQUIRED".into())}
  if kind==Kind::PaymentInLieu&&!mapping.security.as_ref().is_some_and(|s|record.symbol.as_deref()==Some(s.symbol.as_str())&&record.money.currency==s.currency){return Err("BROKER_PAYMENT_IN_LIEU_SECURITY_MAPPING_INVALID".into())}
  // Source cash alone supplies neither ex-date nor reviewed gross/tax/net
  // entitlement. Security dividends use the existing corporate-action owner
  // and exact existing-cash association; this writer must not bypass it.
  if kind==Kind::Dividend{return Err("BROKER_DIVIDEND_ENTITLEMENT_REVIEW_REQUIRED".into())}
  let key=natural_key(&record);let prior:Option<String>=self.vault.database().read(|cn|cn.query_row("SELECT id FROM cash_events WHERE owner=?1 AND source=?2 AND natural_key=?3 AND revision=1",params![self.owner,SOURCE,key],|r|r.get(0)).optional()).map_err(err)?;
  if let Some(id)=prior{let prior=self.broker_economic_receipt(&id)?.ok_or("BROKER_ECONOMIC_RECEIPT_INVALID")?;if prior.provenance.record!=record{return Err("BROKER_ECONOMIC_SOURCE_CHANGED_REVIEW_REQUIRED".into())}return Err(format!("BROKER_ECONOMIC_ALREADY_CONFIRMED:{id}"))}
  if self.vault.database().read_domain(|cn|cash_source_claimed(cn,&self.owner,&key)).map_err(err)?{return Err("BROKER_ECONOMIC_ALREADY_CONFIRMED_OTHER_SOURCE".into())}
  if record.external_id.is_none(){
   let ids:Vec<String>=self.vault.database().read(|cn|cn.prepare("SELECT id FROM cash_events WHERE owner=?1 AND source=?2 AND revision=1")?.query_map(params![self.owner,SOURCE],|r|r.get(0))?.collect()).map_err(err)?;
   for id in ids{let prior=self.broker_economic_receipt(&id)?.ok_or("BROKER_ECONOMIC_RECEIPT_INVALID")?;let old=&prior.provenance.record;if prior.provenance.raw_id!=raw_id&&old.external_id.is_none()&&old.account==record.account&&old.source_type==record.source_type&&old.date_time_text==record.date_time_text&&old.money.currency==record.money.currency&&old.conid==record.conid{return Err("BROKER_ECONOMIC_FINGERPRINT_REVISION_REVIEW_REQUIRED".into())}}
  }
  Ok(Provenance{raw_id:raw_id.into(),raw_sha256:parsed.raw_sha256,parser_version:parsed.parser_version,kind,record,mapping,effective_ms})
 }
 fn broker_economic_build_preview(&mut self,provenance:Provenance,order_review:Option<CashOrderReviewProof>,now:i64)->Result<Preview,String>{
  let local=self.account(&provenance.mapping.account)?;let context=self.context(&local);let domain=order_review.as_ref().map_or_else(||cash_order_domain(&provenance.record),|p|p.order_domain.clone());
  self.vault.database().read_domain(|cn|{if let Some(proof)=&order_review{validate_review_prefix(cn,&context,&provenance,proof,now)?;}if !cash_order_compatible(cn,&context,provenance.effective_ms,now,&domain)?{return Err(crate::events::JournalError::CommandConflict)}Ok(())}).map_err(|_|"BROKER_CASH_ORDER_DOMAIN_REVIEW_REQUIRED".to_string())?;
  let before_cash=self.read(&provenance.mapping.account,now)?.view.cash;let projected_cash=before_cash.checked_add_exact(provenance.record.money.amount).map_err(err)?;
  let token=crate::credentials::KeyId::generate().map_err(err)?.to_string();let basis=self.basis(&provenance.mapping.account)?;
  let preview=Preview{token,provenance,before_cash,projected_cash,order_review};self.pending_broker_economic=Some(Box::new(Pending{preview:preview.clone(),basis,expires_ms:now.checked_add(300000).ok_or("BROKER_ECONOMIC_TIME_INVALID")?}));Ok(preview)
 }
 pub fn broker_economic_cancel(&mut self,token:&str)->Result<(),String>{if self.pending_broker_economic.as_ref().is_some_and(|p|p.preview.token==token){self.pending_broker_economic=None;Ok(())}else{Err("BROKER_ECONOMIC_PREVIEW_MISSING".into())}}
 pub fn broker_economic_confirm(&mut self,token:&str,confirmed:bool,now:i64)->Result<Receipt,String>{
  self.financial_writable()?;if !confirmed{return Err("BROKER_ECONOMIC_HUMAN_CONFIRMATION_REQUIRED".into())}if let Some(receipt)=self.broker_economic_receipt(token)?{return Ok(receipt)}
  let pending=self.pending_broker_economic.as_ref().filter(|p|p.preview.token==token).cloned().ok_or("BROKER_ECONOMIC_PREVIEW_MISSING")?;let p=&pending.preview.provenance;
  if p.kind==Kind::Dividend{return Err("BROKER_DIVIDEND_ENTITLEMENT_REVIEW_REQUIRED".into())}
  if now<p.effective_ms||now>pending.expires_ms||self.basis(&p.mapping.account)?!=pending.basis{return Err("BROKER_ECONOMIC_PREVIEW_STALE".into())}
  self.broker_economic_latest(&p.raw_id)?;let parsed=self.broker_economic_current(&p.raw_id)?;if parsed.raw_sha256!=p.raw_sha256||parsed.parser_version!=p.parser_version||source_record(&parsed,&p.kind,&p.record.stable_id)?!=p.record{return Err("BROKER_ECONOMIC_SOURCE_CHANGED_REVIEW_REQUIRED".into())}
  self.ensure_activity_cash_mapping(&p.record.account,&p.record.money.currency,&p.mapping.account)?;
  let local=self.account(&p.mapping.account)?;let context=self.context(&local);let key=natural_key(&p.record);let review=&pending.preview.order_review;
  let (raw,version,domain)=if let Some(proof)=review{(serde_json::to_vec(&ReviewedEvidence{provenance:p.clone(),order_review:proof.clone()}).map_err(err)?,REVIEWED_VERSION,proof.order_domain.clone())}else{(serde_json::to_vec(p).map_err(err)?,"v1",cash_order_domain(&p.record))};
  self.vault.database().write_domain(|tx|->Result<(),crate::events::JournalError>{
   if cash_source_claimed(tx,&context.owner,&key)?{return Err(crate::events::JournalError::CommandConflict)}
   if let Some(proof)=review{validate_review_prefix(tx,&context,p,proof,now)?;}
   if !cash_order_compatible(tx,&context,p.effective_ms,now,&domain)?{return Err(crate::events::JournalError::CommandConflict)}
   let largest:i64=tx.query_row("SELECT COALESCE(MAX(business_order),0) FROM cash_heads WHERE owner=?1 AND account=?2 AND effective_ms=?3",params![context.owner,context.account,p.effective_ms],|r|r.get(0))?;let order=u32::try_from(largest.checked_add(1).ok_or(crate::events::JournalError::CommandConflict)?).map_err(|_|crate::events::JournalError::CommandConflict)?;
   let event=NewEvent{id:token.into(),evidence:Evidence{source:SOURCE.into(),natural_key:key,version:version.into(),raw},action:Action::Record{fact:CashFact{amount:p.record.money.amount,currency:p.record.money.currency.clone(),effective_ms:p.effective_ms,order,order_domain:domain}}};
   crate::events::append_tx(tx,&Command{context:context.clone(),id:token.into(),events:vec![event]},||Ok(now))?;
   if let Some(proof)=review{crate::events::bind_source_tx(tx,&crate::events::CashSourceBinding{context,source:REVIEW_SOURCE.into(),natural_key:proof.review_token.clone(),event_id:token.into(),evidence:Evidence{source:REVIEW_SOURCE.into(),natural_key:proof.review_token.clone(),version:"v1".into(),raw:serde_json::to_vec(proof)?},recorded_ms:now})?;}
   Ok(())
  }).map_err(err)?;self.pending_broker_economic=None;self.broker_economic_receipt(token)?.ok_or_else(||"BROKER_ECONOMIC_RECEIPT_RECONCILIATION_REQUIRED".into())
 }
 pub fn broker_economic_receipt(&mut self,event_id:&str)->Result<Option<Receipt>,String>{
  let saved:Option<(Vec<u8>,Vec<u8>)>=self.vault.database().read(|cn|cn.query_row("SELECT payload,payload_sha FROM cash_events WHERE id=?1 AND owner=?2 AND source=?3 AND revision=1",params![event_id,self.owner,SOURCE],|r|Ok((r.get(0)?,r.get(1)?))).optional()).map_err(err)?;
  let Some((raw,hash))=saved else{return Ok(None)};if Sha256::digest(&raw).as_slice()!=hash{return Err("BROKER_ECONOMIC_RECEIPT_INTEGRITY".into())}
  let recorded:RecordedEvent=serde_json::from_slice(&raw).map_err(err)?;let (p,order_review)=decode(&recorded.event.evidence)?;return_interpretation(&recorded.event.evidence)?;
  let parsed=self.broker_month_parsed(&p.raw_id,&p.parser_version)?.ok_or("BROKER_ECONOMIC_RECEIPT_SOURCE_MISSING")?;let local=self.account(&p.mapping.account)?;let fact=recorded.event.action.fact().ok_or("BROKER_ECONOMIC_RECEIPT_INTEGRITY")?;
  if parsed.raw_sha256!=p.raw_sha256||source_record(&parsed,&p.kind,&p.record.stable_id)?!=p.record||local.currency!=p.record.money.currency||fact.amount!=p.record.money.amount||fact.currency!=p.record.money.currency||fact.effective_ms!=p.effective_ms||recorded.event.id!=event_id{return Err("BROKER_ECONOMIC_RECEIPT_INTEGRITY".into())}
  let journal=self.source(&p.mapping.account)?.0;if !journal.records().iter().any(|r|r==&recorded){return Err("BROKER_ECONOMIC_RECEIPT_INTEGRITY".into())}
  if let Some(proof)=&order_review{let prior:Vec<_>=journal.records().iter().filter(|r|r.seq<recorded.seq).cloned().collect();let referenced:Vec<_>=prior.iter().filter(|r|proof.same_clock_bindings.iter().any(|b|b.event_id==r.event.id&&b.seq==r.seq)).cloned().collect();if proof.owner!=self.owner||proof.cash_prefix!=prefix_hash(&prior)?||bindings(&referenced)?!=proof.same_clock_bindings||fact.order_domain!=proof.order_domain{return Err("BROKER_CASH_ORDER_REVIEW_EVIDENCE_INVALID".into())}}
  Ok(Some(Receipt{event_id:event_id.into(),provenance:p,order_review}))
 }
}
