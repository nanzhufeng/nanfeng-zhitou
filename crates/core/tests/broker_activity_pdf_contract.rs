use lopdf::{dictionary,Document,Object,Stream};
use nanfeng_core::broker_activity_pdf;
// Deliberately synthetic PDF; separate actual-user-file validation is private.
fn pdf(second:&str)->Vec<u8>{
 let first="Interactive Brokers Activity Statement\nOctober 1, 2026 - October 31, 2026\nAccount\nU***11111\nBase Currency\nUSD\nNet Asset Value\nTotal\nLong\nShort\nTotal\nChange\nCash\n10.00\n5.00\n0.00\n5.00\n-5.00\nStock\n90.00\n108.00\n0.00\n108.00\n18.00\nTotal\n100.00\n113.00\n0.00\n113.00\n13.00\nTime Weighted Rate of Return\n13.00%\nChange in NAV\nTotal\nStarting Value\n100.00\nEnding Value\n113.00\nMark-to-Market Performance Summary\nStocks\nABC\n1\n1\n90\n98\n8\n0\n-5\n0\n3\nDEF\n0\n2\n--\n5\n0\n10\n0\n0\n10\nOpen Positions\nStocks\nUSD\nABC\n1\n1\n90\n90\n98\n98\n8";
 let mut doc=Document::with_version("1.4");let pages=doc.new_object_id();let font=doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"});let mut kids=vec![];
 for text in std::iter::once(first).chain(second.split('\u{000c}')){
  let mut stream=String::from("BT /F1 10 Tf 10 TL 30 700 Td ");for line in text.lines(){let safe=line.replace('\\',"\\\\").replace('(',"\\(").replace(')',"\\)");stream.push_str(&format!("({safe}) Tj T* "));}stream.push_str("ET");
  let content=doc.add_object(Stream::new(dictionary!{},stream.into_bytes()));let page=doc.add_object(dictionary!{"Type"=>"Page","Parent"=>pages,"MediaBox"=>vec![0.into(),0.into(),612.into(),792.into()],"Resources"=>dictionary!{"Font"=>dictionary!{"F1"=>font}},"Contents"=>content});kids.push(Object::Reference(page));
 }
 doc.objects.insert(pages,dictionary!{"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}.into());let catalog=doc.add_object(dictionary!{"Type"=>"Catalog","Pages"=>pages});doc.trailer.set("Root",catalog);let mut raw=vec![];doc.save_to(&mut raw).unwrap();raw
}
const CONTINUATION:&str="Open Positions\nDEF\n2\n1\n0\n0\n5\n10\n10\nForex Balances";
#[test]fn repeated_page_heading_keeps_stock_and_currency_scope_without_creating_daily_data(){
 let raw=pdf(CONTINUATION);let frozen=raw.clone();let r=broker_activity_pdf::inspect(&raw,"2026-10").unwrap();assert_eq!(r.positions.len(),2);assert_eq!(r.positions[1].symbol,"DEF");assert_eq!(r.positions[1].currency,"USD");assert_eq!(r.positions[1].value.to_string(),"10");assert_eq!(r.stock_profit.len(),2);assert_eq!(r.stock_profit[0].total_profit.to_string(),"3");assert_eq!(r.nav["Total"].closing.to_string(),"113");assert_eq!(r.reported_twr_percent.to_string(),"13");assert!(r.account_binding_required);assert!(!r.authenticity_verified);assert!(!r.daily_nav_available);assert_eq!(raw,frozen);
}
#[test]fn different_month_is_rejected_instead_of_rebinding_report(){assert!(broker_activity_pdf::inspect(&pdf(CONTINUATION),"2026-09").is_err());}
#[test]fn damaged_position_amount_cannot_be_silently_skipped_or_replaced_by_zero(){let bad=CONTINUATION.replace("\n5\n10\n10","\n5\nNaN\n10");assert!(broker_activity_pdf::inspect(&pdf(&bad),"2026-10").is_err());}
#[test]fn duplicate_position_identity_is_rejected_across_page_continuation(){let bad=CONTINUATION.replace("DEF","ABC");assert!(broker_activity_pdf::inspect(&pdf(&bad),"2026-10").is_err());}

#[test]fn damaged_nav_component_is_rejected_instead_of_silently_omitting_the_row(){let mut raw=pdf(CONTINUATION);let pattern=b"(5.00) Tj";let start=raw.windows(pattern.len()).position(|w|w==pattern).unwrap()+1;raw[start..start+4].copy_from_slice(b"NaN!");assert!(broker_activity_pdf::inspect(&raw,"2026-10").is_err());}

#[test]fn reported_twr_keeps_the_exact_printed_decimal_precision(){let r=broker_activity_pdf::inspect(&pdf(CONTINUATION),"2026-10").unwrap();assert_eq!(r.reported_twr_percent_text,"13.00%");}

#[test]fn dated_history_retains_source_rows_page_and_local_time_without_promoting_execution(){
 let extra="Trades\nSymbol\nDate/Time\nQuantity\nT. Price\nC. Price\nProceeds\nComm/Fee\nBasis\nRealized P/L\nMTM P/L\nCode\nStocks\nUSD\nABC\n2026-10-05,10:34:34\n2\n105.0000\n107.7700\n-210.00\n-1.99\n211.99\n0.00\n5.54\nO\nWithholding Tax\nDate\nDescription\nAmount\nCode\nUSD\n2026-10-01\nABC Cash Dividend - US Tax\n-1.05\nDividends\nDate\nDescription\nAmount\nUSD\n2026-10-01\nABC Cash Dividend\n10.50\nNotes/Legal Notes\nTrade execution times are displayed in Eastern Time.";
 let raw=pdf(extra);let r=broker_activity_pdf::inspect(&raw,"2026-10").unwrap();let j=serde_json::to_value(&r).unwrap();
 let h=&j["source_history"];assert_eq!(h["version"],"ibkr-activity-history-evidence-v1");assert_eq!(h["trades"].as_array().unwrap().len(),1);assert_eq!(h["cash"].as_array().unwrap().len(),2);
 let t=&h["trades"][0];assert_eq!(t["symbol"],"ABC");assert_eq!(t["date_time_as_printed"],"2026-10-05,10:34:34");assert_eq!(t["reported_time_zone"],"Eastern Time");assert_eq!(t["trade_price"],"105");assert_eq!(t["source"]["page"],2);assert_eq!(t["source"]["sha256"],r.source_sha256);assert!(t.get("effective_ms").is_none());assert!(t.get("execution_id").is_none());assert_eq!(h["cash"][0]["currency"],"USD");assert_eq!(h["cash"][0]["amount"],"-1.05");assert_eq!(h["cash"][1]["amount"],"10.5");assert_eq!(r.parser_version,"ibkr-activity-monthly-evidence-v1");assert!(!r.daily_nav_available);
}

