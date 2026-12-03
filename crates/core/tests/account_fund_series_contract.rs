use nanfeng_core::account_analysis::{fund_series,calendar::PrincipalObservation,funds::{Observation,NavHistory}};
use serde_json::json;
use std::collections::BTreeMap;
fn at(s:&str)->i64{s.parse::<jiff::civil::Date>().unwrap().to_zoned(jiff::tz::TimeZone::UTC).unwrap().timestamp().as_millisecond()}
fn observation()->Observation{serde_json::from_value(json!({"account":"A","id":"snapshot","sha256":"a".repeat(64),"snapshot":{"version":"fund-assets-screenshot-v1","channel":"渠道A","asOf":"2026-02-02","unchanged":true,"total":"100","rows":[{"code":"000001","name":"基金甲","amount":"100","navDate":"2026-02-02","shares":"100","nav":"1","cumulative":"20","cumulativeCapital":"80"}]}})).unwrap()}
fn histories()->BTreeMap<String,NavHistory>{serde_json::from_value(json!({"000001":{"code":"000001","points":[{"date":"2026-02-02","nav":"1","event":""},{"date":"2026-02-03","nav":"1.1","event":""},{"date":"2026-02-04","nav":"1.2","event":""}]}})).unwrap()}
fn principal()->PrincipalObservation{PrincipalObservation{account:"A".into(),currency:"CNY".into(),at_ms:at("2026-02-02"),principal:"80".parse().unwrap(),net_profit:"20".parse().unwrap(),source:"snapshot".into()}}
#[test]fn confirmed_units_form_real_nav_date_returns_and_historical_principal(){let r=fund_series::calculate(&["A".into()],&[observation()],&histories(),&[principal()],None,None).unwrap();assert_eq!(r.performance.points.len(),2);assert_eq!(r.performance.points[1].profit.unwrap().to_string(),"20");assert_eq!(r.performance.points[1].mwr_period.as_ref().unwrap().lower.to_string(),"0.2");assert_eq!(r.calendar.days[0].key,"2026-02-03");assert_eq!(r.calendar.days[0].principal.as_ref().unwrap().lower.to_string(),"0.375");assert_eq!(r.principal_return.rate.as_ref().unwrap().lower.to_string(),"0.5");let window=fund_series::calculate(&["A".into()],&[observation()],&histories(),&[principal()],Some("2026-02-04"),None).unwrap();assert_eq!(window.performance.points[0].profit.unwrap().to_string(),"10");assert_eq!(window.principal_return.rate.as_ref().unwrap().lower.to_string(),"0.5");}
#[test]fn no_units_no_unchanged_proof_and_distribution_do_not_create_normal_returns(){let mut s=observation();s.snapshot.rows[0].shares=None;assert!(!fund_series::calculate(&["A".into()],&[s],&histories(),&[],None,None).unwrap().issues.is_empty());let mut s=observation();s.snapshot.unchanged=false;assert!(fund_series::calculate(&["A".into()],&[s],&histories(),&[],None,None).unwrap().performance.points.is_empty());let mut h=histories();h.get_mut("000001").unwrap().points[1].event="现金分红".into();assert!(!fund_series::calculate(&["A".into()],&[observation()],&h,&[],None,None).unwrap().issues.is_empty());assert!(fund_series::calculate(&["B".into()],&[observation()],&histories(),&[],None,None).is_err());}
#[test]fn selected_channels_only_share_actual_common_nav_dates(){let mut b=observation();b.account="B".into();b.id="snapshot-b".into();b.snapshot.rows[0].code="000002".into();let mut h=histories();let mut other=h["000001"].clone();other.code="000002".into();other.points.pop();h.insert("000002".into(),other);let r=fund_series::calculate(&["A".into(),"B".into()],&[observation(),b],&h,&[],None,None).unwrap();assert_eq!(r.performance.points.len(),1);assert_eq!(r.performance.points[0].at_ms,at("2026-02-03"));assert_eq!(r.performance.points[0].net_assets.unwrap().to_string(),"220");}
#[test]fn principal_summary_remains_lifetime_when_the_visible_window_ends_earlier(){let r=fund_series::calculate(&["A".into()],&[observation()],&histories(),&[principal()],None,Some("2026-02-03")).unwrap();assert_eq!(r.performance.points.last().unwrap().at_ms,at("2026-02-03"));assert_eq!(r.principal_return.rate.as_ref().unwrap().lower.to_string(),"0.5");assert_eq!(r.principal_dates,vec!["2026-02-04"]);}

#[test]
fn each_incomplete_channel_names_its_own_source_gaps_without_hiding_a_valid_channel() {
    let good = observation();
    let mut units_missing = observation();
    units_missing.account = "B".into();
    units_missing.snapshot.channel = "渠道B".into();
    units_missing.snapshot.rows[0].shares = None;
    let mut trading_unclear = observation();
    trading_unclear.account = "C".into();
    trading_unclear.snapshot.channel = "渠道C".into();
    trading_unclear.snapshot.unchanged = false;
    let sources = [good, units_missing, trading_unclear];
    let all = fund_series::calculate(&["A".into(),"B".into(),"C".into()], &sources, &histories(), &[], None, None).unwrap();
    assert!(all.performance.points.is_empty());
    assert!(all.issues.iter().any(|issue| issue.contains("渠道B") && issue.contains("份额")));
    assert!(all.issues.iter().any(|issue| issue.contains("渠道C") && issue.contains("未变")));
    let available = fund_series::calculate(&["A".into()], &sources[..1], &histories(), &[], None, None).unwrap();
    assert_eq!(available.performance.points.len(), 2);
}
