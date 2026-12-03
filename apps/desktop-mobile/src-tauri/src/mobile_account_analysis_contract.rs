#[path="mobile_account_analysis_public_weekly_fixture.rs"]mod public_weekly_fixture;
#[path="mobile_account_analysis_risk_fixture.rs"]mod risk_fixture;
#[path="mobile_account_principal_history_fixture.rs"]mod principal_history_fixture;
#[path="mobile_account_analysis_ordinary_session_fixture.rs"]mod ordinary_session_fixture;
#[path="mobile_account_analysis_collection_fixture.rs"]mod collection_fixture;
#[path="mobile_account_analysis_negative_iana_fixture.rs"]mod negative_iana_fixture;
#[path="mobile_account_analysis_channels_fixture.rs"]mod channels_fixture;
#[path="mobile_account_analysis_fx_channels_fixture.rs"]mod fx_channels_fixture;
#[path="mobile_account_analysis_session_fixture.rs"]mod session_fixture;
#[path="mobile_account_analysis_iana_fixture.rs"]mod iana_fixture;
#[path="mobile_account_analysis_net_lifecycle.rs"]mod net_lifecycle;
#[path="mobile_account_analysis_fund_series_fixture.rs"]mod fund_series_fixture;
#[path="mobile_account_analysis_security_fixture.rs"]mod security_fixture;
use super::*;
use crate::ledger::Request as F;
fn send(open:&mut public_source_fixture::Opened,operation:F)->Value{
 let action=format!("{:?}",std::mem::discriminant(&operation));
 let reply=open.runtime.dispatch(Request::Finance{key:profile().key(),access_id:open.access.clone(),operation:Box::new(operation)},&mut open.service).unwrap();
 assert!(reply.error.is_none(),"action {action}: {:?}",reply.error);serde_json::to_value(reply.finance.unwrap()).unwrap()
}
fn source_failure_leaves_other_account_reads_available() {
    let mut open = public_source_fixture::open();
    // The selected fund may have been disabled since its view was loaded.
    let rejected = open.runtime.dispatch(Request::Finance {
        key: profile().key(),
        access_id: open.access.clone(),
        operation: Box::new(F::FundAccountAnalysis {
            accounts: vec!["a".repeat(32)], histories: Default::default(),
            from_date: None, to_date: None, risk_reference: None, benchmark_histories: vec![],
        }),
    }, &mut open.service).unwrap();
    assert_eq!(rejected.error.as_deref(), Some("基金账户范围不一致"));
    assert_eq!(rejected.access_id, open.access, "a scoped analysis error closed the entire asset session");
    assert!(rejected.finance.is_none(), "a failed analysis cannot publish financial data");
    assert_eq!(send(&mut open, F::Accounts)["accounts"][0]["id"], open.account);
    assert!(send(&mut open, F::BrokerActivitySources)["broker_activity_sources"].is_object());
    assert!(send(&mut open, F::BrokerAssetSnapshotRead)["unlocked"].as_bool().unwrap());
    let stale_month = open.runtime.dispatch(Request::Finance {
        key: profile().key(),
        access_id: open.access.clone(),
        operation: Box::new(F::BrokerAccountAnalysis {
            raw_id: "b".repeat(64), source: "stale".into(),
            from_date: None, to_date: None, risk_reference: None, benchmark_histories: vec![],
        }),
    }, &mut open.service).unwrap();
    assert_eq!(stale_month.error.as_deref(), Some("BROKER_MONTH_SOURCE_MISMATCH"));
    assert_eq!(stale_month.access_id, open.access);
    assert!(stale_month.finance.is_none());
    assert_eq!(send(&mut open, F::Accounts)["accounts"][0]["id"], open.account);

    let denied = open.runtime.dispatch(Request::Finance {
        key: profile().key(),
        access_id: "invalid-grant".into(),
        operation: Box::new(F::BrokerAssetSnapshotRead),
    }, &mut open.service).unwrap();
    assert!(denied.error.is_some());
    assert!(denied.finance.is_none());
}

