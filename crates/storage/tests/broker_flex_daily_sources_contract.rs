#[path = "../test-support/identity_fixture.rs"] mod identity_fixture;
use identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input}};
use std::sync::Arc;
#[path="../../core/test-support/broker_pdf_fixture.rs"]mod pdf_fixture;


fn raw()->Vec<u8>{br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U1234567" fromDate="20261001" toDate="20261001"><EquitySummaryInBase><EquitySummaryByReportDateInBase accountId="U1234567" reportDate="20261001" currency="USD" total="100.000000001"/></EquitySummaryInBase></FlexStatement></FlexStatements></FlexQueryResponse>"#.to_vec()}
#[test]fn daily_source_uses_current_identity_and_exact_original_account(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC IDENTITY ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();let opening=ledger.preview(Input::Account{label:"Synthetic daily source".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC fixture only".into()},100).unwrap();let account=ledger.confirm(&opening.token,101).unwrap().result.account.id;
 let preview=ledger.broker_flex_daily_preview(&account,"U1234567","synthetic.xml",&raw()).expect("explicit daily source preview");assert!(serde_json::to_value(&preview).unwrap().get("report").is_none(),"wire preview must remain bounded and exclude full XML row dump");assert_eq!(serde_json::to_value(&preview).unwrap()["summary"]["days"],1);assert_eq!(preview.report.days[0].rows[0].attributes["total"],"100.000000001");assert!(ledger.broker_flex_daily_preview(&account,"U1234568","synthetic.xml",&raw()).is_err());assert!(ledger.broker_flex_daily_preview(&"f".repeat(32),"U1234567","synthetic.xml",&raw()).is_err());
 let before=serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap();
 assert!(ledger.broker_flex_daily_sources().unwrap().records.is_empty());assert!(ledger.broker_flex_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","synthetic.xml",&raw(),false,150).is_err());
 let saved=ledger.broker_flex_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","synthetic.xml",&raw(),true,150).expect("confirmed original save");assert_eq!(saved.version,1);assert_eq!(ledger.broker_flex_daily_raw(&saved.id).unwrap().as_slice(),raw());assert_eq!(ledger.broker_flex_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","synthetic.xml",&raw(),true,151).unwrap(),saved);assert_eq!(ledger.broker_flex_daily_sources().unwrap().records.len(),1);assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);

 drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(ledger.broker_flex_daily_sources().unwrap().records[0],saved);assert_eq!(ledger.broker_flex_daily_raw(&saved.id).unwrap().as_slice(),raw());
 let revised=String::from_utf8(raw()).unwrap().replace("100.000000001","100.000000002").into_bytes();let preview=ledger.broker_flex_daily_preview(&account,"U1234567","revised.xml",&revised).unwrap();let newer=ledger.broker_flex_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","revised.xml",&revised,true,152).unwrap();assert_eq!(newer.version,2);assert_eq!(ledger.broker_flex_daily_sources().unwrap().records.len(),2);assert_eq!(ledger.broker_flex_daily_raw(&saved.id).unwrap().as_slice(),raw());

 let pa_raw=b"Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\nIntroduction,Data,Synthetic,U1234567,,USD,Individual,October 2026 (Daily),TWR\nAllocation by Asset Class,Header,Date,Equities,Cash,NAV\nAllocation by Asset Class,Data,20261001,80,20,100.000000009\nAllocation by Asset Class,Data,20261002,82,20,102.000000009\nTime Period Performance Statistics,Header,Date,Account,Long,Short,Total\nTime Period Performance Statistics,Data,10/01/26,U1234567,0,-,0\nTime Period Performance Statistics,Data,10/02/26,U1234567,2,-,2\nCumulative Performance Statistics,Header,Date,Account,Long,Short,Total\nCumulative Performance Statistics,Data,10/01/26,U1234567,0,-,0\nCumulative Performance Statistics,Data,10/02/26,U1234567,2,-,2\n";
 let p=ledger.broker_daily_preview(&account,"U1234567","pa.csv",pa_raw).unwrap();let pa=ledger.broker_daily_archive(&p.source,&p.report.sha256,&account,"U1234567","pa.csv",pa_raw,true,153).unwrap();let flex_source=ledger.broker_flex_daily_sources().unwrap().source;
 let combined=ledger.broker_flex_daily_analysis(&saved.id,&flex_source,&pa.id,&p.source,None,None,&[]).unwrap();assert_eq!(combined.exposure.as_ref().expect("selected Flex source must own shared exposure").source_date,"2026-10-01");assert_eq!(combined.exposure.as_ref().unwrap().net_assets.unwrap().to_string(),"100.000000001");assert_eq!(combined.performance.points.len(),2);assert_eq!(combined.allocation.as_ref().unwrap().flex_source.as_ref().unwrap().date,"2026-10-01");let outside=ledger.broker_flex_daily_analysis(&saved.id,&flex_source,&pa.id,&p.source,Some("2026-10-02"),Some("2026-10-02"),&[]).expect("a selected asset version without overlap cannot discard valid PA returns");assert!(outside.allocation.is_none()&&outside.exposure.is_none(),"never backfill an asset day outside selected actual PA dates");let own=outside.performance.reported_daily.as_ref().unwrap();assert_eq!(own.points.len(),1);assert_eq!(own.points[0].twr.as_ref().unwrap().lower.to_string(),"0.02");assert_eq!(own.flex_amounts.as_ref().unwrap().sha256,saved.sha256);assert!(own.flex_amounts.as_ref().unwrap().days.is_empty());assert_eq!(outside.flex_history.as_ref().unwrap().sha256,saved.sha256);assert!(outside.flex_history.as_ref().unwrap().dates.is_empty());assert_eq!(combined.performance.points[0].net_assets.unwrap().to_string(),"100.000000009");assert_eq!(combined.allocation.unwrap().net_assets.unwrap().to_string(),"100.000000001","Flex and PA retain independent original precision without adjustment");
 assert!(ledger.broker_flex_daily_analysis(&saved.id,"foreign",&pa.id,&p.source,None,None,&[]).is_err());
 let attributes=nanfeng_core::broker_flex_daily::amounts::COMPONENTS.iter().map(|key|format!("{key}=\"{}\"",match *key{"mtm"=>"19","dividends"=>"3","commissions"=>"-2",_=>"0"})).collect::<Vec<_>>().join(" ");
 let exact=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U1234567" fromDate="20261001" toDate="20261001"><ChangeInNAV currency="USD" fromDate="20261001" toDate="20261001" startingValue="100" endingValue="120" {attributes}/><EquitySummaryInBase><EquitySummaryByReportDateInBase currency="USD" reportDate="20260930" total="100"/><EquitySummaryByReportDateInBase currency="USD" reportDate="20261001" total="120"/></EquitySummaryInBase><CashReport><CashReportCurrency currency="BASE_SUMMARY" levelOfDetail="BaseCurrency" fromDate="20261001" toDate="20261001" depositWithdrawals="0" accountTransfers="0" internalTransfers="0" commissions="-2"/></CashReport><SecuritiesInfo><SecurityInfo conid="12345" assetCategory="STK" subCategory="ETF" multiplier="1" currency="HKD" symbol="ABC" description="SOURCE ETF" securityID="HK0000000001" securityIDType="ISIN"/></SecuritiesInfo><CashTransactions><CashTransaction conid="12345" assetCategory="STK" subCategory="ETF" multiplier="1" currency="HKD" symbol="ABC" securityID="HK0000000001" securityIDType="ISIN" type="Dividends" amount="24" fxRateToBase="0.125" reportDate="20261001" dateTime="20260930" settleDate="20261003" availableForTradingDate="20261004" transactionID="cash1"/></CashTransactions><Trades><Trade conid="12345" assetCategory="STK" subCategory="ETF" multiplier="1" currency="HKD" symbol="ABC" securityID="HK0000000001" securityIDType="ISIN" quantity="2" tradePrice="100" tradeMoney="200" proceeds="-200" netCash="-201" fifoPnlRealized="77.77" ibCommissionCurrency="USD" ibCommission="-2" reportDate="20261001" tradeDate="20261001" dateTime="20260930;23:30:00 EDT" settleDateTarget="20261003" buySell="BUY" tradeID="trade1" ibExecID="exec1" levelOfDetail="EXECUTION"/></Trades></FlexStatement></FlexStatements></FlexQueryResponse>"#).into_bytes();
 let ep=ledger.broker_flex_daily_preview(&account,"U1234567","amounts.xml",&exact).unwrap();let ea=ledger.broker_flex_daily_archive(&ep.source,&ep.summary.sha256,&account,"U1234567","amounts.xml",&exact,true,154).unwrap();
 let amount_analysis=ledger.broker_flex_daily_analysis(&ea.id,&ep.source,&pa.id,&p.source,None,None,&[]).unwrap();let expected_amounts=serde_json::to_value(&amount_analysis).unwrap();
 assert_eq!(amount_analysis.rows.len(),1,"exact source security execution must reach original shared security detail");let execution=&amount_analysis.rows[0];assert!(execution.profit.is_none()&&execution.realized.is_none()&&execution.fees.is_none());let history=serde_json::to_value(execution).unwrap();assert_eq!(history["flex_history"]["executions"][0]["row"]["attributes"]["fifoPnlRealized"],"77.77");assert_eq!(history["flex_history"]["executions"][0]["row"]["attributes"]["dateTime"],"20260930;23:30:00 EDT");assert_eq!(history["flex_history"]["cash"][0]["row"]["attributes"]["amount"],"24");assert_eq!(execution.currency,"HKD");assert_eq!(execution.category,"ETF");
 assert_eq!(amount_analysis.performance.points[0].profit.unwrap().to_string(),"20");assert!(amount_analysis.performance.points[1].profit.is_none());assert_eq!(amount_analysis.calendar.days[0].profit.unwrap().to_string(),"20");assert!(amount_analysis.calendar.stage[0].profit.is_none());assert_eq!(amount_analysis.performance.points[0].net_assets.unwrap().to_string(),"100.000000009");assert_eq!(amount_analysis.performance.reported_daily.as_ref().unwrap().flex_amounts.as_ref().unwrap().sha256,ea.sha256);
 assert_eq!(amount_analysis.performance.reported_daily.as_ref().unwrap().points.iter().map(|p|p.twr.clone()).collect::<Vec<_>>().len(),2);
 drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();let fresh_flex=ledger.broker_flex_daily_sources().unwrap().source;let fresh_pa=ledger.broker_daily_sources().unwrap().source;
 assert_eq!(serde_json::to_value(ledger.broker_flex_daily_analysis(&saved.id,&fresh_flex,&pa.id,&fresh_pa,Some("2026-10-02"),Some("2026-10-02"),&[]).unwrap()).unwrap(),serde_json::to_value(&outside).unwrap(),"empty asset coverage and available PA rates survive cold reopen");
 let backups=root.path().join("backups");std::fs::create_dir(&backups).unwrap();let backup=ledger.backup_finance(&backups).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let encrypted=std::fs::read(&backup.package_path).unwrap();let(pending,preview_restore)=nanfeng_storage::financial_recovery::prepare(&root.path().join("restored"),&grant,&encrypted,&material,155).unwrap();let(mut readonly,_)=pending.confirm(&preview_restore.token,&grant,Arc::new(TestKeys::default()),156).unwrap();assert_eq!(readonly.broker_flex_daily_sources().unwrap().records.len(),3);assert_eq!(readonly.broker_flex_daily_raw(&saved.id).unwrap().as_slice(),raw());assert_eq!(readonly.broker_flex_daily_report(&saved.id).unwrap(),ledger.broker_flex_daily_report(&saved.id).unwrap());let restored_flex=readonly.broker_flex_daily_sources().unwrap().source;let restored_pa=readonly.broker_daily_sources().unwrap().source;assert_eq!(serde_json::to_value(readonly.broker_flex_daily_analysis(&ea.id,&restored_flex,&pa.id,&restored_pa,None,None,&[]).unwrap()).unwrap(),expected_amounts);assert_eq!(serde_json::to_value(readonly.broker_flex_daily_analysis(&saved.id,&restored_flex,&pa.id,&restored_pa,Some("2026-10-02"),Some("2026-10-02"),&[]).unwrap()).unwrap(),serde_json::to_value(&outside).unwrap(),"read-only backup restore retains source gaps and PA rates");assert!(readonly.broker_flex_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","revised.xml",&revised,true,157).is_err());

 let full=String::from_utf8(exact).unwrap()
  .replacen(r#"<FlexStatements count="1">"#,r#"<FlexStatements count="2">"#,1)
  .replacen("</FlexStatements>",r#"<FlexStatement accountId="U1234567" fromDate="20261002" toDate="20261002"><EquitySummaryInBase><EquitySummaryByReportDateInBase currency="USD" reportDate="20261002" total="120"/></EquitySummaryInBase></FlexStatement></FlexStatements>"#,1);
 let full_preview=ledger.broker_flex_daily_preview(&account,"U1234567","two-day.xml",full.as_bytes()).unwrap();
 let full_archive=ledger.broker_flex_daily_archive(&full_preview.source,&full_preview.summary.sha256,&account,"U1234567","two-day.xml",full.as_bytes(),true,158).unwrap();
 let automatic=ledger.broker_daily_account_analysis(&pa.id,&fresh_pa,None,None,&[]).unwrap();
 assert_eq!(automatic.performance.points[0].profit.unwrap().to_string(),"20");
 assert!(automatic.performance.points[1].profit.is_none());
 assert_eq!(automatic.performance.reported_daily.as_ref().unwrap().flex_amounts.as_ref().unwrap().sha256,full_archive.sha256);


 // A separate, confirmed daily report can be newer than the selected PA export.
 let components = nanfeng_core::broker_flex_daily::amounts::COMPONENTS.iter()
  .map(|key| format!(r#"{key}="{}""#, if *key == "mtm" { "8" } else { "0" }))
  .collect::<Vec<_>>().join(" ");
 let recent = format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1">
 <FlexStatement accountId="U1234567" fromDate="20261005" toDate="20261005">
 <ChangeInNAV currency="USD" fromDate="20261005" toDate="20261005" startingValue="102" endingValue="110" {components}/>
 <EquitySummaryInBase><EquitySummaryByReportDateInBase currency="USD" reportDate="20261002" total="102"/><EquitySummaryByReportDateInBase currency="USD" reportDate="20261005" total="110"/></EquitySummaryInBase>
 <CashReport><CashReportCurrency currency="BASE_SUMMARY" levelOfDetail="BaseCurrency" fromDate="20261005" toDate="20261005" depositWithdrawals="0" accountTransfers="0" internalTransfers="0" commissions="0"/></CashReport>
 <CashTransactions/><Trades/>
 </FlexStatement></FlexStatements></FlexQueryResponse>"#);
 let preview = ledger.broker_flex_daily_preview(&account, "U1234567", "recent.xml", recent.as_bytes()).unwrap();
 let recent = ledger.broker_flex_daily_archive(&preview.source, &preview.summary.sha256, &account, "U1234567", "recent.xml", recent.as_bytes(), true, 159).unwrap();
 let automatic = ledger.broker_daily_account_analysis(&pa.id, &fresh_pa, None, None, &[]).unwrap();
 assert_eq!(automatic.to_date.as_deref(), Some("2026-10-05"), "the ordinary analysis entry must extend beyond the old PA export");
 assert_eq!(automatic.performance.reported_daily.as_ref().unwrap().points.len(), 2);
 assert_eq!(automatic.calendar.days.last().unwrap().profit.unwrap().to_string(), "8");
 assert_eq!(automatic.performance.points[0].profit.unwrap().to_string(), "20", "the historical amount remains available");
 assert!(automatic.performance.points.last().unwrap().profit.is_none(), "an unresolved intervening date prevents cumulative return");
 assert!(automatic.calendar.stage[0].profit.is_none(), "the stage cannot sum across an unresolved day");
 let explicit = ledger.broker_flex_daily_analysis(&recent.id, &preview.source, &pa.id, &fresh_pa, Some("2026-10-05"), Some("2026-10-05"), &[]).unwrap();
 assert_eq!(explicit.to_date.as_deref(), Some("2026-10-05"));
 assert_eq!(explicit.performance.points[0].net_assets.unwrap().to_string(), "110");
 assert_eq!(explicit.performance.points[0].profit.unwrap().to_string(), "8");
 assert!(explicit.performance.reported_daily.as_ref().unwrap().points.is_empty());
 assert_eq!(explicit.calendar.days[0].profit.unwrap().to_string(), "8");
 assert_eq!(explicit.calendar.stage[0].profit.unwrap().to_string(), "8");
 assert!(explicit.calendar.days[0].twr.is_none());
 assert_eq!(explicit.exposure.as_ref().unwrap().source_date, "2026-10-05");
 assert_eq!(explicit.flex_history.as_ref().unwrap().dates, ["2026-10-05"]);


 let first_replay = serde_json::to_value(&automatic).unwrap();
 drop(ledger);
 let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
 let fresh_pa = ledger.broker_daily_sources().unwrap().source;
 let replay = ledger.broker_daily_account_analysis(&pa.id, &fresh_pa, None, None, &[]).unwrap();
 assert_eq!(serde_json::to_value(replay).unwrap(), first_replay, "new dates are available after reopening the encrypted ledger");
 let changed = ledger.broker_flex_daily_raw(&recent.id).unwrap();
 let changed = std::str::from_utf8(&changed).unwrap().replace(r#"mtm="8""#, r#"mtm="7""#);
 let revision = ledger.broker_flex_daily_preview(&account, "U1234567", "recent-revision.xml", changed.as_bytes()).unwrap();
 ledger.broker_flex_daily_archive(&revision.source, &revision.summary.sha256, &account, "U1234567", "recent-revision.xml", changed.as_bytes(), true, 160).unwrap();
 let unresolved = ledger.broker_daily_account_analysis(&pa.id, &fresh_pa, None, None, &[]).unwrap();
 assert_eq!(unresolved.to_date.as_deref(), Some("2026-10-02"), "a competing source revision must not select a winner without review");
 let chosen = ledger.broker_flex_daily_analysis(&recent.id, &preview.source, &pa.id, &fresh_pa, Some("2026-10-05"), Some("2026-10-05"), &[]).unwrap();
 assert_eq!(chosen.calendar.days[0].profit.unwrap().to_string(), "8", "explicit selection still reads the original immutable version");


 let one_day = ledger.broker_flex_daily_raw(&recent.id).unwrap();
 let one_day = std::str::from_utf8(&one_day).unwrap();
 let (header, body) = one_day.split_once(r#"<FlexStatements count="1">"#).unwrap();
 let (first, footer) = body.split_once("</FlexStatements>").unwrap();
 let second = first.replace("20261005","20261006").replace("20261002","20261005")
  .replace(r#"startingValue="102""#,r#"startingValue="110""#)
  .replace(r#"endingValue="110""#,r#"endingValue="114""#)
  .replace(r#"total="110""#,r#"total="114""#)
  .replace(r#"total="102""#,r#"total="110""#)
  .replace(r#"mtm="8""#,r#"mtm="4""#);
 let pair = format!(r#"{header}<FlexStatements count="2">{first}{second}</FlexStatements>{footer}"#);
 let preview = ledger.broker_flex_daily_preview(&account, "U1234567", "continuous.xml", pair.as_bytes()).unwrap();
 let pair = ledger.broker_flex_daily_archive(&preview.source, &preview.summary.sha256, &account, "U1234567", "continuous.xml", pair.as_bytes(), true, 161).unwrap();
 let continuous = ledger.broker_flex_daily_analysis(&pair.id, &preview.source, &pa.id, &fresh_pa, Some("2026-10-05"), Some("2026-10-06"), &[]).unwrap();
 assert_eq!(continuous.calendar.days[1].profit.unwrap().to_string(), "4");
 assert_eq!(continuous.performance.points[1].profit.unwrap().to_string(), "12");
 assert_eq!(continuous.calendar.stage[0].profit.unwrap().to_string(), "12");
 assert_eq!(continuous.calendar.months[0].profit.unwrap().to_string(), "12");
 assert!(continuous.calendar.stage[0].twr.is_none());

 let p2=profile(&"2".repeat(32));let grant2=cache.save_verified(&p2,"SECOND SYNTHETIC IDENTITY",&session(&p2)).unwrap();let mut foreign=Ledger::open_identity(&parent,keys,&grant2).unwrap();assert!(foreign.broker_flex_daily_sources().unwrap().records.is_empty());assert!(foreign.broker_flex_daily_raw(&saved.id).is_err());assert!(foreign.broker_flex_daily_report(&saved.id).is_err());

}
