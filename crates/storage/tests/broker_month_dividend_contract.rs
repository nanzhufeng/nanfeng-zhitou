#[path="../test-support/identity_fixture.rs"] mod fixture;
use fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input},broker_months,broker_credentials::BrokerCredentialRef,broker_economic_events::{Kind,Mapping}};
use nanfeng_core::{cash_analysis::FlowKind,securities::InstrumentKind};
use std::sync::Arc;
#[path="../../core/tests/support/action_application_fixture.rs"] mod action_fixture;

fn private_dividend_trace(label:&str,value:serde_json::Value){
 if let Ok(path)=std::env::var("NANFENG_M3_DIVIDEND_TRACE"){
  use std::io::Write;
  let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
  serde_json::to_writer(&mut file,&serde_json::json!({"phase":label,"value":value})).unwrap();file.write_all(b"\n").unwrap();
 }
}

#[test]
fn reviewed_broker_dividend_associates_existing_net_cash_once_and_reopens() {
 run_dividend_association(false);
}
#[test]
fn existing_corporate_dividend_receipt_cannot_be_booked_again_through_broker_source() {
 run_dividend_association(true);
}
fn run_dividend_association(legacy_first:bool) {
 run_dividend_source_mode(legacy_first,false);
}
#[test]
fn flex_only_reviewed_dividend_posts_original_cash_once_and_reopens() {
 run_dividend_source_mode(false,true);
}
fn run_dividend_source_mode(legacy_first:bool,first_source_cash:bool) {
 run_dividend_case(legacy_first,first_source_cash,false);
}
#[test]
fn negative_dividend_explicit_original_paid_receipt_preview_cancel_confirm_once() {
 run_dividend_case(false,true,true);
}
#[test]
fn negative_dividend_correction_original_preview_lease_survives_failed_finish() {
 run_dividend_case_with_lease(false,true,true,true);
}
#[test]
fn frozen_paid_dividend_correction_serializes_source_bound_proof_for_readers() {
 run_dividend_case_with_wire(false,true,true,false,true);
}
fn run_dividend_case(legacy_first:bool,first_source_cash:bool,negative_correction:bool) {
 run_dividend_case_with_lease(legacy_first,first_source_cash,negative_correction,false);
}
fn run_dividend_case_with_lease(legacy_first:bool,first_source_cash:bool,negative_correction:bool,lease_checks:bool) {
 run_dividend_case_with_wire(legacy_first,first_source_cash,negative_correction,lease_checks,false);
}
fn run_dividend_case_with_wire(legacy_first:bool,first_source_cash:bool,negative_correction:bool,lease_checks:bool,wire_checks:bool) {
 run_dividend_case_with_period(legacy_first,first_source_cash,negative_correction,lease_checks,wire_checks,false);
}
#[path="broker_month_dividend_period_assertions.rs"]mod period_assertions;
#[test]
fn partial_corrections_preserve_selected_period_frozen_history_and_original_writer_ceiling(){
 run_dividend_case_with_period(false,true,true,false,false,true);
}
fn run_dividend_case_with_period(legacy_first:bool,first_source_cash:bool,negative_correction:bool,lease_checks:bool,wire_checks:bool,period_checks:bool) {
 std::thread::Builder::new().name("broker-dividend-association".into()).stack_size(8*1024*1024).spawn(move || {
  use nanfeng_storage::{broker_dividend_receipts as bridge,corporate_application_workflow as application};
  use nanfeng_core::{corporate_action_sources as source,corporate_actions::CorporateActionKind,trade_executions::TradeSide};
  let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"ISOLATED SYNTHETIC ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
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
  let cash_root=if first_source_cash {String::new()} else {let cash=ledger.preview(Input::Cash{account:account.clone(),amount:d("8.75"),effective_ms:paid,order:1,evidence:"Independent source-confirmed net cash already recorded; do not post twice".into()},now+14).unwrap();let cash=ledger.confirm(&cash.token,now+15).unwrap();cash.result.cash_events.last().unwrap().root.clone()};
  let mapping=Mapping{account:account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:Some(security),evidence:"Human reviewed source Conid100700/symbol, original account, USD, net amount and funds nature".into()};
  let draft=bridge::Draft{raw_id:meta.id.clone(),stable_id:record.stable_id.clone(),mapping,application_id:application.record.id,cash_root:cash_root.clone(),business_ms:through,ex_entitlement_ms:ex,gross:d("10"),tax:d("1.25"),net:d("8.75"),financial_values_reviewed:true,cash_mode:None,cash_legs:vec![]};
  let draft=if first_source_cash {let mut value=serde_json::to_value(&draft).unwrap();value["cash_mode"]=serde_json::json!("first_source_cash");serde_json::from_value::<bridge::Draft>(value).expect("public SDK accepts explicit source-first mode without a hand-written cash fact")} else {draft};
  let before=ledger.read(&account,now+20).unwrap();assert_eq!(before.view.cash.to_string(),if first_source_cash {"799"} else {"807.75"});assert_eq!(before.cash_events.len(),usize::from(!first_source_cash));
  if legacy_first {
   let original=ledger.prepare_dividend_receipt(nanfeng_storage::dividend_cash_receipts::Draft{account:account.clone(),business_ms:through,application_id:draft.application_id.clone(),cash_root:cash_root.clone(),evidence:"Existing exact corporate dividend receipt, no broker alias yet".into()},now+20).unwrap();
   let original=ledger.finish_dividend_receipt(&original.token,true,now+21).unwrap().unwrap();
   assert!(ledger.prepare_broker_dividend(draft,now+22).is_err());assert_eq!(ledger.read(&account,now+23).unwrap().cash_events,before.cash_events);assert!(ledger.dividend_receipt_view(&account,through,now+24).unwrap().choices[0].entitlement.cash_booked);
   drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.read_dividend_receipt(&original.token).unwrap(),Some(original));assert_eq!(ledger.read(&account,now+25).unwrap().cash_events,before.cash_events);return;
  }
  if !first_source_cash {let mut duplicate=draft.clone();duplicate.cash_mode=Some(bridge::CashMode::FirstSourceCash);duplicate.cash_root.clear();assert_eq!(ledger.prepare_broker_dividend(duplicate,now+20).err().as_deref(),Some("BROKER_DIVIDEND_EXISTING_CASH_REVIEW_REQUIRED"));assert_eq!(ledger.read(&account,now+21).unwrap().cash_events,before.cash_events);}
  for (mutation,error) in [
   (0,"BROKER_DIVIDEND_EXPLICIT_FINANCIAL_REVIEW_REQUIRED"),(1,"BROKER_DIVIDEND_ENTITLEMENT_GROSS_TAX_NET_MISMATCH"),(2,"BROKER_DIVIDEND_SOURCE_NET_CURRENCY_TIME_MISMATCH"),(3,"BROKER_DIVIDEND_EX_ENTITLEMENT_DATE_MISMATCH"),(4,"BROKER_DIVIDEND_EXISTING_SOURCE_CASH_REQUIRED")
  ] {
   if first_source_cash&&mutation==4 {continue}
   let mut invalid=draft.clone();match mutation{0=>invalid.financial_values_reviewed=false,1=>invalid.tax=d("0"),2=>invalid.net=d("10"),3=>invalid.ex_entitlement_ms+=1,_=>invalid.cash_root="f".repeat(32)};
   assert_eq!(ledger.prepare_broker_dividend(invalid,now+20).err().as_deref(),Some(error));assert_eq!(ledger.read(&account,now+21).unwrap().cash_events,before.cash_events);
  }
  let preview=ledger.prepare_broker_dividend(draft.clone(),now+20).expect("public SDK must associate original source with reviewed entitlement and reviewed cash mode");assert_eq!(preview.provenance.record,record);if !first_source_cash {assert_eq!(preview.association.receipt.cash_root,cash_root)}assert_eq!(ledger.read(&account,now+21).unwrap().cash_events,before.cash_events);
  ledger.cancel_broker_dividend(&preview.token).unwrap();assert!(ledger.finish_broker_dividend(&preview.token,true,now+22).is_err());assert_eq!(ledger.read(&account,now+22).unwrap().cash_events,before.cash_events);
  let preview=ledger.prepare_broker_dividend(draft.clone(),now+23).unwrap();assert!(ledger.finish_broker_dividend(&preview.token,false,now+24).unwrap().is_none());assert!(ledger.read_broker_dividend(&preview.token).unwrap().is_none());assert_eq!(ledger.read(&account,now+24).unwrap().cash_events,before.cash_events);
  let receipt=ledger.finish_broker_dividend(&preview.token,true,now+25).unwrap().unwrap();let cash_root=receipt.association.cash_root.clone();let expected_cash=ledger.read(&account,now+25).unwrap().cash_events;assert_eq!(expected_cash.len(),1);assert_eq!(ledger.read(&account,now+25).unwrap().view.cash.to_string(),"807.75");if !first_source_cash {assert_eq!(expected_cash,before.cash_events)}assert_eq!(ledger.finish_broker_dividend(&preview.token,true,now+26).unwrap(),Some(receipt.clone()));assert_eq!(ledger.read(&account,now+27).unwrap().cash_events,expected_cash);
  let view=ledger.dividend_receipt_view(&account,through,now+28).unwrap();assert!(view.choices[0].entitlement.cash_booked);assert_eq!(view.choices[0].entitlement.gross,d("10"));assert_eq!(view.choices[0].entitlement.tax,d("1.25"));assert_eq!(view.choices[0].entitlement.net,d("8.75"));
  assert!(ledger.prepare_broker_dividend(draft,now+29).is_err());
  // The existing scope-return consumer must expose confirmed net income even
  // while missing security prices keep the aggregate return unknown.
  use nanfeng_storage::{portfolio_returns::scoped as returns,financial_summary as summary};
  let scope=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"Synthetic original security and cash scope".into(),cash_accounts:vec![account.clone()],groups:vec![],reason:"Human reviewed original portfolio boundary".into()},now+30).unwrap();let scope=ledger.finish_fund_portfolio_scope(&scope,true,now+31).unwrap().unwrap();
  let query=returns::Query{summary:summary::Query{currency:"USD".into(),at_ms:through,known_ms:now+32,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(summary::FundScopeQuery{id:scope.id,nav_max_age_ms:86400000})},from_ms:from+1};
  let sources=ledger.portfolio_return_sources(&query).unwrap();let income=sources.flows.iter().find(|f|f.id==cash_root).unwrap();assert_eq!(income.amount,d("8.75"));assert_eq!(income.currency,"USD");
  if first_source_cash {
   assert_eq!(income.fixed_external,Some(false));assert_eq!(income.proof.as_deref(),Some(receipt.token.as_str()));
   let recorded: nanfeng_core::events::RecordedEvent=serde_json::from_str(&income.source).unwrap();
   let verify=|r:&nanfeng_core::events::RecordedEvent,owner:&str,account:&str,currency:&str,amount:&str,at:i64|bridge::matches_cash_record(r,owner,account,currency,d(amount),at,&receipt.token);
   assert!(verify(&recorded,&p.user_id,&account,"USD","8.75",paid));
   assert!(!verify(&recorded,&"f".repeat(32),&account,"USD","8.75",paid));assert!(!verify(&recorded,&p.user_id,&"f".repeat(32),"USD","8.75",paid));
   let mut wrong=recorded.clone();wrong.event.id="f".repeat(32);wrong.root=wrong.event.id.clone();assert!(!verify(&wrong,&p.user_id,&account,"USD","8.75",paid));
   let mut wrong=recorded.clone();if let nanfeng_core::events::Action::Record{fact}=&mut wrong.event.action {fact.amount=d("100")};assert!(!verify(&wrong,&p.user_id,&account,"USD","100",paid));
   let mut wrong=recorded.clone();if let nanfeng_core::events::Action::Record{fact}=&mut wrong.event.action {fact.effective_ms+=1};assert!(!verify(&wrong,&p.user_id,&account,"USD","8.75",paid+1));
   let mut wrong=recorded.clone();wrong.recorded_ms+=1;assert!(!verify(&wrong,&p.user_id,&account,"USD","8.75",paid));
   let mut wrong=recorded.clone();if let nanfeng_core::events::Action::Record{fact}=&mut wrong.event.action {fact.currency="EUR".into()};assert!(!verify(&wrong,&p.user_id,&account,"EUR","8.75",paid));
  }
  let source_ref=receipt.token.clone();
  let choice=returns::Choice{id:cash_root.clone(),kind:returns::Kind::Within{category:returns::IncomeExpense::Dividend,source_ref:source_ref.clone(),not_transfer_confirmed:true},reason:"Reviewed exact net security dividend receipt; not external capital or transfer".into()};
  let report=ledger.prepare_portfolio_return(returns::Draft{query,choices:vec![choice],points:vec![],reviewed:true,approximate_requested:false,reason:"Known net cash income; missing security quote must stay unknown".into()},now+33).unwrap();assert!(report.report.result.money_pnl.is_none(),"no quote was supplied, so aggregate P&L must not be guessed");
  assert!(report.report.result.external_total.is_none(),"the current strict result keeps aggregate fields unknown when boundary valuation is missing");
  assert!(!report.report.result.issues.iter().any(|issue|issue.contains("income_expense_source_unconfirmed")||issue.contains("flow_boundary")),"missing valuation must not hide a rejected dividend classification");
  let frozen=ledger.finish_portfolio_return(&report,true,now+34).unwrap().unwrap();assert!(matches!(frozen.report.draft.choices[0].kind,returns::Kind::Within{category:returns::IncomeExpense::Dividend,not_transfer_confirmed:true,..}));
  let declared=ledger.portfolio_return_declared_dividend_cash(&frozen.id).unwrap();assert_eq!(declared.total,Some(d("8.75")));assert!(declared.issue.is_none());assert_eq!(declared.items.len(),1);assert_eq!(declared.items[0].cash_event_id,cash_root);assert_eq!(declared.items[0].native_amount,d("8.75"));assert_eq!(declared.items[0].source_ref,source_ref);
  assert_eq!(ledger.read(&account,now+35).unwrap().cash_events,expected_cash);
  use nanfeng_core::market_intake::{SourceContract,DataKind,Permission,Coverage};
  let listing=receipt.draft.mapping.security.as_ref().unwrap().listing.clone();let quote_ms=through-1000;
  let source=SourceContract{name:"EXPLICIT SYNTHETIC endpoint quote".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:from,to_ms:through,delay_ms:Some(0)};
  ledger.archive_market_file(&listing,0,"2026-09-30".into(),source.clone(),format!("{{\"kind\":\"quote\",\"effective_ms\":{quote_ms},\"price\":\"100\",\"status\":\"derived_estimate\",\"interval\":\"tick\"}}").into_bytes(),now+40).unwrap();
  let mut session_source=source;session_source.kind=DataKind::Session;session_source.coverage=Coverage::Complete;
  ledger.archive_market_file(&listing,0,"2026-09-30".into(),session_source,format!("{{\"kind\":\"session\",\"effective_ms\":{quote_ms},\"status\":\"trading\"}}").into_bytes(),now+41).unwrap();
  let mut complete_query=frozen.report.draft.query.clone();complete_query.summary.known_ms=now+42;
  let quote_sources=ledger.portfolio_return_sources(&complete_query).unwrap();let market=quote_sources.closing.rows[0].markets[0].clone();
  if negative_correction{private_dividend_trace("positive-before-confirm",serde_json::json!({"query":complete_query,"sources":quote_sources,"market":market}));}
  drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
  nanfeng_storage::market_intake::confirm_snapshot(vault.database(),&nanfeng_core::market_intake::ConfirmMarket{id:action_fixture::id(29001),query:market.query,expected_fingerprint:market.input_fingerprint,confirmed_by:p.user_id.clone(),confirmed_ms:now+43,quote_action_basis:nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions,reason:"Human reviewed explicitly synthetic unadjusted post-dividend endpoint quote".into()},&nanfeng_core::market_intake::MarketActor::Human{user_id:p.user_id.clone()}).unwrap();
  drop(vault);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let mut complete_draft=frozen.report.draft.clone();complete_query.summary.known_ms=now+44;complete_draft.query=complete_query;
  let complete=ledger.prepare_portfolio_return(complete_draft,now+45).unwrap();
  if negative_correction{private_dividend_trace("positive-prepared",serde_json::json!(complete));}
  assert_eq!(complete.report.result.external_total,Some(d("0")),"actual return calculation must not treat the confirmed net dividend as external capital");assert_eq!(complete.report.result.money_pnl,Some(d("7.75")),"net dividend 8.75 less original trade fee 1, with unchanged synthetic quote");assert!(complete.report.result.issues.is_empty(),"{:?}",complete.report.result.issues);
  // Public formal-security reader: one net Journal leg, original entitlement breakdown.
  let analysis_source=complete.report.sources.closing.clone();
  let analysis=ledger.ledger_security_account_analysis(&analysis_source,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
  assert_eq!(analysis.rows[0].profit,Some(d("7.75")),"{:?}",analysis.rows[0].issues);
  assert_eq!(analysis.rows[0].dividends,Some(d("10")),"gross comes from the original verified entitlement");
  assert_eq!(analysis.rows[0].taxes,Some(d("1.25")));
  assert_eq!(analysis.rows[0].fees,Some(d("1")));
  assert_eq!(analysis.cash.len(),1,"presentation must not invent gross/tax cash legs");
  assert_eq!(analysis.cash[0].amount,d("8.75"));
  assert!(analysis.rows[0].issues.is_empty(),"{:?}",analysis.rows[0].issues);
  assert_eq!(ledger.read(&account,now+45).unwrap().cash_events,expected_cash);
  let complete=ledger.finish_portfolio_return(&complete,true,now+46).unwrap().unwrap();let contribution=ledger.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap();assert!(contribution.issue.is_none(),"{:?}",contribution.issue);assert_eq!(contribution.dividend,Some(d("8.75")));assert_eq!(contribution.fee,Some(d("-1")));assert_eq!(contribution.total,Some(d("7.75")));
  if period_checks{
   let wire=std::thread::scope(|scope|std::thread::Builder::new().name("paid-period-source-chain".into()).stack_size(8*1024*1024).spawn_scoped(scope,||period_assertions::run(&mut ledger,&receipt,request.clone(),&account,&complete,now)).unwrap().join().unwrap());
   drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
   std::thread::scope(|scope|std::thread::Builder::new().name("paid-period-cold".into()).stack_size(8*1024*1024).spawn_scoped(scope,||period_assertions::verify(&mut ledger,&wire)).unwrap().join().unwrap());
   private_dividend_trace("period-reader-wire",wire);return;
  }
  if negative_correction {
   let original=receipt.clone();let original_cash=expected_cash.clone();
   let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="799"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="DIV_CORRECTION_1" type="Dividends" currency="USD" amount="-8.75" dateTime="20260911;120000" conid="100700" symbol="SYN_DIV" description="SYNTHETIC explicit original paid receipt correction"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
   let mut request=request.clone();request.id="4".repeat(32);request.requested_ms=now+60;ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456780").unwrap();let meta=ledger.broker_month_archive(&request.id,raw,now+61).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();let record=parsed.source.dividends[0].clone();
   let canonical=ledger.dividend_receipt_view(&account,through,now+62).unwrap();
   let canonical_json=serde_json::to_value(canonical).unwrap();let token=canonical_json["choices"][0]["paid_receipt"]["token"].as_str().expect("original paid canonical receipt must be explicitly available, not inferred from a cash amount");
   let mut value=serde_json::to_value(&original.draft).unwrap();value["raw_id"]=serde_json::json!(meta.id);value["stable_id"]=serde_json::json!(record.stable_id);value["cash_root"]=serde_json::json!(original.association.cash_root);value["net"]=serde_json::json!("-8.75");value["cash_mode"]=serde_json::json!({"correction_of_paid_receipt":{"receipt_token":token}});
   let draft:bridge::Draft=serde_json::from_value(value).expect("public source bridge must accept explicit canonical paid-receipt correction mode");
   if lease_checks {
    drop(ledger);
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
    let failure_at=now+300099;
    vault.database().write(|tx|tx.execute_batch(&format!("CREATE TRIGGER isolated_dividend_correction_failure BEFORE INSERT ON cash_source_bindings WHEN json_extract(CAST(NEW.payload AS TEXT),'$.recorded_ms')={failure_at} BEGIN SELECT RAISE(ABORT,'isolated dividend correction failure'); END;"))).unwrap();
    drop(vault);
    ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let before=ledger.read(&account,now+63).unwrap();
    let early=ledger.prepare_broker_dividend(draft.clone(),now+64).unwrap();
    assert_eq!(early.expires_ms,now+300064);
    assert_eq!(ledger.finish_broker_dividend(&early.token,true,now+63).unwrap_err(),"BROKER_DIVIDEND_CORRECTION_PREVIEW_STALE","confirmation cannot precede this preview, even after the original paid receipt");
    assert_eq!(ledger.read(&account,now+65).unwrap().cash_events,before.cash_events);
    assert!(ledger.read_broker_dividend(&early.token).unwrap().is_none());
    ledger.cancel_broker_dividend(&early.token).unwrap();
    let failed=ledger.prepare_broker_dividend(draft.clone(),now+100).unwrap();
    assert!(ledger.finish_broker_dividend(&failed.token,true,now+300099).unwrap_err().contains("isolated dividend correction failure"));
    assert_eq!(ledger.read(&account,now+300099).unwrap().cash_events,before.cash_events,"cash append must roll back with failed source binding");
    assert!(ledger.read_broker_dividend(&failed.token).unwrap().is_none());
    assert_eq!(ledger.read_broker_dividend(&original.token).unwrap(),Some(original.clone()));
    assert_eq!(ledger.finish_broker_dividend(&failed.token,true,now+300101).unwrap_err(),"BROKER_DIVIDEND_CORRECTION_PREVIEW_STALE","failed revalidation and transaction must not renew the original expiry");
    let cancelled=ledger.prepare_broker_dividend(draft.clone(),now+300102).unwrap();ledger.cancel_broker_dividend(&cancelled.token).unwrap();
    assert_eq!(ledger.finish_broker_dividend(&cancelled.token,true,now+300103).unwrap_err(),"BROKER_DIVIDEND_PREVIEW_MISSING");
    let cold=ledger.prepare_broker_dividend(draft,now+300104).unwrap();drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    assert_eq!(ledger.finish_broker_dividend(&cold.token,true,now+300105).unwrap_err(),"BROKER_DIVIDEND_PREVIEW_MISSING","unconfirmed lease is not restored after reopening");
    assert_eq!(ledger.read(&account,now+300105).unwrap().cash_events,before.cash_events);assert_eq!(ledger.read_broker_dividend(&original.token).unwrap(),Some(original));
    return;
   }
   let before=ledger.read(&account,now+63).unwrap();let preview=ledger.prepare_broker_dividend(draft.clone(),now+64).expect("negative Dividend uses exact reviewed original entitlement and paid receipt");assert_eq!(ledger.read(&account,now+65).unwrap().cash_events,before.cash_events);ledger.cancel_broker_dividend(&preview.token).unwrap();assert_eq!(ledger.read(&account,now+66).unwrap().cash_events,before.cash_events);
   let preview=ledger.prepare_broker_dividend(draft.clone(),now+67).unwrap();assert!(ledger.finish_broker_dividend(&preview.token,false,now+68).unwrap().is_none());assert_eq!(ledger.read(&account,now+68).unwrap().cash_events,before.cash_events);
   let corrected=ledger.finish_broker_dividend(&preview.token,true,now+69).unwrap().unwrap();assert_eq!(ledger.finish_broker_dividend(&preview.token,true,now+70).unwrap(),Some(corrected.clone()));let after=ledger.read(&account,now+71).unwrap();assert_eq!(after.view.cash.to_string(),"799");assert_eq!(after.cash_events.len(),2);assert_eq!(&after.cash_events[..1],&original_cash);assert_eq!(ledger.read_broker_dividend(&original.token).unwrap(),Some(original));assert_eq!(ledger.read_broker_dividend(&corrected.token).unwrap(),Some(corrected.clone()));assert!(ledger.prepare_broker_dividend(draft,now+72).is_err());assert_eq!(ledger.read(&account,now+73).unwrap().cash_events,after.cash_events);
   let mut corrected_query=frozen.report.draft.query.clone();corrected_query.summary.known_ms=now+75;
   let corrected_sources=ledger.portfolio_return_sources(&corrected_query).unwrap();assert_eq!(corrected_sources.flows.len(),2);
   let corrected_source=ledger.reporting_summary(&corrected_query.summary).unwrap();
   let corrected_analysis=ledger.ledger_security_account_analysis(&corrected_source,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
   assert_eq!(corrected_analysis.rows[0].profit,Some(d("-1")),"reviewed original-paid-receipt adjustment is internal income correction: {:?}",corrected_analysis.rows[0].issues);
   assert_eq!(corrected_analysis.rows[0].dividends,Some(d("10")));
   assert_eq!(corrected_analysis.rows[0].taxes,Some(d("1.25")));
   assert_eq!(corrected_analysis.cash.len(),2);
   assert_eq!(serde_json::to_value(ledger.ledger_security_account_analysis(&analysis_source,&[account.clone()],"2026-09-02","2026-09-30").unwrap()).unwrap(),serde_json::to_value(&analysis).unwrap(),"later correction cannot alter old source analysis");

   private_dividend_trace("corrected-before-confirm",serde_json::json!({"query":corrected_query,"sources":corrected_sources}));
   // A cash-only correction does not change the already confirmed quote basis.
   // Both valuations are already known; a second confirmation is unnecessary.
   // The independent diagnostic retained its Domain(Invalid) failure without
   // changing the production market immutability or quote-selection rules.
   assert!(corrected_sources.opening.total.is_some()&&corrected_sources.closing.total.is_some(),"both boundary valuations must remain known from the original confirmed quote");
   let choices=corrected_sources.flows.iter().map(|f|returns::Choice{id:f.id.clone(),reason:"Human reviewed original payment and explicit original-receipt cash correction".into(),kind:returns::Kind::Within{category:returns::IncomeExpense::Dividend,not_transfer_confirmed:true,source_ref:f.proof.clone().expect("both original and correction have validated source-bound proof")}}).collect();
   let mut adjusted_draft=frozen.report.draft.clone();adjusted_draft.query=corrected_query.clone();adjusted_draft.choices=choices;adjusted_draft.reason="Human reviewed original 8.75 and exact paid-receipt correction -8.75; no external capital".into();let adjusted=ledger.prepare_portfolio_return(adjusted_draft,now+76).unwrap();
   private_dividend_trace("corrected-prepared",serde_json::json!(adjusted));
   assert!(adjusted.report.result.issues.is_empty(),"{:?}",adjusted.report.result.issues);assert_eq!(adjusted.report.result.external_total,Some(d("0")));assert_eq!(adjusted.report.result.money_pnl,Some(d("-1")));
   let adjusted=ledger.finish_portfolio_return(&adjusted,true,now+77).unwrap().unwrap();let income=ledger.portfolio_return_declared_dividend_cash(&adjusted.id).unwrap();private_dividend_trace("corrected-declared",serde_json::json!(income));assert_eq!(income.total,Some(d("0")));assert!(income.issue.is_none());assert_eq!(income.items.len(),2);
   let contribution_report=ledger.portfolio_return_contribution(&adjusted.id).unwrap();let attributed=contribution_report.security_attribution.clone().unwrap();private_dividend_trace("corrected-contribution",serde_json::json!(attributed));assert!(attributed.issue.is_none(),"{:?}",attributed.issue);assert_eq!(attributed.dividend,Some(d("0")));assert_eq!(attributed.fee,Some(d("-1")));assert_eq!(attributed.total,Some(d("-1")));
   if wire_checks {
    let wire=serde_json::to_value(&income).unwrap();
    let proofs=wire.get("paid_dividend_corrections").and_then(serde_json::Value::as_array).expect("verified Storage correction must serialize its frozen source proof; a version whitelist is insufficient");
    assert_eq!(proofs.len(),1);let proof=&proofs[0];
    assert_eq!(proof["version"],"frozen-source-bound-paid-dividend-correction-v1");
    assert_eq!(proof["frozen_id"],adjusted.id);assert_eq!(proof["from_ms"],adjusted.report.draft.query.from_ms);assert_eq!(proof["to_ms"],adjusted.report.draft.query.summary.at_ms);assert_eq!(proof["report_currency"],"USD");
    let flow=adjusted.report.sources.flows.iter().find(|f|f.id==corrected.token[..32]).unwrap();
    assert_eq!(proof["owner"],flow.owner);assert_eq!(proof["account"],account);assert_eq!(proof["currency"],"USD");assert_eq!(proof["cash_event_id"],flow.id);assert_eq!(proof["cash_token"],corrected.token);assert_eq!(proof["cash_root"],corrected.token[..32]);assert_eq!(proof["source_ref"],flow.proof.clone().unwrap());
    assert_eq!(proof["original_paid_token"],token);assert_eq!(proof["original_net"],"8.75");assert_eq!(proof["negative_total_scope"],"selected_frozen_period");assert_eq!(proof["cumulative_negative_native_amount"],"-8.75");
    assert_eq!(proof["paid_receipt"],serde_json::to_value(&corrected.association).unwrap());assert_eq!(proof["correction_receipt"],serde_json::to_value(&corrected).unwrap());assert_eq!(proof["cash_record"],serde_json::from_str::<serde_json::Value>(&flow.source).unwrap());
    assert_eq!(serde_json::to_value(&attributed).unwrap()["paid_dividend_corrections"],wire["paid_dividend_corrections"]);
    let legacy=serde_json::to_value(&declared).unwrap();assert!(legacy.get("paid_dividend_corrections").is_none());assert_eq!(serde_json::from_value::<nanfeng_core::contribution_attribution::DeclaredDividendReport>(legacy).unwrap(),declared);
    let legacy=serde_json::to_value(&contribution).unwrap();assert!(legacy.get("paid_dividend_corrections").is_none());assert_eq!(serde_json::from_value::<nanfeng_core::security_attribution::Report>(legacy).unwrap(),contribution);
    private_dividend_trace("reader-wire",serde_json::json!({"producer":"storage-ledger-sdk","frozen":adjusted,"declared":income,"contribution":contribution_report}));
   }
   assert_eq!(ledger.portfolio_return_declared_dividend_cash(&frozen.id).unwrap(),declared);
   let old_contribution_now=ledger.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap();
   private_dividend_trace("old-frozen-contribution",serde_json::json!({"before":contribution,"after":old_contribution_now}));assert_eq!(old_contribution_now,contribution);
   drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.read(&account,now+78).unwrap().cash_events,after.cash_events);assert_eq!(ledger.read_broker_dividend(&preview.token).unwrap(),Some(corrected));assert_eq!(ledger.portfolio_return_declared_dividend_cash(&adjusted.id).unwrap(),income);assert_eq!(ledger.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap(),contribution);
   return;
  }
  assert_eq!(ledger.read(&account,now+47).unwrap().cash_events,expected_cash);drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(ledger.read_broker_dividend(&receipt.token).unwrap(),Some(receipt));assert_eq!(ledger.portfolio_return_declared_dividend_cash(&frozen.id).unwrap(),declared);assert_eq!(ledger.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap(),contribution);assert_eq!(ledger.read(&account,now+48).unwrap().cash_events,expected_cash);
 }).unwrap().join().unwrap();
}