pub(super) fn run(){
 if std::env::var_os("NANFENG_ACCOUNT_SOURCE_FAILURE_ONLY").is_some(){source_failure_leaves_other_account_reads_available();return}
 if std::env::var_os("NANFENG_ACCOUNT_PUBLIC_WEEKLY_ONLY").is_some(){let out=public_weekly_fixture::run();std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&out).unwrap()).unwrap();return}
 if std::env::var_os("NANFENG_ACCOUNT_RISK_ONLY").is_some(){let out=risk_fixture::run();std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&out).unwrap()).unwrap();return}
 if std::env::var_os("NANFENG_CLASSIFICATION_RECEIPT_ONLY").is_some(){classification_receipt_run();return}
 if std::env::var_os("NANFENG_ACCOUNT_PRINCIPAL_HISTORY_ONLY").is_some(){let out=principal_history_fixture::run();std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&out).unwrap()).unwrap();return}
 if std::env::var_os("NANFENG_ACCOUNT_COLLECTION_ONLY").is_some(){let out=collection_fixture::run();std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&out).unwrap()).unwrap();return}
 if std::env::var_os("NANFENG_ACCOUNT_ORDINARY_SESSION").is_some(){let out=ordinary_session_fixture::run();std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&out).unwrap()).unwrap();return}
 if std::env::var_os("NANFENG_ACCOUNT_NEGATIVE_OFFSET").is_some(){
  let mut open=public_source_fixture::open();drop(open.runtime);
  let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
  let mut ledger=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();let(account,sources,legacy,frozen)=negative_iana_fixture::arrange(&mut ledger);drop(ledger);
  open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  let reports=negative_iana_fixture::verify(&mut open,&account,&sources);
  let legacy_reports=negative_iana_fixture::verify_legacy(&mut open,&account,&legacy);negative_iana_fixture::verify_frozen(&mut open,&frozen);
  let range=negative_iana_fixture::verify_range(&mut open,&account,&sources[2]);
  drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  assert_eq!(negative_iana_fixture::verify(&mut open,&account,&sources),reports);
  assert_eq!(negative_iana_fixture::verify_legacy(&mut open,&account,&legacy),legacy_reports);negative_iana_fixture::verify_frozen(&mut open,&frozen);
  assert_eq!(negative_iana_fixture::verify_range(&mut open,&account,&sources[2]),range);
  std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&json!({"synthetic_only":true,"zones":vec!["America/New_York","America/Los_Angeles"],"account":account,"sources":sources,"reports":reports,"range":range,"legacy_sources":legacy,"legacy_reports":legacy_reports,"frozen":frozen,"runtime_reopen_equal":true})).unwrap()).unwrap();return
 }
 if std::env::var_os("NANFENG_ACCOUNT_IANA_ONLY").is_some(){
  let mut open=public_source_fixture::open();drop(open.runtime);
  let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
  let mut ledger=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();let(account,sources,legacy,frozen)=iana_fixture::arrange(&mut ledger);drop(ledger);
  open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  let reports=iana_fixture::verify(&mut open,&account,&sources);
  let legacy_reports=iana_fixture::verify_legacy(&mut open,&account,&legacy);iana_fixture::verify_frozen(&mut open,&frozen);
  let range=iana_fixture::verify_range(&mut open,&account,&sources[2]);
  drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
  assert_eq!(iana_fixture::verify(&mut open,&account,&sources),reports);
  assert_eq!(iana_fixture::verify_legacy(&mut open,&account,&legacy),legacy_reports);iana_fixture::verify_frozen(&mut open,&frozen);
  assert_eq!(iana_fixture::verify_range(&mut open,&account,&sources[2]),range);
  std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&json!({"synthetic_only":true,"zones":if std::env::var_os("NANFENG_ACCOUNT_IANA_HK").is_some(){vec!["America/New_York","Asia/Hong_Kong"]}else{vec!["America/New_York","Europe/London"]},"account":account,"sources":sources,"reports":reports,"range":range,"legacy_sources":legacy,"legacy_reports":legacy_reports,"frozen":frozen,"runtime_reopen_equal":true})).unwrap()).unwrap();return
 }

 if std::env::var_os("NANFENG_ACCOUNT_FX_CHANNELS_ONLY").is_some(){let out=std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap();std::fs::write(out,serde_json::to_vec_pretty(&fx_channels_fixture::run()).unwrap()).unwrap();return}
 if std::env::var_os("NANFENG_ACCOUNT_CHANNELS_ONLY").is_some(){let out=std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap();std::fs::write(out,serde_json::to_vec_pretty(&channels_fixture::run()).unwrap()).unwrap();return}

 let mut open=public_source_fixture::open();let account="U_SYN_NATIVE_REVIEW";
 let source=open.source.clone();let mut last=String::new();
 for (i,period,end,positions,trades,cash) in [
  (1,"2026-08","20260831",r#"<OpenPosition accountId="U_SYN_NATIVE_REVIEW" conid="101" symbol="SYN" assetCategory="STK" currency="USD" reportDate="20260831" levelOfDetail="SUMMARY" side="Long" position="2" multiplier="1" costBasisMoney="200" markPrice="120" positionValue="240" fifoPnlUnrealized="40"/>"#,"",""),
  (2,"2026-09","20260930","",r#"<Trade accountId="U_SYN_NATIVE_REVIEW" tradeID="T1" levelOfDetail="EXECUTION" assetCategory="STK" conid="101" symbol="SYN" exchange="NYSE" currency="USD" buySell="SELL" quantity="-2" tradePrice="130" ibCommission="-1" ibCommissionCurrency="USD" taxes="0.5" dateTime="20260903;143000" settleDateTarget="20260904"/>"#,r#"<CashTransaction accountId="U_SYN_NATIVE_REVIEW" transactionID="DIV1" type="Dividends" currency="USD" amount="3" dateTime="20260902;120000" description="synthetic dividend" conid="101" symbol="SYN"/>"#)
 ]{
  let nav_end=if i==1{"1000"}else{"1100"};let gain=if i==1{"0"}else{"100"};
  let prefix=period.replace('-',"");let raw=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="{account}" fromDate="{prefix}01" toDate="{end}"><AccountInformation accountId="{account}" currency="USD"/><ChangeInNAV accountId="{account}" fromDate="{prefix}01" toDate="{end}" startingValue="1000" endingValue="{nav_end}" depositsWithdrawals="0" internalCashTransfers="0" assetTransfers="0" markToMarket="{gain}"/><CashReport/><Trades>{trades}</Trades><OpenPositions>{positions}</OpenPositions><CashTransactions>{cash}</CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#);
  let request=months::Request{id:format!("{:032x}",9000+i),account:account.into(),period:period.into(),query_id:"900001".into(),credential:open.reference.clone(),requested_ms:1};
  let lease=open.runtime.broker_month_begin_bound(&profile().key(),&open.access,request,&source,true).unwrap();
  open.runtime.broker_month_callback(&lease,Operation::Start).unwrap();open.runtime.broker_month_callback(&lease,Operation::Reference("123456789")).unwrap();
  open.runtime.broker_month_callback(&lease,Operation::Archive(raw.as_bytes())).unwrap();
 }
 let view=serde_json::to_value(open.runtime.broker_month_view(&profile().key(),&open.access).unwrap()).unwrap();
 for raw in view["raw"].as_array().unwrap(){if raw["period"]=="2026-09"{last=raw["id"].as_str().unwrap().into()}}
 assert!(!last.is_empty());let before=send(&mut open,F::Accounts)["accounts"].clone();
 let benchmark_histories=std::env::var("NANFENG_BENCHMARK_RECEIPT_DIR").ok().map(|dir|{
  let root=std::path::Path::new(&dir);let metadata:serde_json::Value=serde_json::from_slice(&std::fs::read(root.join("live-receipts.json")).unwrap()).unwrap();
  ["csi300","sse","sp500","ndx","fx_usdcny"].into_iter().filter(|id|root.join(format!("{id}-live.json")).exists()).map(|id|nanfeng_core::account_analysis::benchmarks::RawHistory{id:id.into(),body:std::fs::read_to_string(if root.join(format!("{id}-production-live.json")).exists(){root.join(format!("{id}-production-live.json"))}else{root.join(format!("{id}-live.json"))}).unwrap(),fetched_ms:metadata["fetched_ms"].as_i64().unwrap()}).collect::<Vec<_>>()
 }).unwrap_or_default();
 let request=||F::BrokerAccountAnalysis{risk_reference:None,benchmark_histories:benchmark_histories.clone(),raw_id:last.clone(),source:source.clone(),from_date:Some("2026-09-01".into()),to_date:Some("2026-09-30".into())};
 let exposure_snapshot=serde_json::from_value(json!({"version":1,"broker":"ibkr","account":account,"currency":"USD","captured_ms":140,"source_date":"2026-09-30","source_time":"12:34","source_hashes":["a".repeat(64)],"securities_value":"1320","holding_profit":"320","principal":{"amount":"1000","opening":"1000","net_inflows":"0","history":{"start_date":"2026-08-31","opening":"1000","flows":[]}},"positions":[{"symbol":"SYN","name":"Synthetic exposure","quantity":"10","market_value":"1320","price":"132","average_cost":"100","profit":"320","profit_percent":"32"}],"account_summary":{"source_hash":"a".repeat(64),"source_date":"2026-09-30","source_time":"12:34","net_asset":"1100","securities_value":"1320","cash_balance":"-220","financing":"220"}})).unwrap();
 send(&mut open,F::IbkrScreenshotSave{snapshot:exposure_snapshot,confirmed:true});
 let result=send(&mut open,request());let report=&result["broker_account_analysis"];
 assert_eq!(report["exposure"]["rate"]["lower"],"1.2");assert_eq!(report["exposure"]["source_date"],"2026-09-30");assert_eq!(report["exposure"]["cash"],"-220");
 assert_eq!(report["performance"]["points"][0]["profit"],"100");assert_eq!(report["performance"]["points"][0]["twr"]["interval"]["lower"],"0.1");assert_eq!(report["performance"]["points"][0]["mwr_period"]["lower"],"0.1");
 if !benchmark_histories.is_empty(){let comparisons=report["benchmarks"].as_array().unwrap();assert_eq!(comparisons.len(),4);for b in comparisons{assert!(!b["points"].as_array().unwrap().is_empty(),"{b}");assert_eq!(b["price_return"],true);if benchmark_histories.iter().any(|h|h.id=="fx_usdcny")||matches!(b["id"].as_str(),Some("sp500"|"ndx")){assert!(!b["points"][0]["mwr_period"].is_null(),"{b}");assert!(!b["points"][0]["twr_lead_pp"].is_null());}else{assert!(b["points"][0]["twr_lead_pp"].is_null());}}}
 assert_eq!(report["calendar"]["months"].as_array().unwrap().len(),2);assert_eq!(report["calendar"]["months"][0]["profit"],"0");assert_eq!(report["calendar"]["months"][1]["profit"],"100");assert_eq!(report["calendar"]["months"][1]["contributions"][0]["profit"],"21.5");assert_eq!(report["calendar"]["years"][0]["twr"]["lower"],"0.1");assert!(report["calendar"]["days"].as_array().unwrap().is_empty());
 assert_eq!(report["account"],account);assert_eq!(report["rows"][0]["conid"],"101");assert_eq!(report["rows"][0]["closed"],true);assert_eq!(report["rows"][0]["profit"],"21.5");assert_eq!(report["rows"][0]["realized"],"58.5");assert_eq!(report["rows"][0]["records"].as_array().unwrap().len(),2);
 assert_eq!(send(&mut open,F::Accounts)["accounts"],before);
 let out=std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").expect("isolated output path required");let raw=view["raw"].as_array().unwrap().iter().find(|r|r["id"]==last).unwrap();
 let display=send(&mut open,F::BrokerMonthStatementRead{raw_id:last.clone(),source:source.clone()});
 let all=send(&mut open,F::BrokerAccountAnalysis{risk_reference:None,benchmark_histories:benchmark_histories.clone(),raw_id:last.clone(),source:source.clone(),from_date:None,to_date:None});
 // Arrange a formal confirmed fund position in the same isolated private vault;
 // its analysis still travels through the production public Finance dispatch.
 drop(open.runtime);
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();
 let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut ledger=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let (security_summary,security_account)=security_fixture::arrange(&mut ledger);
 let platform=ledger.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"synthetic formal fund".into(),true,"isolated source".into(),true,100).unwrap();
 let file=ledger.archive_fund(&platform.id,"formal-source.json".into(),serde_json::to_vec(&json!({"version":4,"source_method":"manual_transcription","fund_code":"SYN001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","book_cost":"18","cost_basis":"remaining_book_cost","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"isolated statement"})).unwrap(),true,170).unwrap();assert!(file.issues.is_empty());
 ledger.confirm_fund(&file.id,&file.raw_sha256,true,180).unwrap();
 let preview=ledger.prepare_fund_order(nanfeng_storage::identity_fund_orders::Draft{statement_id:file.id,kind:nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,currency:"CNY".into(),amount:Some("18".parse().unwrap()),shares:Some("10".parse().unwrap()),order_ms:150,estimate:None,estimate_ms:None,reason:"independent source cost".into(),distribution_ref:None,corrects:None},190).unwrap();
 let order=match &preview{nanfeng_storage::identity_fund_orders::Preview::Candidate(p)=>p.order.id.clone(),_=>panic!("opening candidate required")};ledger.finish_fund_order_preview(&preview,true,191).unwrap();
 let confirmation=ledger.archive_fund_confirmation(&order,"formal-confirmation.json".into(),serde_json::to_vec(&json!({"order_id":order,"shares":"10","value":"18","nav":"2","confirmation_ms":150,"nav_ms":140,"disclosure_ms":160,"status":"confirmed"})).unwrap(),true,192).unwrap();
 let preview=ledger.prepare_fund_confirmation(&confirmation.id,193).unwrap();ledger.finish_fund_order_preview(&preview,true,194).unwrap();
 let groups=ledger.fund_portfolio_inventory().unwrap().groups;let group=&groups[0].group;
 let account=group.account.clone();
 let preview=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"isolated exact scope".into(),cash_accounts:vec![],groups:vec![group.id.clone()],reason:"native account analysis".into()},210).unwrap();
 let scope=ledger.finish_fund_portfolio_scope(&preview,true,211).unwrap().unwrap();
 let summary=ledger.reporting_summary(&nanfeng_storage::financial_summary::Query{currency:"CNY".into(),at_ms:300,known_ms:400,market_offset:480,market_max_age:300000,fx_max_age:300000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundEntitlementsV4,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:scope.id,nav_max_age_ms:604800000})}).unwrap();
 let snapshot_scope=ledger.fund_account_original_scope(&platform.id).unwrap();let snapshot_account=snapshot_scope.account_reference.clone();
 let snapshot=json!({"version":"fund-assets-screenshot-v1","channel":"synthetic formal fund","asOf":"2026-02-02","unchanged":true,"total":"100","profitSummary":{"cumulative":"10","cumulativeCapital":"100","principalHistory":{"start_date":"2026-02-02","through_date":"2026-02-04","opening":"100","flows":[]}},"sources":[{"name":"SYNTHETIC","sha256":"a".repeat(64)}],"rows":[{"code":"000001","name":"合成基金","amount":"100","navDate":"2026-02-02","shares":"100","nav":"1","held":"5","cumulative":"10","cumulativeCapital":"100"}]});
 let document=serde_json::to_vec(&snapshot).unwrap();let original=nanfeng_storage::fund_account_originals::Original{id:"9".repeat(32),scope:snapshot_scope,canonical_source:nanfeng_core::research::SourceReference::Archive("基金截图资产·synthetic formal fund".into()),published_ms:1780000000000,collected_ms:1780000000010,document_sha256:nanfeng_core::research::bytes_hash(&document),document,archive_extraction:None};ledger.archive_fund_account_original(&platform.id,&original,true,1780000000020).unwrap();
 let snapshot_histories:std::collections::BTreeMap<String,nanfeng_core::account_analysis::funds::NavHistory>=serde_json::from_value(json!({"000001":{"code":"000001","points":[{"date":"2026-02-02","nav":"1","event":""},{"date":"2026-02-03","nav":"1.02","event":""},{"date":"2026-02-04","nav":"1.03","event":""}]}})).unwrap();
 let (series_summary,series_account)=fund_series_fixture::arrange(&mut ledger);
 if std::env::var_os("NANFENG_ACCOUNT_NAV_INDEPENDENT").is_some(){assert_eq!(series_summary.fund_portfolio.as_ref().unwrap().rows[0].sources.len(),1);}
 let mixed_summary=fund_series_fixture::arrange_mixed(&mut ledger,&series_summary);
 let sold_summary=fund_series_fixture::arrange_mixed_sale(&mut ledger,&mixed_summary);
 let (session_account,session_sources)=session_fixture::arrange(&mut ledger);
 let (channels_old,channels_current,channels_accounts)=channels_fixture::arrange(&mut ledger);
 let fund_before=serde_json::to_value(ledger.fund_order_view(400).unwrap()).unwrap();drop(ledger);
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();
 open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let fund_reply=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(summary.clone()),accounts:vec![account.clone()],from_date:None,to_date:None});
 let classification:nanfeng_storage::account_analysis::classification::Observation=serde_json::from_value(json!({"id":"dddddddddddddddddddddddddddddddd","account":"U_SYN_NATIVE_REVIEW","target":"SYN","kind":"broker","effective_ms":1790726400000_i64,"market":"美国市场","industry":"信息技术","source":"isolated explicit instrument classification source","evidence_fingerprint":"d".repeat(64),"published_ms":1790726400000_i64,"collected_ms":1790726400001_i64})).unwrap();
 assert_eq!(send(&mut open,F::AssetClassificationRecord{observation:classification.clone(),confirmed:true})["asset_classification_id"],classification.id);
 assert_eq!(send(&mut open,F::AssetClassificationRecord{observation:classification.clone(),confirmed:true})["asset_classification_id"],classification.id);
 let fresh_view=serde_json::to_value(open.runtime.broker_month_view(&profile().key(),&open.access).unwrap()).unwrap();let fresh_source=fresh_view["source"].as_str().unwrap().to_string();
 let classified=send(&mut open,F::BrokerAccountAnalysis{risk_reference:None,benchmark_histories:benchmark_histories.clone(),raw_id:last.clone(),source:fresh_source,from_date:Some("2026-09-01".into()),to_date:Some("2026-09-30".into())});assert_eq!(classified["broker_account_analysis"]["allocation"]["net_assets"],"1100");assert_eq!(classified["broker_account_analysis"]["allocation"]["dimensions"]["industry"].as_array().unwrap().iter().find(|b|b["name"]=="信息技术").unwrap()["value"],"1320");
 let calendar_observation:nanfeng_storage::account_analysis::fund_calendar::Observation=serde_json::from_value(json!({"id":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee","account":series_account,"group_id":series_summary.fund_portfolio.as_ref().unwrap().rows[0].group.id,"date_ms":1789948800000_i64,"status":"closed","source":"isolated explicit fund calendar notice","evidence_fingerprint":"e".repeat(64),"published_ms":1789948800000_i64,"collected_ms":1789948800001_i64})).unwrap();
 let notice=send(&mut open,F::FundCalendarObservationRecord{observation:calendar_observation.clone(),confirmed:true});assert_eq!(notice["fund_calendar_observation_id"],calendar_observation.id);
 assert_eq!(send(&mut open,F::FundCalendarObservationRecord{observation:calendar_observation.clone(),confirmed:true})["fund_calendar_observation_id"],calendar_observation.id);
 let notice_receipt=send(&mut open,F::FundCalendarObservationReceipt{id:calendar_observation.id.clone(),account:calendar_observation.account.clone(),group_id:calendar_observation.group_id.clone()});
 assert_eq!(notice_receipt["fund_calendar_observation_receipt"]["observation"],serde_json::to_value(&calendar_observation).unwrap());
 let absent_notice=send(&mut open,F::FundCalendarObservationReceipt{id:"1".repeat(32),account:calendar_observation.account.clone(),group_id:calendar_observation.group_id.clone()});
 assert!(absent_notice["fund_calendar_observation_receipt"]["observation"].is_null());
 let mixed_reply=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(mixed_summary.clone()),accounts:vec![series_account.clone()],from_date:None,to_date:None});
 let mixed=&mixed_reply["fund_account_analysis"];
 assert_eq!(mixed["performance"]["points"].as_array().unwrap().last().unwrap()["net_assets"],"1134.5");
 assert_eq!(mixed["performance"]["points"].as_array().unwrap().last().unwrap()["profit"],"34.5");
 assert_eq!(mixed["allocation"]["net_assets"],"1134.5");
 assert_eq!(mixed["principal_return"]["net_profit"],"34.5");
 assert_eq!(mixed["rows"].as_array().unwrap().iter().find(|r|r["symbol"]=="NATIVE_MIXED").unwrap()["profit"],"3","{}",mixed["rows"]);
 let old_mixed_bytes=serde_json::to_vec(mixed).unwrap();
 let sold=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(sold_summary.clone()),accounts:vec![series_account.clone()],from_date:None,to_date:None});
 let sold=&sold["fund_account_analysis"];
 assert_eq!(sold["performance"]["points"].as_array().unwrap().last().unwrap()["net_assets"],"1133.75");
 assert_eq!(sold["performance"]["points"].as_array().unwrap().last().unwrap()["profit"],"33.75");
 assert_eq!(sold["allocation"]["net_assets"],"1133.75");assert_eq!(sold["principal_return"]["net_profit"],"33.75");
 let sold_security=sold["rows"].as_array().unwrap().iter().find(|r|r["symbol"]=="NATIVE_MIXED").unwrap();
 assert_eq!(sold_security["profit"],"2.25");assert_eq!(sold_security["fees"],"1.5");assert_eq!(sold_security["taxes"],"0.25");
 let replay=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(mixed_summary.clone()),accounts:vec![series_account.clone()],from_date:None,to_date:None});
 assert_eq!(serde_json::to_vec(&replay["fund_account_analysis"]).unwrap(),old_mixed_bytes,"late native security sale cannot rewrite the earlier full scope");
 let series_reply=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:benchmark_histories.clone(),summary:Box::new(series_summary.clone()),accounts:vec![series_account.clone()],from_date:None,to_date:None});let series=&series_reply["fund_account_analysis"];
 assert!(series["calendar"]["events"].as_array().unwrap().len()>=9);assert!(series["calendar"]["day_evidence"].as_array().unwrap().is_empty(),"historical knowledge cannot include newly imported notices");
 assert_eq!(series["performance"]["points"].as_array().unwrap().len(),2);assert_eq!(series["performance"]["points"][1]["profit"],"31.5");assert_eq!(series["performance"]["points"][1]["net_assets"],"1131.5");assert_eq!(series["rows"][0]["profit"],"31.5");assert_eq!(series["rows"][0]["fees"],"-0.5");assert_eq!(series["calendar"]["days"][1]["key"],"2026-09-30");assert_eq!(series["calendar"]["days"][1]["profit"],"21.5");assert_eq!(series["calendar"]["days"][1]["contributions"][0]["profit"],"21.5");assert_eq!(series["scope"]["cash_accounts"].as_array().unwrap().len(),1);
 if !benchmark_histories.is_empty(){assert_eq!(series["benchmarks"].as_array().unwrap().len(),4);for b in series["benchmarks"].as_array().unwrap(){assert_eq!(b["currency"],"CNY");assert!(b["issue"].is_null(),"{b}");assert_eq!(b["points"].as_array().unwrap().len(),2);assert!(b["points"][1]["period_twr"].is_object());}}
 if std::env::var_os("NANFENG_ACCOUNT_NAV_INDEPENDENT").is_some(){
  assert!(series["nav_source"]["prefix"].as_i64().unwrap()>=2);
  let nav_source=serde_json::from_value(series["nav_source"].clone()).unwrap();
  let replay=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:Some(nav_source),benchmark_histories:benchmark_histories.clone(),summary:Box::new(series_summary.clone()),accounts:vec![series_account.clone()],from_date:None,to_date:None});
  assert_eq!(replay["fund_account_analysis"],*series);
 }
 assert_eq!(series["principal_return"]["principal"],"1100");assert_eq!(series["principal_return"]["net_profit"],"31.5");assert_eq!(series["allocation"]["net_assets"],"1131.5");assert_eq!(series["allocation"]["cash"],"950");assert_eq!(series["allocation"]["holdings"],"181.5");assert!(series["principal_source"]["id"].is_string());
 let risk_reply=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:Some(nanfeng_core::account_analysis::risk::Reference{sampling:None,interval_ms:Some(86400000),per_interval:"0".parse().unwrap(),source:"explicit isolated same-interval zero reference assumption".into()}),nav_source:None,benchmark_histories:benchmark_histories.clone(),summary:Box::new(series_summary.clone()),accounts:vec![series_account.clone()],from_date:None,to_date:None});let risk=&risk_reply["fund_account_analysis"]["risk"];assert_eq!(risk["samples"],2);assert!(risk["volatility"].is_null());assert!(risk["sharpe"].is_null());assert!(risk["reference"]["source"].is_string());
 let mut series_days=serde_json::Map::new();for (day,profit) in [("2026-09-29","10"),("2026-09-30","21.5")]{let reply=send(&mut open,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:benchmark_histories.clone(),summary:Box::new(series_summary.clone()),accounts:vec![series_account.clone()],from_date:Some(day.into()),to_date:Some(day.into())});assert_eq!(reply["fund_account_analysis"]["rows"][0]["profit"],profit);series_days.insert(day.into(),reply["fund_account_analysis"].clone());}
 let snapshot_reply=send(&mut open,F::FundAccountAnalysis{risk_reference:None,benchmark_histories:benchmark_histories.clone(),accounts:vec![snapshot_account.clone()],histories:snapshot_histories.clone(),from_date:None,to_date:None});let snapshot_report=&snapshot_reply["fund_account_analysis"];
 assert_eq!(snapshot_report["performance"]["points"].as_array().unwrap().len(),2);assert_eq!(snapshot_report["performance"]["points"][1]["profit"],"3");assert_eq!(snapshot_report["performance"]["points"][1]["mwr_period"]["lower"],"0.03");assert_eq!(snapshot_report["performance"]["points"][1]["principal_return"]["rate"]["lower"],"0.13");assert_eq!(snapshot_report["calendar"]["days"][0]["profit"],"2");assert_eq!(snapshot_report["calendar"]["days"][0]["contributions"][0]["profit"],"2");
 if !benchmark_histories.is_empty(){for comparison in report["benchmarks"].as_array().unwrap(){assert_eq!(comparison["principal_points"].as_array().unwrap().len(),1);assert!(comparison["principal_points"][0]["rate"].is_object(),"{comparison}");}for comparison in snapshot_report["benchmarks"].as_array().unwrap(){assert_eq!(comparison["principal_points"].as_array().unwrap().len(),2);assert!(comparison["principal_points"][1]["rate"].is_object(),"{comparison}");}}
 let snapshot_day3=send(&mut open,F::FundAccountAnalysis{risk_reference:None,benchmark_histories:vec![],accounts:vec![snapshot_account.clone()],histories:snapshot_histories.clone(),from_date:Some("2026-02-03".into()),to_date:Some("2026-02-03".into())});let snapshot_day4=send(&mut open,F::FundAccountAnalysis{risk_reference:None,benchmark_histories:vec![],accounts:vec![snapshot_account.clone()],histories:snapshot_histories.clone(),from_date:Some("2026-02-04".into()),to_date:Some("2026-02-04".into())});
 assert_eq!(snapshot_day3["fund_account_analysis"]["rows"][0]["profit"],"2");assert_eq!(snapshot_day3["fund_account_analysis"]["principal_return"]["rate"]["lower"],"0.13");assert_eq!(snapshot_day4["fund_account_analysis"]["rows"][0]["profit"],"1");
 let fund=&fund_reply["fund_account_analysis"];assert_eq!(fund["rows"][0]["profit"],"2");assert_eq!(fund["rows"][0]["value"],"20");assert_eq!(fund["rows"][0]["records"][0]["kind"],"fund_order");
 assert!(send(&mut open,F::FundOrdersView)["fund_orders_view"]["facts"]==fund_before["facts"],"analysis must preserve all fund source facts");
 let security_reply=send(&mut open,F::LedgerSecurityAccountAnalysis{summary:Box::new(security_summary.clone()),accounts:vec![security_account.clone()],from_date:Some("2026-09-02".into()),to_date:Some("2026-09-30".into()),benchmark_histories:benchmark_histories.clone(),risk_reference:None});let securities=&security_reply["ledger_security_account_analysis"];
 assert_eq!(securities["rows"][0]["profit"],"10");assert_eq!(securities["rows"][0]["category"],"ETF");assert_eq!(securities["allocation"]["net_assets"],"1010");assert_eq!(securities["principal_return"]["principal"],"1000");assert_eq!(securities["principal_return"]["net_profit"],"10");assert_eq!(securities["performance"]["points"].as_array().unwrap().last().unwrap()["profit"],"10");
 let security_classification=nanfeng_storage::account_analysis::classification::Observation{id:"f".repeat(32),account:security_account.clone(),target:securities["rows"][0]["conid"].as_str().unwrap().into(),kind:"security".into(),effective_ms:1790726400000_i64,market:"美国市场".into(),industry:"信息技术".into(),source:"ISOLATED explicitly reviewed formal security factsheet".into(),evidence_fingerprint:"f".repeat(64),published_ms:1790726400001_i64,collected_ms:1790726400002_i64};
 let saved=send(&mut open,F::AssetClassificationRecord{observation:security_classification.clone(),confirmed:true});assert_eq!(saved["asset_classification_id"],security_classification.id);
 let original_again=send(&mut open,F::LedgerSecurityAccountAnalysis{summary:Box::new(security_summary.clone()),accounts:vec![security_account.clone()],from_date:Some("2026-09-02".into()),to_date:Some("2026-09-30".into()),benchmark_histories:benchmark_histories.clone(),risk_reference:None});assert_eq!(original_again["ledger_security_account_analysis"],*securities);
 let mut refresh_query=security_summary.query.clone();refresh_query.known_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
 let refresh=send(&mut open,F::SummaryRead{query:refresh_query});let classified_security_summary=serde_json::from_value::<nanfeng_storage::financial_summary::Report>(refresh["summary"].clone()).unwrap();
 let classified_security_reply=send(&mut open,F::LedgerSecurityAccountAnalysis{summary:Box::new(classified_security_summary.clone()),accounts:vec![security_account.clone()],from_date:Some("2026-09-02".into()),to_date:Some("2026-09-30".into()),benchmark_histories:benchmark_histories.clone(),risk_reference:None});let classified_security=&classified_security_reply["ledger_security_account_analysis"];assert_eq!(classified_security["allocation"]["classifications"].as_array().unwrap().len(),1);assert_eq!(classified_security["allocation"]["net_assets"],"1010");
 let foreign=open.runtime.dispatch(Request::Finance{key:profile().key(),access_id:open.access.clone(),operation:Box::new(F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(summary.clone()),accounts:vec!["foreign".into()],from_date:None,to_date:None})},&mut open.service);assert!(foreign.is_err()||foreign.unwrap().error.is_some());
 let foreign_security=open.runtime.dispatch(Request::Finance{key:profile().key(),access_id:open.access.clone(),operation:Box::new(F::LedgerSecurityAccountAnalysis{summary:Box::new(security_summary.clone()),accounts:vec!["foreign".into()],from_date:None,to_date:None,benchmark_histories:vec![],risk_reference:None})},&mut open.service);assert!(foreign_security.is_err()||foreign_security.unwrap().error.is_some());
 open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let native_sessions=session_fixture::verify(&mut open,&session_account,&session_sources);
 drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 assert_eq!(session_fixture::verify(&mut open,&session_account,&session_sources),native_sessions);
 let native_channels=channels_fixture::verify(&mut open,&channels_old,&channels_current,&channels_accounts);
 let net_lifecycle=net_lifecycle::run();
 let bundle=json!({"native_five_channels":native_channels,"native_mixed_sessions":native_sessions,"native_single_net_lifecycle":net_lifecycle,"mixed_sale_report":sold,"mixed_sale_summary":sold_summary,"mixed_report":mixed,"mixed_summary":mixed_summary,"formal_security_classified_report":classified_security,"formal_security_classified_summary":classified_security_summary,"formal_security_report":securities,"formal_security_summary":security_summary,"formal_security_accounts":[{"id":security_account,"label":"合成正式证券账户"}],"classified_broker_report":classified["broker_account_analysis"],"formal_series_days":series_days,"formal_series_report":series,"formal_series_summary":series_summary,"formal_series_accounts":[{"id":series_account,"label":"自然日期基金样例（合成）"}],"snapshot_fund_days":{"2026-02-03":snapshot_day3["fund_account_analysis"],"2026-02-04":snapshot_day4["fund_account_analysis"]},"snapshot_fund_report":snapshot_report,"snapshot_fund_accounts":[{"id":snapshot_account,"label":"synthetic fixed holdings"}],"snapshot_fund_histories":snapshot_histories,"fund_report":fund,"fund_summary":summary,"fund_accounts":[{"id":account,"label":"synthetic formal fund"}],"report":report,"all_report":all["broker_account_analysis"],"display":display["broker_statement"],"raw":raw,"view":view});
 let denied=open.runtime.dispatch(Request::Finance{key:profile().key(),access_id:open.access.clone(),operation:Box::new(F::BrokerAccountAnalysis{risk_reference:None,benchmark_histories:vec![],raw_id:last.clone(),source:"0".repeat(64),from_date:None,to_date:None})},&mut open.service);
 assert!(denied.is_err()||denied.unwrap().error.is_some(),"stale source must be denied");
 std::fs::write(out,serde_json::to_vec_pretty(&bundle).unwrap()).unwrap();
 println!("Private Native dispatch → encrypted immutable month sources → Rust closed-security PNL: PASS; stale source denied; no financial postings; synthetic fixture only. Formal fund public dispatch → natural dates, declared cash, PNL31.5/days10+21.5/contributions/four real-receipt indices; old profit2 preserved; foreign account denied; no analysis writes: PASS.");
}

