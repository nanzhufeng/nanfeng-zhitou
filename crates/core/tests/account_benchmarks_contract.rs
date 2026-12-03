use nanfeng_core::{account_analysis::{benchmarks::{compare,History,Quote},performance::Segment},portfolio_returns::scoped::{Input,Flow}};
const DAY:i64=86_400_000;const START:i64=1_735_776_000_000;
fn segment()->Segment{Segment{account:"A".into(),currency:"USD".into(),source:"statement".into(),input:Input{from_ms:START,to_ms:START+365*DAY,opening:Some("100".parse().unwrap()),closing:Some("320".parse().unwrap()),flows:vec![Flow{id:"deposit".into(),at_ms:START+180*DAY,amount:Some("100".parse().unwrap()),external:Some(true)}],points:vec![],reviewed:true,approximate_requested:false,issues:vec![],fee_tax_proofs:vec![]}}}
fn history()->History{History{id:"ndx".into(),currency:"USD".into(),timezone:"America/New_York".into(),price_return:true,source:"Yahoo Finance · ^NDX · daily close".into(),quotes:[(0,"10"),(180,"20"),(365,"30")].into_iter().map(|(day,v)|Quote{day_ms:START+day*DAY,close:v.parse().unwrap()}).collect()}}
#[test]fn same_cash_flows_shadow_investment_is_not_plain_index_return(){let r=compare("A","USD",&[segment()],&history()).unwrap();let p=&r.points[0];assert_eq!(p.twr.lower.to_string(),"2");let m=p.mwr_period.as_ref().unwrap();assert!(m.lower.to_string().parse::<rust_decimal::Decimal>().unwrap()>"1.80".parse().unwrap()&&m.upper.to_string().parse::<rust_decimal::Decimal>().unwrap()<"1.84".parse().unwrap(),"100 buys 10 units; another 100 buys 5; terminal 450 gives MWR about 182%, not price return 200%");assert!(p.twr_lead_pp.is_none(),"account TWR lacks pre/post valuation");assert!(p.mwr_lead_pp.as_ref().unwrap().upper.to_string().parse::<rust_decimal::Decimal>().unwrap()<"0".parse().unwrap());}
#[test]fn foreign_currency_has_reference_only_and_never_false_lead(){let r=compare("A","CNY",&[Segment{currency:"CNY".into(),..segment()}],&history()).unwrap();assert_eq!(r.points[0].twr.lower.to_string(),"2");assert!(r.points[0].mwr_period.is_none());assert!(r.points[0].twr_lead_pp.is_none());assert!(r.issue.as_ref().unwrap().contains("汇率"));}
#[test]fn cash_on_closed_day_waits_for_real_next_quote(){let mut h=history();h.quotes[1].day_ms+=DAY;let r=compare("A","USD",&[segment()],&h).unwrap();assert!(r.points[0].mwr_period.is_some());assert_eq!(h.quotes.len(),3);}
#[test]fn missing_flow_price_invalid_identity_and_wrong_account_are_rejected(){let mut h=history();h.quotes.remove(1);let r=compare("A","USD",&[segment()],&h).unwrap();assert!(r.points[0].mwr_period.is_none());h=history();h.id="ixic".into();assert!(compare("A","USD",&[segment()],&h).is_err());assert!(compare("B","USD",&[segment()],&history()).is_err());}
#[test]fn repeated_deposits_preserve_exact_shadow_units_across_many_distinct_prices(){
 let mut s=segment();s.input.flows.clear();let mut h=history();h.quotes=vec![h.quotes[0].clone()];
 for (i,price) in ["100.01","100.03","100.07","100.09","100.37","100.39","100.61","100.67","100.69","100.79","100.91","100.93"].into_iter().enumerate(){let at=START+(i as i64+1)*20*DAY;s.input.flows.push(Flow{id:format!("deposit-{i}"),at_ms:at,amount:Some("10".parse().unwrap()),external:Some(true)});h.quotes.push(Quote{day_ms:at,close:price.parse().unwrap()})}
 h.quotes.push(Quote{day_ms:s.input.to_ms,close:"120".parse().unwrap()});s.input.closing=Some("1500".parse().unwrap());let r=compare("A","USD",&[s],&h).unwrap();assert!(r.points[0].mwr_period.is_some(),"{:?}",r.points[0].mwr_issue);
}
#[test]fn currency_comparison_uses_historical_conversion_at_both_boundaries(){
 let mut s=segment();s.input.flows.clear();s.input.closing=Some("110".parse().unwrap());let mut h=history();h.id="csi300".into();h.currency="CNY".into();h.timezone="Asia/Shanghai".into();h.quotes=vec![Quote{day_ms:START,close:"100".parse().unwrap()},Quote{day_ms:s.input.to_ms,close:"120".parse().unwrap()}];
 let fx=History{id:"fx_usdcny".into(),currency:"CNY".into(),timezone:"Europe/London".into(),price_return:false,source:"USD/CNY spot daily close".into(),quotes:vec![Quote{day_ms:START,close:"6".parse().unwrap()},Quote{day_ms:s.input.to_ms,close:"7.2".parse().unwrap()}]};
 let r=nanfeng_core::account_analysis::benchmarks::compare_with_fx("A","USD",&[s],&h,Some(&fx)).unwrap();assert_eq!(r.currency,"USD");assert_eq!(r.points[0].twr.lower.to_string(),"0");assert_eq!(r.points[0].mwr_period.as_ref().unwrap().lower.to_string(),"0");assert_eq!(r.points[0].twr_lead_pp.as_ref().unwrap().lower.to_string(),"10");
}