#[test]
fn dividend_cash_source_without_reviewed_security_entitlement_cannot_post_generic_cash() {
 std::thread::Builder::new().name("broker-dividend-contract".into()).stack_size(8*1024*1024).spawn(|| {
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());
  let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));
  let grant=cache.save_verified(&p,"ISOLATED SYNTHETIC ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
  let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();
  let opening=ledger.preview(Input::Account{label:"Synthetic dividend source".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC ONLY".into()},100).unwrap();
  let account=ledger.confirm(&opening.token,101).unwrap().result.account.id;
  let security=ledger.define_security("SYN_DIV","XNAS","USD","Synthetic dividend company","ISOLATED SYNTHETIC",InstrumentKind::Stock,"UTC",1,102).unwrap();
  let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="1008.75"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="DIV1" type="Dividends" currency="USD" amount="8.75" dateTime="20260910;120000" conid="100700" symbol="SYN_DIV" description="synthetic dividend cash; entitlement terms not supplied"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  let request=broker_months::Request{id:"2".repeat(32),account:"U_SYN_DIV".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:1};
  ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456789").unwrap();
  let meta=ledger.broker_month_archive(&request.id,raw,150).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();let dividend=&parsed.source.dividends[0];
  let now=1_791_504_000_000;let mapping=Mapping{account:account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:Some(security),evidence:"Human mapped original account, currency, source symbol and Conid; no reviewed ex-date/gross/tax entitlement exists".into()};
  let result=ledger.broker_economic_preview(&meta.id,Kind::Dividend,&dividend.stable_id,mapping,now);
  assert_eq!(result.err().as_deref(),Some("BROKER_DIVIDEND_ENTITLEMENT_REVIEW_REQUIRED"),"a dividend cash source must not become complete security dividend income through the generic cash writer");
  let state=ledger.read(&account,now).unwrap();assert_eq!(state.view.cash.to_string(),"1000");assert!(state.cash_events.is_empty());assert_eq!(ledger.broker_month_raw(&meta.id).unwrap().as_slice(),raw);
 }).unwrap().join().unwrap();
}