fn classification_receipt_run(){
 let mut open=public_source_fixture::open();drop(open.runtime);
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut ledger=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let(summary,account)=security_fixture::arrange(&mut ledger);drop(ledger);
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let query=||F::LedgerSecurityAccountAnalysis{summary:Box::new(summary.clone()),accounts:vec![account.clone()],from_date:None,to_date:None,benchmark_histories:vec![],risk_reference:None};
 let before=send(&mut open,query());let target=before["ledger_security_account_analysis"]["rows"][0]["conid"].as_str().unwrap().to_string();
 let observation=nanfeng_storage::account_analysis::classification::Observation{id:"f".repeat(32),account:account.clone(),target:target.clone(),kind:"security".into(),effective_ms:1790726400000,market:"美国市场".into(),industry:"信息技术".into(),source:"ISOLATED exact classification receipt".into(),evidence_fingerprint:"f".repeat(64),published_ms:1790726400001,collected_ms:1790726400002};
 let receipt=||F::AssetClassificationReceipt{id:observation.id.clone(),account:account.clone(),target:target.clone(),kind:"security".into()};
 let absent=send(&mut open,receipt());assert!(absent["asset_classification_receipt"]["observation"].is_null());
 send(&mut open,F::AssetClassificationRecord{observation:observation.clone(),confirmed:true});
 let recovered=send(&mut open,receipt());assert_eq!(recovered["asset_classification_receipt"]["observation"],serde_json::to_value(&observation).unwrap());
 assert_eq!(send(&mut open,query())["ledger_security_account_analysis"],before["ledger_security_account_analysis"],"read receipt must not change old financial source");
 let foreign=open.runtime.dispatch(Request::Finance{key:profile().key(),access_id:open.access.clone(),operation:Box::new(F::AssetClassificationReceipt{id:observation.id.clone(),account:"foreign".into(),target:target.clone(),kind:"security".into()})},&mut open.service).unwrap();assert!(foreign.error.is_some());
 drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 assert_eq!(send(&mut open,receipt())["asset_classification_receipt"],recovered["asset_classification_receipt"]);assert_eq!(send(&mut open,query())["ledger_security_account_analysis"],before["ledger_security_account_analysis"]);
 std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(),serde_json::to_vec_pretty(&json!({"synthetic_only":true,"absent":absent,"recovered":recovered,"unchanged_analysis":before,"foreign_scope_rejected":true,"runtime_reopen_equal":true})).unwrap()).unwrap();
}
