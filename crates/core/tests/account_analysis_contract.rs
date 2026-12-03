use nanfeng_core::{account_analysis::broker_period, broker_flex_statement::StandardMonth};
use serde_json::{json,Value};

fn position(conid:&str,quantity:&str,value:&str,cost:&str)->Value {
 json!({"stable_id":conid,"account":"SYNTHETIC","conid":conid,"symbol":"SAME","asset_category":"STK","currency":"USD","report_date":"20260131","level_of_detail":"SUMMARY","side":"Long","quantity":quantity,"multiplier":"1","cost_basis_money":cost,"mark_price":"100","position_value":value,"unrealized_pnl":null})
}
fn month(period:&str,positions:Vec<Value>,trades:Vec<Value>)->StandardMonth {
 serde_json::from_value(json!({"broker":"ibkr","account":"SYNTHETIC","period":period,"parser_version":"test","raw_sha256":"a".repeat(64),"trades":trades,"positions":positions,"cash_flows":[],"dividends":[],"fees":[],"interest":[],"corporate_actions":[],"nav_snapshots":[],"time_zone_confirmation_required":true,"complete_numeric_schema_verified":false})).unwrap()
}
fn sale()->Value {json!({"stable_id":"sale","trade_id":"1","account":"SYNTHETIC","conid":"101","asset_category":"STK","symbol":"SAME","exchange":"NYSE","side":"SELL","currency":"USD","quantity":"-2","price":"130","commission":{"currency":"USD","amount":"-1"},"taxes":"0.5","date_time_text":"20260203;120000","settlement_date_text":"20260204"})}

#[test]
fn cleared_security_keeps_identity_and_net_period_profit() {
 let opening=month("2026-01",vec![position("101","2","240","200"),position("202","1","100","100")],vec![]);
 let mut closing=month("2026-02",vec![position("202","1","100","100")],vec![sale()]);
 closing.dividends=serde_json::from_value(json!([{"stable_id":"div","external_id":null,"identity_basis":"test","occurrence":1,"source_type":"Dividends","account":"SYNTHETIC","date_time_text":"20260202;120000","money":{"currency":"USD","amount":"3"},"description":"dividend","conid":"101","symbol":"SAME"}])).unwrap();
 let r=broker_period(&closing,Some(&opening)).unwrap();
 let row=r.rows.iter().find(|r|r.conid=="101").expect("closed security must remain in the period list");
 assert_eq!(row.profit.unwrap().to_string(),"21.5"); // 260 - 240 - 1 - .5 + 3
 assert_eq!(row.realized.unwrap().to_string(),"58.5"); // cost 200, fees already included
 assert_eq!(row.unrealized_change.unwrap().to_string(),"-40");
 assert_eq!(row.dividends.to_string(),"3");
 assert!(row.closed);
 assert_eq!(r.rows.len(),2,"same ticker with different conid must stay separate");
}

#[test]
fn missing_opening_is_unknown_and_account_mismatch_is_rejected() {
 let closing=month("2026-02",vec![],vec![sale()]);
 let r=broker_period(&closing,None).unwrap();
 assert!(r.rows.iter().find(|r|r.conid=="101").unwrap().profit.is_none());
 let mut other=month("2026-01",vec![],vec![]);other.account="OTHER".into();
 assert!(broker_period(&closing,Some(&other)).is_err());
}

#[test]
fn deposits_do_not_become_profit_and_zero_loss_and_missing_months_stay_distinct(){
 use nanfeng_core::account_analysis::combine_periods;
 let opening=month("2026-01",vec![position("101","2","240","200")],vec![]);
 let mut closing=month("2026-02",vec![position("101","2","220","200")],vec![]);
 closing.cash_flows=serde_json::from_value(json!([{"stable_id":"dep","external_id":null,"identity_basis":"test","occurrence":1,"source_type":"Deposits/Withdrawals","account":"SYNTHETIC","date_time_text":"20260202;120000","money":{"currency":"USD","amount":"50000"},"description":"deposit","conid":"101","symbol":"SAME"}])).unwrap();
 let negative=broker_period(&closing,Some(&opening)).unwrap();assert_eq!(negative.rows[0].profit.unwrap().to_string(),"-20");
 closing.positions[0].position_value="240".parse().unwrap();let zero=broker_period(&closing,Some(&opening)).unwrap();assert_eq!(zero.rows[0].profit.unwrap().to_string(),"0");
 let mut later=zero.clone();later.period="2026-04".into();assert!(combine_periods(&[zero,later]).unwrap()[0].profit.is_none());
 closing.positions[0].account="OTHER".into();assert!(broker_period(&closing,Some(&opening)).is_err());
}

#[test]
fn confirmed_principal_return_is_cumulative_unannualized_and_requires_positive_user_basis(){
 use nanfeng_core::account_analysis::principal_return;
 let r=principal_return(Some("20000".parse().unwrap()),Some("100000".parse().unwrap()));let rate=r.rate.unwrap();assert_eq!(rate.lower.to_string(),"0.2");assert_eq!(rate.upper,rate.lower);
 for p in [None,Some("0"),Some("-100")]{assert!(principal_return(Some("20000".parse().unwrap()),p.map(|p|p.parse().unwrap())).rate.is_none());}
 assert_eq!(principal_return(Some("0".parse().unwrap()),Some("100".parse().unwrap())).rate.unwrap().lower.to_string(),"0");
 assert_eq!(principal_return(Some("-20".parse().unwrap()),Some("100".parse().unwrap())).rate.unwrap().lower.to_string(),"-0.2");
}