#[test]fn history_keeps_duplicate_printed_rows_backdated_cash_and_unknown_time_zone(){
 let row="ABC\n2026-10-05,10:34:34\n2\n105.0000\n107.7700\n-210.00\n-1.99\n211.99\n0.00\n5.54\nO";
 let r=broker_activity_pdf::inspect(&pdf(&format!("Trades\nStocks\nUSD\n{row}\n{row}\nWithholding Tax\nDate\nDescription\nAmount\nUSD\n2026-06-11\nABC historical tax correction\n10.37")),"2026-10").unwrap();let h=r.source_history.unwrap();assert_eq!(h.trades.len(),2);assert_ne!(h.trades[0].source.line,h.trades[1].source.line);assert!(h.trades[0].reported_time_zone.is_none());assert_eq!(h.cash[0].date_as_printed,"2026-06-11");assert_eq!(h.cash[0].amount.to_string(),"10.37");
}
#[test]fn unreadable_history_does_not_invalidate_old_monthly_binding_or_silently_become_zero(){
 let extra="Trades\nStocks\nUSD\nABC\n2026-10-05,10:34:34\n2\nNaN\n107.77\n-210\n-1.99\n211.99\n0\n5.54\nO\nFees\nDate\nDescription\nAmount\n2026-10-01\nMissing currency fee\n-0.20";
 let r=broker_activity_pdf::inspect(&pdf(extra),"2026-10").unwrap();let h=r.source_history.unwrap();assert!(h.trades.is_empty());assert!(h.cash.is_empty());assert_eq!(h.unreadable.len(),2);assert_eq!(h.unreadable[0].source.page,2);assert_eq!(r.parser_version,"ibkr-activity-monthly-evidence-v1");assert_eq!(r.nav["Total"].closing.to_string(),"113");
}
#[test]fn malformed_printed_history_date_is_retained_for_review_instead_of_disappearing(){
 let r=broker_activity_pdf::inspect(&pdf("Dividends\nDate\nDescription\nAmount\nUSD\n2026-10-99\nABC dividend\n10.50"),"2026-10").unwrap();let h=r.source_history.unwrap();assert!(h.cash.is_empty());assert_eq!(h.unreadable.len(),1);assert!(h.unreadable[0].source.raw_lines.iter().any(|s|s=="2026-10-99"));
}

