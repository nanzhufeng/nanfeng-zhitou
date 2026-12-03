//! Independent mixed-scope QDII cash examples, through the original Ledger owner.
use super::*;
use nanfeng_core::{trade_executions::TradeSide, market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation}, market_prices::{PriceStatus,Interval}};

#[test]
fn mixed_qdii_dividend_reinvestment_redemption_and_security_fee_tax_keep_one_cash_owner() {
    for reinvest in [false,true] {
        let mut f=Fixture::new();
        let first=f.statement("2026-01-02","10","10","100");
        f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
        f.rights(&first,"2026-01-05","20","1","3");
        let div=f.order(&first,if reinvest{FundOrderKind::ReinvestDividend}else{FundOrderKind::CashDividend},"2026-01-05",if reinvest{"2"}else{"0"},"16","8");
        if !reinvest {f.settle(&div,"2026-01-05","16",None);}
        f.statement("2026-01-05","8",if reinvest{"12"}else{"10"},if reinvest{"116"}else{"100"});
        let at=f.tick();let sec=f.ledger.define_security("MIXED_LIFECYCLE","XNAS","CNY","独立混合费税证券","isolated original source",nanfeng_core::securities::InstrumentKind::Stock,"UTC",day("2026-01-01"),at).unwrap();
        let buy_ms=day("2026-01-05")+3600000;
        let at=f.tick();let p=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0.5".parse().unwrap(),trade_ms:buy_ms,settlement_ms:buy_ms,evidence:"independent buy gross20 fee1 tax0.5".into()},at,None,Some(sec.listing.clone())).unwrap();let at=f.tick();f.ledger.confirm(&p.token,at).unwrap();
        for (date,price) in [("2026-01-05","10"),("2026-01-06","12")] {
            let effective=day(date)+43200000;
            for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:effective,price:Some(price.parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:effective,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading})] {
                let at=f.tick();f.ledger.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:"independent mixed lifecycle date".into(),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31"),delay_ms:if kind==DataKind::Quote{Some(50)}else{None}},serde_json::to_vec(&wire).unwrap(),at).unwrap();
            }
        }
        let (old,account)=f.summary(true,"2026-01-05");let mut query=old.query.clone();query.market_offset=0;query.market_max_age=43200000;
        let old=f.ledger.reporting_summary(&query).unwrap();let old_report=f.ledger.fund_ledger_account_analysis(&old,&[account.clone()],None,None).unwrap();let old_bytes=serde_json::to_vec(&old_report).unwrap();
        assert_eq!(old_report.allocation.as_ref().unwrap().net_assets.map(|v|v.to_string()),Some("1094.5".into()));
        // Full redemption on the next NAV date; the bank independently charges 2.
        let sell=f.order(&first,FundOrderKind::Redeem,"2026-01-06",if reinvest{"12"}else{"10"},if reinvest{"108"}else{"90"},"9");
        f.settle(&sell,"2026-01-06",if reinvest{"106"}else{"88"},Some("2"));
        let sell_ms=day("2026-01-06")+3600000;
        let at=f.tick();let p=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side:TradeSide::Sell,quantity:"1".parse().unwrap(),price:"12".parse().unwrap(),fee:"0.5".parse().unwrap(),tax:"0.25".parse().unwrap(),trade_ms:sell_ms,settlement_ms:sell_ms,evidence:"independent sell gross12 fee0.5 tax0.25".into()},at,None,Some(sec.listing.clone())).unwrap();let at=f.tick();f.ledger.confirm(&p.token,at).unwrap();
        query.at_ms=day("2026-01-06")+86399999;query.known_ms=f.clock+1;
        let current=f.ledger.reporting_summary(&query).unwrap();let report=f.ledger.fund_ledger_account_analysis(&current,&[account.clone()],None,None).unwrap();
        // Literal arithmetic: cash case 1000+16-21.5+88+11.25=1093.75;
        // reinvest case 1000-21.5+106+11.25=1095.75. One remaining security =12.
        let assets=if reinvest{"1107.75"}else{"1105.75"};let pnl=if reinvest{"7.75"}else{"5.75"};
        assert_eq!(report.allocation.as_ref().unwrap().net_assets.map(|v|v.to_string()),Some(assets.into()),"{:?}",report.issues);
        let points=&report.performance.as_ref().unwrap().points;
        assert_eq!(points.last().and_then(|p|p.net_assets).map(|v|v.to_string()),Some(assets.into()));
        assert_eq!(points.last().and_then(|p|p.profit).map(|v|v.to_string()),Some(pnl.into()),"{:?}",report.issues);
        let security=report.rows.iter().find(|r|r.symbol=="MIXED_LIFECYCLE").unwrap();
        assert_eq!(security.profit.map(|v|v.to_string()),Some("1.75".into()),"{:?}",security.issues);
        assert_eq!(security.fees.map(|v|v.to_string()),Some("1.5".into()));assert_eq!(security.taxes.map(|v|v.to_string()),Some("0.75".into()));
        let fund=report.rows.iter().find(|r|r.category=="FUND").unwrap();assert!(fund.closed);assert_eq!(fund.profit.map(|v|v.to_string()),Some(if reinvest{"6"}else{"4"}.into()));
        let last=report.calendar.as_ref().unwrap().days.iter().find(|d|d.key=="2026-01-06").unwrap();assert_eq!(last.profit.map(|v|v.to_string()),Some(if reinvest{"13.25"}else{"11.25"}.into()));
        assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&old,&[account],None,None).unwrap()).unwrap(),old_bytes,"new redemption and security sale cannot rewrite the old QDII scope");
    }
}

