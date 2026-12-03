#[path="../test-support/identity_fixture.rs"] mod fixture;
use nanfeng_storage::{ledger_workflow::Ledger,identity_workspace::IdentityCache,broker_months::Request,broker_credentials::BrokerCredentialRef};
use std::sync::Arc;

#[test]
fn immutable_broker_analysis_roundtrip_account_and_owner_isolation() {
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(fixture::TestKeys::default());
 let mut identity=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=fixture::profile(&"1".repeat(32));
 let grant=identity.save_verified(&p,"SYNTHETIC",&fixture::session(&p)).unwrap();let finance=root.path().join("finance");std::fs::create_dir(&finance).unwrap();
 let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();
 let mut last=String::new();
 for (i,account,period) in [(1,"SYNTHETIC","2026-01"),(2,"OTHER","2026-01"),(3,"SYNTHETIC","2026-02")] {
  let r=Request{id:format!("{i:032x}"),account:account.into(),period:period.into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:p.user_id.clone(),id:"3".repeat(32),version:1},requested_ms:1};
  ledger.broker_month_prepare(r.clone()).unwrap();ledger.broker_month_start_send(&r.id).unwrap();ledger.broker_month_save_reference(&r.id,"123456789").unwrap();
  let end=if period.ends_with("01"){31}else{28};let prefix=period.replace('-',"");
  let xml=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="{account}" fromDate="{prefix}01" toDate="{prefix}{end}"><AccountInformation accountId="{account}" currency="USD"/><ChangeInNAV accountId="{account}" fromDate="{prefix}01" toDate="{prefix}{end}" startingValue="1000" endingValue="1000" depositsWithdrawals="0" internalCashTransfers="0" assetTransfers="0" markToMarket="0"/><CashReport/><Trades/><OpenPositions/><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#);
  last=ledger.broker_month_archive(&r.id,xml.as_bytes(),150+i).unwrap().id;
 }
 let source_only=ledger.broker_account_analysis(&last,None,None).unwrap();
 let assets=source_only.allocation.as_ref().expect("archived statement NAV must reach assets without requiring a separate screenshot");
 assert_eq!(assets.net_assets.unwrap().to_string(),"1000");
 assert!(!assets.complete,"absent cash must remain unknown, not be derived from NAV");assert!(assets.cash.is_none());
 let mut snapshot: nanfeng_storage::ibkr_screenshot::Snapshot=serde_json::from_value(serde_json::json!({"version":1,"broker":"ibkr","account":"SYNTHETIC","currency":"USD","captured_ms":140,"source_date":"2026-02-28","source_time":"12:34","source_hashes":["a".repeat(64)],"securities_value":"1200","holding_profit":"200","principal":{"amount":"1000","opening":"1000","net_inflows":"0"},"positions":[{"symbol":"SYN","name":"Synthetic","quantity":"10","market_value":"1200","price":"120","average_cost":"100","profit":"200","profit_percent":"20"}],"account_summary":{"source_hash":"a".repeat(64),"source_date":"2026-02-28","source_time":"12:34","net_asset":"1000","securities_value":"1200","cash_balance":"-200","financing":"200"}})).unwrap();
 snapshot.principal.history=Some(serde_json::from_value(serde_json::json!({"start_date":"2025-01-02","opening":"1000","flows":[]})).unwrap());
 ledger.ibkr_screenshot_save(snapshot,true,150).unwrap();
 let report=ledger.broker_account_analysis(&last,None,None).unwrap();
 let projection=serde_json::to_value(&report).unwrap();assert_eq!(projection["exposure"]["rate"]["lower"],"1.2","financing permits exposure above 100%; it is not clamped or deducted twice");assert_eq!(projection["exposure"]["cash"],"-200");assert_eq!(projection["exposure"]["source_date"],"2026-02-28");
