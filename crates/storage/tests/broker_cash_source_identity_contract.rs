#[path="../test-support/identity_fixture.rs"] mod fixture;
#[path="../../core/tests/support/action_application_fixture.rs"] mod action_fixture;
use fixture::{TestKeys,profile,session};
use std::sync::Arc;
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input},broker_months,broker_credentials::BrokerCredentialRef,broker_dividend_receipts as bridge,broker_economic_events::{Kind,Mapping},corporate_application_workflow as application};
use nanfeng_core::{cash_analysis::FlowKind,securities::InstrumentKind,corporate_action_sources as source,corporate_actions::CorporateActionKind,trade_executions::TradeSide};

// All records are independently declared synthetic facts in an isolated SDK vault.
// Same amount/time is not an event identity; a distinct transactionID must work.
fn scenario(tax_first:bool,cross_raw:bool){scenario_with(tax_first,cross_raw,false,false)}
fn scenario_with(tax_first:bool,cross_raw:bool,race:bool,legacy:bool){
 scenario_with_review(tax_first,cross_raw,race,legacy,false)
}
fn scenario_with_review(tax_first:bool,cross_raw:bool,race:bool,legacy:bool,review:bool){
 scenario_with_fault(tax_first,cross_raw,race,legacy,review,false)
}
fn scenario_with_fault(tax_first:bool,cross_raw:bool,race:bool,legacy:bool,review:bool,proof_fault:bool){
 scenario_with_proof_fault(tax_first,cross_raw,race,legacy,review,proof_fault.then_some("financial_prefix"))
}
fn scenario_with_proof_fault(tax_first:bool,cross_raw:bool,race:bool,legacy:bool,review:bool,proof_fault:Option<&'static str>){
 scenario_with_boundary(tax_first,cross_raw,race,legacy,review,proof_fault,None)
}
fn scenario_with_boundary(tax_first:bool,cross_raw:bool,race:bool,legacy:bool,review:bool,proof_fault:Option<&'static str>,boundary:Option<&'static str>){
 std::thread::Builder::new().name("cash-source-identity-contract".into()).stack_size(8*1024*1024).spawn(move||{
  let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"ISOLATED SYNTHETIC ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let now=1_791_504_000_000;let from=1_788_220_800_000;let buy=1_788_350_400_000;let ex=1_788_566_400_000;let paid:i64=1_789_041_600_000;let through=1_790_812_740_000;
  let opening=ledger.preview(Input::Account{label:"Synthetic cross-entry source identity".into(),opening:d("1000"),opening_ms:from,evidence:"SYNTHETIC ONLY".into()},now).unwrap();let account=ledger.confirm(&opening.token,now+1).unwrap().result.account.id;
  let security=ledger.define_security("SYN_DIV","XNAS","USD","Synthetic source identity company","SYNTHETIC ONLY",InstrumentKind::Stock,"UTC",from,now+2).unwrap();
  let trade=ledger.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:buy,settlement_ms:buy,evidence:"SYNTHETIC original position".into()},now+3,None,Some(security.listing.clone())).unwrap();ledger.confirm(&trade.token,now+4).unwrap();
  let raw=r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="807.75"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="GROSS_LEG_1" type="Dividends" currency="USD" amount="10" dateTime="20260910;120000" conid="100700" symbol="SYN_DIV" description="SYNTHETIC gross dividend"/><CashTransaction accountId="U_SYN_DIV" transactionID="WITHHOLDING_LEG_1" type="Withholding Tax" currency="USD" amount="-1.25" dateTime="20260910;120000" conid="100700" symbol="SYN_DIV" description="SYNTHETIC tax leg"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  let request=broker_months::Request{id:"2".repeat(32),account:"U_SYN_DIV".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:now+5};
  ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456789").unwrap();let meta=ledger.broker_month_archive(&request.id,raw.as_bytes(),now+6).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();
  let gross=parsed.source.dividends[0].clone();let tax=parsed.source.cash_flows[0].clone();
  let mut observation=action_fixture::observation(1,CorporateActionKind::CashDividend,ex);observation.terms.ratio_numerator=None;observation.terms.ratio_denominator=None;observation.terms.cash_per_unit=Some(d("5"));
  let original=serde_json::to_vec(&serde_json::json!({"events":[{"event_key":"SYN_DIV_ENTITLEMENT_1","kind":observation.kind,"state":observation.state,"terms":observation.terms,"effective_ms":ex,"order":1,"date_basis":"ex_entitlement","payment_ms":paid,"cash_currency":"USD"}]})).unwrap();
  let archived=ledger.prepare_corporate_source(source::Input{listing:security.listing.clone(),source:"SYNTHETIC exact declared terms".into(),source_namespace:"cross-entry-source-identity".into(),version:"1".into(),from_ms:from,to_ms:through,coverage:source::Coverage::Complete,raw:original,reason:"Human archive, no guessed values".into()},now+10).unwrap();let archived=ledger.finish_corporate_source(&archived,true,now+11).unwrap().unwrap();
  let applied=ledger.prepare_corporate_application(application::Draft{source_id:archived.body.context.id,event_key:"SYN_DIV_ENTITLEMENT_1".into(),account:account.clone(),flat_at_ms:from,history_through_ms:through,history_evidence:"Complete synthetic position history".into(),withholding_tax:Some(d("1.25")),reason:"Human reviewed exact entitlement".into()},now+12).unwrap();let applied=ledger.finish_corporate_application(&applied.token,true,now+13).unwrap().unwrap();
  let mapping=Mapping{account:account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:Some(security),evidence:"Human selected stable identities; no amount/time pairing".into()};
  let mut draft:bridge::Draft=serde_json::from_value(serde_json::json!({"raw_id":meta.id,"stable_id":gross.stable_id,"mapping":mapping,"application_id":applied.record.id,"cash_root":"","business_ms":through,"ex_entitlement_ms":ex,"gross":"10","tax":"1.25","net":"8.75","financial_values_reviewed":true,"cash_mode":"first_source_cash","cash_legs":[{"stable_id":gross.stable_id,"role":"gross_dividend"},{"stable_id":tax.stable_id,"role":"withholding_tax"}]})).unwrap();
  let mut original_receipt=None;let mut tax_receipt=None;
  if race{
   let generic=ledger.broker_economic_preview(&meta.id,Kind::Tax,&tax.stable_id,mapping.clone(),now+20).unwrap();let dividend=ledger.prepare_broker_dividend(draft.clone(),now+20).unwrap();
   if tax_first{let winner=ledger.broker_economic_confirm(&generic.token,true,now+21).unwrap();let before=ledger.read(&account,now+21).unwrap();assert!(ledger.finish_broker_dividend(&dividend.token,true,now+22).is_err());assert_eq!(ledger.read(&account,now+23).unwrap().cash_events,before.cash_events);assert_eq!(ledger.broker_economic_confirm(&generic.token,true,now+24).unwrap(),winner);assert_eq!(ledger.read_broker_dividend(&dividend.token).unwrap(),None);assert_eq!(before.view.cash,d("797.75"));}
   else{let winner=ledger.finish_broker_dividend(&dividend.token,true,now+21).unwrap().unwrap();let before=ledger.read(&account,now+21).unwrap();assert!(ledger.broker_economic_confirm(&generic.token,true,now+22).is_err());assert_eq!(ledger.read(&account,now+23).unwrap().cash_events,before.cash_events);assert_eq!(ledger.finish_broker_dividend(&dividend.token,true,now+24).unwrap(),Some(winner));assert_eq!(ledger.broker_economic_receipt(&generic.token).unwrap(),None);assert_eq!(before.view.cash,d("807.75"));}
   let before=ledger.read(&account,now+25).unwrap();drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
   let rows:Vec<(String,String,String,String,String,Vec<u8>)>=vault.database().read(|cn|cn.prepare("SELECT owner,account,source,natural_key,event_id,payload FROM cash_source_bindings ORDER BY source,natural_key")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?.collect()).unwrap();
   assert_eq!(rows.len(),if tax_first{0}else{3});for row in rows{let b:nanfeng_storage::events::CashSourceBinding=serde_json::from_slice(&row.5).unwrap();assert_eq!((&row.0,&row.1,&row.2,&row.3,&row.4),(&b.context.owner,&b.context.account,&b.source,&b.natural_key,&b.event_id));assert_eq!(b.context.owner,p.user_id);assert_eq!(b.context.account,account);}
   drop(vault);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.read(&account,now+26).unwrap().cash_events,before.cash_events);return;
  }
  if tax_first{let preview=ledger.broker_economic_preview(&meta.id,Kind::Tax,&tax.stable_id,mapping.clone(),now+20).unwrap();
   if legacy{
    // Independent legacy-v1 wire fixture through the public immutable Journal.
    // No existing event is edited; no production/actual user database is touched.
    let old_source="ibkr-flex-economic-event-v1";let command=nanfeng_core::events::Command{context:nanfeng_core::events::AccountContext{owner:p.user_id.clone(),account:account.clone(),currency:"USD".into()},id:preview.token.clone(),events:vec![nanfeng_core::events::NewEvent{id:preview.token.clone(),evidence:nanfeng_core::events::Evidence{source:old_source.into(),natural_key:format!("ibkr-flex:{}",tax.stable_id),version:"v1".into(),raw:serde_json::to_vec(&preview.provenance).unwrap()},action:nanfeng_core::events::Action::Record{fact:nanfeng_core::events::CashFact{amount:d("-1.25"),currency:"USD".into(),effective_ms:paid,order:1,order_domain:old_source.into()}}}]};
    drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();nanfeng_storage::events::append(vault.database(),&command,||Ok(now+21)).unwrap();drop(vault);ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();tax_receipt=ledger.broker_economic_receipt(&preview.token).unwrap();assert!(tax_receipt.is_some());
   }else{tax_receipt=Some(ledger.broker_economic_confirm(&preview.token,true,now+21).unwrap());}}
  else{let preview=ledger.prepare_broker_dividend(draft.clone(),now+20).unwrap();original_receipt=ledger.finish_broker_dividend(&preview.token,true,now+21).unwrap();}
  if cross_raw{
   let mut next=request.clone();next.id="4".repeat(32);next.requested_ms=now+22;ledger.broker_month_prepare(next.clone()).unwrap();ledger.broker_month_start_send(&next.id).unwrap();ledger.broker_month_save_reference(&next.id,"123456790").unwrap();
   let revised=raw.replace("<CashReport/>","<CashReport/>\n");let revised=ledger.broker_month_archive(&next.id,revised.as_bytes(),now+23).unwrap();assert_ne!(revised.sha256,meta.sha256);let new=ledger.broker_month_rebuild_parsed(&revised.id).unwrap();assert_eq!(new.source.cash_flows[0],tax);draft.raw_id=revised.id;
  }
  let before=ledger.read(&account,now+24).unwrap();
  if tax_first{let error=ledger.prepare_broker_dividend(draft.clone(),now+25).expect_err("generic tax must already occupy the same stable source in the dividend entry");let expected=if legacy{"ORDER_DOMAIN_REVIEW_REQUIRED"}else{"ALREADY_POSTED_OR_ASSOCIATED"};assert!(error.contains(expected),"{error}");assert_eq!(before.view.cash,d("797.75"));}
  else{let error=ledger.broker_economic_preview(&draft.raw_id,Kind::Tax,&tax.stable_id,mapping.clone(),now+25).expect_err("dividend tax leg must already occupy the same stable source in the generic entry");assert!(error.contains("ALREADY_CONFIRMED_OTHER_SOURCE"),"{error}");assert_eq!(before.view.cash,d("807.75"));}
  assert_eq!(ledger.read(&account,now+26).unwrap().cash_events,before.cash_events);
  if let Some(receipt)=original_receipt.as_ref(){assert_eq!(ledger.read_broker_dividend(&receipt.token).unwrap(),Some(receipt.clone()));}
  if let Some(receipt)=tax_receipt.as_ref(){assert_eq!(ledger.broker_economic_receipt(&receipt.event_id).unwrap(),Some(receipt.clone()));}
  // An independent external identity with identical amount, currency and time
  // must still preview, cancel, confirm once and survive a real reopen.
  let mut next=request;next.id="5".repeat(32);next.requested_ms=now+27;ledger.broker_month_prepare(next.clone()).unwrap();ledger.broker_month_start_send(&next.id).unwrap();ledger.broker_month_save_reference(&next.id,"123456791").unwrap();
  let different=raw.replace("WITHHOLDING_LEG_1","WITHHOLDING_INDEPENDENT_2");let extra=ledger.broker_month_archive(&next.id,different.as_bytes(),now+28).unwrap();let extra=ledger.broker_month_rebuild_parsed(&extra.id).unwrap();let independent=extra.source.cash_flows[0].clone();assert_eq!(independent.money,tax.money);assert_ne!(independent.stable_id,tax.stable_id);
  if legacy&&!review{let error=ledger.broker_economic_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping,now+29).expect_err("legacy order domain must require review before any new cash posting");assert!(error.contains("ORDER_DOMAIN_REVIEW_REQUIRED"),"{error}");let unchanged=ledger.read(&account,now+30).unwrap();assert_eq!(unchanged.cash_events,before.cash_events);let receipt=tax_receipt.unwrap();assert_eq!(ledger.broker_economic_receipt(&receipt.event_id).unwrap(),Some(receipt.clone()));drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.read(&account,now+31).unwrap().cash_events,before.cash_events);assert_eq!(ledger.broker_economic_receipt(&receipt.event_id).unwrap(),Some(receipt));return;}
  if boundary==Some("binding_only_pending"){
   // Use the same exclusive Ledger's normal existing-cash association. The
   // later payment time keeps the legacy review's same-clock set unchanged.
   let payment=ledger.preview(Input::Cash{account:account.clone(),amount:d("8.75"),effective_ms:paid+1,order:1,evidence:"ISOLATED independently declared existing net dividend cash".into()},now+29).unwrap();
   let payment=ledger.confirm(&payment.token,now+30).unwrap();
   let stable=ledger.read(&account,now+31).unwrap();assert_eq!(stable.view.cash,d("806.50"));
   let association=ledger.prepare_dividend_receipt(nanfeng_storage::dividend_cash_receipts::Draft{account:account.clone(),business_ms:through,application_id:applied.record.id.clone(),cash_root:payment.result.cash_events.last().unwrap().root.clone(),evidence:"Human associated the already recorded synthetic net cash; do not post new cash".into()},now+31).unwrap();
   let old_review=ledger.broker_cash_order_review_prepare(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),"Human reviewed the original same-clock legacy cash before another source binding".into(),now+32).unwrap();
   let old_proof=ledger.broker_cash_order_review_finish(&old_review.token,true,true,now+33).unwrap().unwrap();
   let old_cash=ledger.broker_economic_reviewed_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),&old_review.token,now+34).unwrap();
   let associated=ledger.finish_dividend_receipt(&association.token,true,now+35).unwrap().unwrap();
   assert_eq!(ledger.read_dividend_receipt(&association.token).unwrap(),Some(associated.clone()));
   let after_binding=ledger.read(&account,now+35).unwrap();
   assert_eq!(after_binding.cash_events,stable.cash_events,"association adds no cash fact");
   assert_eq!(after_binding.trades,stable.trades,"association adds no trade");
   assert_eq!(after_binding.trade_sources,stable.trade_sources);
   assert_eq!(after_binding.trade_source_locations,stable.trade_source_locations);
   let error=ledger.broker_economic_confirm(&old_cash.token,true,now+36).expect_err("source-binding-only change must reject the original live cash confirmation");
   assert!(!error.contains("PREVIEW_MISSING")&&!error.contains("PREVIEW_STALE"),"the live token has unchanged cash/trade basis and has not expired: {error}");
   assert_eq!(ledger.broker_economic_receipt(&old_cash.token).unwrap(),None);
   assert_eq!(ledger.read(&account,now+36).unwrap().cash_events,stable.cash_events);
   let fresh=ledger.broker_cash_order_review_prepare(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),"Human re-reviewed after the explicit existing-cash source association".into(),now+37).unwrap();
   let proof=ledger.broker_cash_order_review_finish(&fresh.token,true,true,now+38).unwrap().unwrap();
   assert_eq!(proof.cash_prefix,old_proof.cash_prefix);
   assert_eq!(proof.financial_prefix,old_proof.financial_prefix,"cash/trade prefix must not change");
   assert_eq!(proof.provenance,old_proof.provenance);
   assert_eq!(proof.same_clock_bindings,old_proof.same_clock_bindings);
   assert_ne!(proof.source_bindings_prefix,old_proof.source_bindings_prefix,"only the actual source-binding prefix changed");
   // Audit only after dropping this Ledger; never open a second writer while
   // the exclusive ManagedVault is live. No rejected review witness exists.
   let fresh_cash=ledger.broker_economic_reviewed_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),&fresh.token,now+39).unwrap();
   let receipt=ledger.broker_economic_confirm(&fresh_cash.token,true,now+40).unwrap();
   assert_eq!(ledger.broker_economic_confirm(&fresh_cash.token,true,now+41).unwrap(),receipt);
   let final_state=ledger.read(&account,now+42).unwrap();assert_eq!(final_state.view.cash,d("805.25"));assert_eq!(final_state.cash_events.len(),stable.cash_events.len()+1);assert_eq!(final_state.trades,stable.trades);
   drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
   let bindings:Vec<(String,String,String)>=vault.database().read(|cn|cn.prepare("SELECT source,natural_key,event_id FROM cash_source_bindings WHERE owner=?1 AND account=?2")?.query_map(rusqlite::params![p.user_id,account],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?.collect()).unwrap();
   let witnesses:Vec<_>=bindings.iter().filter(|b|b.0=="ibkr-flex-cash-order-review-v1").collect();assert_eq!(witnesses.len(),1);assert_eq!(witnesses[0].1,fresh.token);assert_eq!(witnesses[0].2,receipt.event_id);assert_eq!(bindings.len(),2,"one cash association and only the winning review witness");
   assert!(!bindings.iter().any(|b|b.1==old_review.token||b.2==old_cash.token));drop(vault);
   let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.read(&account,now+43).unwrap().cash_events,final_state.cash_events);assert_eq!(ledger.broker_economic_receipt(&receipt.event_id).unwrap(),Some(receipt));assert_eq!(ledger.read_dividend_receipt(&association.token).unwrap(),Some(associated));return;
  }
  if boundary==Some("leases"){
   let mut active_raw=extra.raw_id.clone();
   macro_rules! approve{($at:expr)=>{{let pending=ledger.broker_cash_order_review_prepare(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),"ISOLATED human review of the complete legacy cash set".into(),$at).unwrap();ledger.broker_cash_order_review_finish(&pending.token,true,true,$at).unwrap().unwrap();pending}}}
   for (i,changed) in ["mapping","account","raw","stable_id","token"].into_iter().enumerate(){
    let at=now+50+i as i64*4;let pending=approve!(at);let mut altered=mapping.clone();if changed=="mapping"{altered.evidence="Different human mapping declaration".into()}if changed=="account"{altered.account="f".repeat(32)}
    let raw_id=if changed=="raw"{&meta.id}else{&active_raw};let stable=if changed=="stable_id"{"unrelated-stable-identity"}else{&independent.stable_id};let token=if changed=="token"{"unrelated-review-token"}else{&pending.token};
    assert!(ledger.broker_economic_reviewed_preview(raw_id,Kind::Tax,stable,altered,token,at+1).is_err(),"review permission must not transfer after {changed} changes");
    assert!(ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,at+2).is_err(),"a wrong use consumes that isolated permission");
    assert_eq!(ledger.read(&account,at+3).unwrap().cash_events,before.cash_events);
   }
   let pending=approve!(now+90);assert!(ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,now+300091).is_err());assert_eq!(ledger.read(&account,now+300092).unwrap().cash_events,before.cash_events);
   // A cash preview must not extend the independent review's original lease.
   let pending=approve!(now+350000);let preview=ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,now+450000).unwrap();
   assert!(ledger.broker_economic_confirm(&preview.token,true,now+650001).is_err());assert_eq!(ledger.read(&account,now+650002).unwrap().cash_events,before.cash_events);
   let t=now+1000000;
   let pending=approve!(t);drop(ledger);ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
   assert!(ledger.broker_cash_order_review_finish(&pending.token,true,true,t+1).is_err());assert!(ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,t+1).is_err());ledger.broker_month_rebuild_parsed(&active_raw).unwrap();
   let pending=approve!(t+10);let backup=ledger.backup_finance(&root.path().join("backup")).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let raw=std::fs::read(&backup.package_path).unwrap();
   let (restore,restore_preview)=nanfeng_storage::financial_recovery::prepare(&root.path().join("readonly"),&grant,&raw,&material,t+11).unwrap();let (mut readonly,_)=restore.confirm(&restore_preview.token,&grant,keys.clone(),t+12).unwrap();
   let error=readonly.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,t+13).unwrap_err();assert!(error.contains("只读"),"{error}");assert_eq!(readonly.read(&account,t+13).unwrap().cash_events,before.cash_events);drop(readonly);
   ledger.discard_review_previews();assert!(ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,t+14).is_err());
   // An independently stored pre-review alias must be part of the approval's
   // reconstructed prefix. Release the exclusive owner first, never bypass it.
   drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
   let alias=nanfeng_storage::events::CashSourceBinding{context:nanfeng_core::events::AccountContext{owner:p.user_id.clone(),account:account.clone(),currency:"USD".into()},source:"isolated-review-alias".into(),natural_key:"synthetic-pre-review-alias".into(),event_id:tax_receipt.as_ref().unwrap().event_id.clone(),evidence:nanfeng_core::events::Evidence{source:"isolated-review-alias".into(),natural_key:"synthetic-pre-review-alias".into(),version:"v1".into(),raw:b"ISOLATED pre-review alias".to_vec()},recorded_ms:t+15};
   vault.database().write(|tx|nanfeng_storage::events::bind_source_tx(tx,&alias).map_err(|_|rusqlite::Error::InvalidQuery)).unwrap();drop(vault);ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();ledger.broker_month_rebuild_parsed(&active_raw).unwrap();
   let pending=approve!(t+20);let mut revised_request=next.clone();revised_request.id="6".repeat(32);revised_request.requested_ms=t+21;ledger.broker_month_prepare(revised_request.clone()).unwrap();ledger.broker_month_start_send(&revised_request.id).unwrap();ledger.broker_month_save_reference(&revised_request.id,"123456792").unwrap();
   let revised=different.replace("<CashReport/>","<CashReport/>\n");let revised=ledger.broker_month_archive(&revised_request.id,revised.as_bytes(),t+22).unwrap();ledger.broker_month_rebuild_parsed(&revised.id).unwrap();
   assert!(ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,t+23).is_err());active_raw=revised.id;assert_eq!(ledger.read(&account,t+23).unwrap().cash_events,before.cash_events);
   let pending=approve!(t+30);let preview=ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,t+30).unwrap();
   assert!(matches!(nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()),Err(nanfeng_storage::managed::ManagedVaultError::InUse)),"the original vault excludes another simultaneous managed writer");
   ledger.broker_economic_cancel(&preview.token).unwrap();assert_eq!(ledger.read(&account,t+32).unwrap().cash_events,before.cash_events);
   let pending=approve!(t+40);let preview=ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping.clone(),&pending.token,t+40).unwrap();
   let trade=ledger.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("1"),price:d("5"),fee:d("0"),tax:d("0"),trade_ms:buy,settlement_ms:buy,evidence:"ISOLATED competing public Ledger operation".into()},t+41,None,Some(before.trades[0].listing.clone())).unwrap();ledger.confirm(&trade.token,t+42).unwrap();
   assert!(ledger.broker_economic_confirm(&preview.token,true,t+43).is_err());assert_eq!(ledger.read(&account,t+43).unwrap().cash_events,before.cash_events);assert_eq!(ledger.read(&account,t+43).unwrap().trades.len(),2);
   let pending=approve!(t+50);let preview=ledger.broker_economic_reviewed_preview(&active_raw,Kind::Tax,&independent.stable_id,mapping,&pending.token,t+50).unwrap();let receipt=ledger.broker_economic_confirm(&preview.token,true,t+50).unwrap();assert_eq!(ledger.broker_economic_confirm(&preview.token,true,t+52).unwrap(),receipt);
   assert_eq!(ledger.read(&account,t+52).unwrap().view.cash,d("791.50"));assert_eq!(ledger.read(&account,t+52).unwrap().cash_events.len(),before.cash_events.len()+1);drop(ledger);
   let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
   let counts:(i64,i64)=vault.database().read(|cn|cn.query_row("SELECT COUNT(*),SUM(source='ibkr-flex-cash-order-review-v1') FROM cash_source_bindings WHERE owner=?1 AND account=?2",rusqlite::params![p.user_id,account],|r|Ok((r.get(0)?,r.get(1)?)))).unwrap();assert_eq!(counts,(2,1),"one declared pre-review alias and only the winning review witness; failed/cancelled permissions add none");drop(vault);
   let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.broker_economic_receipt(&receipt.event_id).unwrap(),Some(receipt));assert_eq!(ledger.read(&account,t+53).unwrap().view.cash,d("791.50"));return;
  }
  let review_token=if review{
   let pending=ledger.broker_cash_order_review_prepare(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),"Human reviewed complete same-clock synthetic cash identities; not real finance".into(),now+29).expect("legitimate old v1 cash domain must offer explicit review, not only refusal");
   assert_eq!(pending.same_clock_events.len(),1);assert_eq!(pending.same_clock_events[0].event.id,tax_receipt.as_ref().unwrap().event_id);assert_eq!(pending.order_domain,"ibkr-flex-economic-event-v1");
   assert_eq!(ledger.read(&account,now+29).unwrap().cash_events,before.cash_events);assert_eq!(ledger.broker_cash_order_review_finish(&pending.token,false,false,now+29).unwrap(),None);
   assert_eq!(ledger.read(&account,now+29).unwrap().cash_events,before.cash_events);
   let pending=ledger.broker_cash_order_review_prepare(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),"Human verified original owner/account/external identity and complete same-clock set".into(),now+29).unwrap();
   assert!(ledger.broker_cash_order_review_finish(&pending.token,true,false,now+29).is_err());assert!(ledger.broker_cash_order_review_finish(&pending.token,true,true,now+29).unwrap().is_some());Some(pending.token)
  }else{None};
  let preview=if let Some(token)=review_token{ledger.broker_economic_reviewed_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),&token,now+29).unwrap()}else{ledger.broker_economic_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),now+29).unwrap()};ledger.broker_economic_cancel(&preview.token).unwrap();assert_eq!(ledger.read(&account,now+30).unwrap().cash_events,before.cash_events);
  let preview=if review{let pending=ledger.broker_cash_order_review_prepare(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping.clone(),"Human explicitly reviewed again after cancel; no reusable global permission".into(),now+31).unwrap();ledger.broker_cash_order_review_finish(&pending.token,true,true,now+31).unwrap();ledger.broker_economic_reviewed_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping,&pending.token,now+31).unwrap()}else{ledger.broker_economic_preview(&extra.raw_id,Kind::Tax,&independent.stable_id,mapping,now+31).unwrap()};
  if let Some(fault)=proof_fault{
   use nanfeng_storage::{portfolio_returns::scoped as returns,financial_summary as summary};
   let scope=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"Synthetic review proof consumer scope".into(),cash_accounts:vec![account.clone()],groups:vec![],reason:"Human declared original account boundary".into()},now+32).unwrap();let scope=ledger.finish_fund_portfolio_scope(&scope,true,now+33).unwrap().unwrap();
   let query=returns::Query{summary:summary::Query{currency:"USD".into(),at_ms:through,known_ms:now+37,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(summary::FundScopeQuery{id:scope.id,nav_max_age_ms:86400000})},from_ms:from+1};
   assert!(ledger.portfolio_return_sources(&query).is_ok(),"the unchanged original portfolio-return query must be usable before malformed evidence");
   // New malformed fixture through the public immutable Journal and binding
   // APIs, never UPDATE/DROP old facts or bypass the immutable triggers.
   let mut proof=preview.order_review.clone().unwrap();match fault{
    "financial_prefix"=>proof.financial_prefix="0".repeat(64),"source_bindings_prefix"=>proof.source_bindings_prefix="0".repeat(64),
    "missing"=>proof.same_clock_bindings.clear(),"extra"|"duplicate"=>{let mut item=proof.same_clock_bindings[0].clone();if fault=="extra"{item.event_id="f".repeat(32)}proof.same_clock_bindings.push(item)},
    "wrong_id"=>proof.same_clock_bindings[0].event_id="f".repeat(32),"wrong_seq"=>proof.same_clock_bindings[0].seq+=1,"wrong_hash"=>proof.same_clock_bindings[0].payload_sha256="0".repeat(64),
    "wrong_owner"=>proof.owner="f".repeat(32),"wrong_time"=>proof.confirmed_ms=proof.expires_ms+1,
    _=>panic!("unknown isolated proof fault")};
   let encoded=serde_json::to_vec(&serde_json::json!({"provenance":preview.provenance,"order_review":proof})).unwrap();
   let context=nanfeng_core::events::AccountContext{owner:p.user_id.clone(),account:account.clone(),currency:"USD".into()};let id=preview.token.clone();
   let command=nanfeng_core::events::Command{context:context.clone(),id:id.clone(),events:vec![nanfeng_core::events::NewEvent{id:id.clone(),evidence:nanfeng_core::events::Evidence{source:"ibkr-flex-economic-event-v1".into(),natural_key:format!("ibkr-flex:{}",independent.stable_id),version:"v2-reviewed-order".into(),raw:encoded},action:nanfeng_core::events::Action::Record{fact:nanfeng_core::events::CashFact{amount:d("-1.25"),currency:"USD".into(),effective_ms:paid,order:2,order_domain:"ibkr-flex-economic-event-v1".into()}}}]};
   drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();nanfeng_storage::events::append(vault.database(),&command,||Ok(now+33)).unwrap();
   let binding=nanfeng_storage::events::CashSourceBinding{context,source:"ibkr-flex-cash-order-review-v1".into(),natural_key:proof.review_token.clone(),event_id:id.clone(),evidence:nanfeng_core::events::Evidence{source:"ibkr-flex-cash-order-review-v1".into(),natural_key:proof.review_token.clone(),version:"v1".into(),raw:serde_json::to_vec(&proof).unwrap()},recorded_ms:now+33};
   vault.database().write(|tx|nanfeng_storage::events::bind_source_tx(tx,&binding).map_err(|_|rusqlite::Error::InvalidQuery)).unwrap();drop(vault);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();
   assert!(ledger.broker_economic_receipt(&id).is_err(),"false review {fault} must fail even when both row hashes match");
   assert!(ledger.read(&account,now+37).is_err(),"normal cash consumers must reject false review evidence");
   assert!(ledger.portfolio_return_sources(&query).is_err(),"the original portfolio-return consumer must reject false review evidence");return;
  }
  assert!(ledger.broker_economic_confirm(&preview.token,false,now+32).is_err());let independent_receipt=ledger.broker_economic_confirm(&preview.token,true,now+33).unwrap();assert_eq!(ledger.broker_economic_confirm(&preview.token,true,now+34).unwrap(),independent_receipt);
  let final_state=ledger.read(&account,now+35).unwrap();assert_eq!(final_state.cash_events.len(),before.cash_events.len()+1);assert_eq!(final_state.view.cash,d(if tax_first{"796.50"}else{"806.50"}));drop(ledger);
  let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(ledger.read(&account,now+36).unwrap().cash_events,final_state.cash_events);assert_eq!(ledger.broker_economic_receipt(&independent_receipt.event_id).unwrap(),Some(independent_receipt.clone()));
  if let Some(receipt)=original_receipt{assert_eq!(ledger.read_broker_dividend(&receipt.token).unwrap(),Some(receipt));}
  if let Some(receipt)=tax_receipt{assert_eq!(ledger.broker_economic_receipt(&receipt.event_id).unwrap(),Some(receipt));}
  if matches!(boundary,Some("later_alias"|"backdated_alias")){
   let old=before.cash_events.iter().find(|r|r.event.evidence.source=="ibkr-flex-economic-event-v1").unwrap().event.id.clone();let recorded_ms=if boundary==Some("later_alias"){now+41}else{now+30};
   drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();let context=nanfeng_core::events::AccountContext{owner:p.user_id.clone(),account:account.clone(),currency:"USD".into()};
   let alias=nanfeng_storage::events::CashSourceBinding{context:context.clone(),source:"isolated-later-alias".into(),natural_key:"synthetic-later-alias".into(),event_id:old,evidence:nanfeng_core::events::Evidence{source:"isolated-later-alias".into(),natural_key:"synthetic-later-alias".into(),version:"v1".into(),raw:b"ISOLATED source alias recording boundary".to_vec()},recorded_ms};
   vault.database().write(|tx|nanfeng_storage::events::bind_source_tx(tx,&alias).map_err(|_|rusqlite::Error::InvalidQuery)).unwrap();assert_eq!(nanfeng_storage::events::read_journal(vault.database(),&context).unwrap().records(),final_state.cash_events.as_slice());drop(vault);
   let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();if boundary==Some("later_alias"){assert_eq!(ledger.broker_economic_receipt(&independent_receipt.event_id).unwrap(),Some(independent_receipt));assert_eq!(ledger.read(&account,now+43).unwrap().cash_events,final_state.cash_events)}else{assert!(ledger.broker_economic_receipt(&independent_receipt.event_id).is_err());assert!(ledger.read(&account,now+43).is_err())}return;
  }
  if let Some(temporal)=boundary{
   assert!(matches!(temporal,"later_trade"|"backdated_trade"|"same_recorded_time_trade"));
   // Execution time deliberately predates the review in all cases. Only the
   // immutable recording time decides historical membership, not trade date.
   let recorded=match temporal{"later_trade"=>now+40,"backdated_trade"=>now+30,_=>now+31};
   let later=ledger.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("1"),price:d("5"),fee:d("0"),tax:d("0"),trade_ms:buy,settlement_ms:buy,evidence:"ISOLATED synthetic later recording with old execution date".into()},recorded,None,Some(final_state.trades[0].listing.clone())).unwrap();
   let result=ledger.confirm(&later.token,now+41);
   if temporal=="later_trade"{
    assert_eq!(result.unwrap().result.view.cash,d("791.50"));
    assert_eq!(ledger.broker_economic_receipt(&independent_receipt.event_id).unwrap(),Some(independent_receipt.clone()));
    assert_eq!(ledger.read(&account,now+42).unwrap().cash_events,final_state.cash_events);
    drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.broker_economic_receipt(&independent_receipt.event_id).unwrap(),Some(independent_receipt));assert_eq!(ledger.read(&account,now+43).unwrap().trades.len(),2);
   }else{
    assert!(result.is_err(),"a later insertion cannot silently redefine the approved historical prefix");
    assert!(ledger.broker_economic_receipt(&independent_receipt.event_id).is_err());assert!(ledger.read(&account,now+42).is_err());
    drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys).unwrap();
    let context=nanfeng_core::events::AccountContext{owner:p.user_id,account,currency:"USD".into()};
    let cash=nanfeng_storage::events::read_journal(vault.database(),&context).unwrap();assert_eq!(cash.records(),final_state.cash_events.as_slice());
   }
  }
 }).unwrap().join().unwrap();
}
#[test] fn dividend_then_generic_same_raw(){scenario(false,false)}
#[test] fn generic_then_dividend_same_raw(){scenario(true,false)}
#[test] fn dividend_then_generic_revised_raw(){scenario(false,true)}
#[test] fn generic_then_dividend_revised_raw(){scenario(true,true)}
#[test] fn both_previews_generic_wins(){scenario_with(true,false,true,false)}
#[test] fn both_previews_dividend_wins(){scenario_with(false,false,true,false)}
#[test] fn legacy_v1_domain_requires_review_without_writing(){scenario_with(true,false,false,true)}
#[test] fn legacy_v1_review_then_normal_continue(){scenario_with_review(true,false,false,true,true)}
#[test] fn reviewed_receipt_and_return_reads_reject_false_financial_prefix(){scenario_with_fault(true,false,false,true,true,true)}
#[test] fn reviewed_receipt_and_return_reads_reject_false_source_bindings_prefix(){scenario_with_proof_fault(true,false,false,true,true,Some("source_bindings_prefix"))}
#[test] fn reviewed_order_remains_readable_after_normal_later_trade(){scenario_with_boundary(true,false,false,true,true,None,Some("later_trade"))}
#[test] fn later_backdated_trade_does_not_redefine_reviewed_financial_prefix(){scenario_with_boundary(true,false,false,true,true,None,Some("backdated_trade"))}
#[test] fn later_same_recorded_time_trade_is_ambiguous_not_an_old_review_member(){scenario_with_boundary(true,false,false,true,true,None,Some("same_recorded_time_trade"))}
#[test] fn complete_same_clock_references_and_owner_time_are_semantically_checked(){
 for fault in ["missing","extra","duplicate","wrong_id","wrong_seq","wrong_hash","wrong_owner","wrong_time"]{scenario_with_proof_fault(true,false,false,true,true,Some(fault))}
}
#[test] fn reviewed_cash_order_permit_scope_expiry_cold_readonly_and_competition(){scenario_with_boundary(true,false,false,true,true,None,Some("leases"))}
#[test] fn normal_later_source_alias_does_not_redefine_old_review_prefix(){scenario_with_boundary(true,false,false,true,true,None,Some("later_alias"))}
#[test] fn backdated_later_source_alias_cannot_redefine_old_review_prefix(){scenario_with_boundary(true,false,false,true,true,None,Some("backdated_alias"))}
#[test] fn source_binding_only_change_rejects_live_cash_confirm_then_fresh_review_continues(){scenario_with_boundary(true,false,false,true,true,None,Some("binding_only_pending"))}