#[test]
fn fund_closed_dates_cannot_certify_a_mixed_security_market_session() {
    let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");
    f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-05","11",2401);
    let group=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();
    for (id,date) in [(2402,"2026-01-03"),(2403,"2026-01-04")] {
        let observation=nanfeng_storage::account_analysis::fund_calendar::Observation{id:format!("{id:032x}"),account:group.account.clone(),group_id:group.id.clone(),date_ms:day(date),status:nanfeng_storage::account_analysis::fund_calendar::Status::Closed,source:"independent fund-only holiday source".into(),evidence_fingerprint:"e".repeat(64),published_ms:day(date),collected_ms:day(date)+1};
        let at=f.tick();f.ledger.record_fund_calendar_observation(observation,true,at).unwrap();
    }
    let (fund_source,account)=f.summary(true,"2026-01-05");let mut query=fund_source.query.clone();query.market_offset=0;query.market_max_age=43200000;
    let fund_source=f.ledger.reporting_summary(&query).unwrap();let fund=f.ledger.fund_ledger_account_analysis(&fund_source,&[account.clone()],None,None).unwrap();
    assert_eq!(fund.risk.as_ref().unwrap().sampling.as_deref(),Some("trading_sessions"),"the fund-only independent closure remains valid");
    let at=f.tick();let sec=f.ledger.define_security("OTHER_MARKET","XNAS","CNY","独立证券交易日","fund holiday is not a security session proof",nanfeng_core::securities::InstrumentKind::Stock,"UTC",day("2026-01-01"),at).unwrap();
    let trade_ms=day("2026-01-02")+3600000;let at=f.tick();let buy=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms,settlement_ms:trade_ms,evidence:"independent security held across the gap".into()},at,None,Some(sec.listing.clone())).unwrap();let at=f.tick();f.ledger.confirm(&buy.token,at).unwrap();
    for (date,price) in [("2026-01-02","10"),("2026-01-05","12")] {
        let effective=day(date)+43200000;
        for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:effective,price:Some(price.parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:effective,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading})] {
            let at=f.tick();f.ledger.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:"independent endpoint session only".into(),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31"),delay_ms:if kind==DataKind::Quote{Some(50)}else{None}},serde_json::to_vec(&wire).unwrap(),at).unwrap();
        }
    }
    query.known_ms=f.clock+1;let mixed_source=f.ledger.reporting_summary(&query).unwrap();let mixed=f.ledger.fund_ledger_account_analysis(&mixed_source,&[account.clone()],None,None).unwrap();
    assert_eq!(mixed.performance.as_ref().unwrap().points.last().and_then(|p|p.net_assets).map(|v|v.to_string()),Some("1113".into()),"full scope still has valid endpoint valuations");
    let risk=mixed.risk.unwrap();assert!(risk.sampling.is_none(),"fund-only holidays cannot turn a mixed account interval into certified trading-session samples: {:?}",risk.calendar_sources);assert!(risk.calendar_sources.is_empty());
    // A later-known source confirms the security was already flat before the
    // gap. Its mere presence in history must not suppress valid fund closures.
    let flat_ms=day("2026-01-02")+2*3600000;let at=f.tick();let sell=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side:TradeSide::Sell,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"0".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:flat_ms,settlement_ms:flat_ms,evidence:"explicit security flat before both closed fund dates".into()},at,None,Some(sec.listing)).unwrap();let at=f.tick();f.ledger.confirm(&sell.token,at).unwrap();
    query.known_ms=f.clock+1;let flat_source=f.ledger.reporting_summary(&query).unwrap();let flat=f.ledger.fund_ledger_account_analysis(&flat_source,&[account.clone()],None,None).unwrap();assert_eq!(flat.risk.as_ref().unwrap().sampling.as_deref(),Some("trading_sessions"));
    let replay=f.ledger.fund_ledger_account_analysis(&mixed_source,&[account.clone()],None,None).unwrap();assert!(replay.risk.unwrap().sampling.is_none(),"the late flat-position proof cannot alter the mixed frozen source");
    assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&fund_source,&[account],None,None).unwrap()).unwrap(),serde_json::to_vec(&fund).unwrap());
}