assert_eq!(serde_json::to_value(&report).unwrap()["performance"]["points"].as_array().map(Vec::len),Some(2),"verified month endpoints must reach account performance");assert_eq!(report.periods.len(),2);assert_eq!(report.account,"SYNTHETIC");assert_eq!(report.performance.points[1].profit.unwrap().to_string(),"0");
 assert_eq!(report.from_date.as_deref(),Some("2026-01-01"));assert_eq!(report.to_date.as_deref(),Some("2026-02-28"));
 assert!(ledger.broker_account_analysis(&last,Some("2026-02-30"),None).is_err());
 let filtered=ledger.broker_account_analysis(&last,Some("2026-02-01"),Some("2026-02-28")).unwrap();assert_eq!(filtered.from_date.as_deref(),Some("2026-02-01"));
 assert!(ledger.accounts().unwrap().is_empty(),"analysis must not post ledger events");
 let stamp=|date:&str|chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").unwrap().and_hms_opt(16,0,0).unwrap().and_utc().timestamp();
 let benchmark=nanfeng_core::account_analysis::benchmarks::RawHistory{id:"sp500".into(),fetched_ms:1773000000000,body:serde_json::json!({"chart":{"result":[{"meta":{"symbol":"^GSPC","currency":"USD","exchangeTimezoneName":"America/New_York","dataGranularity":"1d"},"timestamp":[stamp("2025-01-02"),stamp("2026-01-30"),stamp("2026-02-27")],"indicators":{"quote":[{"close":[100,110,120]}]}}]}}).to_string()};
 let compared=ledger.broker_account_analysis_with_benchmarks(&last,None,None,&[benchmark.clone()]).unwrap();
 assert_eq!(compared.benchmarks[0].principal_points[0].rate.as_ref().unwrap().lower.to_string(),"0.2");
 assert_eq!(compared.benchmarks[0].principal_points[0].lead_pp.as_ref().unwrap().lower.to_string(),"-20");
 let cropped=ledger.broker_account_analysis_with_benchmarks(&last,Some("2026-02-01"),Some("2026-02-28"),&[benchmark]).unwrap();
 assert_eq!(serde_json::to_value(&cropped.benchmarks[0].principal_points).unwrap(),serde_json::to_value(&compared.benchmarks[0].principal_points).unwrap());
 let expected=serde_json::to_value(report).unwrap();drop(ledger);
 let mut reopened=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();assert_eq!(serde_json::to_value(reopened.broker_account_analysis(&last,None,None).unwrap()).unwrap(),expected);drop(reopened);
 let other=fixture::profile(&"2".repeat(32));let grant=identity.save_verified(&other,"OTHER",&fixture::session(&other)).unwrap();
 let mut isolated=Ledger::open_identity(&finance,keys,&grant).unwrap();assert!(isolated.broker_account_analysis(&last,None,None).is_err());
}

