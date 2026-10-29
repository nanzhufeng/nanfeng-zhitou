use nanfeng_core::research::sell_price::*;
use nanfeng_core::market_intake::Quality;
fn id(n:u32)->String{format!("{n:032x}")}
fn fixture()->(Sale,[Point;3],Spec){
 let sale=Sale{trade_id:id(1),catalog:id(2),instrument:id(3),listing:id(4),revision:1,currency:"USD".into(),price:"15".parse().unwrap(),trade_ms:1000};
 let point=|n,instrument,listing,price:&str,effective|Point{snapshot_id:id(n),catalog:id(2),instrument:id(instrument),listing:id(listing),revision:1,currency:"USD".into(),price:Some(price.parse().unwrap()),effective_ms:Some(effective),target_ms:effective,known_ms:3000,confirmed_ms:3100,max_age_ms:100,offset:0,quality:Quality::DeclaredOfficialDelayed,blocked:false};
 (sale,[point(10,3,4,"16.5",2000),point(11,5,6,"100",1000),point(12,5,6,"105",2000)],Spec{end_ms:2000,known_ms:3200,max_gap_ms:100})
}
fn exact(rate:&Rate,n:&str,d:&str){match rate{Rate::Exact{numerator,denominator,..}=>{assert_eq!(numerator,n);assert_eq!(denominator,d)},_=>panic!("expected exact rate")}}
#[test]
fn independent_raw_price_arithmetic_and_relative_wealth_are_distinct(){let(s,p,q)=fixture();let a=analyze(&s,&p,&q).unwrap();exact(&a.asset_change,"1","10");exact(&a.benchmark_change,"1","20");match a.comparison{Comparison::Comparable{arithmetic_difference,relative_wealth}=>{exact(&arithmetic_difference,"1","20");exact(&relative_wealth,"1","21")},_=>panic!("expected comparable")}}
#[test]
fn asynchronous_or_different_currency_never_claims_strict_period_comparison(){let(s,mut p,q)=fixture();p[1].effective_ms=Some(999);p[1].target_ms=999;let a=analyze(&s,&p,&q).unwrap();assert_eq!(a.gaps_ms,[0,1,0]);assert_eq!(a.target_gaps_ms,[0,1,0]);assert!(matches!(a.comparison,Comparison::NotComparable{..}));exact(&a.asset_change,"1","10");p[1].effective_ms=Some(1000);p[1].target_ms=1000;p[1].currency="HKD".into();p[2].currency="HKD".into();assert!(matches!(analyze(&s,&p,&q).unwrap().comparison,Comparison::NotComparable{..}));}
#[test]
fn bad_identity_time_quality_price_or_policy_cannot_become_zero_returns(){let(s,p,q)=fixture();for mode in 0..12{let mut x=p.clone();match mode{0=>x[0].listing=id(99),1=>x[2].revision=2,2=>x[0].price=Some("0".parse().unwrap()),3=>x[1].price=Some("-1".parse().unwrap()),4=>x[0].price=None,5=>x[0].effective_ms=Some(2001),6=>x[0].known_ms=3300,7=>x[0].confirmed_ms=3300,8=>x[0].max_age_ms=101,9=>x[0].quality=Quality::Unknown,10=>x[0].target_ms=1999,_=>x[0].effective_ms=Some(1899)};assert!(analyze(&s,&x,&q).is_err(),"case {mode}");}}

#[test]
fn arithmetic_capacity_is_explicit_not_floating_point_or_zero(){let(s,mut p,q)=fixture();p[0].price=Some("79228162514264337593543950335".parse().unwrap());let a=analyze(&s,&p,&q).unwrap();assert!(matches!(a.asset_change,Rate::Unavailable{..}));exact(&a.benchmark_change,"1","20");}

#[test]
fn pre_sale_or_same_instant_asset_quote_is_not_a_post_sale_endpoint(){let(s,mut p,mut q)=fixture();q.max_gap_ms=2000;for point in &mut p{point.max_age_ms=2000;}for time in [999,1000]{p[0].effective_ms=Some(time);p[0].target_ms=time;assert!(analyze(&s,&p,&q).is_err(),"asset endpoint {time} must follow original sale");}}
