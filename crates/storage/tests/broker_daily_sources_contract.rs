#[path = "../test-support/identity_fixture.rs"] mod identity_fixture;
use identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::{identity_workspace::IdentityCache,ledger_workflow::{Ledger,Input}};
use std::sync::Arc;
#[path="../../core/test-support/broker_pdf_fixture.rs"]mod pdf_fixture;

#[test]
fn official_analysis_sources_can_use_the_existing_broker_account_without_a_ledger_account() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("identity"), keys.clone()).unwrap();
    let profile = profile(&"1".repeat(32));
    let grant = cache.save_verified(&profile, "SYNTHETIC IDENTITY", &session(&profile)).unwrap();
    let finance = root.path().join("finance");
    std::fs::create_dir(&finance).unwrap();
    let mut ledger = Ledger::open_identity(&finance, keys.clone(), &grant).unwrap();
    assert!(ledger.accounts().unwrap().is_empty());
    assert!(ledger.broker_archive_account().unwrap().is_none());

    let broker = "U1234567";
    let request = nanfeng_storage::broker_months::Request {
        id: "2".repeat(32),
        account: broker.into(),
        period: "2026-10".into(),
        query_id: "900001".into(),
        credential: nanfeng_storage::broker_credentials::BrokerCredentialRef {
            owner: profile.user_id.clone(),
            id: "3".repeat(32),
            version: 1,
        },
        requested_ms: 1,
    };
    let flex = br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U1234567" fromDate="20261001" toDate="20261031"><AccountInformation accountId="U1234567" currency="USD"/><ChangeInNAV accountId="U1234567" fromDate="20261001" toDate="20261031" startingValue="100" endingValue="113"/><CashReport/><Trades/><OpenPositions/><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
    ledger.broker_month_prepare(request.clone()).unwrap();
    ledger.broker_month_start_send(&request.id).unwrap();
    ledger.broker_month_save_reference(&request.id, "123456789").unwrap();
    let original = ledger.broker_month_archive(&request.id, flex, 100).unwrap();
    assert!(ledger.broker_archive_account().unwrap().is_none());
    ledger.broker_month_display_read(&original.id).unwrap();
    let display = serde_json::to_value(ledger.broker_month_display_bootstrap().unwrap().unwrap()).unwrap();
    let account = display["archive_account"].as_str().expect("the visible broker account must be available for source archiving");
    let reloaded=ledger.broker_archive_account().unwrap().unwrap();
    assert_eq!((reloaded.id.as_str(),reloaded.broker.as_str()),(account,broker));
    let csv = raw();
    let pdf = pdf_fixture::activity_fixture("U***4567", "13.00");
    assert!(ledger.broker_pdf_preview(account, "U9934567", "2026-10", "original.pdf", &pdf).is_err());
    assert!(ledger.broker_daily_preview(&"f".repeat(32), broker, "original.csv", &csv).is_err());
    let preview = ledger.broker_pdf_preview(account, broker, "2026-10", "original.pdf", &pdf).unwrap();
    let archived = ledger.broker_pdf_archive(&preview.source, &preview.sha256, account, broker, "2026-10", "original.pdf", &pdf, true, 151).unwrap();
    assert!(ledger.broker_activity_sources().unwrap().reports.is_empty());
    assert!(ledger.broker_activity_bind(&preview.source, &archived.id, &archived.sha256, false, 152).is_err());
    ledger.broker_activity_bind(&preview.source, &archived.id, &archived.sha256, true, 152).unwrap();
    let preview = ledger.broker_daily_preview(account, broker, "original.csv", &csv).unwrap();
    assert!(ledger.broker_daily_archive(&preview.source, &preview.report.sha256, account, broker, "original.csv", &csv, false, 153).is_err());
    let twr = ledger.broker_daily_archive(&preview.source, &preview.report.sha256, account, broker, "original.csv", &csv, true, 153).unwrap();
    let mwr = String::from_utf8(csv).unwrap().replace(",TWR", ",MWR");
    let preview = ledger.broker_daily_preview(account, broker, "mwr.csv", mwr.as_bytes()).unwrap();
    ledger.broker_daily_archive(&preview.source, &preview.report.sha256, account, broker, "mwr.csv", mwr.as_bytes(), true, 154).unwrap();
    let daily_flex = br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U1234567" fromDate="20261001" toDate="20261001"><EquitySummaryInBase><EquitySummaryByReportDateInBase accountId="U1234567" reportDate="20261001" currency="USD" total="100.000000001"/></EquitySummaryInBase></FlexStatement></FlexStatements></FlexQueryResponse>"#;
    assert!(ledger.broker_flex_daily_preview(account, "U9934567", "daily.xml", daily_flex).is_err());
    let preview = ledger.broker_flex_daily_preview(account, broker, "daily.xml", daily_flex).unwrap();
    assert!(ledger.broker_flex_daily_archive(&preview.source, &preview.report.sha256, account, broker, "daily.xml", daily_flex, false, 155).is_err());
    let archived_flex = ledger.broker_flex_daily_archive(&preview.source, &preview.report.sha256, account, broker, "daily.xml", daily_flex, true, 155).unwrap();

    drop(ledger);
    let mut ledger = Ledger::open_identity(&finance, keys, &grant).unwrap();
    assert!(ledger.accounts().unwrap().is_empty());
    assert_eq!(ledger.broker_archive_account().unwrap().unwrap().id,account);
    let sources = ledger.broker_activity_sources().unwrap();
    assert_eq!(sources.reports.len(), 1);
    assert_eq!(sources.daily_sources.len(), 2);
    assert_eq!(ledger.broker_flex_daily_sources().unwrap().records[0].id, archived_flex.id);
    assert_eq!(ledger.broker_flex_daily_raw(&archived_flex.id).unwrap().as_slice(), daily_flex);
    let analysis = ledger.broker_daily_account_analysis(&twr.id, &sources.daily_source, None, None, &[]).unwrap();
    assert_eq!(analysis.account, broker);
    assert_eq!(analysis.activity_history[0].report.reported_twr_percent.to_string(), "13");
    assert_eq!(analysis.performance.points.len(), 1);
}


