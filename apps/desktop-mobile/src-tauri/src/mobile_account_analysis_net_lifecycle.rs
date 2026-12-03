//! Isolated literal single-net matrix through the production private Finance dispatcher.
#[path="../../../../crates/core/tests/support/action_application_fixture.rs"] mod action_fixture;
use super::*;
use nanfeng_storage::{ledger_workflow::{Ledger,Input},broker_months,broker_credentials::BrokerCredentialRef,broker_economic_events::Mapping,broker_dividend_receipts as bridge,corporate_application_workflow as application,financial_summary as summary};
use nanfeng_core::{cash_analysis::FlowKind,securities::InstrumentKind,corporate_action_sources as source,corporate_actions::CorporateActionKind,trade_executions::TradeSide};
fn analysis(open:&mut public_source_fixture::Opened,report:&summary::Report,account:&str)->Value{
 send(open,F::LedgerSecurityAccountAnalysis{summary:Box::new(report.clone()),accounts:vec![account.into()],from_date:Some("2026-09-02".into()),to_date:Some("2026-09-30".into()),benchmark_histories:vec![],risk_reference:None})["ledger_security_account_analysis"].clone()
}
pub(super) fn run()->Value{
 let mut results=Vec::new();
 for (reverse,first_source) in [(false,false),(true,false),(false,true),(true,true)] { results.push(case(reverse,first_source)); }
 json!(results)
}
fn case(reverse:bool,first_source:bool)->Value{
  let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
  let mut open=public_source_fixture::open();drop(open.runtime);
  let keys=open.keys.clone();let p=profile();let parent=open.base.join("finance");
  let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),keys.clone()).unwrap();
  let grant=cache.offline(&p.key()).unwrap();drop(cache);
  let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let now=1_791_504_000_000;let from=1_788_220_800_000;let buy=1_788_350_400_000;let ex=1_788_566_400_000;let paid=1_789_041_600_000;let through=1_790_812_740_000;
  let opening=ledger.preview(Input::Account{label:"Synthetic security dividend".into(),opening:d("1000"),opening_ms:from,evidence:"SYNTHETIC ONLY".into()},now).unwrap();let account=ledger.confirm(&opening.token,now+1).unwrap().result.account.id;
  let security=ledger.define_security("SYN_DIV","XNAS","USD","Synthetic dividend company","SYNTHETIC ONLY",InstrumentKind::Stock,"UTC",from,now+2).unwrap();
  let trade=ledger.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:buy,settlement_ms:buy,evidence:"SYNTHETIC original position".into()},now+3,None,Some(security.listing.clone())).unwrap();ledger.confirm(&trade.token,now+4).unwrap();
  let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="807.75"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="DIV_NET_1" type="Dividends" currency="USD" amount="8.75" dateTime="20260910;120000" conid="100700" symbol="SYN_DIV" description="SYNTHETIC explicitly reviewed net cash"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  let request=broker_months::Request{id:"2".repeat(32),account:"U_SYN_DIV".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:now+5};ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456789").unwrap();let meta=ledger.broker_month_archive(&request.id,raw,now+6).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();let record=parsed.source.dividends[0].clone();
  let mut observation=action_fixture::observation(1,CorporateActionKind::CashDividend,ex);observation.terms.ratio_numerator=None;observation.terms.ratio_denominator=None;observation.terms.cash_per_unit=Some(d("5"));
  let original=serde_json::to_vec(&serde_json::json!({"events":[{"event_key":"SYN_DIV_ENTITLEMENT_1","kind":observation.kind,"state":observation.state,"terms":observation.terms,"effective_ms":ex,"order":1,"date_basis":"ex_entitlement","payment_ms":paid,"cash_currency":"USD"}]})).unwrap();
  let archived=ledger.prepare_corporate_source(source::Input{listing:security.listing.clone(),source:"SYNTHETIC independently supplied exact ex-date/gross/tax/net terms".into(),source_namespace:"broker-dividend-contract".into(),version:"1".into(),from_ms:from,to_ms:through,coverage:source::Coverage::Complete,raw:original,reason:"Human archive, no guessed source values".into()},now+10).unwrap();let archived=ledger.finish_corporate_source(&archived,true,now+11).unwrap().unwrap();
  let application=ledger.prepare_corporate_application(application::Draft{spin_off:None,source_id:archived.body.context.id,event_key:"SYN_DIV_ENTITLEMENT_1".into(),account:account.clone(),flat_at_ms:from,history_through_ms:through,history_evidence:"Explicit complete synthetic position history".into(),withholding_tax:Some(d("1.25")),reason:"Human reviewed exact security entitlement".into()},now+12).unwrap();let application=ledger.finish_corporate_application(&application.token,true,now+13).unwrap().unwrap();
  let cash_root=if first_source{String::new()}else{let cash=ledger.preview(Input::Cash{account:account.clone(),amount:d("8.75"),effective_ms:paid,order:1,evidence:"Independent source-confirmed net cash already recorded; do not post twice".into()},now+14).unwrap();let cash=ledger.confirm(&cash.token,now+15).unwrap();cash.result.cash_events.last().unwrap().root.clone()};
  let mapping=Mapping{account:account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:Some(security),evidence:"Human reviewed source Conid100700/symbol, original account, USD, net amount and funds nature".into()};
  let draft=bridge::Draft{raw_id:meta.id.clone(),stable_id:record.stable_id.clone(),mapping,application_id:application.record.id,cash_root:cash_root.clone(),business_ms:through,ex_entitlement_ms:ex,gross:d("10"),tax:d("1.25"),net:d("8.75"),financial_values_reviewed:true,cash_mode:if first_source{Some(bridge::CashMode::FirstSourceCash)}else{None},cash_legs:vec![]};
  use nanfeng_core::market_intake::{SourceContract,DataKind,Permission,Coverage};
  let listing=draft.mapping.security.as_ref().unwrap().listing.clone();let quote_ms=through-1000;
  let source=SourceContract{name:"EXPLICIT SYNTHETIC endpoint quote".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:from,to_ms:through,delay_ms:Some(0)};
  ledger.archive_market_file(&listing,0,"2026-09-30".into(),source.clone(),format!("{{\"kind\":\"quote\",\"effective_ms\":{quote_ms},\"price\":\"100\",\"status\":\"derived_estimate\",\"interval\":\"tick\"}}").into_bytes(),now+40).unwrap();
  let mut session_source=source;session_source.kind=DataKind::Session;session_source.coverage=Coverage::Complete;
  ledger.archive_market_file(&listing,0,"2026-09-30".into(),session_source,format!("{{\"kind\":\"session\",\"effective_ms\":{quote_ms},\"status\":\"trading\"}}").into_bytes(),now+41).unwrap();

  let mut query=summary::Query{currency:"USD".into(),at_ms:through,known_ms:now+42,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:summary::ValuationPolicy::TradeDateV2,fund_scope:None};
  let initial=ledger.reporting_summary(&query).unwrap();let market=initial.rows.iter().find(|r|r.account==account).unwrap().markets[0].clone();
  drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
  nanfeng_storage::market_intake::confirm_snapshot(vault.database(),&nanfeng_core::market_intake::ConfirmMarket{id:action_fixture::id(29002),query:market.query,expected_fingerprint:market.input_fingerprint,confirmed_by:p.user_id.clone(),confirmed_ms:now+43,quote_action_basis:nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions,reason:"Independent literal endpoint quote".into()},&nanfeng_core::market_intake::MarketActor::Human{user_id:p.user_id.clone()}).unwrap();drop(vault);
  let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();query.known_ms=now+50;
  let before=ledger.reporting_summary(&query).unwrap();
  let frozen=ledger.freeze_summary(&query,&before.fingerprint,now+50).unwrap();
  let before_analysis=ledger.ledger_security_account_analysis(&before,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
  assert!(before_analysis.rows[0].profit.is_none(),"unassociated net cash must not be guessed as dividend");
  assert!(before_analysis.rows[0].issues.iter().any(|i|i.contains("关联")||i.contains("归属")));
  let old_bytes=serde_json::to_vec(&before_analysis).unwrap();let frozen_bytes=serde_json::to_vec(&frozen).unwrap();
  let events_before=ledger.read(&account,now+50).unwrap().cash_events;
  // Deliberately identical known time: row prefix, not a wall-clock epsilon, distinguishes late association.
  let preview=ledger.prepare_broker_dividend(draft.clone(),now+50).unwrap();
  let receipt=ledger.finish_broker_dividend(&preview.token,true,now+50).unwrap().unwrap();
  let paid_cash=ledger.read(&account,now+51).unwrap();
  if first_source{assert!(events_before.is_empty());assert_eq!(paid_cash.cash_events.len(),1);assert_eq!(paid_cash.view.cash.to_string(),"807.75");}else{assert_eq!(paid_cash.cash_events,events_before,"association must not post another net cash");}
  let cash_root=receipt.association.cash_root.clone();
  let paid_source=ledger.reporting_summary(&query).unwrap();
  let paid_analysis=ledger.ledger_security_account_analysis(&paid_source,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
  assert_eq!(paid_analysis.rows[0].profit,Some(d("7.75")),"{:?}",paid_analysis.rows[0].issues);
  assert_eq!(paid_analysis.rows[0].dividends,Some(d("10")));assert_eq!(paid_analysis.rows[0].taxes,Some(d("1.25")));assert_eq!(paid_analysis.cash.len(),1);
  assert_eq!(serde_json::to_vec(&ledger.ledger_security_account_analysis(&before,&[account.clone()],"2026-09-02","2026-09-30").unwrap()).unwrap(),old_bytes,"late binding must not contaminate frozen source");
  let paid_bytes=serde_json::to_vec(&paid_analysis).unwrap();
  if reverse && first_source {
   let unchanged=ledger.read(&account,now+60).unwrap();
   let denied=ledger.preview(Input::ReverseCash{account:account.clone(),target:cash_root.clone(),evidence:"manual path cannot rewrite source-owned cash".into()},now+60).unwrap_err();
   assert_eq!(denied,"仅支持冲正本入口的人工现金记录；期初、交易和导入须由各自所有者处理");assert_eq!(ledger.read(&account,now+61).unwrap().cash_events,unchanged.cash_events);
   // The original source owner records a separate reviewed paid-receipt adjustment.
   let correction_raw=std::str::from_utf8(raw).unwrap().replace("DIV_NET_1","DIV_NET_LIFECYCLE_CORRECTION").replace("amount=\"8.75\"","amount=\"-8.75\"");
   let mut correction_request=request.clone();correction_request.id="4".repeat(32);correction_request.requested_ms=now+70;
   ledger.broker_month_prepare(correction_request.clone()).unwrap();ledger.broker_month_start_send(&correction_request.id).unwrap();ledger.broker_month_save_reference(&correction_request.id,"123456789").unwrap();
   let correction_meta=ledger.broker_month_archive(&correction_request.id,correction_raw.as_bytes(),now+71).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&correction_meta.id).unwrap();
   let paid_token=ledger.dividend_receipt_view(&account,through,now+72).unwrap().choices[0].paid_receipt.as_ref().unwrap().token.clone();
   let mut wire=serde_json::to_value(&receipt.draft).unwrap();wire["raw_id"]=serde_json::json!(correction_meta.id);wire["stable_id"]=serde_json::json!(parsed.source.dividends[0].stable_id);wire["cash_root"]=serde_json::json!(receipt.association.cash_root);wire["net"]=serde_json::json!("-8.75");wire["cash_mode"]=serde_json::json!({"correction_of_paid_receipt":{"receipt_token":paid_token}});
   let adjustment=ledger.prepare_broker_dividend(serde_json::from_value(wire).unwrap(),now+72).unwrap();ledger.finish_broker_dividend(&adjustment.token,true,now+73).unwrap();
   query.known_ms=now+74;let corrected=ledger.reporting_summary(&query).unwrap();let corrected=ledger.ledger_security_account_analysis(&corrected,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
   assert_eq!(corrected.rows[0].profit,Some(d("-1")));assert_eq!(corrected.rows[0].dividends,Some(d("10")));assert_eq!(corrected.rows[0].taxes,Some(d("1.25")));assert_eq!(corrected.cash.len(),2);assert_eq!(ledger.read(&account,now+75).unwrap().view.cash.to_string(),"799");
  } else if reverse {
   let pending=ledger.preview(Input::ReverseCash{account:account.clone(),target:cash_root.clone(),evidence:"Independent explicit original net-cash reversal".into()},now+60).unwrap();ledger.confirm(&pending.token,now+61).unwrap();
   query.known_ms=now+62;let revoked=ledger.reporting_summary(&query).unwrap();
   let revoked_analysis=ledger.ledger_security_account_analysis(&revoked,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
   assert!(revoked_analysis.rows[0].profit.is_none(),"reversed cash must revoke paid entitlement");
   assert!(revoked_analysis.rows[0].issues.iter().any(|i|i.contains("关联")),"{:?}",revoked_analysis.rows[0].issues);
   assert!(revoked_analysis.cash.is_empty());assert_eq!(ledger.read(&account,now+63).unwrap().view.cash.to_string(),"799");
   assert!(!ledger.dividend_receipt_view(&account,through,now+63).unwrap().choices[0].entitlement.cash_booked);
   assert!(ledger.prepare_broker_dividend(draft,now+64).is_err(),"reversal cannot silently rebook a paid receipt");
  }

  let current_summary=ledger.reporting_summary(&query).unwrap();
  let current_storage=ledger.ledger_security_account_analysis(&current_summary,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
  let old_storage:Value=serde_json::from_slice(&old_bytes).unwrap();
  let paid_storage:Value=serde_json::from_slice(&paid_bytes).unwrap();
  let current_storage=serde_json::to_value(current_storage).unwrap();
  drop(ledger);
  open.runtime=Runtime::open(open.base.clone(),keys.clone()).unwrap();
  open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  let old_native=analysis(&mut open,&before,&account);
  let paid_native=analysis(&mut open,&paid_source,&account);
  let current_native=analysis(&mut open,&current_summary,&account);
  assert_eq!(old_native,old_storage,"Native before association must preserve original unknown profit");
  assert_eq!(paid_native,paid_storage,"Native canonical paid result must match the original owner");
  assert_eq!(current_native,current_storage,"Native current correction must match original owner");
  assert!(old_native["rows"][0]["profit"].is_null());
  assert_eq!(paid_native["rows"][0]["profit"],"7.75");
  assert_eq!(paid_native["rows"][0]["dividends"],"10");
  assert_eq!(paid_native["rows"][0]["taxes"],"1.25");
  assert_eq!(current_native["rows"][0]["profit"],if reverse {if first_source{json!("-1")}else{Value::Null}}else{json!("7.75")});
  // Close the actual private Runtime, reopen its encrypted vault and replay all three source prefixes.
  drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),keys.clone()).unwrap();
  open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  assert_eq!(analysis(&mut open,&before,&account),old_native);
  assert_eq!(analysis(&mut open,&paid_source,&account),paid_native);
  assert_eq!(analysis(&mut open,&current_summary,&account),current_native);
  drop(open.runtime);
  let mut reopened=Ledger::open_identity(&parent,keys,&grant).unwrap();
  assert_eq!(serde_json::to_vec(&reopened.summary_by_id(&frozen.id).unwrap()).unwrap(),frozen_bytes);
  assert_eq!(reopened.read_broker_dividend(&receipt.token).unwrap(),Some(receipt));
  let events=reopened.read(&account,now+100).unwrap().cash_events;
  json!({"first_source":first_source,"reverse":reverse,"before":old_native,"paid":paid_native,"current":current_native,"cash_events":events,"runtime_reopened":true,"frozen_source_preserved":true})
}
