use nanfeng_core::account_analysis::funds::{self,Observation,NavHistory};
use serde_json::json;
use std::collections::BTreeMap;
fn observation(date:&str,rows:serde_json::Value)->Observation{let total=if rows.as_array().unwrap().is_empty(){"0"}else{"100"};serde_json::from_value(json!({"account":"fund-A","id":date,"sha256":"a".repeat(64),"snapshot":{"version":"fund-assets-screenshot-v1","channel":"合成渠道","asOf":date,"unchanged":true,"total":total,"rows":rows}})).unwrap()}
fn row()->serde_json::Value{json!({"code":"000001","name":"合成基金","amount":"100","navDate":"2026-02-02","shares":"100","nav":"1","held":"5","cumulative":"10","cumulativeCapital":"100"})}
fn nav(event:&str,last:&str)->BTreeMap<String,NavHistory>{serde_json::from_value(json!({"000001":{"code":"000001","points":[{"date":"2026-02-02","nav":"1","event":""},{"date":"2026-02-03","nav":last,"event":event}]}})).unwrap()}
#[test]fn exact_snapshot_cumulative_and_interval_are_distinct_and_distributions_are_not_ignored(){
 let observations=vec![observation("2026-02-02",json!([row()]))];
 let all=funds::analyze(&observations,&nav("","1.02"),None,None).unwrap();assert_eq!(all[0].profit.unwrap().to_string(),"12");assert_eq!(all[0].value.unwrap().to_string(),"102");
 let period=funds::analyze(&observations,&nav("","1.02"),Some("2026-02-02"),Some("2026-02-03")).unwrap();assert_eq!(period[0].profit.unwrap().to_string(),"2");
 let day=funds::analyze(&observations,&nav("","1.02"),Some("2026-02-03"),Some("2026-02-03")).unwrap();assert_eq!(day[0].profit.unwrap().to_string(),"2");
 assert!(funds::analyze(&observations,&nav("现金分红","1.02"),None,None).unwrap()[0].profit.is_none());
 assert_eq!(funds::analyze(&observations,&nav("","1"),Some("2026-02-02"),Some("2026-02-03")).unwrap()[0].profit.unwrap().to_string(),"0");
}
#[test]fn redeemed_fund_and_same_fund_across_channels_keep_their_own_evidence(){
 let mut observations=vec![observation("2026-02-02",json!([row()])),observation("2026-02-03",json!([]))];
 let mut other=observations[0].clone();other.account="fund-B".into();other.snapshot.channel="另一个渠道".into();observations.push(other);
 let rows=funds::analyze(&observations,&nav("","1.02"),None,None).unwrap();assert_eq!(rows.len(),2);assert!(rows.iter().find(|r|r.account=="fund-A").unwrap().closed);assert!(rows.iter().find(|r|r.account=="fund-A").unwrap().profit.is_none());assert!(!rows.iter().find(|r|r.account=="fund-B").unwrap().closed);
}
