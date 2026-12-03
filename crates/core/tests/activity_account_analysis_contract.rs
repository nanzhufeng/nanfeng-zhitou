use nanfeng_core::{account_analysis::activity::{self,Month},broker_activity_pdf};
#[path="../test-support/broker_pdf_fixture.rs"] mod fixture;
fn month(period:&str,id:&str)->Month{let mut report=broker_activity_pdf::inspect(&fixture::activity_fixture("U***4567","13.00"),"2026-10").unwrap();report.period=period.into();Month{raw_id:id.into(),raw_sha256:report.source_sha256.clone(),report}}
#[test]
fn monthly_mtm_aggregates_exactly_without_inventing_daily_or_realized_returns(){
 let a=contract_month("2026-09","sep","12345","COMMON");let mut b=contract_month("2026-10","oct","12345","COMMON");b.report.nav.get_mut("Total").unwrap().opening="113".parse().unwrap();b.report.nav.get_mut("Total").unwrap().closing="126".parse().unwrap();
 let p=activity::project("U1234567",&[a,b],None,None).unwrap();assert_eq!(p.rows.len(),1);let r=&p.rows[0];assert_eq!(r.profit.unwrap().to_string(),"16");assert_eq!(r.profit_basis,"reported_mtm");assert!(r.realized.is_none());assert!(r.unrealized_change.is_none());assert!(r.dividends.is_none());assert!(r.taxes.is_none());assert!(r.rate.is_none());assert_eq!(r.records.len(),2);
 assert_eq!(p.from_date.as_deref(),Some("2026-09-01"));assert_eq!(p.to_date.as_deref(),Some("2026-10-31"));let segments=activity::segments("U1234567",&p.activity_history).unwrap();let performance=nanfeng_core::account_analysis::performance::calculate("U1234567","USD",&segments).unwrap();assert_eq!(performance.points[1].net_assets.unwrap().to_string(),"126");assert!(performance.points.iter().all(|p|p.profit.is_none()&&p.mwr_period.is_none()));let c=nanfeng_core::account_analysis::calendar::build("U1234567","USD",&segments,&[]).unwrap();assert!(c.days.is_empty());assert_eq!(c.months.len(),2);assert!(c.months.iter().all(|c|c.twr.is_none()&&c.profit.is_none()));assert_eq!(p.activity_history[0].report.reported_twr_percent_text,"13.00%");
}
#[test]
fn whole_month_filter_never_splits_a_month_and_gaps_never_become_cumulative_mtm(){
 let a=month("2026-08","aug");let b=month("2026-10","oct");let all=activity::project("U1234567",&[a.clone(),b.clone()],None,None).unwrap();assert!(all.rows[0].profit.is_none());assert_eq!(all.activity_history.len(),2);
 let p=activity::project("U1234567",&[a,b.clone()],Some("2026-10-01"),Some("2026-10-31")).unwrap();assert_eq!(p.rows[0].profit.unwrap().to_string(),"8");assert_eq!(p.activity_history.len(),1);
 let p=activity::project("U1234567",&[b.clone()],Some("2026-10-02"),Some("2026-10-31")).unwrap();assert!(p.rows.is_empty());assert!(!p.issues.is_empty());assert!(activity::project("U1234567",&[b.clone(),b],None,None).is_err());assert!(activity::project("U1234567",&[],Some("2026-02-30"),None).is_err());
}

#[test]fn stock_detail_links_only_exact_currency_source_trades_without_turning_printed_realized_into_account_returns(){
 let row="ABC\n2026-10-05,10:34:34\n2\n105\n107.77\n-210\n-1.99\n211.99\n7.77\n5.54\nO";
 let raw=fixture::activity_fixture_with_extra("U***4567","13.00",&format!("Trades\nStocks\nUSD\n{row}\nHKD\n{row}\nDividends\nDate\nDescription\nAmount\nUSD\n2026-10-01\nABC printed dividend\n10.50"));let report=broker_activity_pdf::inspect(&raw,"2026-10").unwrap();let sha=report.source_sha256.clone();let p=activity::project("U1234567",&[Month{raw_id:"oct".into(),raw_sha256:sha.clone(),report}],None,None).unwrap();let r=&p.rows[0];let j=serde_json::to_value(r).unwrap();assert_eq!(j["activity_trade_sources"].as_array().unwrap().len(),1);assert_eq!(j["activity_trade_sources"][0]["currency"],"USD");assert_eq!(j["activity_trade_sources"][0]["realized_profit"],"7.77");assert_eq!(j["activity_trade_sources"][0]["source"]["sha256"],sha);assert_eq!(r.profit.unwrap().to_string(),"8");assert!(r.realized.is_none());assert!(r.dividends.is_none());
}