#[test]fn benchmark_curve_keeps_real_trading_dates_between_account_endpoints(){let r=compare("A","USD",&[segment()],&history()).unwrap();assert_eq!(r.points.len(),1);assert_eq!(r.daily_points.len(),3);assert_eq!(r.daily_points[1].at_ms,START+180*DAY);assert_eq!(r.daily_points[1].rate.as_ref().unwrap().lower.to_string(),"1");}
#[test]
fn tooltip_daily_and_source_period_returns_have_independent_exact_boundaries(){
 let mut first=segment();first.input.flows.clear();first.source="first".into();first.input.to_ms=START+DAY;first.input.closing=Some("110".parse().unwrap());
 let mut second=first.clone();second.source="second".into();second.input.from_ms=START+DAY;second.input.to_ms=START+2*DAY;second.input.opening=Some("110".parse().unwrap());second.input.closing=Some("121".parse().unwrap());
 let mut h=history();h.quotes=[(0,"100"),(1,"110"),(2,"121")].into_iter().map(|(i,close)|Quote{day_ms:START+i*DAY,close:close.parse().unwrap()}).collect();
 let result=serde_json::to_value(compare("A","USD",&[first,second],&h).unwrap()).unwrap();
 assert_eq!(result["daily_points"][2]["rate"]["lower"],"0.21");
 assert_eq!(result["daily_points"][2]["period_rate"]["lower"],"0.1","daily readout is prior real close to current, not cumulative");
 assert_eq!(result["points"][1]["period_twr"]["lower"],"0.1");
 assert_eq!(result["points"][1]["period_mwr"]["lower"],"0.1");
 assert_eq!(result["points"][1]["from_ms"],START+DAY);
}

#[test]
fn risk_alignment_requires_both_index_and_fx_dates_without_removing_reference_curves(){
 use nanfeng_core::account_analysis::benchmarks::compare_with_fx;
 let mut s=segment();s.input.flows.clear();s.input.to_ms=START+2*DAY;
 let mut h=history();h.quotes=[(0,"100"),(1,"110"),(2,"121")].into_iter().map(|(i,p)|Quote{day_ms:START+i*DAY,close:p.parse().unwrap()}).collect();
 assert!(compare("A","USD",&[s.clone()],&h).unwrap().points[0].risk_dates_aligned);
 let mut missing_end=h.clone();missing_end.quotes.pop();let r=compare("A","USD",&[s.clone()],&missing_end).unwrap();
 assert!(!r.points[0].risk_dates_aligned);assert_eq!(r.points[0].twr.lower.to_string(),"0.1");assert_eq!(r.daily_points.len(),2);
 let mut missing_start=h.clone();missing_start.quotes[0].day_ms-=DAY;
 assert!(!compare("A","USD",&[s.clone()],&missing_start).unwrap().points[0].risk_dates_aligned);
 h.id="csi300".into();h.currency="CNY".into();h.timezone="Asia/Shanghai".into();
 let mut fx=History{id:"fx_usdcny".into(),currency:"CNY".into(),timezone:"Europe/London".into(),price_return:false,source:"isolated exact FX dates".into(),quotes:[0,1,2].into_iter().map(|i|Quote{day_ms:START+i*DAY,close:"7".parse().unwrap()}).collect()};
 assert!(compare_with_fx("A","USD",&[s.clone()],&h,Some(&fx)).unwrap().points[0].risk_dates_aligned);
 fx.quotes.pop();let r=compare_with_fx("A","USD",&[s.clone()],&h,Some(&fx)).unwrap();assert!(!r.points[0].risk_dates_aligned);assert_eq!(r.points[0].twr.lower.to_string(),"0.21");
 fx.quotes.push(Quote{day_ms:START+2*DAY,close:"7".parse().unwrap()});fx.quotes[0].day_ms-=DAY;
 assert!(!compare_with_fx("A","USD",&[s],&h,Some(&fx)).unwrap().points[0].risk_dates_aligned);
}
