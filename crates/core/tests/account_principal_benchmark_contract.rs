use nanfeng_core::account_analysis::{benchmarks::{self,History,Quote},calendar::PrincipalObservation,principal::{Basis,Flow}};
fn day(v:&str)->i64 {v.parse::<jiff::civil::Date>().unwrap().to_zoned(jiff::tz::TimeZone::UTC).unwrap().timestamp().as_millisecond()}
#[test]
fn confirmed_capital_origin_and_dated_flows_own_the_unannualized_benchmark(){
 let basis=Basis{account:"A".into(),currency:"CNY".into(),source:"confirmed capital history".into(),from_ms:day("2025-01-02"),through_ms:day("2026-01-05"),opening:"100".parse().unwrap(),flows:vec![Flow{at_ms:day("2025-01-03"),amount:"100".parse().unwrap()}]};
 let history=History{id:"csi300".into(),currency:"CNY".into(),timezone:"Asia/Shanghai".into(),price_return:true,source:"independent literal index source".into(),quotes:vec![("2025-01-02","100"),("2025-01-03","100"),("2025-12-31","110"),("2026-01-05","120")].into_iter().map(|(d,p)|Quote{day_ms:day(d),close:p.parse().unwrap()}).collect()};
 let observations=vec![PrincipalObservation{account:"A".into(),currency:"CNY".into(),source:"actual account source".into(),at_ms:day("2026-01-05"),principal:"200".parse().unwrap(),net_profit:"50".parse().unwrap()}];
 let result=benchmarks::compare_principal(&basis,&observations,&history,None).unwrap();assert_eq!(result.len(),1);
 assert_eq!(result[0].origin_ms,day("2025-01-02"));assert_eq!(result[0].rate.as_ref().unwrap().lower.to_string(),"0.2");assert_eq!(result[0].lead_pp.as_ref().unwrap().lower.to_string(),"5");
 let mut usd=basis.clone();usd.currency="USD".into();let mut usd_observations=observations.clone();usd_observations[0].currency="USD".into();
 assert!(benchmarks::compare_principal(&usd,&usd_observations,&history,None).is_err());
 let fx=History{id:"fx_usdcny".into(),currency:"CNY".into(),timezone:"Europe/London".into(),price_return:false,source:"literal dated FX".into(),quotes:vec![("2025-01-02","2"),("2025-01-03","2"),("2026-01-05","4")].into_iter().map(|(d,p)|Quote{day_ms:day(d),close:p.parse().unwrap()}).collect()};
 let converted=benchmarks::compare_principal(&usd,&usd_observations,&history,Some(&fx)).unwrap();
 assert_eq!(converted[0].rate.as_ref().unwrap().lower.to_string(),"-0.4");assert_eq!(converted[0].lead_pp.as_ref().unwrap().lower.to_string(),"65");
 // A cropped December/January chart is irrelevant: no window enters the origin API.
 let mut mismatch=observations.clone();mismatch[0].principal="201".parse().unwrap();assert!(benchmarks::compare_principal(&basis,&mismatch,&history,None).unwrap()[0].rate.is_none());
 let mut other=observations.clone();other[0].account="B".into();assert!(benchmarks::compare_principal(&basis,&other,&history,None).is_err());
}

#[test]
fn capital_deposited_on_closed_terminal_date_remains_uninvested_cash(){
 let basis=Basis{account:"A".into(),currency:"CNY".into(),source:"confirmed".into(),from_ms:day("2026-01-02"),through_ms:day("2026-01-04"),opening:"100".parse().unwrap(),flows:vec![Flow{at_ms:day("2026-01-04"),amount:"100".parse().unwrap()}]};
 let history=History{id:"csi300".into(),currency:"CNY".into(),timezone:"Asia/Shanghai".into(),price_return:true,source:"closed market source".into(),quotes:vec![Quote{day_ms:day("2026-01-02"),close:"100".parse().unwrap()}]};
 let o=PrincipalObservation{account:"A".into(),currency:"CNY".into(),source:"actual".into(),at_ms:day("2026-01-04"),principal:"200".parse().unwrap(),net_profit:"0".parse().unwrap()};
 let points=benchmarks::compare_principal(&basis,&[o],&history,None).unwrap();
 assert_eq!(points[0].rate.as_ref().map(|r|r.lower.to_string()),Some("0".into()),"closed-day capital stays cash; no synthetic quote");
 assert_eq!(points[0].quote_ms,Some(day("2026-01-02")));
}

#[test]
fn channel_capital_is_combined_by_principal_with_common_dates(){
 use benchmarks::{PrincipalPoint,combine_principal};use nanfeng_core::strict_xirr::RateInterval;
 let at=day("2026-01-05");let rate=|v:&str|RateInterval{lower:v.parse().unwrap(),upper:v.parse().unwrap()};
 let part=|capital:&str,r:&str|vec![PrincipalPoint{at_ms:at,origin_ms:day("2025-01-02"),principal:Some(capital.parse().unwrap()),rate:Some(rate(r)),lead_pp:None,quote_ms:Some(at),issue:None}];
 let actual=PrincipalObservation{account:"A:B".into(),currency:"CNY".into(),at_ms:at,principal:"400".parse().unwrap(),net_profit:"140".parse().unwrap(),source:"combined actual channels".into()};
 let result=combine_principal(&[part("100","0.1"),part("300","0.3")],&[actual.clone()]).unwrap();assert_eq!(result[0].rate.as_ref().unwrap().lower.to_string(),"0.25");assert_eq!(result[0].lead_pp.as_ref().unwrap().lower.to_string(),"10");
 assert!(combine_principal(&[part("100","0.1"),vec![]],&[actual]).unwrap()[0].rate.is_none());
}

#[test]
fn allocation_preserves_signed_cash_weights_financing_and_unknown_disclosures(){
 use nanfeng_core::account_analysis::allocation::{self,Entry};
 let at=day("2026-01-05");let entry=|id:&str,kind:&str,value:&str|Entry{concentration_key:None,id:id.into(),name:id.into(),kind:kind.into(),currency:"CNY".into(),channel:id.into(),market:None,industry:None,source_date:at,disclosure_date:None,value:Some(value.parse().unwrap()),weight:None};
 let result=allocation::calculate(at,"CNY",vec![entry("A","fund","70"),entry("B","fund","50"),entry("cash","cash","-20")],vec![]).unwrap();
 assert_eq!(result.net_assets.unwrap().to_string(),"100");assert_eq!(result.holdings.unwrap().to_string(),"120");assert_eq!(result.financing.unwrap().to_string(),"20");assert_eq!(result.exposure.unwrap().lower.to_string(),"1.2");assert_eq!(result.top_five.unwrap().lower.to_string(),"1");assert_eq!(result.entries[2].weight.as_ref().unwrap().lower.to_string(),"-0.2");assert_eq!(result.dimensions["industry"][0].name,"未披露");
 let mut old=entry("B","fund","50");old.source_date-=86400000;assert!(allocation::calculate(at,"CNY",vec![entry("A","fund","70"),old],vec![]).unwrap().net_assets.is_none());
}