#[test]fn monthly_projection_rejects_history_origin_from_another_raw_source(){
 let mut m=month("2026-10","oct");let h=m.report.source_history.as_mut().unwrap();h.unreadable.push(nanfeng_core::broker_activity_pdf::history::Unreadable{section:"Trades".into(),reason:"fixture".into(),source:nanfeng_core::broker_activity_pdf::history::Origin{sha256:"other".into(),page:1,line:1,end_line:1,raw_lines:vec!["fixture".into()]}});assert!(activity::project("U1234567",&[m],None,None).is_err());
}

#[test]fn printed_contract_reaches_shared_allocation_without_fabricating_financing_or_classification_ids(){
 let extra="Financial Instrument Information\nSymbol\nDescription\nConid\nSecurity ID\nUnderlying\nListing Exch\nMultiplier\nType\nCode\nStocks\nABC\nEXAMPLE ETF\n12345\nUS0000000001\nABC\nNASDAQ\n1\nETF\nCodes";
 let report=broker_activity_pdf::inspect(&fixture::activity_fixture_with_extra("U***4567","13.00",extra),"2026-10").unwrap();let sha=report.source_sha256.clone();let p=activity::project("U1234567",&[Month{raw_id:"oct".into(),raw_sha256:sha.clone(),report}],None,None).unwrap();let j=serde_json::to_value(&p).unwrap();let a=&j["allocation"];assert_eq!(a["net_assets"],"113");assert_eq!(a["holdings"],"98");assert_eq!(a["cash"],"15");assert!(a["financing"].is_null());assert_eq!(a["entries"][0]["concentration_key"],"ibkr:12345");assert_ne!(a["entries"][0]["id"],"12345");assert_eq!(a["entries"][0]["kind"],"etf");assert!(a["entries"][0]["industry"].is_null());assert_eq!(a["reported_source"]["sha256"],sha);assert_eq!(a["reported_source"]["positions"][0]["contract"]["security_id"],"US0000000001");assert!(!j["activity_history"][0]["report"]["daily_nav_available"].as_bool().unwrap());
}

#[test]fn monthly_allocation_preserves_negative_cash_accrual_and_missing_fx_without_inferred_financing(){
 let mut m=month("2026-10","oct");m.report.nav.get_mut("Cash").unwrap().closing="-5".parse().unwrap();m.report.nav.get_mut("Total").unwrap().closing="103".parse().unwrap();let mut accrued=m.report.nav["Cash"].clone();accrued.closing="10".parse().unwrap();m.report.nav.insert("Dividend Accruals".into(),accrued);
 let a=activity::project("U1234567",&[m.clone()],None,None).unwrap().allocation.unwrap();assert_eq!(a.net_assets.unwrap().to_string(),"103");assert_eq!(a.cash.unwrap().to_string(),"-5");assert_eq!(a.holdings.unwrap().to_string(),"98");assert!(a.financing.is_none());assert!(a.entries.iter().any(|e|e.kind=="accrual"&&e.value.unwrap().to_string()=="10"));assert_eq!(a.top_five.as_ref().unwrap().lower.to_string(),"1");
 m.report.positions[0].currency="HKD".into();let a=activity::project("U1234567",&[m],None,None).unwrap().allocation.unwrap();assert!(a.entries[0].value.is_none());assert_eq!(a.reported_source.unwrap().positions[0].value.to_string(),"98");assert!(a.dimensions.is_empty());assert!(a.top_five.is_none());assert_eq!(a.net_assets.unwrap().to_string(),"103");assert!(a.financing.is_none());
}
#[test]fn conflicting_contracts_never_create_a_canonical_classification_or_concentration_identity(){
 let mut m=month("2026-10","oct");let raw=fixture::activity_fixture_with_extra("U***4567","13.00","Financial Instrument Information\nStocks\nABC\nEXAMPLE\n12345\nUS0000000001\nABC\nNASDAQ\n1\nETF\nCodes");m.report=broker_activity_pdf::inspect(&raw,"2026-10").unwrap();m.raw_sha256=m.report.source_sha256.clone();let info=m.report.instrument_information.as_mut().unwrap();let mut other=info.rows[0].clone();other.conid="99999".into();info.rows.push(other);
 let a=activity::project("U1234567",&[m.clone()],None,None).unwrap().allocation.unwrap();assert!(a.entries[0].concentration_key.is_none());assert_eq!(a.entries[0].kind,"security");assert!(a.reported_source.unwrap().positions[0].contract.is_none());m.report.instrument_information.as_mut().unwrap().rows[0].source.sha256="other".into();assert!(activity::project("U1234567",&[m],None,None).is_err());
}

