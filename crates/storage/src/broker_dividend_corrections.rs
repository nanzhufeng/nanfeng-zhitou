//! Explicit paid-receipt cash adjustments through the original cash Journal.
//! Original entitlement, payment, receipt and frozen reports are never rewritten.
use crate::{broker_dividend_receipts::{self as bridge,CashMode,Draft,Preview,Receipt},broker_economic_events::{self,Kind,Provenance},dividend_cash_receipts,events};
use nanfeng_core::{decimal::DecimalValue,events::{Evidence,Action,CashFact,Command,NewEvent,RecordedEvent}};
fn negative(value:DecimalValue)->bool{!value.is_positive()&&value!="0".parse::<DecimalValue>().expect("literal zero")}
pub(crate) const VERSION:&str="v3-paid-receipt-correction";
fn reference(draft:&Draft)->Result<&str,String>{match &draft.cash_mode{Some(CashMode::CorrectionOfPaidReceipt{receipt_token}) if receipt_token.len()==64&&receipt_token.bytes().all(|b|b.is_ascii_hexdigit())=>Ok(receipt_token),_=>Err("BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAID_RECEIPT_REQUIRED".into())}}
fn root(token:&str)->Result<&str,String>{if token.len()==64&&token.bytes().all(|b|b.is_ascii_hexdigit()){Ok(&token[..32])}else{Err("BROKER_DIVIDEND_CORRECTION_TOKEN_INVALID".into())}}
pub(crate) fn interpretation(evidence:&Evidence)->Result<Option<(Option<bool>,String)>,String>{
 let r:Receipt=serde_json::from_slice(&evidence.raw).map_err(|_|"BROKER_DIVIDEND_CORRECTION_EVIDENCE_INVALID")?;
 let security=r.draft.mapping.security.as_ref().ok_or("BROKER_DIVIDEND_CORRECTION_SECURITY_REQUIRED")?;let scope=&r.association.request.scope;
 if evidence.source!=bridge::SOURCE||evidence.version!=VERSION||evidence.natural_key!=bridge::source_key(&r.provenance)||reference(&r.draft)?!=dividend_cash_receipts::receipt_token(&r.association)||r.token!=bridge::token(&r.draft,&r.provenance,&r.association)||!r.cash_legs.is_empty()||!r.draft.cash_legs.is_empty()||!r.draft.financial_values_reviewed||!r.association.dividend_income_confirmed||!r.association.cash_roots.is_empty()||r.draft.cash_root!=r.association.cash_root||r.draft.application_id!=r.association.application_id||scope.context.account!=r.draft.mapping.account||scope.context.currency!=r.provenance.record.money.currency||scope.catalog!=security.catalog||scope.instrument!=security.instrument||scope.listing!=security.listing||scope.listing_revision!=security.revision||r.provenance.mapping!=r.draft.mapping||r.provenance.kind!=Kind::Dividend||r.provenance.record.source_type!="Dividends"||r.provenance.record.conid.is_none()||r.provenance.record.symbol.as_deref()!=Some(security.symbol.as_str())||r.draft.raw_id!=r.provenance.raw_id||r.draft.stable_id!=r.provenance.record.stable_id||r.draft.net!=r.provenance.record.money.amount||!negative(r.draft.net)||nanfeng_core::broker_cash_time::utc_ms(&r.provenance.record.date_time_text,r.draft.mapping.offset_minutes)?!=r.provenance.effective_ms{return Err("BROKER_DIVIDEND_CORRECTION_EVIDENCE_INVALID".into())}
 Ok(Some((Some(false),r.token)))
}
pub(crate) fn matches_cash(record:&RecordedEvent,owner:&str,account:&str,currency:&str,amount:DecimalValue,at:i64,proof:&str)->bool{
 let Ok(Some((Some(false),expected)))=interpretation(&record.event.evidence) else{return false};let Ok(r)=serde_json::from_slice::<Receipt>(&record.event.evidence.raw) else{return false};let Some(f)=record.event.action.fact() else{return false};let Ok(id)=root(proof) else{return false};let context=&r.association.request.scope.context;
 expected==proof&&record.revision==1&&record.root==id&&record.event.id==id&&record.root_source==bridge::SOURCE&&record.root_key==bridge::source_key(&r.provenance)&&context.owner==owner&&context.account==account&&context.currency==currency&&f.currency==currency&&f.amount==amount&&amount==r.draft.net&&f.effective_ms==at&&at==r.provenance.effective_ms&&record.recorded_ms>=at&&matches!(record.event.action,Action::Record{..})
}
impl<K:crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K>{
 fn correction_original(&mut self,draft:&Draft,now:i64)->Result<(dividend_cash_receipts::Saved,Receipt),String>{
  let paid=self.read_dividend_receipt(reference(draft)?)?.ok_or("BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAID_RECEIPT_MISSING")?;
  let scope=&paid.receipt.request.scope;let security=draft.mapping.security.as_ref().ok_or("BROKER_DIVIDEND_CORRECTION_SECURITY_REQUIRED")?;
  if scope.context.owner!=self.owner||scope.context.account!=draft.mapping.account||scope.catalog!=security.catalog||scope.instrument!=security.instrument||scope.listing!=security.listing||scope.listing_revision!=security.revision||paid.receipt.application_id!=draft.application_id||paid.receipt.cash_root!=draft.cash_root||!paid.receipt.cash_roots.is_empty(){return Err("BROKER_DIVIDEND_CORRECTION_ORIGINAL_SCOPE_MISMATCH".into())}
  let choice=self.dividend_receipt_view(&draft.mapping.account,draft.business_ms,now)?.choices.into_iter().find(|c|c.entitlement.application_id==draft.application_id).ok_or("BROKER_DIVIDEND_CORRECTION_ORIGINAL_ENTITLEMENT_MISSING")?;
  if !choice.entitlement.cash_booked||choice.entitlement.gross!=draft.gross||choice.entitlement.tax!=draft.tax||choice.paid_receipt.as_ref()!=Some(&paid){return Err("BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAYMENT_CHANGED".into())}
  let applied=crate::action_application::read_applied_record(self.vault.database(),&self.owner,&draft.application_id).map_err(|e|e.to_string())?.ok_or("BROKER_DIVIDEND_CORRECTION_ORIGINAL_ENTITLEMENT_MISSING")?;
  if !matches!(applied.body,nanfeng_core::action_application::ActionRecordBody::Apply{candidate,..} if candidate.details.entitlement_ms==draft.ex_entitlement_ms){return Err("BROKER_DIVIDEND_CORRECTION_ENTITLEMENT_DATE_MISMATCH".into())}
  let bindings=self.vault.database().read_domain(events::source_bindings).map_err(|e|e.to_string())?;
  for b in bindings.into_iter().filter(|b|b.context==scope.context&&b.source==bridge::SOURCE&&b.evidence.version!=VERSION){
   let original:Receipt=serde_json::from_slice(&b.evidence.raw).map_err(|e|e.to_string())?;
   if original.association==paid.receipt&&original.cash_legs.is_empty(){let valid=self.read_broker_dividend(&original.token)?.ok_or("BROKER_DIVIDEND_CORRECTION_ORIGINAL_SOURCE_MISSING")?;return Ok((paid,valid))}
  }
  Err("BROKER_DIVIDEND_CORRECTION_ORIGINAL_SOURCE_REQUIRED".into())
 }
 pub(crate) fn prepare_broker_dividend_correction(&mut self,draft:Draft,now:i64)->Result<Preview,String>{
  if !draft.financial_values_reviewed||!draft.cash_legs.is_empty()||draft.mapping.evidence.trim().is_empty()||draft.mapping.evidence.len()>2048||draft.mapping.evidence.chars().any(char::is_control){return Err("BROKER_DIVIDEND_CORRECTION_EXPLICIT_REVIEW_REQUIRED".into())}
  broker_economic_events::validate_boundary(&Kind::Dividend,&draft.mapping.boundary)?;self.broker_economic_latest(&draft.raw_id)?;let parsed=self.broker_economic_current(&draft.raw_id)?;let record=broker_economic_events::source_record(&parsed,&Kind::Dividend,&draft.stable_id)?;
  let account=self.account(&draft.mapping.account)?;let security=draft.mapping.security.as_ref().ok_or("BROKER_DIVIDEND_CORRECTION_SECURITY_REQUIRED")?;let at=nanfeng_core::broker_cash_time::utc_ms(&record.date_time_text,draft.mapping.offset_minutes)?;
  if record.source_type!="Dividends"||!negative(record.money.amount)||record.money.amount!=draft.net||record.money.currency!=account.currency||at<=account.opening_ms||at>draft.business_ms||draft.business_ms>now||!self.securities()?.iter().any(|s|s==security&&s.from_ms<=at){return Err("BROKER_DIVIDEND_CORRECTION_SOURCE_SCOPE_INVALID".into())}
  self.ensure_activity_cash_mapping(&record.account,&record.money.currency,&draft.mapping.account)?;let (paid,original)=self.correction_original(&draft,now)?;
  if record.account!=original.provenance.record.account||record.conid!=original.provenance.record.conid||record.symbol!=original.provenance.record.symbol||at<original.provenance.effective_ms{return Err("BROKER_DIVIDEND_CORRECTION_ORIGINAL_SOURCE_MISMATCH".into())}
  let context=self.context(&account);let key=format!("ibkr-flex:{}",record.stable_id);let mut remaining=original.draft.net;
  let bindings=self.vault.database().read_domain(events::source_bindings).map_err(|e|e.to_string())?;
  for b in bindings.into_iter().filter(|b|b.context==context&&b.source==bridge::SOURCE&&b.evidence.version==VERSION){let r:Receipt=serde_json::from_slice(&b.evidence.raw).map_err(|e|e.to_string())?;if reference(&r.draft)?==paid.token{self.read_broker_dividend_correction(r.clone(),&b)?;remaining=remaining.checked_add_exact(r.draft.net).map_err(|e|e.to_string())?;}}
  if negative(remaining.checked_add_exact(draft.net).map_err(|e|e.to_string())?){return Err("BROKER_DIVIDEND_CORRECTION_EXCEEDS_ORIGINAL_PAID_NET".into())}
  let claimed=self.vault.database().read_domain(|cn|broker_economic_events::cash_source_claimed(cn,&self.owner,&key)).map_err(|e|e.to_string())?;if claimed{return Err("BROKER_DIVIDEND_CORRECTION_SOURCE_ALREADY_CONFIRMED".into())}
  if !self.vault.database().read_domain(|cn|broker_economic_events::cash_order_compatible(cn,&context,at,now,&broker_economic_events::cash_order_domain(&record))).map_err(|e|e.to_string())?{return Err("BROKER_CASH_ORDER_DOMAIN_REVIEW_REQUIRED".into())}
  let provenance=Provenance{raw_id:parsed.raw_id,raw_sha256:parsed.raw_sha256,parser_version:parsed.parser_version,kind:Kind::Dividend,record,mapping:draft.mapping.clone(),effective_ms:at};let prefix=self.vault.database().read(crate::action_application::FinancialPrefix::capture).map_err(|e|e.to_string())?;
  let preview=Preview{token:bridge::token(&draft,&provenance,&paid.receipt),draft,provenance,association:dividend_cash_receipts::Preview{token:paid.token,receipt:paid.receipt,prefix},expires_ms:now.checked_add(300000).ok_or("BROKER_DIVIDEND_TIME_INVALID")?,cash_legs:vec![]};self.pending_broker_dividend=Some(Box::new(preview.clone()));Ok(preview)
 }
 pub(crate) fn finish_broker_dividend_correction(&mut self,preview:Preview,now:i64)->Result<Option<Receipt>,String>{
  // The pending expiry is server-generated from this preview's preparation time.
  let prepared_ms=preview.expires_ms.checked_sub(300000).ok_or("BROKER_DIVIDEND_CORRECTION_PREVIEW_STALE")?;
  if now<prepared_ms||now>preview.expires_ms||now<preview.association.receipt.recorded_ms||self.vault.database().read(crate::action_application::FinancialPrefix::capture).map_err(|e|e.to_string())?!=preview.association.prefix{return Err("BROKER_DIVIDEND_CORRECTION_PREVIEW_STALE".into())}
  let refresh=self.prepare_broker_dividend_correction(preview.draft.clone(),now);self.pending_broker_dividend=Some(Box::new(preview.clone()));let refreshed=refresh?;if refreshed.token!=preview.token||refreshed.provenance!=preview.provenance||refreshed.association.receipt!=preview.association.receipt{return Err("BROKER_DIVIDEND_CORRECTION_SOURCE_CHANGED".into())}
  let receipt=Receipt{token:preview.token.clone(),draft:preview.draft,provenance:preview.provenance,association:preview.association.receipt,cash_legs:vec![]};let id=root(&receipt.token)?.to_string();let context=receipt.association.request.scope.context.clone();let key=bridge::source_key(&receipt.provenance);let raw=serde_json::to_vec(&receipt).map_err(|e|e.to_string())?;
  self.vault.database().write_domain(|tx|->Result<(),events::JournalError>{
   if crate::action_application::FinancialPrefix::capture(tx)?!=preview.association.prefix||broker_economic_events::cash_source_claimed(tx,&context.owner,&key)?{return Err(events::JournalError::CommandConflict)}
   let at=receipt.provenance.effective_ms;let domain=broker_economic_events::cash_order_domain(&receipt.provenance.record);if !broker_economic_events::cash_order_compatible(tx,&context,at,now,&domain)?{return Err(events::JournalError::CommandConflict)}
   let maximum:i64=tx.query_row("SELECT COALESCE(MAX(business_order),0) FROM cash_heads WHERE owner=?1 AND account=?2 AND effective_ms=?3",rusqlite::params![context.owner,context.account,at],|r|r.get(0))?;let order=u32::try_from(maximum.checked_add(1).ok_or(events::JournalError::CommandConflict)?).map_err(|_|events::JournalError::CommandConflict)?;
   let evidence=Evidence{source:bridge::SOURCE.into(),natural_key:key.clone(),version:VERSION.into(),raw:raw.clone()};events::append_tx(tx,&Command{context:context.clone(),id:id.clone(),events:vec![NewEvent{id:id.clone(),evidence:evidence.clone(),action:Action::Record{fact:CashFact{amount:receipt.draft.net,currency:context.currency.clone(),effective_ms:at,order,order_domain:domain}}}]},||Ok(now))?;
   events::bind_source_tx(tx,&events::CashSourceBinding{context:context.clone(),source:bridge::SOURCE.into(),natural_key:key.clone(),event_id:id.clone(),evidence,recorded_ms:now})?;Ok(())
  }).map_err(|e|e.to_string())?;self.pending_broker_dividend=None;Ok(Some(receipt))
 }
 pub(crate) fn read_broker_dividend_correction(&mut self,receipt:Receipt,binding:&events::CashSourceBinding)->Result<Receipt,String>{
  interpretation(&binding.evidence)?;let id=root(&receipt.token)?;let paid=self.read_dividend_receipt(reference(&receipt.draft)?)?.ok_or("BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAID_RECEIPT_MISSING")?;
  if paid.receipt!=receipt.association||binding.context!=receipt.association.request.scope.context||binding.context.owner!=self.owner||binding.event_id!=id||binding.natural_key!=bridge::source_key(&receipt.provenance){return Err("BROKER_DIVIDEND_CORRECTION_RECEIPT_INVALID".into())}
  let parsed=self.broker_month_parsed(&receipt.provenance.raw_id,&receipt.provenance.parser_version)?.ok_or("BROKER_DIVIDEND_CORRECTION_SOURCE_MISSING")?;if parsed.raw_sha256!=receipt.provenance.raw_sha256||broker_economic_events::source_record(&parsed,&Kind::Dividend,&receipt.provenance.record.stable_id)?!=receipt.provenance.record{return Err("BROKER_DIVIDEND_CORRECTION_SOURCE_CHANGED".into())}
  let journal=self.source(&receipt.draft.mapping.account)?.0;let record=journal.records().iter().find(|r|r.root==id&&r.revision==1).ok_or("BROKER_DIVIDEND_CORRECTION_CASH_MISSING")?;
  if record.recorded_ms!=binding.recorded_ms||!matches_cash(record,&self.owner,&receipt.draft.mapping.account,&receipt.provenance.record.money.currency,receipt.draft.net,receipt.provenance.effective_ms,&receipt.token){return Err("BROKER_DIVIDEND_CORRECTION_CASH_CHANGED".into())}Ok(receipt)
 }
}
