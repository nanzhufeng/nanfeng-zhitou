use nanfeng_core::{account_analysis::risk,broker_daily::{self,Point,Report},strict_xirr::RateInterval};
fn series()->broker_daily::analysis::Series{
 let mut points=vec![];for i in 0..20{let date=format!("2026-10-{:02}",i+1);let value=if i%2==0{"0"}else{"20"};points.push(Point{date,nav:"100".parse().unwrap(),nav_text:"100".into(),daily_percent:Some(value.parse().unwrap()),daily_percent_text:value.into(),cumulative_percent:Some("0".parse().unwrap()),cumulative_percent_text:"0".into(),nav_line:i+1,daily_line:i+1,cumulative_line:i+1})}
 let report=Report{version:broker_daily::VERSION.into(),sha256:"a".repeat(64),account:"SYNTHETIC".into(),currency:"USD".into(),measure:"TWR".into(),analysis_period:"Synthetic".into(),points,authenticity_verified:false};broker_daily::analysis::project(&report,None,None,None).unwrap().performance.reported_daily.unwrap()
}
#[test]fn source_statistics_keep_date_gaps_and_do_not_claim_trading_sessions(){
 let mut s=series();for p in &mut s.points[10..]{p.at_ms+=2*86400000;let d=p.twr_original.date.parse::<jiff::civil::Date>().unwrap().checked_add(jiff::Span::new().days(2)).unwrap();p.twr_original.date=d.to_string()}
 let r=risk::reported_daily(&s);assert_eq!(r.samples,20);assert_eq!(r.source_dates,s.points.iter().map(|p|p.at_ms).collect::<Vec<_>>());assert_eq!(r.volatility.unwrap().lower.to_string(),"0.102597835208");assert!(!r.annualized);assert!(r.issues.is_empty());
}
#[test]fn missing_tampered_or_repeated_source_values_are_not_filled_or_dropped(){
 let s=series();for mutation in 0..4{let mut s=s.clone();match mutation{0=>s.points[2].daily_twr=None,1=>s.points[2].daily_twr=Some(RateInterval{lower:"0.1".parse().unwrap(),upper:"0.1".parse().unwrap()}),2=>s.points[2].at_ms=s.points[1].at_ms,_=>s.points[2].twr_original.daily_percent=None};let r=risk::reported_daily(&s);assert_eq!(r.samples,20);assert!(r.volatility.is_none());assert!(r.mean_return.is_none());assert!(!r.issues.is_empty())}
 let mut s=s;s.twr_sha256.clear();assert!(risk::reported_daily(&s).volatility.is_none());
}
#[test]fn old_risk_reports_without_source_statistics_remain_readable(){
 let r=risk::calculate("USD",&[],&[],None);let v=serde_json::to_value(r).unwrap();assert!(v.get("reported_daily").is_none());let r: risk::Report=serde_json::from_value(v).unwrap();assert!(r.reported_daily.is_none());assert!(r.volatility.is_none());
}
