use nanfeng_core::broker_flex_cash::{preview_cash_transactions,Error};
fn source(rows:&str)->Vec<u8>{format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades/><OpenPositions/><CashTransactions>{rows}</CashTransactions></FlexStatement></FlexStatements></FlexQueryResponse>"#).into_bytes()}
const ROWS:&str=r#"
<CashTransaction accountId="U_SYN_M3" currency="USD" dateTime="20260915;143000" amount="100.000000001" type="Deposits/Withdrawals" description="SYNTHETIC identical legitimate deposit"/>
<CashTransaction accountId="U_SYN_M3" currency="USD" dateTime="20260915;143000" amount="100.0000000010" type="Deposits/Withdrawals" description="SYNTHETIC identical legitimate deposit"/>
<CashTransaction accountId="U_SYN_M3" transactionID="DIV1" currency="USD" dateTime="20260916;010200" amount="2.123456789" type="Dividends" description="SYNTHETIC dividend" conid="101" symbol="SYNM3"/>
<CashTransaction accountId="U_SYN_M3" transactionID="FEE1" currency="EUR" dateTime="20260917;020300" amount="-0.123456789" type="Other Fees" description="SYNTHETIC fee"/>
<CashTransaction accountId="U_SYN_M3" transactionID="INT1" currency="HKD" dateTime="20260918;030400" amount="0.023456789" type="Broker Interest Received" description="SYNTHETIC interest"/>
"#;
#[test]fn report_date_anchors_prior_event_cash_corrections_without_rewriting_the_event_date(){
 let row=r#"<CashTransaction accountId="U_SYN_M3" transactionID="TAX_CORRECTION" currency="USD" dateTime="20260815;143000" reportDate="20260920" amount="-0.123456789" type="Withholding Tax" description="SYNTHETIC prior event posted this month"/>"#;
 let preview=preview_cash_transactions(&source(row),"2026-09","U_SYN_M3").expect("a valid in-month report date must preserve the older event date");
 assert_eq!(preview.cash_flows.len(),1);let value=serde_json::to_value(&preview.cash_flows[0]).unwrap();
 assert_eq!(value["date_time_text"],"20260815;143000");assert_eq!(value["report_date"],"20260920");assert_eq!(value["money"]["amount"],"-0.123456789");
 for bad in [row.replace(" reportDate=\"20260920\"",""),row.replace("20260920","20260831"),row.replace("20260920","20260931"),row.replace("20260815;143000","20260832;143000")]{assert!(preview_cash_transactions(&source(&bad),"2026-09","U_SYN_M3").is_err())}
 let old=preview_cash_transactions(&source(ROWS),"2026-09","U_SYN_M3").unwrap();let serialized=serde_json::to_value(&old.cash_flows[0]).unwrap();assert!(serialized.get("report_date").is_none());
 let decoded:nanfeng_core::broker_flex_cash::CashRecord=serde_json::from_value(serialized.clone()).unwrap();assert_eq!(serde_json::to_value(decoded).unwrap(),serialized);
}
#[test]fn cash_dividend_fee_interest_keep_currency_precision_and_legitimate_multiplicity(){
 let raw=source(ROWS);let original=raw.clone();let value=preview_cash_transactions(&raw,"2026-09","U_SYN_M3").expect("four source object families must be normalized without financial writes");
 assert_eq!((value.cash_flows.len(),value.dividends.len(),value.fees.len(),value.interest.len()),(2,1,1,1));
 assert_eq!(value.cash_flows[0].money.amount.to_string(),"100.000000001");assert_ne!(value.cash_flows[0].stable_id,value.cash_flows[1].stable_id);assert_eq!((value.cash_flows[0].occurrence,value.cash_flows[1].occurrence),(1,2));
 assert_eq!(value.dividends[0].money.amount.to_string(),"2.123456789");assert_eq!(value.dividends[0].conid.as_deref(),Some("101"));
 assert_eq!(value.fees[0].money.currency,"EUR");assert_eq!(value.fees[0].money.amount.to_string(),"-0.123456789");assert_eq!(value.interest[0].money.currency,"HKD");
 assert!(value.time_zone_confirmation_required);assert!(!value.complete_numeric_schema_verified);assert_eq!(raw,original);
 let reformatted=source(&ROWS.replace("\n","").replace("100.0000000010","100.00000000100"));let reread=preview_cash_transactions(&reformatted,"2026-09","U_SYN_M3").unwrap();
 assert_eq!(value.cash_flows.iter().map(|r|&r.stable_id).collect::<Vec<_>>(),reread.cash_flows.iter().map(|r|&r.stable_id).collect::<Vec<_>>());assert_eq!(value.dividends[0].stable_id,reread.dividends[0].stable_id);assert_ne!(value.raw_sha256,reread.raw_sha256);
}
#[test]fn cash_source_rejects_unknown_missing_invalid_or_conflicting_identity_without_partial_output(){
 for rows in [ROWS.replace("Other Fees","Unknown cash event"),ROWS.replace("amount=\"-0.123456789\"","amount=\"NaN\""),ROWS.replace("currency=\"EUR\"", ""),ROWS.replace("20260918;030400","20260931;030400"),ROWS.replace("accountId=\"U_SYN_M3\" currency=\"USD\"","accountId=\"U_OTHER\" currency=\"USD\""),format!("{ROWS}{ROWS}")]{assert!(preview_cash_transactions(&source(&rows),"2026-09","U_SYN_M3").is_err());}
 assert!(matches!(preview_cash_transactions(&source(ROWS),"2026-08","U_SYN_M3"),Err(Error::Envelope(_))));
}
