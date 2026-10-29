//! Explicit source-leg review within the original dividend receipt and Journal transaction.
use crate::{broker_dividend_receipts::{self as bridge,CashLeg,CashLegRole,CashMode,Draft,Preview,Receipt},broker_economic_events::{self,Kind,Provenance},dividend_cash_receipts,events,credentials::KeyRepository,ledger_workflow::Ledger};
use nanfeng_core::{decimal::DecimalValue,events::{Evidence,RecordedEvent},identity::valid_id,research::fingerprint};
const VERSION:&str="v2-cash-legs";
fn key(p:&Provenance)->String{format!("ibkr-flex:{}",p.record.stable_id)}
fn token(draft:&Draft,provenance:&Provenance,association:&dividend_cash_receipts::Receipt,legs:&[CashLeg])->String{
 fingerprint(&(draft,provenance,&association.request,&association.application_id,&association.cash_root,&association.cash_roots,&association.entitlement_fingerprint,association.dividend_income_confirmed,&association.evidence,legs))
}
fn invalid()->String{"BROKER_DIVIDEND_EXPLICIT_CASH_LEGS_INVALID".into()}
fn checked(receipt:&Receipt)->Result<(),String>{
 let draft=&receipt.draft;let legs=&receipt.cash_legs;let context=&receipt.association.request.scope.context;
 if legs.len()<2||legs.len()>16||draft.cash_legs.len()!=legs.len()||draft.cash_mode!=Some(CashMode::FirstSourceCash)||!draft.cash_root.is_empty()||!draft.financial_values_reviewed||!receipt.association.dividend_income_confirmed||draft.mapping.evidence.trim().is_empty()||draft.application_id!=receipt.association.application_id||draft.mapping.account!=context.account||draft.mapping!=receipt.provenance.mapping||draft.mapping.boundary!=nanfeng_core::cash_analysis::FlowKind::Internal||receipt.provenance.raw_id!=draft.raw_id||receipt.provenance.record.stable_id!=draft.stable_id||receipt.provenance.kind!=Kind::Dividend||legs[0].role!=CashLegRole::GrossDividend||legs[0].provenance!=receipt.provenance||legs[0].cash_root!=receipt.association.cash_root{return Err(invalid())}
 if receipt.association.cash_roots!=legs.iter().map(|l|l.cash_root.clone()).collect::<Vec<_>>()||receipt.token!=token(draft,&receipt.provenance,&receipt.association,legs){return Err(invalid())}
 let security=draft.mapping.security.as_ref().ok_or_else(invalid)?;let scope=&receipt.association.request.scope;
 if scope.catalog!=security.catalog||scope.instrument!=security.instrument||scope.listing!=security.listing||scope.listing_revision!=security.revision{return Err(invalid())}
 let mut ids=std::collections::BTreeSet::new();let mut roots=std::collections::BTreeSet::new();
 let zero=draft.gross.checked_sub_exact(draft.gross).map_err(|_|invalid())?;let mut gross=zero;let mut taxes=zero;
 for (selection,leg) in draft.cash_legs.iter().zip(legs){
  let p=&leg.provenance;let r=&p.record;
  if selection.stable_id!=r.stable_id||selection.role!=leg.role||!ids.insert(&r.stable_id)||!valid_id(&leg.cash_root)||!roots.insert(&leg.cash_root)||p.raw_id!=receipt.provenance.raw_id||p.raw_sha256!=receipt.provenance.raw_sha256||p.parser_version!=receipt.provenance.parser_version||p.mapping!=draft.mapping||r.account!=receipt.provenance.record.account||r.money.currency!=context.currency||r.conid.as_ref().is_some_and(|v|Some(v)!=receipt.provenance.record.conid.as_ref())||r.symbol.as_ref().is_some_and(|v|v!=&security.symbol)||nanfeng_core::broker_cash_time::utc_ms(&r.date_time_text,draft.mapping.offset_minutes)?!=p.effective_ms||p.effective_ms>draft.business_ms{return Err(invalid())}
  match leg.role{
   CashLegRole::GrossDividend=>{if p.kind!=Kind::Dividend||r.source_type!="Dividends"||!r.money.amount.is_positive()||r.conid.is_none()||r.symbol.as_deref()!=Some(security.symbol.as_str()){return Err(invalid())}gross=gross.checked_add_exact(r.money.amount).map_err(|_|invalid())?;},
   CashLegRole::WithholdingTax=>{if p.kind!=Kind::Tax||!matches!(r.source_type.as_str(),"Withholding Tax"|"Other Withholding Taxes")||r.money.amount.is_positive()||r.money.amount==zero{return Err(invalid())}taxes=taxes.checked_add_exact(r.money.amount).map_err(|_|invalid())?;},
  }
 }
 if gross!=draft.gross||taxes!=zero.checked_sub_exact(draft.tax).map_err(|_|invalid())?||gross.checked_add_exact(taxes).map_err(|_|invalid())?!=draft.net||!draft.net.is_positive(){return Err("BROKER_DIVIDEND_LEGS_GROSS_TAX_NET_MISMATCH".into())}
 Ok(())
}
fn decoded(evidence:&Evidence)->Result<Receipt,String>{
 if evidence.source!=bridge::SOURCE||evidence.version!=VERSION{return Err(invalid())}
 let receipt:Receipt=serde_json::from_slice(&evidence.raw).map_err(|_|invalid())?;checked(&receipt)?;
 if !receipt.cash_legs.iter().any(|leg|key(&leg.provenance)==evidence.natural_key){return Err(invalid())}
 Ok(receipt)
}
pub(crate) fn interpretation(evidence:&Evidence)->Result<Option<(Option<bool>,String)>,String>{let receipt=decoded(evidence)?;Ok(Some((Some(false),receipt.token)))}
pub(crate) fn income_kind(evidence:&Evidence)->Result<Option<Kind>,String>{let receipt=decoded(evidence)?;let leg=receipt.cash_legs.iter().find(|l|key(&l.provenance)==evidence.natural_key).ok_or_else(invalid)?;Ok(Some(leg.provenance.kind.clone()))}
fn matches_record(record:&RecordedEvent,receipt:&Receipt,leg:&CashLeg)->bool{
 let Some(fact)=record.event.action.fact() else{return false};
 record.revision==1&&record.root==leg.cash_root&&record.event.id==leg.cash_root&&record.recorded_ms==receipt.association.recorded_ms&&record.root_source==bridge::SOURCE&&record.root_key==key(&leg.provenance)&&record.event.evidence.source==bridge::SOURCE&&record.event.evidence.version==VERSION&&record.event.evidence.natural_key==key(&leg.provenance)&&fact.amount==leg.provenance.record.money.amount&&fact.currency==leg.provenance.record.money.currency&&fact.effective_ms==leg.provenance.effective_ms&&matches!(record.event.action,nanfeng_core::events::Action::Record{..})&&serde_json::from_slice::<Receipt>(&record.event.evidence.raw).is_ok_and(|r|&r==receipt)
}
pub(crate) fn matches_associated_cash(record:&RecordedEvent,association:&dividend_cash_receipts::Receipt)->bool{
 let Ok(receipt)=decoded(&record.event.evidence) else{return false};
 receipt.association==*association&&receipt.cash_legs.iter().any(|leg|matches_record(record,&receipt,leg))
}
pub(crate) fn matches_cash(record:&RecordedEvent,owner:&str,account:&str,currency:&str,amount:DecimalValue,effective_ms:i64,proof:&str)->bool{
 let Ok(receipt)=decoded(&record.event.evidence) else{return false};let scope=&receipt.association.request.scope.context;
 receipt.token==proof&&scope.owner==owner&&scope.account==account&&scope.currency==currency&&receipt.cash_legs.iter().any(|leg|leg.provenance.record.money.amount==amount&&leg.provenance.effective_ms==effective_ms&&matches_record(record,&receipt,leg))
}
impl<K:KeyRepository> Ledger<K>{
 pub(crate) fn prepare_broker_dividend_legs(&mut self,draft:Draft,now:i64)->Result<Preview,String>{
  if draft.cash_legs.len()<2||draft.cash_legs.len()>16||draft.cash_mode!=Some(CashMode::FirstSourceCash)||!draft.cash_root.is_empty()||!draft.financial_values_reviewed||draft.mapping.evidence.trim().is_empty()||draft.mapping.evidence.len()>2048||draft.mapping.evidence.chars().any(char::is_control){return Err(invalid())}
  broker_economic_events::validate_boundary(&Kind::Dividend,&draft.mapping.boundary)?;self.broker_economic_latest(&draft.raw_id)?;
  let parsed=self.broker_economic_current(&draft.raw_id)?;let account=self.account(&draft.mapping.account)?;let security=draft.mapping.security.as_ref().ok_or_else(invalid)?;
  let before=self.vault.database().read(crate::action_application::FinancialPrefix::capture).map_err(|e|e.to_string())?;
  let mut legs=Vec::new();
  for selection in &draft.cash_legs{
   let kind=match selection.role{CashLegRole::GrossDividend=>Kind::Dividend,CashLegRole::WithholdingTax=>Kind::Tax};
   let record=broker_economic_events::source_record(&parsed,&kind,&selection.stable_id)?;let effective_ms=nanfeng_core::broker_cash_time::utc_ms(&record.date_time_text,draft.mapping.offset_minutes)?;
   self.ensure_activity_cash_mapping(&record.account,&account.currency,&account.id)?;
   if record.money.currency!=account.currency||effective_ms<=account.opening_ms||effective_ms>draft.business_ms||draft.business_ms>now||security.from_ms>effective_ms||!self.securities()?.iter().any(|s|s==security){return Err("BROKER_DIVIDEND_LEGS_SECURITY_CURRENCY_TIME_MISMATCH".into())}
   let provenance=Provenance{raw_id:parsed.raw_id.clone(),raw_sha256:parsed.raw_sha256.clone(),parser_version:parsed.parser_version.clone(),kind,record,mapping:draft.mapping.clone(),effective_ms};
   if self.vault.database().read_domain(|cn|broker_economic_events::cash_source_claimed(cn,&self.owner,&key(&provenance))).map_err(|e|e.to_string())?{return Err("BROKER_DIVIDEND_CASH_LEG_ALREADY_POSTED_OR_ASSOCIATED".into())}
   let order_context=self.context(&account);
   if !self.vault.database().read_domain(|cn|broker_economic_events::cash_order_compatible(cn,&order_context,effective_ms,now,&broker_economic_events::cash_order_domain(&provenance.record))).map_err(|e|e.to_string())?{return Err("BROKER_CASH_ORDER_DOMAIN_REVIEW_REQUIRED".into())}
   legs.push(CashLeg{role:selection.role.clone(),provenance,cash_root:crate::credentials::KeyId::generate().map_err(|e|e.to_string())?.to_string()});
  }
  let view=self.dividend_receipt_view(&draft.mapping.account,draft.business_ms,now)?;let choice=view.choices.iter().find(|c|c.entitlement.application_id==draft.application_id).ok_or("BROKER_DIVIDEND_ENTITLEMENT_MISSING")?;
  if !choice.entitlement.due||choice.entitlement.cash_booked||choice.entitlement.gross!=draft.gross||choice.entitlement.tax!=draft.tax||choice.entitlement.net!=draft.net{return Err("BROKER_DIVIDEND_ENTITLEMENT_GROSS_TAX_NET_MISMATCH".into())}
  if choice.cash.iter().any(|cash|legs.iter().any(|leg|cash.effective_ms==leg.provenance.effective_ms)){return Err("BROKER_DIVIDEND_EXISTING_CASH_REVIEW_REQUIRED".into())}
  let application=crate::action_application::read_applied_record(self.vault.database(),&self.owner,&draft.application_id).map_err(|e|e.to_string())?.ok_or("BROKER_DIVIDEND_ENTITLEMENT_MISSING")?;
  match application.body{nanfeng_core::action_application::ActionRecordBody::Apply{candidate,..} if candidate.details.entitlement_ms==draft.ex_entitlement_ms=>{},_=>return Err("BROKER_DIVIDEND_EX_ENTITLEMENT_DATE_MISMATCH".into())}
  if legs.iter().any(|leg|leg.provenance.effective_ms<choice.entitlement.payable_ms){return Err("BROKER_DIVIDEND_LEG_PRECEDES_PAYABLE_DATE".into())}
  let association=dividend_cash_receipts::Receipt{request:choice.request.clone(),application_id:draft.application_id.clone(),cash_root:legs[0].cash_root.clone(),cash_roots:legs.iter().map(|l|l.cash_root.clone()).collect(),entitlement_fingerprint:fingerprint(&choice.entitlement),dividend_income_confirmed:true,recorded_ms:now,evidence:draft.mapping.evidence.clone()};
  let provenance=legs[0].provenance.clone();let value=token(&draft,&provenance,&association,&legs);let receipt=Receipt{token:value.clone(),draft:draft.clone(),provenance:provenance.clone(),association:association.clone(),cash_legs:legs.clone()};checked(&receipt)?;
  if self.vault.database().read(crate::action_application::FinancialPrefix::capture).map_err(|e|e.to_string())?!=before{return Err("BROKER_DIVIDEND_PREVIEW_SOURCE_CHANGED".into())}
  let preview=Preview{token:value,draft,provenance,association:dividend_cash_receipts::Preview{token:dividend_cash_receipts::receipt_token(&association),receipt:association,prefix:before},expires_ms:now.checked_add(300000).ok_or_else(invalid)?,cash_legs:legs};
  self.pending_broker_dividend=Some(Box::new(preview.clone()));Ok(preview)
 }
 pub(crate) fn finish_broker_dividend_legs(&mut self,preview:Box<Preview>,now:i64)->Result<Option<Receipt>,String>{
  if now<preview.association.receipt.recorded_ms||now>preview.expires_ms{return Err("BROKER_DIVIDEND_PREVIEW_STALE".into())}
  self.broker_economic_latest(&preview.draft.raw_id)?;let parsed=self.broker_economic_current(&preview.draft.raw_id)?;
  for leg in &preview.cash_legs{if parsed.raw_sha256!=leg.provenance.raw_sha256||parsed.parser_version!=leg.provenance.parser_version||broker_economic_events::source_record(&parsed,&leg.provenance.kind,&leg.provenance.record.stable_id)?!=leg.provenance.record{return Err("BROKER_DIVIDEND_SOURCE_CHANGED_REVIEW_REQUIRED".into())}}
  let mut association=preview.association.receipt.clone();association.recorded_ms=now;let receipt=Receipt{token:preview.token.clone(),draft:preview.draft.clone(),provenance:preview.provenance.clone(),association,cash_legs:preview.cash_legs.clone()};checked(&receipt)?;
  let bytes=serde_json::to_vec(&receipt).map_err(|e|e.to_string())?;let context=receipt.association.request.scope.context.clone();
  let base:i64=self.vault.database().read(|cn|cn.query_row("SELECT COALESCE(MAX(business_order),0) FROM cash_heads WHERE owner=?1 AND account=?2",rusqlite::params![self.owner,receipt.draft.mapping.account],|r|r.get(0))).map_err(|e|e.to_string())?;
  let mut bindings=Vec::new();let mut cash=Vec::new();
  for (index,leg) in receipt.cash_legs.iter().enumerate(){
   let evidence=Evidence{source:bridge::SOURCE.into(),natural_key:key(&leg.provenance),version:VERSION.into(),raw:bytes.clone()};
   bindings.push(events::CashSourceBinding{context:context.clone(),source:bridge::SOURCE.into(),natural_key:key(&leg.provenance),event_id:leg.cash_root.clone(),evidence:evidence.clone(),recorded_ms:now});
   let order=u32::try_from(base.checked_add(index as i64+1).ok_or("BROKER_DIVIDEND_ORDER_INVALID")?).map_err(|_|"BROKER_DIVIDEND_ORDER_INVALID")?;
   cash.push(nanfeng_core::events::NewEvent{id:leg.cash_root.clone(),evidence,action:nanfeng_core::events::Action::Record{fact:nanfeng_core::events::CashFact{amount:leg.provenance.record.money.amount,currency:context.currency.clone(),effective_ms:leg.provenance.effective_ms,order,order_domain:broker_economic_events::cash_order_domain(&leg.provenance.record)}}});
  }
  let posting=nanfeng_core::events::Command{context,id:receipt.association.cash_root.clone(),events:cash};
  dividend_cash_receipts::bind_checked_with_source_postings(self.vault.database(),&receipt.association,&self.owner,Some(&preview.association.prefix),&bindings,Some(&posting)).map_err(|e|e.to_string())?;
  self.pending_broker_dividend=None;self.pending_dividend_receipt=None;Ok(Some(receipt))
 }
 pub(crate) fn read_broker_dividend_legs(&mut self,receipt:Receipt)->Result<Option<Receipt>,String>{
  checked(&receipt)?;let parsed=self.broker_month_parsed(&receipt.provenance.raw_id,&receipt.provenance.parser_version)?.ok_or("BROKER_DIVIDEND_RECEIPT_SOURCE_MISSING")?;
  let bindings=self.vault.database().read_domain(|cn|events::source_bindings(cn)).map_err(|e|e.to_string())?;let journal=self.source(&receipt.draft.mapping.account)?.0;
  for leg in &receipt.cash_legs{
   if parsed.raw_sha256!=leg.provenance.raw_sha256||broker_economic_events::source_record(&parsed,&leg.provenance.kind,&leg.provenance.record.stable_id)?!=leg.provenance.record{return Err("BROKER_DIVIDEND_RECEIPT_SOURCE_CHANGED".into())}
   let b=bindings.iter().find(|b|b.context==receipt.association.request.scope.context&&b.source==bridge::SOURCE&&b.natural_key==key(&leg.provenance)).ok_or("BROKER_DIVIDEND_CASH_LEG_BINDING_MISSING")?;
   if b.event_id!=leg.cash_root||b.recorded_ms!=receipt.association.recorded_ms||serde_json::from_slice::<Receipt>(&b.evidence.raw).map_err(|e|e.to_string())?!=receipt{return Err(invalid())}
   let cash=journal.records().iter().find(|r|r.root==leg.cash_root&&r.revision==1).ok_or("BROKER_DIVIDEND_FIRST_SOURCE_CASH_MISSING")?;
   if !matches_record(cash,&receipt,leg){return Err(invalid())}
  }
  let original=self.read_dividend_receipt(&dividend_cash_receipts::receipt_token(&receipt.association))?.ok_or("BROKER_DIVIDEND_ORIGINAL_ENTITLEMENT_RECEIPT_MISSING")?;
  if original.receipt!=receipt.association{return Err(invalid())}Ok(Some(receipt))
 }
}
