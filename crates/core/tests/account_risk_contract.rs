use nanfeng_core::{account_analysis::risk::{self,Observation,Benchmark,Reference},strict_xirr::RateInterval};
fn rate(v:&str)->RateInterval{RateInterval{lower:v.parse().unwrap(),upper:v.parse().unwrap()}}
fn observations(double:bool)->Vec<Observation>{(0..20).map(|i|Observation{from_ms:1767312000000+i*86400000,to_ms:1767312000000+(i+1)*86400000,rate:rate(if i%2==0{"0"}else if double{"0.2"}else{"0.1"}),source:format!("independent dated source {i}"),certified:true}).collect()}
#[test]
fn source_interval_volatility_sharpe_and_beta_use_the_same_twenty_dates(){
 let own=observations(true);let benchmark=Benchmark{id:"index".into(),currency:"CNY".into(),observations:observations(false)};let reference=Reference{sampling:None,interval_ms:Some(86400000),per_interval:"0".parse().unwrap(),source:"explicit zero reference assumption, not a missing rate".into()};
 let result=risk::calculate("CNY",&own,&[benchmark],Some(&reference));assert_eq!(result.samples,20);assert!(!result.annualized);assert_eq!(result.volatility.as_ref().unwrap().lower.to_string(),"0.102597835208");assert_eq!(result.volatility.as_ref().unwrap().upper.to_string(),"0.102597835209");assert_eq!(result.beta[0].value.as_ref().unwrap().lower.to_string(),"2");assert_eq!(result.beta[0].value.as_ref().unwrap().upper.to_string(),"2");let sharpe=result.sharpe.unwrap();assert!(sharpe.lower.to_string().parse::<rust_decimal::Decimal>().unwrap()<"0.97468".parse::<rust_decimal::Decimal>().unwrap());assert!(sharpe.upper.to_string().parse::<rust_decimal::Decimal>().unwrap()>"0.97467".parse::<rust_decimal::Decimal>().unwrap());
}
#[test]
fn insufficient_gapped_uncertified_or_unreferenced_series_do_not_invent_risk(){
 let own=observations(true);assert!(risk::calculate("CNY",&own[..2],&[],None).volatility.is_none());assert!(risk::calculate("CNY",&own,&[],None).sharpe.is_none());let mut gap=own.clone();gap[5].from_ms-=86400000;assert!(risk::calculate("CNY",&gap,&[],None).volatility.is_none());let mut uncertain=own;uncertain[0].certified=false;assert!(risk::calculate("CNY",&uncertain,&[],None).volatility.is_none());
}
#[test]
fn session_risk_requires_explicit_closed_dates_and_aligns_actual_benchmark_dates(){
 let mut own=observations(true);let origin=own[0].from_ms;let mut cursor=origin;let mut closed=vec![];
 for(i,o)in own.iter_mut().enumerate(){o.from_ms=cursor;let length=if i%5==4{3}else{1};o.to_ms=cursor+length*86400000;for d in 1..length{closed.push(risk::ClosedDate{at_ms:cursor+d*86400000,source:format!("explicit market notice {i}/{d}")})}cursor=o.to_ms;}
 let benchmark=Benchmark{id:"index".into(),currency:"CNY".into(),observations:own.iter().map(|o|Observation{rate:rate(if o.rate.lower.to_string()=="0"{"0"}else{"0.1"}),..o.clone()}).collect()};
 assert!(risk::calculate("CNY",&own,&[benchmark.clone()],None).volatility.is_none());
 let result=risk::calculate_sessions("CNY",&own,&[benchmark.clone()],&closed);assert_eq!(result.volatility.as_ref().unwrap().lower.to_string(),"0.102597835208");assert_eq!(result.beta[0].value.as_ref().unwrap().lower.to_string(),"2");assert_eq!(result.from_ms,Some(origin));assert_eq!(result.to_ms,Some(cursor));assert_eq!(result.interval_ms,None);assert!(!result.annualized);
 assert_eq!(result.sampling.as_deref(),Some("trading_sessions"));assert!(!result.calendar_sources.is_empty());
 let reference=Reference{sampling:Some("trading_sessions".into()),interval_ms:None,per_interval:"0".parse().unwrap(),source:"explicit per-session assumption".into()};assert!(risk::with_reference(result.clone(),reference).sharpe.is_some());
 let elapsed=Reference{sampling:None,interval_ms:Some(86400000),per_interval:"0".parse().unwrap(),source:"one calendar day".into()};assert!(risk::with_reference(result,elapsed).sharpe.is_none());
 assert!(risk::calculate_sessions("CNY",&own,&[benchmark.clone()],&closed[1..]).volatility.is_none());
 let mut shifted=benchmark;shifted.observations[0].to_ms+=86400000;assert!(risk::calculate_sessions("CNY",&own,&[shifted],&closed).beta[0].value.is_none());
}
