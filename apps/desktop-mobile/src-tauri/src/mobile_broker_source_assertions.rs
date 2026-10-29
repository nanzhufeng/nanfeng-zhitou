use super::*;
fn send(runtime:&mut Runtime<Keys>,access:&str,operation:crate::ledger::Request,service:&mut Service)->crate::identity_protocol::Response {
   runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.into(),operation:Box::new(operation)},service).unwrap()
  }
  fn reopen(runtime:&mut Runtime<Keys>,service:&mut Service)->String {
   let reply=runtime.dispatch(Request::Offline{key:profile().key()},service).unwrap();assert!(reply.error.is_none());reply.access_id
  }
pub(super) fn mobile_broker_dividend_native_contract(){
 std::thread::Builder::new().name("mobile-broker-dividend".into()).stack_size(8*1024*1024).spawn(||{
  let draft=nanfeng_storage::broker_dividend_receipts::Draft{raw_id:"a".repeat(32),stable_id:"b".repeat(64),mapping:nanfeng_storage::broker_economic_events::Mapping{account:"c".repeat(32),offset_minutes:0,boundary:nanfeng_core::cash_analysis::FlowKind::Internal,security:None,evidence:"Explicitly synthetic Native authorization boundary".into()},application_id:"d".repeat(32),cash_root:"e".repeat(32),business_ms:1,ex_entitlement_ms:1,gross:"10".parse().unwrap(),tax:"1.25".parse().unwrap(),net:"8.75".parse().unwrap(),financial_values_reviewed:false,cash_mode:None,cash_legs:vec![]};
  let operation=serde_json::from_value::<crate::ledger::Request>(json!({"action":"broker_dividend_prepare","source":"stale-source","draft":draft}));
  assert!(operation.is_ok(),"Native public request must accept source-bound broker dividend prepare: {:?}",operation.err());
  let root=tempfile::tempdir().unwrap();let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();let mut service=Service{mismatch:false,offline:false};let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let result=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access,operation:Box::new(operation.unwrap())},&mut service).unwrap();assert_eq!(result.error.as_deref(),Some("BROKER_MONTH_SOURCE_MISMATCH"));assert!(result.finance.is_none());
 }).unwrap().join().unwrap();
}
pub(super) fn mobile_finance_month_trade_archive_requires_current_source_and_human_interpretation() {
 std::thread::Builder::new().name("mobile-finance-month-source".into()).stack_size(8*1024*1024).spawn(|| {
  use crate::ledger::Request as F;
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");
  let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
  let mut access=runtime.dispatch(login(),&mut service).unwrap().access_id;let key=profile().key();
  let opening=send(&mut runtime,&access,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{label:"SYNTHETIC M3 Native source only".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"Isolated fixture; not real finance".into()},currency:Some("USD".into()),listing:None},&mut service);
  let account=send(&mut runtime,&access,F::Confirm{token:opening.finance.unwrap().preview.unwrap().token},&mut service).finance.unwrap().snapshot.unwrap().account;
  let reference=BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1};let platform=Platform::default();
  runtime.broker_credentials(&key,&access,Command::Set{reference:reference.clone(),secret:SecretInput::new(Zeroizing::new("SYNTHETIC_NATIVE_SOURCE_NOT_REAL".into())),confirmed:true},&platform,&mut service).unwrap();
  let request=months::Request{id:"e".repeat(32),account:"U_SYN_M3".into(),period:"2026-09".into(),query_id:"900001".into(),credential:reference,requested_ms:1};
  let source=runtime.broker_month_view(&key,&access).unwrap().source;
  let lease=runtime.broker_month_begin_bound(&key,&access,request,&source,true).unwrap();
  runtime.broker_month_callback(&lease,Operation::Start).unwrap();runtime.broker_month_callback(&lease,Operation::Reference("123456789")).unwrap();
  let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades><Trade accountId="U_SYN_M3" tradeID="NATIVE_M3_T1" levelOfDetail="EXECUTION" assetCategory="STK" conid="101" symbol="SYNM3" exchange="NASDAQ" currency="USD" buySell="BUY" quantity="2" tradePrice="100.123456789" ibCommission="-1" ibCommissionCurrency="USD" taxes="0" dateTime="20260915;143000" settleDateTarget="20260917"/></Trades><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  // Literal fields mirror the original Storage contract's eight nonempty objects.
  // Only identity/credential and transport boundaries are synthetic; parsed writes
  // and current-date financial reads below use the actual Runtime and Ledger.
  let raw_bytes=String::from_utf8(raw.to_vec()).unwrap()
   .replace("<AccountInformation/>",r#"<AccountInformation accountId="U_SYN_M3" currency="USD"/>"#)
   .replace("<ChangeInNAV/>",r#"<ChangeInNAV accountId="U_SYN_M3" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="1099.876543219"/>"#)
   .replace("<OpenPositions/>",r#"<OpenPositions><OpenPosition accountId="U_SYN_M3" conid="101" symbol="SYNM3" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="2" multiplier="1" costBasisMoney="201.246913578" markPrice="123.456789" positionValue="246.913578" fifoPnlUnrealized="45.666664422"/></OpenPositions>"#)
   .replace("<CashTransactions/>",r#"<CashTransactions><CashTransaction accountId="U_SYN_M3" transactionID="DEP1" type="Deposits/Withdrawals" currency="EUR" amount="100.123456789" dateTime="20260902;120000" description="synthetic non-USD deposit"/><CashTransaction accountId="U_SYN_M3" transactionID="DIV1" type="Dividends" currency="USD" amount="-1.25" dateTime="20260902;120000" description="synthetic dividend correction" conid="101" symbol="SYNM3"/><CashTransaction accountId="U_SYN_M3" transactionID="FEE1" type="Other Fees" currency="USD" amount="0.25" dateTime="20260902;120000" description="synthetic fee refund"/><CashTransaction accountId="U_SYN_M3" transactionID="INT1" type="Broker Interest Paid" currency="USD" amount="-0.5" dateTime="20260902;120000" description="synthetic interest"/></CashTransactions>"#)
   .replace("</FlexStatement>",r#"<CorporateActions><CorporateAction accountId="U_SYN_M3" transactionID="CA1" conid="101" symbol="SYNM3" assetCategory="STK" currency="USD" type="FS" reportDate="20260930" dateTime="20260929;120000" description="synthetic split" quantity="0.5"/></CorporateActions></FlexStatement>"#).into_bytes();
  let raw_bytes=if std::env::args().any(|a|a=="--mixed-position-month"||a=="--mixed-trade-month") {
   String::from_utf8(raw_bytes).unwrap().replace("</OpenPositions>",r#"<OpenPosition accountId="U_SYN_M3" conid="202" symbol="SYN_UNSUPPORTED" assetCategory="SYNOTHER" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="3" multiplier="1" markPrice="5" positionValue="15"/></OpenPositions>"#).into_bytes()
  }else{raw_bytes};
  let raw_bytes=if std::env::args().any(|a|a=="--mixed-trade-month") {
   String::from_utf8(raw_bytes).unwrap().replace("</Trades>",r#"<Trade accountId="U_SYN_M3" tradeID="NATIVE_M3_UNKNOWN" levelOfDetail="EXECUTION" assetCategory="SYNOTHER" conid="202" symbol="SYN_UNSUPPORTED" exchange="SYN" currency="USD" buySell="SELL" quantity="-3" tradePrice="5" ibCommission="-0.25" ibCommissionCurrency="USD" taxes="0" dateTime="20260916;143000" settleDateTarget="20260918"/></Trades>"#).into_bytes()
  }else{raw_bytes};
  let raw=raw_bytes.as_slice();
  runtime.broker_month_callback(&lease,Operation::Archive(raw)).unwrap();
  let archived=runtime.broker_month_view(&key,&access).unwrap();assert_eq!(archived.raw.len(),1);let raw_id=archived.raw[0].id.clone();let original_metadata=serde_json::to_value(&archived.raw).unwrap();
  let read_parsed=|stamp:String|F::BrokerMonthParsedRead{raw_id:raw_id.clone(),source:stamp};
  let rebuild_parsed=|stamp:String,confirmed|F::BrokerMonthParsedRebuild{raw_id:raw_id.clone(),source:stamp,confirmed};
  let snapshot_before=send(&mut runtime,&access,F::Read{account:account.id.clone()},&mut service).finance.unwrap().snapshot.unwrap();
  assert!(snapshot_before.as_of_ms>=1_790_812_800_000,"actual Runtime read must be after 2026-09, at or after 2026-10-01 UTC");
  assert_eq!(snapshot_before.view.cash.to_string(),"1000");assert!(snapshot_before.trades.is_empty());assert!(snapshot_before.cash_events.is_empty());
  let absent=send(&mut runtime,&access,read_parsed(source.clone()),&mut service);assert!(absent.error.is_none());assert!(absent.finance.unwrap().broker_month_parsed.is_none(),"reading absent parsed data never rebuilds it");
  assert_eq!(serde_json::to_value(runtime.broker_month_view(&key,&access).unwrap().raw).unwrap(),original_metadata);
  let denied=send(&mut runtime,&access,rebuild_parsed(source.clone(),false),&mut service);assert_eq!(denied.error.as_deref(),Some("BROKER_MONTH_HUMAN_INTERPRETATION_REQUIRED"));assert!(denied.finance.is_none());
  access=reopen(&mut runtime,&mut service);
  let stale=send(&mut runtime,&access,read_parsed(source.clone()),&mut service);assert_eq!(stale.error.as_deref(),Some("BROKER_MONTH_SOURCE_MISMATCH"));assert!(stale.finance.is_none());
  access=reopen(&mut runtime,&mut service);let parsed_source=runtime.broker_month_view(&key,&access).unwrap().source;
  let absent=send(&mut runtime,&access,read_parsed(parsed_source.clone()),&mut service);assert!(absent.error.is_none());assert!(absent.finance.unwrap().broker_month_parsed.is_none(),"rejected rebuild did not write parsed data");
  let rebuilt=send(&mut runtime,&access,rebuild_parsed(parsed_source.clone(),true),&mut service);assert!(rebuilt.error.is_none(),"supported monthly evidence must remain reviewable: {:?}",rebuilt.error);let parsed=rebuilt.finance.unwrap().broker_month_parsed.unwrap();
  assert_eq!([parsed.source.trades.len(),parsed.source.positions.len(),parsed.source.cash_flows.len(),parsed.source.dividends.len(),parsed.source.fees.len(),parsed.source.interest.len(),parsed.source.corporate_actions.len(),parsed.source.nav_snapshots.len()],[1;8]);
  if std::env::args().any(|a|a=="--mixed-trade-month"){
   assert_eq!(parsed.source.unsupported_trades.len(),1);let unknown=&parsed.source.unsupported_trades[0];
   assert_eq!(unknown.asset_category,"SYNOTHER");assert_eq!(unknown.trade_id,"NATIVE_M3_UNKNOWN");assert_eq!(unknown.account,"U_SYN_M3");
   assert_eq!(unknown.raw_fields["quantity"],"-3");assert_eq!(unknown.raw_fields["tradePrice"],"5");assert_eq!(unknown.raw_fields["ibCommission"],"-0.25");
   assert_eq!(unknown.raw_fields["dateTime"],"20260916;143000");assert_eq!(unknown.raw_fields["settleDateTarget"],"20260918");assert_ne!(unknown.stable_id,parsed.source.trades[0].stable_id);
   let fixture=String::from_utf8(raw.to_vec()).unwrap();
   for (from,to) in [("tradeID=\"NATIVE_M3_UNKNOWN\"","tradeID=\"NATIVE_M3_T1\""),("accountId=\"U_SYN_M3\" tradeID=\"NATIVE_M3_UNKNOWN\"","accountId=\"FOREIGN\" tradeID=\"NATIVE_M3_UNKNOWN\""),("quantity=\"-3\"","quantity=\"3\""),("tradePrice=\"5\"","tradePrice=\"INVALID\""),("currency=\"USD\" buySell=\"SELL\"","currency=\"BAD!\" buySell=\"SELL\""),("20260916;143000","20261016;143000"),("assetCategory=\"SYNOTHER\" conid=\"202\"","assetCategory=\"BAD CATEGORY\" conid=\"202\""),("tradeID=\"NATIVE_M3_UNKNOWN\"","tradeID=\"NATIVE_M3_UNKNOWN\" tradeID=\"DUP\""),("taxes=\"0\" dateTime=\"20260916","taxes=\"INVALID\" dateTime=\"20260916")]{
    assert!(nanfeng_core::broker_flex_statement::preview_statement(fixture.replace(from,to).as_bytes(),"2026-09","U_SYN_M3").is_err(),"partial trades must retain invalid/duplicate protection: {from}");
   }
   assert!(nanfeng_core::broker_flex_statement::preview_statement(&vec![b' ';2*1024*1024+1],"2026-09","U_SYN_M3").is_err());
   assert!(nanfeng_core::broker_flex_normalize::preview_trades(raw,"2026-09","U_SYN_M3").is_err(),"legacy stock source remains strict");
  }
  if std::env::args().any(|a|a=="--mixed-position-month"){
   assert_eq!(parsed.source.unsupported_positions.len(),1);let unknown=&parsed.source.unsupported_positions[0];
   assert_eq!(unknown.asset_category,"SYNOTHER");assert_eq!(unknown.conid,"202");assert_eq!(unknown.position_value.to_string(),"15");
   assert!(!parsed.source.complete_numeric_schema_verified);
   let mut fixture=String::from_utf8(raw.to_vec()).unwrap();
   for (from,to) in [("conid=\"202\"","conid=\"101\""),("accountId=\"U_SYN_M3\" conid=\"202\"","accountId=\"FOREIGN\" conid=\"202\""),("side=\"Long\" position=\"3\"","side=\"Long\" position=\"-3\""),("positionValue=\"15\"","positionValue=\"INVALID\"")]{
    let invalid=fixture.replace(from,to);assert!(nanfeng_core::broker_flex_statement::preview_statement(invalid.as_bytes(),"2026-09","U_SYN_M3").is_err(),"partial must retain invalid/duplicate protection");
   }
   let row=r#"<OpenPosition accountId="U_SYN_M3" conid="202" symbol="SYN_UNSUPPORTED" assetCategory="SYNOTHER" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="3" multiplier="1" markPrice="5" positionValue="15"/>"#;
   let many=(202..10203).map(|id|row.replace("conid=\"202\"",&format!("conid=\"{id}\""))).collect::<String>();
   fixture=fixture.replace(row,&many);assert!(nanfeng_core::broker_flex_statement::preview_statement(fixture.as_bytes(),"2026-09","U_SYN_M3").is_err(),"unsupported rows remain bounded by original raw and total-row limits");
   assert!(nanfeng_core::broker_flex_positions::preview_positions(raw,"2026-09","U_SYN_M3").is_err(),"legacy strict profile stays strict");
  }
  assert_eq!(parsed.raw_id,raw_id);assert_eq!(parsed.raw_sha256,archived.raw[0].sha256);assert_eq!(parsed.source.raw_sha256,parsed.raw_sha256);
  assert_eq!(parsed.parser_version.split('|').next(),Some(parsed.source.parser_version.as_str()));assert_eq!(parsed.parser_version.split('|').count(),4);
  assert_eq!(parsed.source.trades[0].price.to_string(),"100.123456789");assert_eq!(parsed.source.positions[0].cost_basis_money.unwrap().to_string(),"201.246913578");assert_eq!(parsed.source.cash_flows[0].money.currency,"EUR");assert_eq!(parsed.source.cash_flows[0].money.amount.to_string(),"100.123456789");assert_eq!(parsed.source.dividends[0].money.amount.to_string(),"-1.25");assert_eq!(parsed.source.fees[0].money.amount.to_string(),"0.25");assert_eq!(parsed.source.interest[0].money.amount.to_string(),"-0.5");assert_eq!(parsed.source.corporate_actions[0].quantity.as_ref().unwrap().to_string(),"0.5");assert_eq!(parsed.source.nav_snapshots[0].ending.amount.to_string(),"1099.876543219");
  for operation in [read_parsed(parsed_source.clone()),rebuild_parsed(parsed_source,true)] {let reply=send(&mut runtime,&access,operation,&mut service);assert!(reply.error.is_none());assert_eq!(reply.finance.unwrap().broker_month_parsed,Some(parsed.clone()));}
  let snapshot_after=send(&mut runtime,&access,F::Read{account:account.id.clone()},&mut service).finance.unwrap().snapshot.unwrap();
  let financial_snapshot=|snapshot:&nanfeng_storage::ledger_workflow::Snapshot|{let mut value=serde_json::to_value(snapshot).unwrap();value.as_object_mut().unwrap().remove("as_of_ms");value};
  assert!(financial_snapshot(&snapshot_after)==financial_snapshot(&snapshot_before),"parsed rebuild must preserve every financial snapshot key and array; only outer query as_of_ms excluded");assert_eq!(snapshot_after.view.cash.to_string(),"1000");
  if let Ok(path)=std::env::var("NANFENG_M3_STANDARD_NATIVE_FIXTURE_OUT"){
   let path=std::path::PathBuf::from(path);assert_eq!(path.parent().unwrap().file_name().unwrap(),"service");assert!(!path.exists());
   let fixture=json!({"raw":archived.raw[0],"parsed":parsed,"financial_before":financial_snapshot(&snapshot_before),"financial_after":financial_snapshot(&snapshot_after),"isolated_synthetic_only":true});
   std::fs::write(path,serde_json::to_vec(&fixture).unwrap()).unwrap();
  }
  assert_eq!(serde_json::to_value(runtime.broker_month_view(&key,&access).unwrap().raw).unwrap(),original_metadata);
  if std::env::args().any(|a|a=="--mixed-trade-month"){
   let stamp=runtime.broker_month_view(&key,&access).unwrap().source;
   let denied=send(&mut runtime,&access,F::BrokerMonthTradeArchive{raw_id:raw_id.clone(),source:stamp,confirmed:true,policy:nanfeng_core::broker_flex_normalize::TradeTimePolicy{offset_minutes:-240,settlement_clock:"16:00:00".into(),negative_commission:true}},&mut service);
   assert!(denied.error.as_deref().is_some_and(|e|e.contains("UnsupportedSchema")),"partial read profile must not enter strict stock file projection: {:?}",denied.error);assert!(denied.finance.is_none());
   access=reopen(&mut runtime,&mut service);
   confirm_fee_and_gap(runtime,access,raw_id,account.id,base,keys,&mut service);
   return;
  }
  let operation=|source:String,confirmed|F::BrokerMonthTradeArchive{raw_id:raw_id.clone(),source,confirmed,policy:nanfeng_core::broker_flex_normalize::TradeTimePolicy{offset_minutes:-240,settlement_clock:"16:00:00".into(),negative_commission:true}};
  let initial_files=serde_json::to_value(send(&mut runtime,&access,F::FileSources{offset:0},&mut service).finance.unwrap().file_page).unwrap();
  let denied=send(&mut runtime,&access,operation(source.clone(),false),&mut service);assert_eq!(denied.error.as_deref(),Some("BROKER_MONTH_HUMAN_INTERPRETATION_REQUIRED"));assert!(denied.finance.is_none());
  access=reopen(&mut runtime,&mut service);
  assert_eq!(serde_json::to_value(send(&mut runtime,&access,F::FileSources{offset:0},&mut service).finance.unwrap().file_page).unwrap(),initial_files,"unconfirmed interpretation must not create a source file");
  let denied=send(&mut runtime,&access,operation(source.clone(),true),&mut service);assert_eq!(denied.error.as_deref(),Some("BROKER_MONTH_SOURCE_MISMATCH"));assert!(denied.finance.is_none(),"lock after a rejected request invalidates the old source stamp");
  access=reopen(&mut runtime,&mut service);let current_source=runtime.broker_month_view(&key,&access).unwrap().source;assert_ne!(current_source,source);
  assert_eq!(serde_json::to_value(runtime.broker_month_view(&key,&access).unwrap().raw).unwrap(),original_metadata);
  let prepared=send(&mut runtime,&access,operation(current_source.clone(),true),&mut service);assert!(prepared.error.is_none(),"{:?}",prepared.error);let file=prepared.finance.unwrap().file.unwrap();
  assert_eq!(file.raw_sha256,archived.raw[0].sha256);assert_eq!(file.document.version,"ibkr-flex-source-trades-v1");assert_eq!(file.document.rows.len(),1);
  let repeated=send(&mut runtime,&access,operation(current_source.clone(),true),&mut service);assert!(repeated.error.is_none());assert_eq!(repeated.finance.unwrap().file.unwrap().id,file.id);
  let snapshot=send(&mut runtime,&access,F::Read{account:account.id.clone()},&mut service).finance.unwrap().snapshot.unwrap();assert!(snapshot.trades.is_empty());assert_eq!(snapshot.view.cash.to_string(),"1000");
  let package=send(&mut runtime,&access,F::Backup,&mut service).finance.unwrap().backup.unwrap();let material=send(&mut runtime,&access,F::RevealRecovery{backup_id:package.id},&mut service).finance.unwrap().recovery_code.unwrap();
  let preview=send(&mut runtime,&access,F::RecoveryPrepare{raw:std::fs::read(package.package_path).unwrap(),recovery_code:material},&mut service).finance.unwrap().recovery_preview.unwrap();
  assert!(send(&mut runtime,&access,F::RecoveryConfirm{token:preview.token},&mut service).finance.unwrap().readonly);
  let denied=send(&mut runtime,&access,rebuild_parsed(current_source.clone(),true),&mut service);assert!(denied.error.as_deref().is_some_and(|error|error.starts_with("BROKER_MONTH_SOURCE_UNAVAILABLE:")));assert!(denied.finance.is_none(),"readonly recovery cannot rebuild parsed data");
  access=reopen(&mut runtime,&mut service);let original=send(&mut runtime,&access,F::RecoveryOpen{workspace:None},&mut service);assert!(original.error.is_none());assert!(!original.finance.unwrap().readonly);
  let returned_source=runtime.broker_month_view(&key,&access).unwrap().source;assert_ne!(returned_source,current_source);
  let returned=send(&mut runtime,&access,operation(returned_source,true),&mut service);assert!(returned.error.is_none());assert_eq!(returned.finance.unwrap().file.unwrap().id,file.id);
  let source=runtime.broker_month_view(&key,&access).unwrap().source;let reply=send(&mut runtime,&access,read_parsed(source),&mut service);assert!(reply.error.is_none());assert_eq!(reply.finance.unwrap().broker_month_parsed,Some(parsed.clone()));
  drop(runtime);let mut cold=Runtime::open(base.clone(),keys.clone()).unwrap();let cold_access=reopen(&mut cold,&mut service);let cold_source=cold.broker_month_view(&key,&cold_access).unwrap().source;
  let read=send(&mut cold,&cold_access,operation(cold_source.clone(),true),&mut service);assert!(read.error.is_none());assert_eq!(read.finance.unwrap().file.unwrap().id,file.id);
  let read=send(&mut cold,&cold_access,read_parsed(cold_source),&mut service);assert!(read.error.is_none());assert_eq!(read.finance.unwrap().broker_month_parsed,Some(parsed));assert_eq!(serde_json::to_value(cold.broker_month_view(&key,&cold_access).unwrap().raw).unwrap(),original_metadata);
  let snapshot=send(&mut cold,&cold_access,F::Read{account:account.id},&mut service).finance.unwrap().snapshot.unwrap();assert!(snapshot.trades.is_empty());assert_eq!(snapshot.view.cash.to_string(),"1000");
  confirm_fee_and_gap(cold,cold_access,raw_id,snapshot.account.id,base,keys,&mut service);
 }).unwrap().join().unwrap();
}

fn confirm_fee_and_gap(mut cold:Runtime<Keys>,cold_access:String,raw_id:String,account:String,base:std::path::PathBuf,keys:Arc<Keys>,service:&mut Service){
 use crate::ledger::Request as F;
 let key=profile().key();
 let snapshot=send(&mut cold,&cold_access,F::Read{account},service).finance.unwrap().snapshot.unwrap();
 assert_eq!(snapshot.view.cash.to_string(),"1000");assert!(snapshot.cash_events.is_empty());assert!(snapshot.trades.is_empty());
  let source=cold.broker_month_view(&key,&cold_access).unwrap().source;let current=send(&mut cold,&cold_access,F::BrokerMonthParsedRead{raw_id:raw_id.clone(),source:source.clone()},service).finance.unwrap().broker_month_parsed.unwrap();let fee=&current.source.fees[0];
  let mapping=nanfeng_storage::broker_economic_events::Mapping{account:snapshot.account.id.clone(),offset_minutes:-240,boundary:nanfeng_core::cash_analysis::FlowKind::Internal,security:None,evidence:"Human checked synthetic USD fee refund, original source and source-date offset; not capital contribution".into()};
  let preview=|source:String|F::BrokerEconomicPreview{raw_id:raw_id.clone(),source,kind:nanfeng_storage::broker_economic_events::Kind::Fee,stable_id:fee.stable_id.clone(),mapping:mapping.clone()};
  let reply=send(&mut cold,&cold_access,preview(source.clone()),service);assert!(reply.error.is_none(),"{:?}",reply.error);let pending=reply.finance.unwrap().broker_economic_preview.unwrap();assert_eq!(pending.projected_cash.to_string(),"1000.25");
  let cancelled=send(&mut cold,&cold_access,F::BrokerEconomicCancel{source:source.clone(),token:pending.token.clone()},service);assert!(cancelled.error.is_none());assert_eq!(cancelled.finance.unwrap().broker_economic_cancelled_token,Some(pending.token));
  let unchanged=send(&mut cold,&cold_access,F::Read{account:mapping.account.clone()},service).finance.unwrap().snapshot.unwrap();assert!(unchanged.cash_events.is_empty());assert_eq!(unchanged.view.cash.to_string(),"1000");
  let pending=send(&mut cold,&cold_access,preview(source.clone()),service).finance.unwrap().broker_economic_preview.unwrap();let token=pending.token.clone();let reply=send(&mut cold,&cold_access,F::BrokerEconomicConfirm{source:source.clone(),token:token.clone(),confirmed:true},service);assert!(reply.error.is_none(),"{:?}",reply.error);let receipt=reply.finance.unwrap().broker_economic_receipt.unwrap();assert_eq!(receipt.provenance.kind,nanfeng_storage::broker_economic_events::Kind::Fee);assert_eq!(receipt.provenance.record.money.amount.to_string(),"0.25");
  let repeated=send(&mut cold,&cold_access,F::BrokerEconomicConfirm{source:source.clone(),token:token.clone(),confirmed:true},service);assert!(repeated.error.is_none());assert_eq!(repeated.finance.unwrap().broker_economic_receipt,Some(receipt.clone()));
  let read=send(&mut cold,&cold_access,F::BrokerEconomicReceipt{source,event_id:token.clone()},service);assert!(read.error.is_none());assert_eq!(read.finance.unwrap().broker_economic_receipt,Some(receipt.clone()));let after=send(&mut cold,&cold_access,F::Read{account:mapping.account.clone()},service).finance.unwrap().snapshot.unwrap();assert_eq!(after.view.cash.to_string(),"1000.25");assert_eq!(after.cash_events.len(),1);assert!(after.trades.is_empty());
  drop(cold);let mut reopened=Runtime::open(base.clone(),keys.clone()).unwrap();let access=reopen(&mut reopened,service);let source=reopened.broker_month_view(&key,&access).unwrap().source;let read=send(&mut reopened,&access,F::BrokerEconomicReceipt{source,event_id:token},service);assert!(read.error.is_none());assert_eq!(read.finance.unwrap().broker_economic_receipt,Some(receipt.clone()));let snapshot=send(&mut reopened,&access,F::Read{account:mapping.account},service).finance.unwrap().snapshot.unwrap();assert_eq!(snapshot.view.cash.to_string(),"1000.25");assert_eq!(snapshot.cash_events.len(),1);assert!(snapshot.trades.is_empty());
  if let Ok(path)=std::env::var("NANFENG_M3_STANDARD_NATIVE_FIXTURE_OUT"){
   let mut fixture:Value=serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();fixture["explicit_fee_receipt"]=json!(receipt);fixture["fee_financial_after"]=json!(snapshot);
   std::fs::write(path,serde_json::to_vec(&fixture).unwrap()).unwrap();
  }
  if std::env::args().any(|a|a=="--mixed-position-month"||a=="--mixed-trade-month"){mixed_month_gap_readback(reopened,&access,&raw_id,&snapshot.account.id,&base,keys,service);}
}
fn mixed_month_gap_readback(mut runtime:Runtime<Keys>,access:&str,raw_id:&str,account:&str,base:&std::path::Path,keys:Arc<Keys>,service:&mut Service){
 use crate::ledger::Request as F;
 let send=|rt:&mut Runtime<Keys>,grant:&str,op:F,s:&mut Service|{
  let reply=rt.dispatch(Request::Finance{key:profile().key(),access_id:grant.into(),operation:Box::new(op)},s).unwrap();
  assert!(reply.error.is_none(),"mixed public Runtime: {:?}",reply.error);reply.finance.unwrap()
 };
 let source=runtime.broker_month_view(&profile().key(),access).unwrap().source;
 let parsed=send(&mut runtime,access,F::BrokerMonthParsedRead{raw_id:raw_id.into(),source:source.clone()},service).broker_month_parsed.unwrap();
 let coverage=send(&mut runtime,access,F::BrokerPositionCoverage{source:source.clone(),raw_id:raw_id.into(),scope:nanfeng_storage::broker_position_comparison::CoverageScope{account:account.into(),currency:"USD".into(),report_clock:"160000".into(),offset_minutes:0,quantity_basis:"settled".into(),mappings:vec![]}},service).broker_position_coverage.unwrap();
 assert_eq!(coverage.source_count,2);assert_eq!(coverage.other_currency_source_count,0);assert_eq!(coverage.status,"partial");assert!(!coverage.source_scope_complete);
 assert_eq!(coverage.rows.iter().filter(|r|r.status=="unsupported").count(),1);
 assert!(coverage.rows.iter().filter(|r|r.status=="unsupported").all(|r|r.quantity_status=="unknown"&&r.cost_status=="unknown"));
 let pending=send(&mut runtime,access,F::SummaryScopePrepare{draft:nanfeng_storage::fund_portfolio::Draft{label:"Synthetic mixed monthly selected cash scope".into(),cash_accounts:vec![account.into()],groups:vec![],reason:"Isolated selected local scope; unsupported source positions remain gaps".into()}},service).summary_scope_preview.unwrap();
 let scope=send(&mut runtime,access,F::SummaryScopeFinish{token:pending.id,publish:true,confirmed:true},service).summary_scope.unwrap();
 let mapping=nanfeng_storage::broker_nav_comparison::Mapping{source_account:"U_SYN_M3".into(),scope_id:scope.id,account_links:vec![nanfeng_storage::broker_nav_comparison::AccountLink{account:account.into(),source_account:"U_SYN_M3".into(),evidence:"Original confirmed synthetic fee/cash relation".into()}],starting_boundary:"period_open".into(),start_local:"20260901;000000".into(),end_local:"20260930;160000".into(),start_offset:0,end_offset:0,market_offset:0,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,market_max_age_ms:86400000,fx_max_age_ms:86400000,fund_nav_max_age_ms:86400000,position_links:vec![],full_scope_confirmed:true,evidence:"Human selected local scope; never certifies full source account".into()};
 let nav=send(&mut runtime,access,F::BrokerNavCompare{source:source.clone(),raw_id:raw_id.into(),stable_id:parsed.source.nav_snapshots[0].stable_id.clone(),command_id:"9".repeat(32),mapping,confirmed:true},service).broker_nav_comparison.unwrap();
 assert_eq!(nav.receipt.status,"unknown");assert!(nav.receipt.gaps.iter().any(|g|g=="unsupported_source_positions"));
 if !parsed.source.unsupported_trades.is_empty(){
  assert!(nav.receipt.gaps.iter().any(|g|g=="unsupported_source_trades"));assert!(coverage.reason.contains("暂不支持交易来源 1 行"));
  let snapshot=send(&mut runtime,access,F::Read{account:account.into()},service).snapshot.unwrap();assert_eq!(snapshot.view.cash.to_string(),"1000.25");assert!(snapshot.trades.is_empty());assert_eq!(snapshot.cash_events.len(),1);
 }
 drop(runtime);
 let mut cold=Runtime::open(base.to_path_buf(),keys).unwrap();let grant=cold.dispatch(Request::Offline{key:profile().key()},service).unwrap().access_id;
 let cold_source=cold.broker_month_view(&profile().key(),&grant).unwrap().source;
 let cold_parsed=send(&mut cold,&grant,F::BrokerMonthParsedRead{raw_id:raw_id.into(),source:cold_source.clone()},service).broker_month_parsed.unwrap();assert_eq!(cold_parsed,parsed);
 let cold_nav=send(&mut cold,&grant,F::BrokerNavReceipt{source:cold_source,raw_id:raw_id.into(),command_id:Some("9".repeat(32))},service).broker_nav_comparison.unwrap();
 assert_eq!(serde_json::to_value(&cold_nav.receipt).unwrap(),serde_json::to_value(&nav.receipt).unwrap());
 if let Ok(path)=std::env::var("NANFENG_M3_STANDARD_NATIVE_FIXTURE_OUT"){
  let mut fixture:Value=serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();fixture["mixed_coverage"]=json!(coverage);fixture["mixed_nav"]=json!(nav);fixture["cold_nav"]=json!(cold_nav);fixture["cold_parsed"]=json!(cold_parsed);
  std::fs::write(path,serde_json::to_vec(&fixture).unwrap()).unwrap();
 }
 println!("Mixed month public Runtime: supported source review, unsupported coverage/NAV Unknown, immutable source and cold receipts passed; synthetic only.");
}