#[test]fn reported_accrual_is_not_a_sixth_security_in_top_five_concentration(){
 let mut m=month("2026-10","oct");let base=m.report.positions[0].clone();m.report.positions=(0..6).map(|i|{let mut p=base.clone();p.symbol=format!("STOCK{i}");p.value="1".parse().unwrap();p}).collect();m.report.nav.get_mut("Stock").unwrap().closing="6".parse().unwrap();m.report.nav.get_mut("Cash").unwrap().closing="0".parse().unwrap();m.report.nav.get_mut("Total").unwrap().closing="106".parse().unwrap();let mut accrual=m.report.nav["Cash"].clone();accrual.closing="100".parse().unwrap();m.report.nav.insert("Dividend Accruals".into(),accrual);
 let a=activity::project("U1234567",&[m],None,None).unwrap().allocation.unwrap();assert!(a.top_five.unwrap().lower.to_string().starts_with("0.833333"));assert_eq!(a.holdings.unwrap().to_string(),"6");
}

fn contract_month(period:&str,id:&str,conid:&str,kind:&str)->Month {
 let raw=fixture::activity_fixture_with_extra("U***4567","13.00",&format!("Financial Instrument Information\nStocks\nABC\nEXAMPLE {kind}\n{conid}\nUS0000000001\nABC\nNASDAQ\n1\n{kind}\nCodes"));
 let mut report=broker_activity_pdf::inspect(&raw,"2026-10").unwrap();report.period=period.into();Month{raw_id:id.into(),raw_sha256:report.source_sha256.clone(),report}
}
#[test]fn monthly_profit_uses_printed_contract_type_and_preserves_base_currency(){
 let mut m=contract_month("2026-10","oct","12345","ADR");m.report.positions[0].currency="HKD".into();
 let p=activity::project("U1234567",&[m],None,None).unwrap();let row=&p.rows[0];assert_eq!(row.category,"ADR");assert_eq!(row.currency,"USD");assert_eq!(row.profit.unwrap().to_string(),"8");assert!(row.value.is_none());let j=serde_json::to_value(row).unwrap();assert_eq!(j["activity_instruments"][0]["conid"],"12345");assert_eq!(j["activity_instruments"][0]["instrument_type"],"ADR");assert_ne!(row.conid,"12345");assert!(row.realized.is_none());
}
#[test]fn monthly_profit_never_merges_a_reused_ticker_or_inherits_its_new_contract_holding(){
 let a=contract_month("2026-09","sep","12345","ETF");let b=contract_month("2026-10","oct","99999","COMMON");let p=activity::project("U1234567",&[a,b],None,None).unwrap();assert_eq!(p.rows.len(),2);assert!(p.rows.iter().all(|r|r.profit.unwrap().to_string()=="8"));let old=p.rows.iter().find(|r|r.category=="ETF").unwrap();assert!(old.value.is_none());assert!(old.quantity.is_none());assert!(!old.closed,"absence is not a printed closing trade");let current=p.rows.iter().find(|r|r.category=="STK").unwrap();assert_eq!(current.value.unwrap().to_string(),"98");assert_ne!(old.conid,current.conid);
}
#[test]fn monthly_profit_aggregates_only_exact_contract_and_retains_each_original_proof(){
 let a=contract_month("2026-09","sep","12345","ETF");let b=contract_month("2026-10","oct","12345","ETF");let p=activity::project("U1234567",&[a,b],None,None).unwrap();assert_eq!(p.rows.len(),1);assert_eq!(p.rows[0].category,"ETF");assert_eq!(p.rows[0].profit.unwrap().to_string(),"16");let j=serde_json::to_value(&p.rows[0]).unwrap();assert_eq!(j["activity_instruments"].as_array().unwrap().len(),2);assert_eq!(p.rows[0].records.len(),2);
}
#[test]fn missing_or_ambiguous_monthly_contract_does_not_guess_cross_month_identity(){
 let a=month("2026-09","sep");let b=month("2026-10","oct");let p=activity::project("U1234567",&[a,b],None,None).unwrap();assert_eq!(p.rows.len(),2);assert!(p.rows.iter().all(|r|r.category=="SECURITY"));
 let mut a=contract_month("2026-09","sep","12345","ETF");let mut other=a.report.instrument_information.as_ref().unwrap().rows[0].clone();other.conid="99999".into();a.report.instrument_information.as_mut().unwrap().rows.push(other);let b=contract_month("2026-10","oct","12345","ETF");let p=activity::project("U1234567",&[a,b],None,None).unwrap();assert_eq!(p.rows.len(),2);let unknown=p.rows.iter().find(|r|r.category=="SECURITY").unwrap();assert!(serde_json::to_value(unknown).unwrap()["activity_instruments"].as_array().unwrap().is_empty());assert!(unknown.value.is_none());assert!(!unknown.issues.is_empty());
}
