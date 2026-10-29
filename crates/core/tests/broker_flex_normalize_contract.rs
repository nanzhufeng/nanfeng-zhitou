use nanfeng_core::broker_flex_normalize::preview_trades;

#[test]fn mixed_source_review_preserves_raw_unknown_fields_and_all_row_guards(){
 use nanfeng_core::broker_flex_normalize::{preview_partial_trades,project_trades,TradeTimePolicy};
 let unknown=ROW.replace("M3_T1","M3_UNKNOWN").replace("assetCategory=\"STK\"","assetCategory=\"SYNOTHER\"");
 let bytes=month(&format!("{ROW}{unknown}"));let preview=preview_partial_trades(&bytes,"2026-09","U_SYN_M3").unwrap();
 assert_eq!(preview.trades.len(),1);assert_eq!(preview.unsupported_trades.len(),1);assert_eq!(preview.unsupported_trades[0].raw_fields["quantity"],"2");assert_eq!(preview.unsupported_trades[0].raw_fields["tradePrice"],"100.123456789");
 assert_eq!(preview.unsupported_trades[0].trade_id,"M3_UNKNOWN");assert!(!preview.complete_numeric_schema_verified);
 assert!(preview_trades(&bytes,"2026-09","U_SYN_M3").is_err());assert!(project_trades(&bytes,"2026-09","U_SYN_M3",&TradeTimePolicy{offset_minutes:0,settlement_clock:"16:00:00".into(),negative_commission:true}).is_err());
 for row in [unknown.replace("M3_UNKNOWN","M3_T1"),unknown.replace("accountId=\"U_SYN_M3\"","accountId=\"FOREIGN\""),unknown.replace("tradePrice=\"100.123456789\"","tradePrice=\"BAD\""),unknown.replace("quantity=\"2\"","quantity=\"-2\""),unknown.replace("currency=\"USD\"","currency=\"BAD!\""),unknown.replace("20260915;143000","20261015;143000"),unknown.replace("taxes=\"0\"","taxes=\"NaN\""),unknown.replace("SYNOTHER","BAD CATEGORY"),unknown.replace("tradeID=\"M3_UNKNOWN\"","tradeID=\"M3_UNKNOWN\" tradeID=\"DUP\""),unknown.replace("levelOfDetail=\"EXECUTION\"","levelOfDetail=\"ORDER\"")]{assert!(preview_partial_trades(&month(&format!("{ROW}{row}")),"2026-09","U_SYN_M3").is_err());}
 let many=(0..10001).map(|i|unknown.replace("M3_UNKNOWN",&format!("M3_U_{i}"))).collect::<String>();
 assert!(preview_partial_trades(&month(&many),"2026-09","U_SYN_M3").is_err());
}
// Explicit synthetic public input; no real account, credential, HTTP or ledger writes.
const ROW:&str=r#"<Trade accountId="U_SYN_M3" tradeID="M3_T1" levelOfDetail="EXECUTION" assetCategory="STK" conid="101" symbol="SYNM3" exchange="NASDAQ" currency="USD" buySell="BUY" quantity="2" tradePrice="100.123456789" ibCommission="-1" ibCommissionCurrency="USD" taxes="0" dateTime="20260915;143000" settleDateTarget="20260917"/>"#;
fn month(row:&str)->Vec<u8>{format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades>{row}</Trades><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#).into_bytes()}
#[test]fn monthly_trade_preview_preserves_exact_source_numbers_and_uninterpreted_time(){
 let raw=month(ROW);let before=raw.clone();let preview=preview_trades(&raw,"2026-09","U_SYN_M3").expect("valid detailed monthly source must produce a typed preview");
 assert_eq!(preview.trades.len(),1);let trade=&preview.trades[0];
 assert_eq!(trade.quantity.to_string(),"2");assert_eq!(trade.price.to_string(),"100.123456789");assert_eq!(trade.commission.amount.to_string(),"-1");assert_eq!(trade.commission.currency,"USD");assert_eq!(trade.date_time_text,"20260915;143000");assert_eq!(trade.settlement_date_text,"20260917");
 assert!(preview.time_zone_confirmation_required,"source time is not silently assumed UTC");assert!(!preview.complete_numeric_schema_verified,"trade preview cannot claim all eight standard-object families");assert_eq!(raw,before);
}
#[test]fn stable_trade_identity_survives_xml_formatting_but_not_another_external_trade(){
 let a=preview_trades(&month(ROW),"2026-09","U_SYN_M3").unwrap();
 let b=preview_trades(&month(&ROW.replace(" quantity=\"2\""," quantity=\"2.000\"").replace("<Trade ","<Trade\n ")),"2026-09","U_SYN_M3").unwrap();
 assert_eq!(a.trades[0].stable_id,"50aeaf8ba6c3053636ce911909b3e4393e8561b881347722bbb2c6e637e7a5a9");assert_eq!(a.trades[0].stable_id,b.trades[0].stable_id);assert_ne!(a.raw_sha256,b.raw_sha256);
 let c=preview_trades(&month(&ROW.replace("M3_T1","M3_T2")),"2026-09","U_SYN_M3").unwrap();assert_ne!(a.trades[0].stable_id,c.trades[0].stable_id);
}
#[test]fn partial_ambiguous_nonfinite_or_wrong_account_sources_never_become_candidates(){
 for row in [ROW.replace("levelOfDetail=\"EXECUTION\"","levelOfDetail=\"ORDER\""),ROW.replace("tradePrice=\"100.123456789\"","tradePrice=\"NaN\""),ROW.replace(" quantity=\"2\""," quantity=\"0\""),ROW.replace(" quantity=\"2\""," quantity=\"-2\""),ROW.replace("ibCommission=\"-1\"",""),ROW.replace("accountId=\"U_SYN_M3\"","accountId=\"U_OTHER_SYN\""),ROW.replace("conid=\"101\"","conid=\"\""),ROW.replace("20260915;143000","20260931;143000"),ROW.replace("20260915;143000","20260915;250000"),format!("{ROW}{ROW}"),format!("{ROW}{}",ROW.replace("M3_T1","M3_T2").replace("assetCategory=\"STK\"","assetCategory=\"OPT\""))]{assert!(preview_trades(&month(&row),"2026-09","U_SYN_M3").is_err());}
}
#[test]fn signed_sell_and_cross_currency_commission_are_preserved_without_conversion(){
 let row=ROW.replace("buySell=\"BUY\"","buySell=\"SELL\"").replace("quantity=\"2\"","quantity=\"-2\"").replace("ibCommissionCurrency=\"USD\"","ibCommissionCurrency=\"HKD\"");
 let preview=preview_trades(&month(&row),"2026-09","U_SYN_M3").unwrap();assert_eq!(preview.trades[0].quantity.to_string(),"-2");assert_eq!(preview.trades[0].commission.currency,"HKD");assert_eq!(preview.trades[0].commission.amount.to_string(),"-1");assert_eq!(preview.trades[0].currency,"USD");assert!(!preview.complete_numeric_schema_verified);
}