#[test]
fn mixed_two_markets_require_every_exact_session_and_preserve_old_prefix() {
    let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");
    f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-05","11",2401);
    let group=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();
    for (id,date) in [(2402,"2026-01-03"),(2403,"2026-01-04")] {
        let observation=nanfeng_storage::account_analysis::fund_calendar::Observation{id:format!("{id:032x}"),account:group.account.clone(),group_id:group.id.clone(),date_ms:day(date),status:nanfeng_storage::account_analysis::fund_calendar::Status::Closed,source:"independent fund-only holiday source".into(),evidence_fingerprint:"e".repeat(64),published_ms:day(date),collected_ms:day(date)+1};
        let at=f.tick();f.ledger.record_fund_calendar_observation(observation,true,at).unwrap();
    }

    let mut securities=vec![];
    for (symbol,exchange) in [("MULTI_US","XNAS"),("MULTI_HK","XHKG")] {
        let at=f.tick();let sec=f.ledger.define_security(symbol,exchange,"CNY",symbol,"independent exact listing",nanfeng_core::securities::InstrumentKind::Stock,"UTC",day("2026-01-01"),at).unwrap();
        let ms=day("2026-01-02")+3600000;let at=f.tick();let buy=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:ms,settlement_ms:ms,evidence:"independent nonzero position across both dates".into()},at,None,Some(sec.listing.clone())).unwrap();let at=f.tick();f.ledger.confirm(&buy.token,at).unwrap();
        for date in ["2026-01-02","2026-01-05"] {
            for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:day(date)+43200000,price:Some("10".parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:day(date)+43200000,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading})] {
                let at=f.tick();f.ledger.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:format!("independent {symbol} endpoint"),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31"),delay_ms:Some(50)},serde_json::to_vec(&wire).unwrap(),at).unwrap();
            }
        }
        securities.push(sec);
    }
    let (source,account)=f.summary(true,"2026-01-05");let mut query=source.query.clone();query.market_offset=0;query.market_max_age=43200000;
    query.known_ms=f.clock+1;let missing=f.ledger.reporting_summary(&query).unwrap();let old=f.ledger.fund_ledger_account_analysis(&missing,&[account.clone()],None,None).unwrap();assert!(old.risk.as_ref().unwrap().sampling.is_none());let old_bytes=serde_json::to_vec(&old).unwrap();
    for (n,sec) in securities.iter().enumerate() {
        for date in ["2026-01-03","2026-01-04"] {
            let at=f.tick();f.ledger.archive_market_file(&sec.listing,0,date.into(),SourceContract{name:format!("explicit independent market {n} closure"),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day(date),to_ms:day(date)+86399999,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms:day(date)+43200000,status:nanfeng_core::market_sessions::MarketSessionStatus::Closed}).unwrap(),at).unwrap();
        }
        query.known_ms=f.clock+1;let source=f.ledger.reporting_summary(&query).unwrap();let report=f.ledger.fund_ledger_account_analysis(&source,&[account.clone()],None,None).unwrap();
        if n==0 {assert!(report.risk.unwrap().sampling.is_none(),"one market cannot certify the other");}
        else {let risk=report.risk.unwrap();assert_eq!(risk.sampling.as_deref(),Some("trading_sessions"),"both nonzero markets have exact original session records: {:?}",risk.issues);assert!(risk.calendar_sources.iter().any(|s|s.contains("market")),"disclose security calendar sources");}
    }
    query.known_ms=f.clock+1;let certified=f.ledger.reporting_summary(&query).unwrap();let certified_bytes=serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&certified,&[account.clone()],None,None).unwrap()).unwrap();
    let at=f.tick();f.ledger.archive_market_file(&securities[1].listing,0,"2026-01-03".into(),SourceContract{name:"explicit contradicting market trading session".into(),version:"1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-03"),to_ms:day("2026-01-03")+86399999,delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms:day("2026-01-03")+43200000,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading}).unwrap(),at).unwrap();
    query.known_ms=f.clock+1;let conflict=f.ledger.reporting_summary(&query).unwrap();let risk=f.ledger.fund_ledger_account_analysis(&conflict,&[account.clone()],None,None).unwrap().risk.unwrap();assert!(risk.sampling.is_none(),"a conflicting original market record must deny closure");
    assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&certified,&[account.clone()],None,None).unwrap()).unwrap(),certified_bytes);
    assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&missing,&[account],None,None).unwrap()).unwrap(),old_bytes);
}

