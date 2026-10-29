use nanfeng_core::broker_flex_positions::preview_positions;
fn raw(row:&str)->Vec<u8>{format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades/><OpenPositions>{row}</OpenPositions><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#).into_bytes()}
const ROW:&str=r#"<OpenPosition accountId="U_SYN_M3" conid="101" symbol="SYNM3" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="2" multiplier="1" costBasisMoney="201.246913578" markPrice="123.456789" positionValue="246.913578" fifoPnlUnrealized="45.666664422"/>"#;
#[test]fn position_source_keeps_declared_cost_value_and_precision_without_calibrating_ledger(){
 let source=raw(ROW);let bytes=source.clone();let preview=preview_positions(&source,"2026-09","U_SYN_M3").unwrap();assert_eq!(preview.positions.len(),1,"position source must not silently disappear");let p=&preview.positions[0];assert_eq!(p.quantity.to_string(),"2");assert_eq!(p.cost_basis_money.unwrap().to_string(),"201.246913578");assert_eq!(p.position_value.to_string(),"246.913578");assert_eq!(p.unrealized_pnl.as_ref().unwrap().to_string(),"45.666664422");assert_eq!(p.currency,"USD");assert_eq!(p.report_date,"20260930");assert!(!preview.complete_numeric_schema_verified);assert_eq!(source,bytes);
 let revised=preview_positions(&raw(&ROW.replace("201.246913578","202.246913578")),"2026-09","U_SYN_M3").unwrap();assert_eq!(p.stable_id,revised.positions[0].stable_id);assert_ne!(preview.raw_sha256,revised.raw_sha256);
}
#[test]fn missing_cost_unsupported_detail_and_ambiguous_summary_are_rejected_not_zero_filled(){
 for row in [ROW.replace("SUMMARY","LOT"),ROW.replace("reportDate=\"20260930\"","reportDate=\"20260929\""),format!("{ROW}{ROW}")]{assert!(preview_positions(&raw(&row),"2026-09","U_SYN_M3").is_err());}
}

#[test]fn missing_cost_remains_unknown_source_without_zero_or_market_guess(){let p=preview_positions(&raw(&ROW.replace("costBasisMoney=\"201.246913578\"","")),"2026-09","U_SYN_M3").unwrap();assert_eq!(p.positions[0].quantity.to_string(),"2");assert_eq!(p.positions[0].cost_basis_money,None);}

#[test]fn listing_exchange_is_retained_for_unambiguous_readonly_quote_matching(){
 let source=raw(&ROW.replace("assetCategory=", "listingExchange=\"NASDAQ\" assetCategory="));
 let p=preview_positions(&source,"2026-09","U_SYN_M3").unwrap();
 assert_eq!(serde_json::to_value(&p.positions[0]).unwrap()["listing_exchange"],"NASDAQ");
 let old=preview_positions(&raw(ROW),"2026-09","U_SYN_M3").unwrap();
 assert!(serde_json::to_value(&old.positions[0]).unwrap().get("listing_exchange").is_none());
}
