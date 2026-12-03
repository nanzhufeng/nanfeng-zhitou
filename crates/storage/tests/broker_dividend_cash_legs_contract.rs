#[path="../test-support/identity_fixture.rs"] mod fixture;
#[path="../../core/tests/support/action_application_fixture.rs"] mod action_fixture;
use fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input},broker_months,broker_credentials::BrokerCredentialRef,broker_dividend_receipts as bridge,broker_economic_events::Mapping,corporate_application_workflow as application};
use nanfeng_core::{cash_analysis::FlowKind,securities::InstrumentKind,corporate_action_sources as source,corporate_actions::CorporateActionKind,trade_executions::TradeSide};
use std::sync::Arc;
fn bindings_snapshot(database:&nanfeng_storage::vault::EncryptedDatabase)->Vec<Vec<rusqlite::types::Value>>{
 database.read(|cn|{let mut statement=cn.prepare("SELECT * FROM cash_source_bindings ORDER BY owner,account,source,natural_key")?;let columns=statement.column_count();let result=statement.query_map([],|row|(0..columns).map(|i|row.get::<usize,rusqlite::types::Value>(i)).collect::<rusqlite::Result<Vec<_>>>())?.collect::<rusqlite::Result<Vec<_>>>();result}).unwrap()
}

// Literal independent fixture: opening 1000 - buy 200 - fee 1 + gross 10
// - source withholding 1.25 = 807.75. No production calculator supplies expectations.
#[test]
fn explicit_gross_and_withholding_source_legs_post_once_as_one_dividend() {
 std::thread::Builder::new().name("explicit-source-dividend-legs".into()).stack_size(8*1024*1024).spawn(|| {
  let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"ISOLATED SYNTHETIC ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  let now=1_791_504_000_000;let from=1_788_220_800_000;let buy=1_788_350_400_000;let ex=1_788_566_400_000;let paid:i64=1_789_041_600_000;let through=1_790_812_740_000;
  let opening=ledger.preview(Input::Account{label:"Synthetic dividend source legs".into(),opening:d("1000"),opening_ms:from,evidence:"SYNTHETIC ONLY".into()},now).unwrap();let account=ledger.confirm(&opening.token,now+1).unwrap().result.account.id;
  let security=ledger.define_security("SYN_DIV","XNAS","USD","Synthetic dividend company","SYNTHETIC ONLY",InstrumentKind::Stock,"UTC",from,now+2).unwrap();
  let trade=ledger.preview_mapped(Input::Trade{account:account.clone(),side:TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:buy,settlement_ms:buy,evidence:"SYNTHETIC original position".into()},now+3,None,Some(security.listing.clone())).unwrap();ledger.confirm(&trade.token,now+4).unwrap();
  let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="807.75"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="GROSS_LEG_1" type="Dividends" currency="USD" amount="10" dateTime="20260910;120000" conid="100700" symbol="SYN_DIV" description="SYNTHETIC independently supplied gross dividend"/><CashTransaction accountId="U_SYN_DIV" transactionID="WITHHOLDING_LEG_1" type="Withholding Tax" currency="USD" amount="-1.25" dateTime="20260910;120000" conid="100700" symbol="SYN_DIV" description="SYNTHETIC tax leg; association requires human review"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  let request=broker_months::Request{id:"2".repeat(32),account:"U_SYN_DIV".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:now+5};ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456789").unwrap();let meta=ledger.broker_month_archive(&request.id,raw,now+6).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();
  let gross=parsed.source.dividends.iter().find(|r|r.external_id.as_deref()==Some("GROSS_LEG_1")).unwrap();let tax=parsed.source.cash_flows.iter().find(|r|r.external_id.as_deref()==Some("WITHHOLDING_LEG_1")).unwrap();assert_eq!(gross.money.amount,d("10"));assert_eq!(tax.money.amount,d("-1.25"));
  let mut observation=action_fixture::observation(1,CorporateActionKind::CashDividend,ex);observation.terms.ratio_numerator=None;observation.terms.ratio_denominator=None;observation.terms.cash_per_unit=Some(d("5"));
  let original=serde_json::to_vec(&serde_json::json!({"events":[{"event_key":"SYN_DIV_ENTITLEMENT_1","kind":observation.kind,"state":observation.state,"terms":observation.terms,"effective_ms":ex,"order":1,"date_basis":"ex_entitlement","payment_ms":paid,"cash_currency":"USD"}]})).unwrap();
  let archived=ledger.prepare_corporate_source(source::Input{listing:security.listing.clone(),source:"SYNTHETIC independently supplied exact ex-date/gross/tax/net terms".into(),source_namespace:"explicit-source-dividend-legs".into(),version:"1".into(),from_ms:from,to_ms:through,coverage:source::Coverage::Complete,raw:original,reason:"Human archive, no guessed source values".into()},now+10).unwrap();let archived=ledger.finish_corporate_source(&archived,true,now+11).unwrap().unwrap();
  let application=ledger.prepare_corporate_application(application::Draft{spin_off:None,source_id:archived.body.context.id,event_key:"SYN_DIV_ENTITLEMENT_1".into(),account:account.clone(),flat_at_ms:from,history_through_ms:through,history_evidence:"Explicit complete synthetic position history".into(),withholding_tax:Some(d("1.25")),reason:"Human reviewed exact security entitlement".into()},now+12).unwrap();let application=ledger.finish_corporate_application(&application.token,true,now+13).unwrap().unwrap();
  let mapping=Mapping{account:account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:Some(security),evidence:"Human explicitly binds GROSS_LEG_1 and WITHHOLDING_LEG_1 to this original entitlement; same account/currency/security reviewed".into()};
  let value=serde_json::json!({"raw_id":meta.id,"stable_id":gross.stable_id,"mapping":mapping,"application_id":application.record.id,"cash_root":"","business_ms":through,"ex_entitlement_ms":ex,"gross":"10","tax":"1.25","net":"8.75","financial_values_reviewed":true,"cash_mode":"first_source_cash","cash_legs":[{"stable_id":gross.stable_id,"role":"gross_dividend"},{"stable_id":tax.stable_id,"role":"withholding_tax"}]});
  let draft=serde_json::from_value::<bridge::Draft>(value.clone()).expect("public source dividend input must accept explicitly reviewed stable-ID cash legs");
  let before=ledger.read(&account,now+20).unwrap();assert_eq!(before.view.cash.to_string(),"799");assert_eq!(before.cash_events.len(),0);
  let mut invalid=Vec::new();
  let mut wrong=draft.clone();wrong.cash_legs[1].role=bridge::CashLegRole::GrossDividend;invalid.push(wrong);
  let mut wrong=draft.clone();wrong.cash_legs[1].stable_id=gross.stable_id.clone();invalid.push(wrong);
  let mut wrong=draft.clone();wrong.cash_legs[0].stable_id=tax.stable_id.clone();invalid.push(wrong);
  let mut wrong=draft.clone();wrong.mapping.account="e".repeat(32);invalid.push(wrong);
  let mut wrong=draft.clone();wrong.raw_id="e".repeat(32);invalid.push(wrong);
  let mut wrong=draft.clone();wrong.gross=d("9");invalid.push(wrong);
  let mut wrong=draft.clone();wrong.net=d("9");invalid.push(wrong);
  let mut wrong=draft.clone();wrong.business_ms=paid-1;invalid.push(wrong);
  let mut wrong=draft.clone();wrong.ex_entitlement_ms=ex+1;invalid.push(wrong);
  let mut wrong=draft.clone();wrong.financial_values_reviewed=false;invalid.push(wrong);
  for wrong in invalid {assert!(ledger.prepare_broker_dividend(wrong,now+20).is_err());assert_eq!(ledger.read(&account,now+20).unwrap().cash_events,before.cash_events);}
  let preview=ledger.prepare_broker_dividend(draft.clone(),now+21).expect("gross/tax source legs must be reviewed together, not invented net cash");assert_eq!(ledger.read(&account,now+22).unwrap().cash_events,before.cash_events);
  ledger.cancel_broker_dividend(&preview.token).unwrap();assert_eq!(ledger.read(&account,now+23).unwrap().cash_events,before.cash_events);
  drop(ledger);
  let mut fault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
  let bindings_before=bindings_snapshot(fault.database());
  // Fail after both cash legs, the corporate receipt binding and first source alias
  // have been inserted. Only the isolated fixture database receives this trigger.
  fault.database().write(|tx|tx.execute_batch(&format!("CREATE TRIGGER isolated_dividend_leg_failure AFTER INSERT ON cash_source_bindings WHEN NEW.natural_key='ibkr-flex:{}' BEGIN SELECT RAISE(ABORT,'isolated second source alias failure'); END;",tax.stable_id))).unwrap();
  drop(fault);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();let preview=ledger.prepare_broker_dividend(draft.clone(),now+24).unwrap();
  assert!(ledger.finish_broker_dividend(&preview.token,true,now+25).unwrap_err().contains("isolated second source alias failure"));
  assert_eq!(ledger.read(&account,now+25).unwrap().cash_events,before.cash_events);
  assert!(!ledger.dividend_receipt_view(&account,through,now+25).unwrap().choices[0].entitlement.cash_booked);
  assert_eq!(ledger.read_broker_dividend(&preview.token).unwrap(),None);
  drop(ledger);let mut fault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();assert_eq!(bindings_snapshot(fault.database()),bindings_before);
  fault.database().write(|tx|tx.execute_batch("DROP TRIGGER isolated_dividend_leg_failure;")).unwrap();drop(fault);
  let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();let preview=ledger.prepare_broker_dividend(draft.clone(),now+26).unwrap();
  let receipt=ledger.finish_broker_dividend(&preview.token,true,now+26).unwrap().unwrap();
  assert_eq!(ledger.finish_broker_dividend(&preview.token,true,now+26).unwrap(),Some(receipt.clone()));
  let after=ledger.read(&account,now+27).unwrap();assert_eq!(after.view.cash.to_string(),"807.75");assert_eq!(after.cash_events.len(),2);
  let mut amounts=after.cash_events.iter().map(|e|e.event.action.fact().unwrap().amount.to_string()).collect::<Vec<_>>();amounts.sort();assert_eq!(amounts,vec!["-1.25","10"]);
  assert!(ledger.prepare_broker_dividend(draft,now+28).is_err());assert_eq!(ledger.read(&account,now+29).unwrap().cash_events,after.cash_events);
  assert!(ledger.dividend_receipt_view(&account,through,now+30).unwrap().choices[0].entitlement.cash_booked);
  use nanfeng_storage::{portfolio_returns::scoped as returns,financial_summary as summary};
  let scope=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"Synthetic explicit legs scope".into(),cash_accounts:vec![account.clone()],groups:vec![],reason:"Human reviewed original portfolio boundary".into()},now+32).unwrap();let scope=ledger.finish_fund_portfolio_scope(&scope,true,now+33).unwrap().unwrap();
  let query=returns::Query{summary:summary::Query{currency:"USD".into(),at_ms:through,known_ms:now+34,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(summary::FundScopeQuery{id:scope.id,nav_max_age_ms:86400000})},from_ms:from+1};
  let flows=ledger.portfolio_return_sources(&query).unwrap();let mut choices=Vec::new();
  for (amount,category) in [("10",returns::IncomeExpense::Dividend),("-1.25",returns::IncomeExpense::Tax)]{
   let flow=flows.flows.iter().find(|f|f.amount==d(amount)&&f.proof.as_deref()==Some(receipt.token.as_str())).unwrap();assert_eq!(flow.fixed_external,Some(false));
   let recorded:nanfeng_core::events::RecordedEvent=serde_json::from_str(&flow.source).unwrap();assert!(bridge::matches_cash_record(&recorded,&p.user_id,&account,"USD",d(amount),paid,&receipt.token));
   for (owner,scope_account,currency,value,at,proof) in [
    ("e".repeat(32),account.clone(),"USD",d(amount),paid,receipt.token.clone()),
    (p.user_id.clone(),"e".repeat(32),"USD",d(amount),paid,receipt.token.clone()),
    (p.user_id.clone(),account.clone(),"EUR",d(amount),paid,receipt.token.clone()),
    (p.user_id.clone(),account.clone(),"USD",d("9"),paid,receipt.token.clone()),
    (p.user_id.clone(),account.clone(),"USD",d(amount),paid+1,receipt.token.clone()),
    (p.user_id.clone(),account.clone(),"USD",d(amount),paid,"e".repeat(64))] {
    assert!(!bridge::matches_cash_record(&recorded,&owner,&scope_account,currency,value,at,&proof));
   }
   let mut wrong_records=Vec::new();
   let mut wrong=recorded.clone();wrong.root="e".repeat(32);wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.event.id="e".repeat(32);wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.recorded_ms+=1;wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.root_key="arbitrary tax reference".into();wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.event.evidence.source="manual-tax".into();wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.event.evidence.natural_key="arbitrary source reference".into();wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.event.evidence.version="v1".into();wrong_records.push(wrong);
   let mut wrong=recorded.clone();wrong.revision=2;wrong_records.push(wrong);
   for wrong in wrong_records {assert!(!bridge::matches_cash_record(&wrong,&p.user_id,&account,"USD",d(amount),paid,&receipt.token));}
   choices.push(returns::Choice{id:flow.id.clone(),kind:returns::Kind::Within{category,source_ref:receipt.token.clone(),not_transfer_confirmed:true},reason:"Human reviewed explicit synthetic dividend or withholding leg, not external capital".into()});
  }
  let missing=ledger.prepare_portfolio_return(returns::Draft{query,choices,points:vec![],reviewed:true,approximate_requested:false,reason:"Synthetic exact source legs with no guessed quote".into()},now+35).unwrap();assert!(missing.report.result.money_pnl.is_none());assert!(!missing.report.result.issues.iter().any(|s|s.contains("income_expense_source_unconfirmed")||s.contains("flow_boundary")));
  let frozen=ledger.finish_portfolio_return(&missing,true,now+36).unwrap().unwrap();
  use nanfeng_core::market_intake::{SourceContract,DataKind,Permission,Coverage};
  let listing=receipt.draft.mapping.security.as_ref().unwrap().listing.clone();let quote_ms=through-1000;
  let source=SourceContract{name:"EXPLICIT SYNTHETIC endpoint quote".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:from,to_ms:through,delay_ms:Some(0)};
  ledger.archive_market_file(&listing,0,"2026-09-30".into(),source.clone(),format!("{{\"kind\":\"quote\",\"effective_ms\":{quote_ms},\"price\":\"100\",\"status\":\"derived_estimate\",\"interval\":\"tick\"}}").into_bytes(),now+40).unwrap();
  let mut session_source=source;session_source.kind=DataKind::Session;session_source.coverage=Coverage::Complete;ledger.archive_market_file(&listing,0,"2026-09-30".into(),session_source,format!("{{\"kind\":\"session\",\"effective_ms\":{quote_ms},\"status\":\"trading\"}}").into_bytes(),now+41).unwrap();
  let mut complete_draft=frozen.report.draft.clone();complete_draft.query.summary.known_ms=now+42;let quote_sources=ledger.portfolio_return_sources(&complete_draft.query).unwrap();let market=quote_sources.closing.rows[0].markets[0].clone();
  drop(ledger);let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()),keys.clone()).unwrap();
  nanfeng_storage::market_intake::confirm_snapshot(vault.database(),&nanfeng_core::market_intake::ConfirmMarket{id:action_fixture::id(29001),query:market.query,expected_fingerprint:market.input_fingerprint,confirmed_by:p.user_id.clone(),confirmed_ms:now+43,quote_action_basis:nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions,reason:"Human reviewed synthetic unchanged endpoint quote".into()},&nanfeng_core::market_intake::MarketActor::Human{user_id:p.user_id.clone()}).unwrap();drop(vault);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
  complete_draft.query.summary.known_ms=now+44;let complete=ledger.prepare_portfolio_return(complete_draft,now+45).unwrap();assert_eq!(complete.report.result.external_total,Some(d("0")));assert_eq!(complete.report.result.money_pnl,Some(d("7.75")));assert!(complete.report.result.issues.is_empty(),"{:?}",complete.report.result.issues);
  // Public account-analysis projection must use both real Journal legs exactly once.
  let analysis_source=complete.report.sources.closing.clone();
  let analysis=ledger.ledger_security_account_analysis(&analysis_source,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
  assert_eq!(analysis.rows.len(),1);let row=&analysis.rows[0];
  assert_eq!(row.profit,Some(d("7.75")),"net includes trade fee, actual gross dividend and separate withholding once: {:?}",row.issues);
  assert_eq!(row.dividends,Some(d("10")));assert_eq!(row.taxes,Some(d("1.25")));assert_eq!(row.fees,Some(d("1")));
  assert_eq!(analysis.cash.len(),2);assert!(analysis.cash.iter().all(|r|r.catalog.is_some()&&r.instrument.is_some()));
  assert_eq!(serde_json::to_value(ledger.reporting_summary(&analysis_source.query).unwrap()).unwrap(),serde_json::to_value(&analysis_source).unwrap());
  let complete=ledger.finish_portfolio_return(&complete,true,now+46).unwrap().unwrap();let contribution=ledger.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap();assert!(contribution.issue.is_none(),"{:?}",contribution.issue);assert_eq!(contribution.dividend,Some(d("10")));assert_eq!(contribution.tax,Some(d("-1.25")));assert_eq!(contribution.fee,Some(d("-1")));assert_eq!(contribution.total,Some(d("7.75")));
  drop(ledger);let mut reopened=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(reopened.read_broker_dividend(&receipt.token).unwrap(),Some(receipt.clone()));assert_eq!(reopened.read(&account,now+48).unwrap().cash_events,after.cash_events);assert_eq!(reopened.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap(),contribution);
  let backups=root.path().join("backups");std::fs::create_dir(&backups).unwrap();let backup=reopened.backup_finance(&backups).unwrap();let material=reopened.reveal_recovery(&backup.id).unwrap();let bytes=std::fs::read(&backup.package_path).unwrap();
  let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&root.path().join("readonly-recovery"),&grant,&bytes,&material,now+50).unwrap();
  let (mut readonly,_)=pending.confirm(&preview.token,&grant,Arc::new(TestKeys::default()),now+51).unwrap();
  assert_eq!(readonly.read_broker_dividend(&receipt.token).unwrap(),Some(receipt.clone()));assert_eq!(readonly.read(&account,now+52).unwrap().cash_events,after.cash_events);assert_eq!(readonly.portfolio_return_contribution(&complete.id).unwrap().security_attribution.unwrap(),contribution);
  let attempted=readonly.prepare_broker_dividend(serde_json::from_value(value).unwrap(),now+53).unwrap_err();assert_eq!(attempted,"恢复工作区只读，禁止财务写入与预览创建");assert_eq!(readonly.read(&account,now+54).unwrap().cash_events,after.cash_events);
  // Separate, explicitly security-mapped fee from a later archived source.
  let fee_raw=std::str::from_utf8(raw).unwrap().replace("</CashTransactions>",r#"<CashTransaction accountId="U_SYN_DIV" transactionID="FEE_LEG_1" type="Other Fees" currency="USD" amount="-2" dateTime="20260911;120000" conid="100700" symbol="SYN_DIV" description="Synthetic explicit security fee"/></CashTransactions>"#);
  let mut fee_request=request.clone();fee_request.id="4".repeat(32);fee_request.requested_ms=now+60;
  reopened.broker_month_prepare(fee_request.clone()).unwrap();reopened.broker_month_start_send(&fee_request.id).unwrap();reopened.broker_month_save_reference(&fee_request.id,"123456789").unwrap();let fee_meta=reopened.broker_month_archive(&fee_request.id,fee_raw.as_bytes(),now+61).unwrap();let fee_parsed=reopened.broker_month_rebuild_parsed(&fee_meta.id).unwrap();
  let fee_record=fee_parsed.source.fees.iter().find(|f|f.external_id.as_deref()==Some("FEE_LEG_1")).unwrap();
  let fee_preview=reopened.broker_economic_preview(&fee_meta.id,nanfeng_storage::broker_economic_events::Kind::Fee,&fee_record.stable_id,receipt.draft.mapping.clone(),now+62).unwrap();reopened.broker_economic_confirm(&fee_preview.token,true,now+63).unwrap();
  // Original frozen source cannot absorb the new fee. New source includes it once.
  assert_eq!(reopened.ledger_security_account_analysis(&analysis_source,&[account.clone()],"2026-09-02","2026-09-30").unwrap().rows[0].profit,Some(d("7.75")));
  let mut with_fee=analysis_source.query.clone();with_fee.known_ms=now+64;let with_fee=reopened.reporting_summary(&with_fee).unwrap();let fee_analysis=reopened.ledger_security_account_analysis(&with_fee,&[account.clone()],"2026-09-02","2026-09-30").unwrap();
  assert_eq!(fee_analysis.rows[0].profit,Some(d("5.75")),"{:?}",fee_analysis.rows[0].issues);assert_eq!(fee_analysis.rows[0].fees,Some(d("3")));assert_eq!(fee_analysis.cash.len(),3);
  let no_opening=reopened.ledger_security_account_analysis(&with_fee,&[account.clone()],"2026-09-01","2026-09-30").unwrap();assert!(no_opening.rows[0].profit.is_none(),"earlier than declared flat history must stay unknown");
 }).unwrap().join().unwrap();
}