#[test]
fn independent_active_deposit_keeps_fund_holiday_gap_as_actual_interval() {
    let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");
    f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-05","11",2401);
    let group=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();
    for (id,date) in [(2402,"2026-01-03"),(2403,"2026-01-04")] {
        let observation=nanfeng_storage::account_analysis::fund_calendar::Observation{id:format!("{id:032x}"),account:group.account.clone(),group_id:group.id.clone(),date_ms:day(date),status:nanfeng_storage::account_analysis::fund_calendar::Status::Closed,source:"independent fund-only holiday source".into(),evidence_fingerprint:"e".repeat(64),published_ms:day(date),collected_ms:day(date)+1};
        let at=f.tick();f.ledger.record_fund_calendar_observation(observation,true,at).unwrap();
    }

    let (old,account)=f.summary(true,"2026-01-05");let old_bytes=serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&old,&[account.clone()],None,None).unwrap()).unwrap();
    let at=f.tick();let p=f.ledger.preview(nanfeng_storage::ledger_workflow::Input::Cash{account:f.cash.clone(),amount:"-100".parse().unwrap(),effective_ms:day("2026-01-02")+3600000,order:1,evidence:"independent original deposit funding receipt".into()},at).unwrap();let at=f.tick();let receipt=f.ledger.confirm(&p.token,at).unwrap();
    let terms=nanfeng_core::term_deposits::Terms{id:"a1".repeat(16),context:nanfeng_core::events::AccountContext{owner:"1".repeat(32),account:f.cash.clone(),currency:"CNY".into()},principal:"100".parse().unwrap(),opened_ms:day("2026-01-02")+3600000,maturity_ms:day("2026-02-02"),funding_cash_root:receipt.result.cash_events.last().unwrap().root.clone(),evidence:nanfeng_core::events::Evidence{source:"independent deposit contract".into(),natural_key:"isolated-active-deposit".into(),version:"1".into(),raw:b"literal principal100; no unreceived interest".to_vec()}};
    f.ledger.open_term_deposit(&f.cash,&terms).unwrap();
    let (source,_)=f.summary(true,"2026-01-05");let mixed=f.ledger.fund_ledger_account_analysis(&source,&[account.clone()],None,None).unwrap();let risk=mixed.risk.as_ref().unwrap();assert!(risk.sampling.is_none(),"a deposit is not certified by a fund holiday");assert!(risk.calendar_sources.is_empty());
    let allocation=mixed.allocation.as_ref().unwrap();assert_eq!(allocation.entries.iter().find(|e|e.kind=="term_deposit").unwrap().value.map(|v|v.to_string()),Some("100".into()));
    assert_eq!(mixed.performance.as_ref().unwrap().points.last().unwrap().net_assets.map(|v|v.to_string()),Some("1110".into()),"fund110 + actual cash900 + original deposit100");
    let active_bytes=serde_json::to_vec(&mixed).unwrap();
    let at=f.tick();let p=f.ledger.preview(nanfeng_storage::ledger_workflow::Input::Cash{account:f.cash.clone(),amount:"101".parse().unwrap(),effective_ms:day("2026-01-02")+2*3600000,order:2,evidence:"independent early termination actual receipt101".into()},at).unwrap();let at=f.tick();let receipt=f.ledger.confirm(&p.token,at).unwrap();
    let settlement=nanfeng_core::term_deposits::Settlement{id:"a2".repeat(16),deposit_id:terms.id.clone(),kind:nanfeng_core::term_deposits::SettlementKind::EarlyWithdrawal,settled_ms:day("2026-01-02")+2*3600000,interest:"1".parse().unwrap(),tax:"0".parse().unwrap(),penalty:"0".parse().unwrap(),receipt_cash_root:receipt.result.cash_events.last().unwrap().root.clone(),evidence:nanfeng_core::events::Evidence{source:"independent early deposit settlement".into(),natural_key:"isolated-settlement101".into(),version:"1".into(),raw:b"principal100 plus actual interest1".to_vec()}};
    f.ledger.settle_term_deposit(&f.cash,&settlement).unwrap();
    let (settled,_)=f.summary(true,"2026-01-05");let flat=f.ledger.fund_ledger_account_analysis(&settled,&[account.clone()],None,None).unwrap();assert_eq!(flat.risk.as_ref().unwrap().sampling.as_deref(),Some("trading_sessions"));assert_eq!(flat.performance.as_ref().unwrap().points.last().unwrap().net_assets.map(|v|v.to_string()),Some("1111".into()));
    assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&source,&[account.clone()],None,None).unwrap()).unwrap(),active_bytes);
    assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&old,&[account],None,None).unwrap()).unwrap(),old_bytes);
}