#[test]fn printed_instrument_contract_keeps_identity_type_and_page_without_guessing(){
 let extra="Financial Instrument Information\nSymbol\nDescription\nConid\nSecurity ID\nUnderlying\nListing Exch\nMultiplier\nType\nCode\nStocks\nABC\nEXAMPLE FUND\n12345\nUS0000000001\nABC\nNASDAQ\n1\nETF\nCodes";
 let r=broker_activity_pdf::inspect(&pdf(extra),"2026-10").unwrap();let j=serde_json::to_value(&r).unwrap();let info=&j["instrument_information"];assert_eq!(info["version"],"ibkr-activity-instrument-evidence-v1");let row=&info["rows"][0];assert_eq!(row["conid"],"12345");assert_eq!(row["security_id"],"US0000000001");assert_eq!(row["instrument_type"],"ETF");assert_eq!(row["listing_exchange"],"NASDAQ");assert_eq!(row["source"]["page"],2);assert_eq!(row["source"]["sha256"],r.source_sha256);assert_eq!(r.parser_version,"ibkr-activity-monthly-evidence-v1");
}

#[test]fn instrument_missing_cells_stay_optional_and_unknown_type_is_not_guessed_from_name(){
 let r=broker_activity_pdf::inspect(&pdf("Financial Instrument Information\nStocks\nABC\nEXAMPLE ETF\n12345\n--\n--\n--\n1\nMYSTERY\nCodes"),"2026-10").unwrap();let i=r.instrument_information.unwrap();assert_eq!(i.rows.len(),1);assert!(i.rows[0].security_id.is_none());assert!(i.rows[0].listing_exchange.is_none());assert!(i.rows[0].underlying.is_none());assert_eq!(i.rows[0].instrument_type.as_deref(),Some("MYSTERY"));
 let r=broker_activity_pdf::inspect(&pdf("Financial Instrument Information\nStocks\nABC\nEXAMPLE\n12345\nUS0000000001\nABC\nNASDAQ\nNaN\nETF\nCodes"),"2026-10").unwrap();assert!(r.instrument_information.as_ref().unwrap().rows.is_empty());assert!(!r.instrument_information.unwrap().unreadable.is_empty());assert_eq!(r.nav["Total"].closing.to_string(),"113");
}

#[test]fn instrument_continuation_reuses_explicit_section_and_keeps_each_page_origin(){
 let rows="Financial Instrument Information\nStocks\nABC\nEXAMPLE COMMON\n12345\nUS0000000001\nABC\nNASDAQ\n1\nCOMMON\n\u{000c}Financial Instrument Information\nSymbol\nDescription\nConid\nSecurity ID\nUnderlying\nListing Exch\nMultiplier\nType\nCode\nDEF\nEXAMPLE ADR\n67890\nUS0000000002\nDEF\nNYSE\n1\nADR\nCodes";
 let r=broker_activity_pdf::inspect(&pdf(rows),"2026-10").unwrap();let i=r.instrument_information.unwrap();assert_eq!(i.rows.len(),2);assert_eq!(i.rows[0].source.page,2);assert_eq!(i.rows[1].source.page,3);assert_eq!(i.rows[1].conid,"67890");assert!(i.unreadable.is_empty());
}
