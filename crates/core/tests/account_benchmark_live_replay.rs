//! Explicit local replay of five public Native receipts; no network or user account access.
use nanfeng_core::account_analysis::{benchmarks::{self, RawHistory},performance::Segment};
use nanfeng_core::portfolio_returns::scoped::Input;
#[test]
#[ignore = "requires NANFENG_BENCHMARK_RECEIPTS from an actual public transport capture"]
fn replay_native_public_sources_preserves_identity_completed_dates_and_fx_boundaries() {
 let path=std::env::var("NANFENG_BENCHMARK_RECEIPTS").expect("explicit saved public receipt path");
 let bytes=std::fs::read(path).unwrap();assert!(bytes.len()<6_000_000);
 let receipts:Vec<serde_json::Value>=serde_json::from_slice(&bytes).unwrap();assert_eq!(receipts.len(),5);
 let mut histories=Vec::new();let mut summary=Vec::new();
 for id in ["csi300","sp500","ndx","sse","fx_usdcny"] {
  let raw=receipts.iter().find(|r|r["id"]==id).unwrap();
  let raw=RawHistory{id:id.into(),body:raw["body"].as_str().unwrap().into(),fetched_ms:raw["fetchedMs"].as_i64().unwrap()};
  let h=benchmarks::parse(&raw).unwrap();assert!(h.quotes.len()>1000);assert!(h.quotes.windows(2).all(|q|q[0].day_ms<q[1].day_ms));assert!(h.quotes.iter().all(|q|q.close.is_positive()));
  let last=h.quotes.last().unwrap().day_ms;
  let fetched=jiff::Timestamp::from_millisecond(raw.fetched_ms).unwrap().to_zoned(jiff::tz::TimeZone::get(&h.timezone).unwrap()).date();
  let last_date=jiff::Timestamp::from_millisecond(last).unwrap().to_zoned(jiff::tz::TimeZone::UTC).date();assert!(last_date<fetched,"never use today's partial bar");
  summary.push(serde_json::json!({"id":id,"currency":h.currency,"timezone":h.timezone,"source":h.source,"parsed_points":h.quotes.len(),"first_ms":h.quotes[0].day_ms,"last_ms":last,"fetched_ms":raw.fetched_ms}));histories.push(h);
 }
 let common=histories[0].quotes.iter().map(|q|q.day_ms).filter(|d|histories.iter().all(|h|h.quotes.iter().any(|q|q.day_ms==*d))).collect::<Vec<_>>();
 let pair=common.windows(2).rev().find(|d|d[1]-d[0]==86_400_000).unwrap();
 let segment=Segment{account:"ISOLATED_PUBLIC_REPLAY".into(),currency:"CNY".into(),source:"SYNTHETIC constant 100 account; not user history".into(),input:Input{from_ms:pair[0],to_ms:pair[1],opening:Some("100".parse().unwrap()),closing:Some("100".parse().unwrap()),flows:vec![],points:vec![],reviewed:true,approximate_requested:false,issues:vec![],fee_tax_proofs:vec![]}};
 for h in &histories[..4] {
  let c=benchmarks::compare_with_fx(&segment.account,"CNY",&[segment.clone()],h,Some(&histories[4])).unwrap();
  assert_eq!(c.currency,"CNY");assert!(c.issue.is_none());assert_eq!(c.points.len(),1);assert!(c.points[0].risk_dates_aligned);assert_eq!(c.points[0].quote_ms,pair[1]);
  if h.currency=="USD"{assert_eq!(c.points[0].fx_quote_ms,Some(pair[1]));}
 }
 let output=std::env::var("NANFENG_BENCHMARK_REPLAY_OUT").expect("explicit report path");
 std::fs::write(output,serde_json::to_vec_pretty(&serde_json::json!({"public_sources":summary,"same_currency_boundaries":pair,"synthetic_account_only":true,"full_account_risk_acceptance":false})).unwrap()).unwrap();
}
