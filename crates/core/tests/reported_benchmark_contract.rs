use nanfeng_core::{account_analysis::benchmarks::{self,History,Quote},broker_daily::{self,analysis}};
fn stamp(s:&str)->i64{s.parse::<jiff::civil::Date>().unwrap().to_zoned(jiff::tz::TimeZone::UTC).unwrap().timestamp().as_millisecond()}
fn source()->broker_daily::Report{
 let mut raw=String::from("Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\nIntroduction,Data,Synthetic,U1234567,,USD,Individual,October 2026 (Daily),TWR\nAllocation by Asset Class,Header,Date,Equities,Cash,NAV\nTime Period Performance Statistics,Header,Date,Account,Long,Short,Total\nCumulative Performance Statistics,Header,Date,Account,Long,Short,Total\n");
 for (day,total) in [(1,"10"),(2,"21"),(3,"33.1")]{raw+=&format!("Allocation by Asset Class,Data,202610{day:02},80,20,100\nTime Period Performance Statistics,Data,10/{day:02}/26,U1234567,10,-,10\nCumulative Performance Statistics,Data,10/{day:02}/26,U1234567,{total},-,{total}\n")}
 broker_daily::inspect(raw.as_bytes()).unwrap()
}
fn history(id:&str,currency:&str,tz:&str,prices:&[&str])->History{History{id:id.into(),currency:currency.into(),timezone:tz.into(),price_return:id!="fx_usdcny",source:"SYNTHETIC independent golden endpoints".into(),quotes:prices.iter().enumerate().map(|(i,v)|Quote{day_ms:stamp(&format!("2026-10-{:02}",i+1)),close:v.parse().unwrap()}).collect()}}
#[test]fn reported_source_requires_actual_origin_and_retains_per_date_gaps(){
 let twr=source();let h=history("sp500","USD","America/New_York",&["100","110","121"]);
 let full=analysis::project(&twr,None,None,None).unwrap();let full=benchmarks::reported::compare(&twr,full.performance.reported_daily.as_ref().unwrap(),&h,None).unwrap();
 assert!(full.points.is_empty());let full=full.reported_daily.unwrap();assert_eq!(full.origin_ms,None);assert!(full.points.iter().all(|p|p.rate.is_none()&&p.lead_pp.is_none()&&p.issue.is_some()));assert!(!full.software_certified);
 let reference=full.price_reference.as_ref().unwrap();
 assert_eq!(reference.from_ms,stamp("2026-10-01"));
 assert_eq!(reference.to_ms,stamp("2026-10-03"));
 assert_eq!(reference.rate.lower.to_string(),"0.21");
 assert_eq!(full.points.iter().map(|point|point.price_reference_rate.as_ref().unwrap().lower.to_string()).collect::<Vec<_>>(),["0","0.1","0.21"]);
 let sub=analysis::project(&twr,None,Some("2026-10-02"),None).unwrap();let sub=sub.performance.reported_daily.unwrap();let result=benchmarks::reported::compare(&twr,&sub,&h,None).unwrap().reported_daily.unwrap();
 assert_eq!(result.origin_ms,Some(stamp("2026-10-01")));assert_eq!(result.points[0].rate.as_ref().unwrap().lower.to_string(),"0.1");assert_eq!(result.points[1].rate.as_ref().unwrap().lower.to_string(),"0.21");assert_eq!(result.points[1].lead_pp.as_ref().unwrap().lower.to_string(),"0");
 let mut missing=h.clone();missing.quotes.remove(1);let result=benchmarks::reported::compare(&twr,&sub,&missing,None).unwrap().reported_daily.unwrap();assert!(result.points[0].rate.is_none());assert!(result.points[0].price_reference_rate.is_none());assert!(result.points[0].issue.as_ref().unwrap().contains("同日"));assert!(result.points[1].rate.is_some());assert!(result.points[1].period_rate.is_none(),"do not fill an absent source endpoint with a previous close");
}
#[test]fn reported_source_requires_exact_fx_dates_and_never_supplies_mwr_or_principal(){
 let twr=source();let sub=analysis::project(&twr,None,Some("2026-10-02"),None).unwrap().performance.reported_daily.unwrap();let h=history("csi300","CNY","Asia/Shanghai",&["100","110","121"]);let mut fx=history("fx_usdcny","CNY","Europe/London",&["7","7.7","7.7"]);
 let absent=benchmarks::reported::compare(&twr,&sub,&h,None).unwrap().reported_daily.unwrap();assert!(absent.points.iter().all(|p|p.rate.is_none()));
 let value=benchmarks::reported::compare(&twr,&sub,&h,Some(&fx)).unwrap();assert!(value.points.is_empty()&&value.daily_points.is_empty()&&value.principal_points.is_empty());let value=value.reported_daily.unwrap();assert_eq!(value.points[0].rate.as_ref().unwrap().lower.to_string(),"0");assert_eq!(value.points[1].rate.as_ref().unwrap().lower.to_string(),"0.1");assert_eq!(value.points[1].lead_pp.as_ref().unwrap().lower.to_string(),"11");assert_eq!(value.points[1].origin_fx_quote_ms,Some(stamp("2026-10-01")));
 fx.quotes.remove(1);let gap=benchmarks::reported::compare(&twr,&sub,&h,Some(&fx)).unwrap().reported_daily.unwrap();assert!(gap.points[0].rate.is_none());assert!(gap.points[1].rate.is_some());
 let mut tampered=sub.clone();tampered.points[0].twr=None;assert!(benchmarks::reported::compare(&twr,&tampered,&h,Some(&fx)).is_err());
 let mut foreign=sub;foreign.twr_sha256="different".into();assert!(benchmarks::reported::compare(&twr,&foreign,&h,Some(&fx)).is_err());
}
