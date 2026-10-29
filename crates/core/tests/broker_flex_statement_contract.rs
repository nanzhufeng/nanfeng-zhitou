use nanfeng_core::broker_flex_statement::preview_statement;

#[test]fn archived_native_v2_partial_positions_source_hash_and_bytes_remain_unchanged(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixtures/m3-standard-source-v2-mixed-native-01a12b2a.json")).unwrap();
 let old=fixture["source"].clone();
 let decoded:nanfeng_core::broker_flex_statement::StandardMonth=serde_json::from_value(old.clone()).unwrap();
 assert_eq!(decoded.parser_version,"ibkr-flex-standard-source-v2-partial-positions");assert_eq!(decoded.unsupported_positions.len(),1);assert!(decoded.unsupported_trades.is_empty());
 assert_eq!(serde_json::to_value(&decoded).unwrap(),old);
 assert_eq!(nanfeng_core::research::bytes_hash(&serde_json::to_vec(&decoded).unwrap()),fixture["parsed_sha256"].as_str().unwrap());
}

#[test]fn archived_native_v1_source_canonical_hash_and_semantics_remain_unchanged(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixtures/m3-standard-source-v1-native.json")).unwrap();
 let old=fixture["source"].clone();
 let decoded:nanfeng_core::broker_flex_statement::StandardMonth=serde_json::from_value(old.clone()).unwrap();
 assert_eq!(decoded.parser_version,"ibkr-flex-standard-source-v1");assert!(decoded.unsupported_positions.is_empty());
 assert_eq!(serde_json::to_value(&decoded).unwrap(),old);
 assert_eq!(nanfeng_core::research::bytes_hash(&serde_json::to_vec(&decoded).unwrap()),fixture["parsed_sha256"].as_str().unwrap());
}
fn raw(actions:&str,nav:&str)->Vec<u8>{format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_M3" currency="USD"/>{nav}<CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_M3" transactionID="DEP1" type="Deposits/Withdrawals" currency="EUR" amount="100.123456789" dateTime="20260902;120000" description="synthetic deposit"/><CashTransaction accountId="U_SYN_M3" transactionID="DIV1" type="Dividends" currency="USD" amount="-1.25" dateTime="20260902;120000" description="synthetic correction" conid="101" symbol="SYNM3"/><CashTransaction accountId="U_SYN_M3" transactionID="FEE1" type="Other Fees" currency="USD" amount="0.25" dateTime="20260902;120000" description="synthetic fee refund"/><CashTransaction accountId="U_SYN_M3" transactionID="INT1" type="Broker Interest Paid" currency="USD" amount="-0.5" dateTime="20260902;120000" description="synthetic interest"/></CashTransactions><CorporateActions>{actions}</CorporateActions></FlexStatement></FlexStatements></FlexQueryResponse>"#).into_bytes()}
const NAV:&str=r#"<ChangeInNAV accountId="U_SYN_M3" fromDate="20260901" toDate="20260930" startingValue="1000.123456789" endingValue="1099.876543219" dividends="-1.25" withholdingTax="-0.1"/>"#;
const ACTION:&str=r#"<CorporateAction accountId="U_SYN_M3" transactionID="CA1" conid="101" symbol="SYNM3" assetCategory="STK" currency="USD" type="FS" reportDate="20260930" dateTime="20260929;120000" description="synthetic split leg" quantity="0.5" value="0.123456789"/>"#;
#[test]fn native_flex_nav_field_names_keep_exact_components_and_reject_conflicting_aliases(){
 let nav=NAV.replace("dividends=\"-1.25\"",r#"dividends="-1.25" mtm="123.123456789" fxTranslation="0.123" netFxTrading="0" feesReceivables="0" commissionReceivables="0" otherIncome="1.5" withholdingTaxCollected="0.1" twr="2.5""#);
 let parsed=preview_statement(&raw("",&nav),"2026-09","U_SYN_M3").unwrap();let c=&parsed.nav_snapshots[0].components;
 for (key,value) in [("markToMarket","123.123456789"),("forexTranslation","0.123"),("netForexTrading","0"),("feesReceivable","0"),("commissionsReceivable","0"),("otherIncome","1.5"),("withholdingTaxCollected","0.1")]{assert_eq!(c.get(key).unwrap().to_string(),value)}
 assert!(!c.contains_key("mtm")&&!c.contains_key("twr"),"aliases must not double-count and percentage return is not a monetary component");
 let same=nav.replace("mtm=",r#"markToMarket="123.123456789" mtm="#);assert!(preview_statement(&raw("",&same),"2026-09","U_SYN_M3").is_ok());
 let conflict=nav.replace("mtm=",r#"markToMarket="999" mtm="#);assert!(preview_statement(&raw("",&conflict),"2026-09","U_SYN_M3").is_err());
}
#[test]fn full_standard_month_retains_corporate_and_nav_source_without_deriving_cash_or_fx(){
 let bytes=raw(ACTION,NAV);let original=bytes.clone();let p=preview_statement(&bytes,"2026-09","U_SYN_M3").unwrap();
 assert_eq!(p.corporate_actions.len(),1);let action=&p.corporate_actions[0];assert_eq!(action.external_id.as_deref(),Some("CA1"));assert_eq!(action.source_type,"FS");assert_eq!(action.quantity.as_ref().unwrap().to_string(),"0.5");assert_eq!(action.value.as_ref().unwrap().to_string(),"0.123456789");assert!(action.amount.is_none()&&action.proceeds.is_none());
 let nav=&p.nav_snapshots[0];assert_eq!(nav.starting.amount.to_string(),"1000.123456789");assert_eq!(nav.ending.amount.to_string(),"1099.876543219");assert_eq!(nav.base_currency,"USD");assert!(!nav.components.contains_key("interest"));assert_eq!(p.cash_flows[0].money.currency,"EUR");assert_eq!(p.dividends[0].money.amount.to_string(),"-1.25");assert_eq!(p.fees[0].money.amount.to_string(),"0.25");assert_eq!(p.interest[0].money.amount.to_string(),"-0.5");assert!(p.time_zone_confirmation_required&&!p.complete_numeric_schema_verified);assert_eq!(bytes,original);
 let revised=preview_statement(&raw(&ACTION.replace("0.123456789","0.987654321"),NAV),"2026-09","U_SYN_M3").unwrap();assert_eq!(action.stable_id,revised.corporate_actions[0].stable_id);assert_ne!(p.raw_sha256,revised.raw_sha256);
}
#[test]fn corporate_fallback_keeps_equal_occurrences_and_nav_missing_values_are_not_zero_filled(){
 let anonymous=ACTION.replace("transactionID=\"CA1\"","");let p=preview_statement(&raw(&format!("{anonymous}{anonymous}"),NAV),"2026-09","U_SYN_M3").unwrap();assert_eq!(p.corporate_actions.len(),2);assert_ne!(p.corporate_actions[0].stable_id,p.corporate_actions[1].stable_id);assert_eq!(p.corporate_actions[1].occurrence,2);
 for (actions,nav) in [(format!("{ACTION}{ACTION}"),NAV.to_owned()),(ACTION.to_owned(),NAV.replace("endingValue=\"1099.876543219\"","")),(ACTION.replace("dateTime=\"20260929;120000\"","dateTime=\"20261001;120000\""),NAV.to_owned()),(ACTION.to_owned(),NAV.replace("fromDate=\"20260901\"","fromDate=\"20260801\""))]{assert!(preview_statement(&raw(&actions,&nav),"2026-09","U_SYN_M3").is_err());}
}
