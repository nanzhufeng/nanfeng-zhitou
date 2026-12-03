//! Independently specified, isolated complete-liquidation example for private dispatch.
use nanfeng_storage::{credentials::KeyRepository,ledger_workflow::{Ledger,Input},financial_summary::{Report,Query,ValuationPolicy}};
use nanfeng_core::{securities::InstrumentKind,trade_executions::TradeSide};
fn date(s:&str)->i64{chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis()}
pub(super) fn arrange<K:KeyRepository>(l:&mut Ledger<K>)->(Report,String){
 let d=|s:&str|s.parse().unwrap();let now=date("2026-10-01");let from=date("2026-09-01");
 let p=l.preview_mapped(Input::Account{label:"合成正式证券账户".into(),opening:d("1000"),opening_ms:from,evidence:"ISOLATED SYNTHETIC ONLY".into()},now,Some("CNY".into()),None).unwrap();let account=l.confirm(&p.token,now+1).unwrap().result.account.id;
 let security=l.define_security("SEC_NATIVE","XNAS","CNY","合成证券闭环","ISOLATED SYNTHETIC ONLY",InstrumentKind::Etf,"UTC",from,now+2).unwrap();
 for (n,day,side,quantity,price) in [(0,"2026-09-02",TradeSide::Buy,"2","10"),(1,"2026-09-03",TradeSide::Sell,"1","15"),(2,"2026-09-04",TradeSide::Sell,"1","18")]{
  let at=date(day)+3600000;let p=l.preview_mapped(Input::Trade{account:account.clone(),side,quantity:d(quantity),price:d(price),fee:d("1"),tax:d("0"),trade_ms:at,settlement_ms:at,evidence:"ISOLATED independent literal execution".into()},now+3+n*2,None,Some(security.listing.clone())).unwrap();l.confirm(&p.token,now+4+n*2).unwrap();
 }
 use nanfeng_core::market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation};
 for (day,price) in [("2026-09-02","12"),("2026-09-03","16")] {
  let at=date(day)+43200000;
  for (kind,observation) in [(DataKind::Quote,WireObservation::Quote{effective_ms:at,price:Some(d(price)),status:nanfeng_core::market_prices::PriceStatus::OfficialDelayed,interval:nanfeng_core::market_prices::Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:at,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading})]{
   l.archive_market_file(&security.listing,0,day.into(),SourceContract{name:"ISOLATED explicit dated quote/session".into(),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:from,to_ms:date("2026-09-30"),delay_ms:if kind==DataKind::Quote{Some(50)}else{None}},serde_json::to_vec(&observation).unwrap(),now+9).unwrap();
  }
 }
 let p=l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"合成普通证券完整范围".into(),cash_accounts:vec![account.clone()],groups:vec![],reason:"ISOLATED exact ordinary account boundary".into()},now+10).unwrap();let scope=l.finish_fund_portfolio_scope(&p,true,now+11).unwrap().unwrap();
 l.record_account_principal(&"c".repeat(32),&scope.id,"CNY",nanfeng_core::account_analysis::principal::SourceHistory{start_date:"2026-09-01".into(),through_date:Some("2026-09-30".into()),opening:d("1000"),flows:vec![]},"ISOLATED independently confirmed capital, not position cost",true,now+12).unwrap();
 let report=l.reporting_summary(&Query{currency:"CNY".into(),at_ms:date("2026-09-30")+86399999,known_ms:now+13,market_offset:0,market_max_age:43200000,fx_max_age:43200000,valuation_policy:ValuationPolicy::FundAssetsV3,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:scope.id,nav_max_age_ms:86400000})}).unwrap();
 (report,account)
}
