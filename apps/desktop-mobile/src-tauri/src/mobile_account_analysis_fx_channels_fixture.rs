//! Isolated production Finance contract: five institutions plus original USD cash.
use super::*;
use nanfeng_storage::{ledger_workflow::{Ledger, Input}, financial_summary::Report};
const DAY: i64 = 86_400_000;
fn day(s: &str) -> i64 { chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis() }
fn analyze(open: &mut public_source_fixture::Opened, summary: &Report, accounts: &[String], timings: &mut Vec<Value>, label: &str) -> Value {
    let start = std::time::Instant::now();
    let report = send(open, F::FundLedgerAccountAnalysis { risk_reference: None, nav_source: None, benchmark_histories: vec![], summary: Box::new(summary.clone()), accounts: accounts.to_vec(), from_date: None, to_date: None })["fund_account_analysis"].clone();
    let ms = start.elapsed().as_millis(); eprintln!("FX channel {label}: {ms}ms");
    timings.push(json!({"label":label,"elapsed_ms":ms})); report
}
pub(super) fn run() -> Value {
    let varying = std::env::var_os("NANFENG_ACCOUNT_FX_VARYING").is_some();
    assert!(!varying || (std::env::var_os("NANFENG_ACCOUNT_FX_CLASSIFICATION").is_none() && std::env::var_os("NANFENG_ACCOUNT_FX_DISCLOSURE").is_none()), "varying FX is an independent scenario");
    let (cash_nav,cash_value,cash_profit,usd_cash,security_nav,security_cash,security_profit,security_value,sold_cash) = if varying {("3340","1800","240","800","3356","1640","256","176","1816")}else{("3240","1700","140","700","3254","1560","154","154","1714")};
    let mut open = public_source_fixture::open(); drop(open.runtime);
    let mut cache = nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();
    let grant = cache.offline(&profile().key()).unwrap(); drop(cache);
    let mut ledger = Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
    let (_, cny, accounts) = channels_fixture::arrange(&mut ledger);
    let mut clock = day("2026-02-04");
    let p = ledger.preview_mapped(Input::Account { label:"synthetic USD cash100".into(), opening:"100".parse().unwrap(), opening_ms:day("2026-01-01"), evidence:"independent USD cash owner".into() },clock,Some("USD".into()),None).unwrap();
    clock+=1; let usd = ledger.confirm(&p.token,clock).unwrap().result.account.id;
    let original = &cny.fund_portfolio.as_ref().unwrap().scope;
    let mut cash = original.cash_accounts.clone(); cash.push(usd.clone());
    clock+=1; let draft = ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft { label:"five channels plus CNY and USD cash".into(),cash_accounts:cash,groups:original.groups.iter().map(|g|g.id.clone()).collect(),reason:"independent original-currency cash and exact FX proof".into() },clock).unwrap();
    clock+=1; let scope = ledger.finish_fund_portfolio_scope(&draft,true,clock).unwrap().unwrap();
    clock+=1; ledger.record_account_principal(&"b2".repeat(16),&scope.id,"CNY",nanfeng_core::account_analysis::principal::SourceHistory { start_date:"2026-01-02".into(),through_date:Some("2026-01-05".into()),opening:"3100".parse().unwrap(),flows:vec![] },"explicit CNY principal2400 plus USD100 at independently confirmed rate7",true,clock).unwrap();
    let mut query=cny.query.clone(); query.fund_scope.as_mut().unwrap().id=scope.id; query.known_ms=clock+1;
    let missing=ledger.reporting_summary(&query).unwrap();
    assert!(missing.total.is_none(),"USD without an FX receipt cannot be treated as CNY");
    let missing_bytes=serde_json::to_vec(&missing).unwrap();
    for date in ["2026-01-02","2026-01-05"] {
        clock+=1; let raw=serde_json::to_vec(&json!({"base":"USD","quote":"CNY","rate":if varying && date=="2026-01-05"{"8"}else{"7"},"effective_ms":day(date)+DAY-1,"source":"independent fixed USD/CNY receipt","status":"official","timezone":"UTC","offset":0,"market_date":date,"session":"trading"})).unwrap();
        ledger.archive_fx_file(&raw,"isolated explicit source, no network".into(),true,clock).unwrap();
    }
    query.known_ms=clock+1; let complete=ledger.reporting_summary(&query).unwrap();
    assert_eq!(complete.total.unwrap().to_string(),cash_nav);
    let fx_sources=ledger.summary_fx_sources(&complete).unwrap();
    let usd_security=if std::env::var_os("NANFENG_ACCOUNT_FX_SECURITY").is_some(){
        use nanfeng_core::{securities::InstrumentKind,trade_executions::TradeSide,market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation},market_prices::{PriceStatus,Interval},market_sessions::MarketSessionStatus};
        clock+=1;let sec=ledger.define_security("SYN_FX_SECURITY","XNAS","USD","独立美元证券","independent original USD security identity",InstrumentKind::Stock,"UTC",day("2026-01-01"),clock).unwrap();
        clock+=1;let at=day("2026-01-02")+3_600_000;let buy=ledger.preview_mapped(Input::Trade{account:usd.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"0".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:at,settlement_ms:at,evidence:"independent USD cash purchase, no external flow".into()},clock,None,Some(sec.listing.clone())).unwrap();clock+=1;ledger.confirm(&buy.token,clock).unwrap();
        for (date,price) in [("2026-01-02","10"),("2026-01-05","11")]{
            for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:day(date)+43_200_000,price:Some(price.parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:day(date)+43_200_000,status:MarketSessionStatus::Trading})]{
                clock+=1;ledger.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:"Synthetic original USD security history".into(),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31")+DAY-1,delay_ms:Some(50)},serde_json::to_vec(&wire).unwrap(),clock).unwrap();
            }
        }
        let mut q=complete.query.clone();q.known_ms=clock+1;let report=ledger.reporting_summary(&q).unwrap();
        if report.total.is_none(){let out=std::path::PathBuf::from(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap()).with_file_name("native-fx-security-summary-red.json");std::fs::write(out,serde_json::to_vec_pretty(&report).unwrap()).unwrap();for r in &report.rows{eprintln!("USD security diagnostic {} {} cash={:?} holdings={:?} issues={:?}",r.label,r.currency,r.cash,r.holdings,r.issues);}}
        assert_eq!(report.total.map(|v|v.to_string()),Some(security_nav.into()));
        clock+=1;let at=day("2026-01-05")+72_000_000;let sell=ledger.preview_mapped(Input::Trade{account:usd.clone(),side:TradeSide::Sell,quantity:"2".parse().unwrap(),price:"11".parse().unwrap(),fee:"0".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:at,settlement_ms:at,evidence:"independent full USD position liquidation into its original cash owner".into()},clock,None,Some(sec.listing.clone())).unwrap();clock+=1;ledger.confirm(&sell.token,clock).unwrap();q.known_ms=clock+1;let sold=ledger.reporting_summary(&q).unwrap();assert_eq!(sold.total.map(|v|v.to_string()),Some(security_nav.into()));
        let ordinary=if std::env::var_os("NANFENG_ACCOUNT_FX_ORDINARY").is_some() {
            let mut cash_accounts=original.cash_accounts.clone();cash_accounts.push(usd.clone());
            clock+=1;let draft=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"independent ordinary cash and USD security".into(),cash_accounts,groups:vec![],reason:"explicit ordinary-only comparison, never borrow fund principal".into()},clock).unwrap();
            clock+=1;let ordinary=ledger.finish_fund_portfolio_scope(&draft,true,clock).unwrap().unwrap();
            clock+=1;ledger.record_account_principal(&"b3".repeat(16),&ordinary.id,"CNY",nanfeng_core::account_analysis::principal::SourceHistory{start_date:"2026-01-03".into(),through_date:Some("2026-01-05".into()),opening:"1700".parse().unwrap(),flows:vec![]},"original CNY1000 and USD100 at explicit opening FX7; fund positions excluded",true,clock).unwrap();
            let mut q=sold.query.clone();q.fund_scope.as_mut().unwrap().id=ordinary.id;q.known_ms=clock+1;
            Some(ledger.reporting_summary(&q).unwrap())
        }else{None};
        Some((report,sec.instrument,sold,ordinary))
    }else{None};
    drop(ledger);
    open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap(); open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
    let mut timings=vec![];
    let absent=analyze(&mut open,&missing,&accounts,&mut timings,"missing-original-prefix");
    assert!(absent["allocation"]["net_assets"].is_null()); assert!(absent["allocation"]["cash"].is_null()); assert!(absent["principal_return"]["net_profit"].is_null());
    let current=analyze(&mut open,&complete,&accounts,&mut timings,"complete-full-scope");
    assert_eq!(current["allocation"]["currency"],"CNY"); assert_eq!(current["allocation"]["net_assets"],cash_nav); assert_eq!(current["allocation"]["cash"],cash_value);
    assert_eq!(current["principal_return"]["principal"],"3100"); assert_eq!(current["principal_return"]["net_profit"],cash_profit);
    let usd_row=current["allocation"]["entries"].as_array().unwrap().iter().find(|e|e["currency"]=="USD"&&e["kind"]=="cash").unwrap(); assert_eq!(usd_row["value"],usd_cash);
    let child=analyze(&mut open,&complete,&accounts[..1],&mut timings,"child-scope");
    assert!(child["principal_return"]["principal"].is_null()); assert!(child["allocation"]["entries"].as_array().unwrap().iter().all(|e|e["kind"]!="cash"));
    assert_eq!(serde_json::to_vec(&missing).unwrap(),missing_bytes);
    drop(open.runtime); open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap(); open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
    assert_eq!(analyze(&mut open,&missing,&accounts,&mut timings,"reopen-missing"),absent);
    assert_eq!(analyze(&mut open,&complete,&accounts,&mut timings,"reopen-complete"),current);
    let original_report=analyze(&mut open,&cny,&accounts,&mut timings,"original-cny");
    assert_eq!(original_report["allocation"]["net_assets"],"2540"); assert_eq!(original_report["principal_return"]["principal"],"2400");
    let security=if let Some((summary,instrument,sold_summary,ordinary_summary))=usd_security{
        let report=analyze(&mut open,&summary,&accounts,&mut timings,"USD-security-full");
        assert_eq!(report["allocation"]["net_assets"],security_nav);assert_eq!(report["allocation"]["cash"],security_cash);assert_eq!(report["principal_return"]["principal"],"3100");assert_eq!(report["principal_return"]["net_profit"],security_profit);
        assert_eq!(report["rows"].as_array().unwrap().len(),15);let row=report["rows"].as_array().unwrap().iter().find(|r|r["category"]!="FUND").unwrap();assert_eq!(row["currency"],"USD");assert_eq!(row["profit"],"2");
        let allocation=report["allocation"]["entries"].as_array().unwrap().iter().find(|e|e["kind"]=="stock").unwrap();assert_eq!(allocation["currency"],"USD");assert_eq!(allocation["value"],security_value);
        assert_eq!(report["performance"]["points"].as_array().unwrap().last().unwrap()["net_assets"],security_nav);
        assert_eq!(analyze(&mut open,&complete,&accounts,&mut timings,"USD-security-old-source"),current);
        drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;assert_eq!(analyze(&mut open,&summary,&accounts,&mut timings,"USD-security-reopen"),report);
        let sold=analyze(&mut open,&sold_summary,&accounts,&mut timings,"USD-security-closed");
        let closed=sold["rows"].as_array().unwrap().iter().find(|r|r["category"]!="FUND").unwrap();assert_eq!(closed["closed"],true);assert_eq!(closed["profit"],"2");assert_eq!(closed["value"],"0");assert_eq!(sold["allocation"]["cash"],sold_cash);assert_eq!(sold["allocation"]["net_assets"],security_nav);assert_eq!(sold["principal_return"]["net_profit"],security_profit);
        assert_eq!(analyze(&mut open,&summary,&accounts,&mut timings,"USD-security-open-frozen"),report);
        drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;assert_eq!(analyze(&mut open,&sold_summary,&accounts,&mut timings,"USD-security-closed-reopen"),sold);
        let ordinary=if let Some(ref summary)=ordinary_summary {
            let accounts=summary.fund_portfolio.as_ref().unwrap().scope.cash_accounts.clone();
            let read=|open:&mut public_source_fixture::Opened|send(open,F::LedgerSecurityAccountAnalysis{summary:Box::new(summary.clone()),accounts:accounts.clone(),from_date:Some("2026-01-03".into()),to_date:Some("2026-01-05".into()),benchmark_histories:vec![],risk_reference:None})["ledger_security_account_analysis"].clone();
            let result=read(&mut open);assert_eq!(result["allocation"]["net_assets"],if varying{"1816"}else{"1714"});assert_eq!(result["principal_return"]["principal"],"1700");assert_eq!(result["principal_return"]["net_profit"],if varying{"116"}else{"14"});
            let month=&result["calendar"]["months"][0];assert_eq!(month["profit"],if varying{"116"}else{"14"});assert_eq!(month["fx_split"]["fx_change"],if varying{"100"}else{"0"});assert_eq!(month["fx_split"]["native_change_at_closing_rate"],if varying{"16"}else{"14"});assert!(month["fx_split"]["issue"].is_null());assert_eq!(result["rows"][0]["profit"],"2");
            drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;assert_eq!(read(&mut open),result);result
        }else{Value::Null};
        json!({"summary":summary,"current":report,"instrument":instrument,"sold_summary":sold_summary,"sold":sold,"ordinary_summary":ordinary_summary,"ordinary":ordinary})
    }else{Value::Null};
    if varying {
        for (r,native) in [(&current,"0"),(&security["current"],"16"),(&security["sold"],"16")] {
            if r.is_null(){continue}
            let month=&r["calendar"]["months"][0];assert_eq!(month["fx_split"]["fx_change"],"100");assert_eq!(month["fx_split"]["native_change_at_closing_rate"],native);assert!(month["fx_split"]["issue"].is_null());
            for row in r["rows"].as_array().unwrap().iter().filter(|r|r["currency"]=="USD") {assert_eq!(row["profit"],"2");assert_eq!(row["reporting_profit"]["conversion"]["amount"],"16");assert_eq!(row["reporting_profit"]["conversion"]["request"]["quote"],"CNY");assert!(!row["reporting_profit"]["conversion"]["observation_ids"].as_array().unwrap().is_empty());}
        }
    }
    let classifications=if std::env::var_os("NANFENG_ACCOUNT_FX_CLASSIFICATION").is_some(){
        let groups=&complete.fund_portfolio.as_ref().unwrap().scope.groups;
        for (n,group) in groups.iter().enumerate(){
            let observation=nanfeng_storage::account_analysis::classification::Observation{id:format!("{:032x}",7300+n),account:group.account.clone(),target:group.id.clone(),kind:"fund".into(),effective_ms:day("2026-01-02"),market:"合成多市场".into(),industry:"合成行业".into(),source:format!("Synthetic five-channel factsheet {}",n+1),evidence_fingerprint:format!("{:064x}",7300+n),published_ms:day("2026-01-03"),collected_ms:day("2026-01-04")};
            assert_eq!(send(&mut open,F::AssetClassificationRecord{observation:observation.clone(),confirmed:true})["asset_classification_id"],observation.id);
            if n==0{assert_eq!(send(&mut open,F::AssetClassificationRecord{observation:observation.clone(),confirmed:true})["asset_classification_id"],observation.id);}
        }
        let mut q=complete.query.clone();q.known_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64+1000;
        let summary:Report=serde_json::from_value(send(&mut open,F::SummaryRead{query:q})["summary"].clone()).unwrap();
        let classified=analyze(&mut open,&summary,&accounts,&mut timings,"classified-full-scope");
        assert_eq!(classified["allocation"]["classifications"].as_array().unwrap().len(),14);
        for dimension in ["market","industry"]{assert_eq!(classified["allocation"]["dimensions"][dimension].as_array().unwrap().iter().find(|r|r["name"]==if dimension=="market"{"合成多市场"}else{"合成行业"}).unwrap()["value"],"1540");}
        assert_eq!(classified["allocation"]["net_assets"],"3240");assert_eq!(classified["allocation"]["cash"],"1700");assert_eq!(classified["principal_return"]["net_profit"],"140");
        let child=analyze(&mut open,&summary,&accounts[..1],&mut timings,"classified-child");
        assert!(child["allocation"]["classifications"].as_array().unwrap().iter().all(|r|r["account"]==accounts[0]));assert!(child["allocation"]["entries"].as_array().unwrap().iter().all(|r|r["kind"]!="cash"));
        assert_eq!(analyze(&mut open,&complete,&accounts,&mut timings,"preclassification-frozen"),current);
        drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
        assert_eq!(analyze(&mut open,&summary,&accounts,&mut timings,"classified-reopen"),classified);
        json!({"summary":summary,"current":classified,"child":child})
    }else{Value::Null};
    let disclosures=if std::env::var_os("NANFENG_ACCOUNT_FX_DISCLOSURE").is_some(){
        drop(open.runtime);let mut ledger=Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
        let now=complete.query.known_ms;
        let mut define=|code:&str,kind|ledger.define_security(code,"XNAS","USD",code,"independent synthetic disclosure identity",kind,"America/New_York",1,now).unwrap();
        let a=define("SYN_FX_LEAF_A",nanfeng_core::securities::InstrumentKind::Stock);let b=define("SYN_FX_LEAF_B",nanfeng_core::securities::InstrumentKind::Stock);let nested=define("SYN_FX_CHILD",nanfeng_core::securities::InstrumentKind::Etf);
        let root=&complete.fund_portfolio.as_ref().unwrap().scope.groups[0];
        let component=|instrument:String,weight:&str,nested_fund|nanfeng_core::fund_overlap::FundComponent{instrument,nav_weight:Some(weight.parse().unwrap()),nested_fund};
        let top=vec![component(a.instrument.clone(),"0.6",None),component(nested.instrument.clone(),"0.4",Some(nanfeng_core::fund_overlap::NestedFundIdentity{catalog:nested.catalog.clone(),fund:nested.instrument.clone()}))];
        let bottom=vec![component(a.instrument.clone(),"0.5",None),component(b.instrument.clone(),"0.5",None)];
        let mut partial=None;
        for (fund_catalog,fund,key,mut components) in [(Some(root.catalog.clone()),root.fund.clone(),"root",top),(None,nested.instrument.clone(),"child",bottom)]{
            components.sort_by(|a,b|a.instrument.cmp(&b.instrument));
            let preview=ledger.prepare_fund_overlap_fact(nanfeng_storage::identity_fund_overlap::Draft::Disclosure(nanfeng_storage::identity_fund_overlap::DisclosureDraft{catalog:a.catalog.clone(),fund_catalog,fund,as_of_ms:day("2026-01-02"),published_ms:day("2026-01-03"),source:format!("Synthetic exact {key} same-time disclosure"),record_key:format!("FX-five-channel-{key}"),evidence:"independent literal holdings, not actual user disclosure".into(),coverage:nanfeng_core::fund_overlap::Coverage::Complete,quality:nanfeng_core::fund_overlap::DataQuality::Confirmed,components}),now).unwrap();
            ledger.finish_fund_overlap(&preview.token,true,true,now).unwrap();
            if key=="root"{let source=ledger.reporting_summary(&complete.query).unwrap();let report=serde_json::to_value(ledger.fund_ledger_account_analysis(&source,&accounts,None,None).unwrap()).unwrap();partial=Some((source,report));}
        }
        let summary=ledger.reporting_summary(&complete.query).unwrap();drop(ledger);
        open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
        assert_eq!(analyze(&mut open,&complete,&accounts,&mut timings,"same-time-disclosure-old"),current);
        let (partial_summary,partial_report)=partial.unwrap();assert_eq!(analyze(&mut open,&partial_summary,&accounts,&mut timings,"late-child-frozen-parent"),partial_report);
        let report=analyze(&mut open,&summary,&accounts,&mut timings,"recursive-disclosure-new");
        let lookthrough=report["allocation"]["lookthrough"].as_array().unwrap();assert!(!lookthrough.is_empty());
        let exact=lookthrough.iter().find(|d|d["group"]==root.id).unwrap();assert_eq!(exact["sources"].as_array().unwrap().len(),2);
        for (instrument,value) in [(&a.instrument,"88"),(&b.instrument,"22")]{assert_eq!(exact["underlying"].as_array().unwrap().iter().find(|c|c["instrument"]==*instrument).unwrap()["value"],value);}
        assert_eq!(report["allocation"]["net_assets"],"3240");assert_eq!(report["allocation"]["cash"],"1700");assert_eq!(report["principal_return"]["net_profit"],"140");
        drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
        assert_eq!(analyze(&mut open,&summary,&accounts,&mut timings,"recursive-disclosure-reopen"),report);
        assert_eq!(analyze(&mut open,&complete,&accounts,&mut timings,"disclosure-old-reopen"),current);
        assert_eq!(analyze(&mut open,&partial_summary,&accounts,&mut timings,"late-child-old-reopen"),partial_report);
        json!({"summary":summary,"current":report,"partial_summary":partial_summary,"partial":partial_report,"group":root.id,"leaf_a":a.instrument,"leaf_b":b.instrument,"same_known_ms":now})
    }else{Value::Null};
    json!({"synthetic_only":true,"opening_fx":"7","closing_fx":if varying{"8"}else{"7"},"missing":absent,"current":current,"child":child,"original":original_report,"missing_summary":missing,"complete_summary":complete,"fx_sources":fx_sources,"classifications":classifications,"disclosures":disclosures,"security":security,"timings":timings})
}