fn raw()->Vec<u8>{b"Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\nIntroduction,Data,Synthetic,U1234567,,USD,Individual,October 2026 (Daily),TWR\nAllocation by Asset Class,Header,Date,Equities,Cash,NAV\nAllocation by Asset Class,Data,20261001,80,20,100.000000001\nTime Period Performance Statistics,Header,Date,Account,Long,Short,Total\nTime Period Performance Statistics,Data,10/01/26,U1234567,0,-,0\nCumulative Performance Statistics,Header,Date,Account,Long,Short,Total\nCumulative Performance Statistics,Data,10/01/26,U1234567,0,-,0\n".to_vec()}
#[test]fn daily_source_uses_current_identity_and_exact_original_account(){
 let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let mut cache=IdentityCache::open(&root.path().join("identity"),keys.clone()).unwrap();let p=profile(&"1".repeat(32));let grant=cache.save_verified(&p,"SYNTHETIC IDENTITY ONLY",&session(&p)).unwrap();let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();let opening=ledger.preview(Input::Account{label:"Synthetic daily source".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC fixture only".into()},100).unwrap();let account=ledger.confirm(&opening.token,101).unwrap().result.account.id;
 let preview=ledger.broker_daily_preview(&account,"U1234567","synthetic.csv",&raw()).expect("explicit daily source preview");assert_eq!(preview.report.points[0].nav_text,"100.000000001");assert!(ledger.broker_daily_preview(&account,"U1234568","synthetic.csv",&raw()).is_err());assert!(ledger.broker_daily_preview(&"f".repeat(32),"U1234567","synthetic.csv",&raw()).is_err());
 let before=serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap();
 assert!(ledger.broker_daily_sources().unwrap().records.is_empty());assert!(ledger.broker_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","synthetic.csv",&raw(),false,150).is_err());
 let saved=ledger.broker_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","synthetic.csv",&raw(),true,150).expect("confirmed original save");assert_eq!(saved.version,1);assert_eq!(ledger.broker_daily_raw(&saved.id).unwrap().as_slice(),raw());assert_eq!(ledger.broker_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","synthetic.csv",&raw(),true,151).unwrap(),saved);assert_eq!(ledger.broker_daily_sources().unwrap().records.len(),1);assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(),before);

 let source=ledger.broker_daily_sources().unwrap().source;let standalone=ledger.broker_daily_account_analysis(&saved.id,&source,None,None,&[]).unwrap();assert_eq!(standalone.performance.points.len(),1);assert!(standalone.activity_history.is_empty());assert_eq!(standalone.local_account,account);assert!(ledger.broker_daily_account_analysis(&saved.id,"foreign",None,None,&[]).is_err());
 let pdf=pdf_fixture::activity_fixture("U***4567","13.00");let pv=ledger.broker_pdf_preview(&account,"U1234567","2026-10","synthetic.pdf",&pdf).unwrap();let pdf=ledger.broker_pdf_archive(&pv.source,&pv.sha256,&account,"U1234567","2026-10","synthetic.pdf",&pdf,true,151).unwrap();ledger.broker_activity_bind(&pv.source,&pdf.id,&pdf.sha256,true,152).unwrap();let sources=ledger.broker_activity_sources().unwrap();let analysis=ledger.broker_activity_analysis(&pdf.id,&sources.source,None,None,&[]).unwrap();assert!(analysis.performance.reported_daily.is_some(),"existing account analysis must consume daily sources");assert_eq!(analysis.calendar.days.len(),1);assert_eq!(analysis.performance.points[0].net_assets.unwrap().to_string(),"100.000000001");assert!(analysis.performance.points[0].profit.is_none());
 drop(ledger);let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(ledger.broker_daily_sources().unwrap().records[0],saved);assert_eq!(ledger.broker_daily_raw(&saved.id).unwrap().as_slice(),raw());
 let revised=String::from_utf8(raw()).unwrap().replace("100.000000001","100.000000002").into_bytes();let preview=ledger.broker_daily_preview(&account,"U1234567","revised.csv",&revised).unwrap();let newer=ledger.broker_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","revised.csv",&revised,true,152).unwrap();assert_eq!(newer.version,2);assert_eq!(ledger.broker_daily_sources().unwrap().records.len(),2);assert_eq!(ledger.broker_daily_raw(&saved.id).unwrap().as_slice(),raw());
 let source=ledger.broker_daily_sources().unwrap().source;assert_eq!(ledger.broker_daily_account_analysis(&saved.id,&source,None,None,&[]).unwrap().performance.points[0].net_assets.unwrap().to_string(),"100.000000001");assert_eq!(ledger.broker_daily_account_analysis(&newer.id,&source,None,None,&[]).unwrap().performance.points[0].net_assets.unwrap().to_string(),"100.000000002");
 let backups=root.path().join("backups");std::fs::create_dir(&backups).unwrap();let backup=ledger.backup_finance(&backups).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let encrypted=std::fs::read(&backup.package_path).unwrap();let(pending,preview_restore)=nanfeng_storage::financial_recovery::prepare(&root.path().join("restored"),&grant,&encrypted,&material,155).unwrap();let(mut readonly,_)=pending.confirm(&preview_restore.token,&grant,Arc::new(TestKeys::default()),156).unwrap();assert_eq!(readonly.broker_daily_sources().unwrap().records.len(),2);assert_eq!(readonly.broker_daily_raw(&saved.id).unwrap().as_slice(),raw());let restored_source=readonly.broker_daily_sources().unwrap().source;assert_eq!(serde_json::to_value(readonly.broker_daily_account_analysis(&saved.id,&restored_source,None,None,&[]).unwrap().performance).unwrap(),serde_json::to_value(ledger.broker_daily_account_analysis(&saved.id,&source,None,None,&[]).unwrap().performance).unwrap());assert!(readonly.broker_daily_archive(&preview.source,&preview.report.sha256,&account,"U1234567","revised.csv",&revised,true,157).is_err());

 let p2=profile(&"2".repeat(32));let grant2=cache.save_verified(&p2,"SECOND SYNTHETIC IDENTITY",&session(&p2)).unwrap();let mut foreign=Ledger::open_identity(&parent,keys,&grant2).unwrap();assert!(foreign.broker_daily_sources().unwrap().records.is_empty());assert!(foreign.broker_daily_raw(&saved.id).is_err());assert!(foreign.broker_daily_account_analysis(&saved.id,&source,None,None,&[]).is_err());

}
