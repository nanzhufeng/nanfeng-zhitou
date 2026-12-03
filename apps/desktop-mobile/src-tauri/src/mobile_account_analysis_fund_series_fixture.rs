//! Isolated synthetic formal orders with natural NAV, disclosure and collection dates.
use nanfeng_core::{fund_orders::FundOrderKind as Kind, fund_platforms::FundPlatform};
use nanfeng_storage::{
    credentials::KeyRepository,
    financial_summary::{FundScopeQuery, Query, Report, ValuationPolicy},
    identity_fund_orders::{Draft, Preview},
    ledger_workflow::{Input, Ledger},
};
use serde_json::json;
const DAY: i64 = 86_400_000;
const START: i64 = 1_790_553_600_000; // 2026-09-28 UTC
pub(super) fn statement<K: KeyRepository>(
    l: &mut Ledger<K>,
    platform: &str,
    at: i64,
    nav: &str,
    shares: &str,
    cost: &str,
    clock: &mut i64,
) -> String {
    statement_for_code(l,platform,at,nav,shares,cost,"NATURAL001",clock)
}
pub(super) fn statement_for_code<K:KeyRepository>(l:&mut Ledger<K>,platform:&str,at:i64,nav:&str,shares:&str,cost:&str,code:&str,clock:&mut i64)->String {
    *clock += 1;
    let f=l.archive_fund(platform,"natural-source.json".into(),serde_json::to_vec(&json!({"version":4,"source_method":"manual_transcription","fund_code":code,"currency":"CNY","scope":"single_fund_position","shares":shares,"nav":nav,"book_cost":cost,"cost_basis":"remaining_book_cost","as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at+DAY,"status":"confirmed","source":"isolated natural-date formal source"})).unwrap(),true,*clock).unwrap();
    assert!(f.issues.is_empty());
    *clock += 1;
    l.confirm_fund(&f.id, &f.raw_sha256, true, *clock).unwrap();
    f.id
}
pub(super) fn order<K: KeyRepository>(
    l: &mut Ledger<K>,
    anchor: &str,
    kind: Kind,
    at: i64,
    shares: &str,
    value: &str,
    nav: &str,
    clock: &mut i64,
) -> (String, String, String, String) {
    *clock += 1;
    let p = l
        .prepare_fund_order(
            Draft {
                statement_id: anchor.into(),
                kind,
                currency: "CNY".into(),
                amount: (kind != Kind::Redeem).then(|| value.parse().unwrap()),
                shares: (kind != Kind::Subscribe).then(|| shares.parse().unwrap()),
                order_ms: at,
                estimate: None,
                estimate_ms: None,
                reason: "isolated independently confirmed order".into(),
                distribution_ref: None,
                corrects: None,
            },
            *clock,
        )
        .unwrap();
    let (id, fp) = match &p {
        Preview::Candidate(p) => (p.order.id.clone(), p.order.source_fingerprint.clone()),
        _ => panic!("candidate required"),
    };
    *clock += 1;
    l.finish_fund_order_preview(&p, true, *clock).unwrap();
    *clock += 1;
    let f=l.archive_fund_confirmation(&id,"natural-confirmation.json".into(),serde_json::to_vec(&json!({"order_id":id,"shares":shares,"value":value,"nav":nav,"confirmation_ms":at,"nav_ms":at,"disclosure_ms":at+DAY,"status":"confirmed"})).unwrap(),true,*clock).unwrap();
    assert!(f.issues.is_empty());
    *clock += 1;
    let p = l.prepare_fund_confirmation(&f.id, *clock).unwrap();
    *clock += 1;
    l.finish_fund_order_preview(&p, true, *clock).unwrap();
    (id, fp, f.id, f.raw_sha256)
}
fn settle<K: KeyRepository>(
    l: &mut Ledger<K>,
    cash: &str,
    o: &(String, String, String, String),
    at: i64,
    actual: &str,
    fee: &str,
    clock: &mut i64,
) {
    *clock += 1;
    let f=l.archive_fund_settlement(&o.0,"natural-bank.json".into(),serde_json::to_vec(&json!({"order_id":o.0,"confirmation_id":o.2,"order_source_fingerprint":o.1,"confirmation_evidence_fingerprint":o.3,"currency":"CNY","source":"isolated bank","source_ref":o.0,"status":"settled","settlement_ms":at,"actual_amount":actual,"fee_amount":fee})).unwrap(),true,*clock).unwrap();
    assert!(f.issues.is_empty());
    *clock += 1;
    let p = l
        .prepare_fund_settlement(
            nanfeng_storage::fund_settlements::Draft {
                file_id: f.id,
                cash_account: cash.into(),
                choice: nanfeng_storage::fund_settlements::Choice::Create {
                    business_order: 1,
                    order_domain: "natural-bank".into(),
                },
                reason: "independent actual settlement".into(),
            },
            *clock,
        )
        .unwrap();
    *clock += 1;
    l.finish_fund_settlement(&p, true, *clock).unwrap();
}
pub(super) fn arrange<K: KeyRepository>(l: &mut Ledger<K>) -> (Report, String) {
    let independent=std::env::var_os("NANFENG_ACCOUNT_NAV_INDEPENDENT").is_some();
    let mut clock = START + 18 * DAY;
    let p = l
        .preview_mapped(
            Input::Account {
                label: "isolated natural fund cash".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: START - DAY,
                evidence: "independent opening".into(),
            },
            clock,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    clock += 1;
    let cash = l.confirm(&p.token, clock).unwrap().result.account.id;
    clock += 1;
    let platform = l
        .configure_fund_account(
            FundPlatform::Southern,
            None,
            "自然日期基金样例".into(),
            true,
            "isolated synthetic source".into(),
            true,
            clock,
        )
        .unwrap();
    let first = statement(l, &platform.id, START, "10", "10", "100", &mut clock);
    order(
        l,
        &first,
        Kind::OpeningPosition,
        START,
        "10",
        "100",
        "10",
        &mut clock,
    );
    let buy = order(
        l,
        &first,
        Kind::Subscribe,
        START + DAY,
        "10",
        "110",
        "11",
        &mut clock,
    );
    settle(l, &cash, &buy, START + DAY, "110", "0", &mut clock);
    if independent {
        let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.group.fund_code=="NATURAL001").unwrap().group;
        l.record_fund_nav_observation(&group.account,&nanfeng_core::fund_nav::FundNavObservation {
            id:format!("{:032x}",921),catalog:group.catalog,fund:group.fund,currency:"CNY".into(),
            kind:nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,nav:"11".parse().unwrap(),nav_date_ms:Some(START + DAY),
            disclosure_date_ms:Some(START + DAY+DAY),collected_ms:START + DAY+DAY+1,qdii:true,
            source:"independent official NAV source; isolated fixture".into(),raw_fingerprint:"e".repeat(64),confidence:"official disclosed".into(),
        }).unwrap();
    } else {
    statement(
        l,
        &platform.id,
        START + DAY,
        "11",
        "20",
        "210",
        &mut clock,
    );
    }
    let sell = order(
        l,
        &first,
        Kind::Redeem,
        START + 2 * DAY,
        "5",
        "60.5",
        "12.1",
        &mut clock,
    );
    settle(l, &cash, &sell, START + 2 * DAY, "60", "0.5", &mut clock);
    if independent {
        let group=l.fund_portfolio_inventory().unwrap().groups.into_iter().find(|g|g.group.fund_code=="NATURAL001").unwrap().group;
        l.record_fund_nav_observation(&group.account,&nanfeng_core::fund_nav::FundNavObservation {
            id:format!("{:032x}",922),catalog:group.catalog,fund:group.fund,currency:"CNY".into(),
            kind:nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,nav:"12.1".parse().unwrap(),nav_date_ms:Some(START + 2 * DAY),
            disclosure_date_ms:Some(START + 2 * DAY+DAY),collected_ms:START + 2 * DAY+DAY+1,qdii:true,
            source:"independent official NAV source; isolated fixture".into(),raw_fingerprint:"e".repeat(64),confidence:"official disclosed".into(),
        }).unwrap();
    } else {
    statement(
        l,
        &platform.id,
        START + 2 * DAY,
        "12.1",
        "15",
        "157.5",
        &mut clock,
    );
    }
    let group = l
        .fund_portfolio_inventory()
        .unwrap()
        .groups
        .into_iter()
        .find(|g| g.group.fund_code == "NATURAL001")
        .unwrap()
        .group;
    let account = group.account.clone();
    clock += 1;
    let p = l
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "explicit natural fund and cash scope".into(),
                cash_accounts: vec![cash],
                groups: vec![group.id],
                reason: "same account, declared fund and cash".into(),
            },
            clock,
        )
        .unwrap();
    clock += 1;
    let scope = l
        .finish_fund_portfolio_scope(&p, true, clock)
        .unwrap()
        .unwrap();
    l.record_account_principal(&format!("{:032x}",950),&scope.id,"CNY",serde_json::from_value(json!({"start_date":"2026-09-28","through_date":"2026-09-30","opening":"1100","flows":[]})).unwrap(),"isolated confirmed full scope: opening fund100 and cash1000",true,clock).unwrap();
    let report = l
        .reporting_summary(&Query {
            currency: "CNY".into(),
            at_ms: START + 3 * DAY - 1,
            known_ms: clock + 1,
            market_offset: 480,
            market_max_age: 300000,
            fx_max_age: 300000,
            valuation_policy: ValuationPolicy::FundEntitlementsV4,
            fund_scope: Some(FundScopeQuery {
                id: scope.id,
                nav_max_age_ms: 7 * DAY,
            }),
        })
        .unwrap();
    (report, account)
}

/// Extend the same original scope; old summary remains frozen before these facts.
pub(super) fn arrange_mixed<K:KeyRepository>(l:&mut Ledger<K>,old:&Report)->Report {
 use nanfeng_core::{trade_executions::TradeSide,securities::InstrumentKind,market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation},market_prices::{PriceStatus,Interval}};
 let cash=old.fund_portfolio.as_ref().unwrap().scope.cash_accounts[0].clone();
 let mut clock=old.query.known_ms+100;
 let sec=l.define_security("NATIVE_MIXED","XNAS","CNY","原生混合证券","isolated exact source",InstrumentKind::Stock,"UTC",START-DAY,clock).unwrap();clock+=1;
 let p=l.preview_mapped(Input::Trade{account:cash,side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:START+DAY+3600000,settlement_ms:START+DAY+3600000,evidence:"isolated mixed original trade".into()},clock,None,Some(sec.listing.clone())).unwrap();clock+=1;l.confirm(&p.token,clock).unwrap();
 for (day,price) in [(1,"10"),(2,"12")] {
  let effective=START+day*DAY+43200000;
  for (kind,wire) in [(DataKind::Quote,WireObservation::Quote{effective_ms:effective,price:Some(price.parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:effective,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading})] {
   clock+=1;l.archive_market_file(&sec.listing,0,format!("2026-09-{}",28+day),SourceContract{name:"isolated native mixed dated market".into(),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:START-DAY,to_ms:START+4*DAY,delay_ms:if kind==DataKind::Quote{Some(50)}else{None}},serde_json::to_vec(&wire).unwrap(),clock).unwrap();
  }
 }
 let mut query=old.query.clone();query.known_ms=clock+1;query.market_offset=0;query.market_max_age=43200000;l.reporting_summary(&query).unwrap()
}

/// Later sale with independent fees/tax; original scope and financial cursor survive.
pub(super) fn arrange_mixed_sale<K:KeyRepository>(l:&mut Ledger<K>,old:&Report)->Report {
 let cash=old.fund_portfolio.as_ref().unwrap().scope.cash_accounts[0].clone();
 let sec=l.securities().unwrap().into_iter().find(|s|s.symbol=="NATIVE_MIXED").unwrap();
 let at=START+2*DAY+3600000;let clock=old.query.known_ms+100;
 let p=l.preview_mapped(Input::Trade{account:cash,side:nanfeng_core::trade_executions::TradeSide::Sell,quantity:"1".parse().unwrap(),price:"12".parse().unwrap(),fee:"0.5".parse().unwrap(),tax:"0.25".parse().unwrap(),trade_ms:at,settlement_ms:at,evidence:"independent native sale12 less fee0.5 tax0.25".into()},clock,None,Some(sec.listing)).unwrap();l.confirm(&p.token,clock+1).unwrap();
 let mut query=old.query.clone();query.known_ms=clock+2;l.reporting_summary(&query).unwrap()
}