#[test]
fn fund_analysis_reads_verified_originals_and_rejects_foreign_channel_scope(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(fixture::TestKeys::default());let mut identity=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=fixture::profile(&"1".repeat(32));let grant=identity.save_verified(&p,"SYNTHETIC",&fixture::session(&p)).unwrap();let finance=root.path().join("finance");std::fs::create_dir(&finance).unwrap();let mut ledger=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();
 let profile=ledger.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"合成渠道".into(),true,"SYNTHETIC".into(),true,110).unwrap();
 let scope=ledger.fund_account_original_scope(&profile.id).unwrap();let account=scope.account_reference.clone();
 let snapshot=serde_json::json!({"version":"fund-assets-screenshot-v1","channel":"合成渠道","asOf":"2026-02-02","unchanged":true,"total":"100","profitSummary":{"cumulative":"10","cumulativeCapital":"100","principalHistory":{"start_date":"2025-01-02","through_date":"2026-02-03","opening":"100","flows":[]}},"sources":[{"name":"SYNTHETIC","sha256":"a".repeat(64)}],"rows":[{"code":"000001","name":"合成基金","amount":"100","navDate":"2026-02-02","shares":"100","nav":"1","held":"5","cumulative":"10","cumulativeCapital":"100"}]});
 let document=serde_json::to_vec(&snapshot).unwrap();let original=nanfeng_storage::fund_account_originals::Original{id:"3".repeat(32),scope,canonical_source:nanfeng_core::research::SourceReference::Archive("基金截图资产·合成渠道".into()),published_ms:120,collected_ms:130,document_sha256:nanfeng_core::research::bytes_hash(&document),document,archive_extraction:None};
 ledger.archive_fund_account_original(&profile.id,&original,true,140).unwrap();
 let histories=serde_json::from_value(serde_json::json!({"000001":{"code":"000001","points":[{"date":"2026-02-02","nav":"1","event":""},{"date":"2026-02-03","nav":"1.02","event":""}]}})).unwrap();
 let report=ledger.fund_account_analysis(&[account.clone()],&histories,None,None).unwrap();assert_eq!(report.accounts,vec![account.clone()]);assert_eq!(report.rows[0].profit.unwrap().to_string(),"12");assert_eq!(report.principal_return.net_profit.unwrap().to_string(),"12","account principal return must advance with verified NAV, not stay at screenshot10");assert_eq!(report.principal_dates,vec!["2026-02-03"]);assert_eq!(report.performance.as_ref().unwrap().points[0].profit.unwrap().to_string(),"2");assert_eq!(report.performance.as_ref().unwrap().points[0].principal_return.as_ref().unwrap().rate.as_ref().unwrap().lower.to_string(),"0.12");assert_eq!(report.calendar.as_ref().unwrap().days[0].key,"2026-02-03");assert!(report.rows[0].dividends.is_none(),"missing dividend history is not a proven zero");
 let raw=nanfeng_core::account_analysis::benchmarks::RawHistory{id:"csi300".into(),body:serde_json::json!({"code":0,"data":{"sh000300":{"day":[["2025-01-02","100","100"],["2026-02-02","110","110"],["2026-02-03","112.2","112.2"]]}}}).to_string(),fetched_ms:1771000000000};
 let compared=ledger.fund_account_analysis_with_benchmarks(&[account.clone()],&histories,None,None,&[raw]).unwrap();assert_eq!(compared.benchmarks.len(),1);assert_eq!(compared.benchmarks[0].points[0].twr.lower.to_string(),"0.02");assert_eq!(compared.benchmarks[0].points[0].twr_lead_pp.as_ref().unwrap().lower.to_string(),"0");assert_eq!(compared.principal_return.net_profit.unwrap().to_string(),"12");assert_eq!(compared.benchmarks[0].principal_points[0].rate.as_ref().unwrap().lower.to_string(),"0.122");assert_eq!(compared.benchmarks[0].principal_points[0].lead_pp.as_ref().unwrap().lower.to_string(),"-0.2");
 let window=ledger.fund_account_analysis(&[account.clone()],&histories,Some("2026-02-02"),Some("2026-02-03")).unwrap();assert_eq!(window.principal_return.net_profit.unwrap().to_string(),"12");assert_eq!(window.principal_return.principal.unwrap().to_string(),"100");
 let other_channel=ledger.configure_fund_account(nanfeng_core::fund_platforms::FundPlatform::Southern,None,"合成渠道乙".into(),true,"SYNTHETIC".into(),true,150).unwrap();
 let second_scope=ledger.fund_account_original_scope(&other_channel.id).unwrap();let second_account=second_scope.account_reference.clone();
 let mut second=snapshot.clone();second["channel"]=serde_json::json!("合成渠道乙");second["total"]=serde_json::json!("300");second["rows"][0]["amount"]=serde_json::json!("300");second["rows"][0]["shares"]=serde_json::json!("300");second["rows"][0]["cumulative"]=serde_json::json!("30");second["rows"][0]["cumulativeCapital"]=serde_json::json!("300");second["profitSummary"]["cumulative"]=serde_json::json!("30");second["profitSummary"]["cumulativeCapital"]=serde_json::json!("300");second["profitSummary"]["principalHistory"]["opening"]=serde_json::json!("300");
 let document=serde_json::to_vec(&second).unwrap();let original=nanfeng_storage::fund_account_originals::Original{id:"4".repeat(32),scope:second_scope,canonical_source:nanfeng_core::research::SourceReference::Archive("基金截图资产·合成渠道乙".into()),published_ms:150,collected_ms:151,document_sha256:nanfeng_core::research::bytes_hash(&document),document,archive_extraction:None};ledger.archive_fund_account_original(&other_channel.id,&original,true,152).unwrap();
 let raw=nanfeng_core::account_analysis::benchmarks::RawHistory{id:"csi300".into(),body:serde_json::json!({"code":0,"data":{"sh000300":{"day":[["2025-01-02","100","100"],["2026-02-02","110","110"],["2026-02-03","112.2","112.2"]]}}}).to_string(),fetched_ms:1771000000000};
 let merged=ledger.fund_account_analysis_with_benchmarks(&[account.clone(),second_account],&histories,None,None,&[raw]).unwrap();assert_eq!(merged.principal_return.principal.map(|v|v.to_string()),Some("400".into()),"{:?}",merged.issues);assert_eq!(merged.principal_return.net_profit.unwrap().to_string(),"48");assert_eq!(merged.benchmarks[0].principal_points[0].rate.as_ref().unwrap().lower.to_string(),"0.122");assert_eq!(merged.benchmarks[0].principal_points[0].lead_pp.as_ref().unwrap().lower.to_string(),"-0.2");
 assert!(ledger.fund_account_analysis(&["OTHER".into()],&histories,None,None).is_err());drop(ledger);
 let mut reopened=Ledger::open_identity(&finance,keys.clone(),&grant).unwrap();assert_eq!(reopened.fund_account_analysis(&[account.clone()],&histories,None,None).unwrap().rows[0].profit.unwrap().to_string(),"12");drop(reopened);
 let other=fixture::profile(&"2".repeat(32));let grant=identity.save_verified(&other,"OTHER",&fixture::session(&other)).unwrap();let mut isolated=Ledger::open_identity(&finance,keys,&grant).unwrap();assert!(isolated.fund_account_analysis(&[account],&histories,None,None).is_err());
}
