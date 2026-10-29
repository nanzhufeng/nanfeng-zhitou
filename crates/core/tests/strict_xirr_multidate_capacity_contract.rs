use nanfeng_core::{strict_xirr::{self, StrictXirrStatus}, xirr::DatedCashFlow};
use num_bigint::BigUint;

fn flows(rows: &[(i64, &str)]) -> Vec<DatedCashFlow> {
    rows.iter().map(|(day, amount)| DatedCashFlow { day: *day, amount: amount.parse().unwrap() }).collect()
}
fn unavailable(rows: &[DatedCashFlow], reason: &str) {
    assert_eq!(strict_xirr::solve_endpoints_v2(rows).status,
        StrictXirrStatus::NotAvailable { reason: reason.into() });
}
// Independent terminal-value identity for -100 at day0, -10 at day1,
// +120 at day365. H=120-100a-10a^(364/365), a=1+r>0.
// H is strictly decreasing. Where B=12-10a>0, sign(H) equals
// sign(B^365-a^364). For a=p/q this is an integer comparison.
fn terminal_sign(p: u32, q: u32) -> std::cmp::Ordering {
    assert!(12*q > 10*p);
    BigUint::from(12*q-10*p).pow(365)
        .cmp(&(BigUint::from(p).pow(364)*BigUint::from(q)))
}
#[test]
fn typical_three_irregular_dates_have_independent_unique_goldens_and_exact_current_limit() {
    // Terminal110: H=-100a-10a^(364/365)+110, H(1)=0 and H'<0.
    // This is a unique zero rate, not an undefined all-zero NPV polynomial.
    assert_eq!(-100-10+110, 0);
    unavailable(&flows(&[(0,"-100"),(1,"-10"),(365,"110")]),
        "irregular_date_polynomial_degree_limit");
    assert!(terminal_sign(109,100).is_gt()); // r=.09, H>0
    assert!(terminal_sign(110,100).is_lt()); // r=.10, H<0
    // Strict monotonicity + continuity proves exactly one nonzero root in (.09,.10).
    unavailable(&flows(&[(0,"-100"),(1,"-10"),(365,"120")]),
        "irregular_date_polynomial_degree_limit");
    unavailable(&flows(&[(0,"-100"),(1,"-10"),(37,"-5"),(365,"130")]),
        "irregular_date_polynomial_degree_limit");
}
#[test]
fn date_count_span_and_degree_are_separate_public_capacity_states() {
    let rows: Vec<_>=(0..33).map(|day|DatedCashFlow {day,amount:if day==0{"-100"}else{"1"}.parse().unwrap()}).collect();
    unavailable(&rows,"dated_flow_limit");
    unavailable(&flows(&[(0,"-100"),(365,"10"),(36501,"100")]),"day_span_limit");
    unavailable(&flows(&[(0,"-100"),(1,"-10"),(33,"120")]),"irregular_date_polynomial_degree_limit");
}
#[test]
fn supported_annual_three_date_roots_are_counted_and_enclose_independent_exact_goldens() {
    // -100+230x-132x^2=-100(1-1.1x)(1-1.2x), x=1/(1+r).
    // These are exactly the two positive roots; neither may be chosen silently.
    let result=strict_xirr::solve_current(&flows(&[(0,"-100"),(365,"230"),(730,"-132")]));
    let StrictXirrStatus::MultipleRoots {roots}=result.status else {panic!("{result:?}")};
    assert_eq!(roots.len(),2);
    for (root, golden) in roots.iter().zip(["0.1","0.2"]) {
        let expected: rust_decimal::Decimal=golden.parse().unwrap();
        let lower: rust_decimal::Decimal=root.lower.to_string().parse().unwrap();
        let upper: rust_decimal::Decimal=root.upper.to_string().parse().unwrap();
        assert!(lower<=expected && expected<=upper);
        assert!(upper-lower<=rust_decimal::Decimal::new(1,10));
    }
}
#[test]
fn irregular_three_date_two_root_golden_cannot_be_mislabeled_unique() {
    // P(z)=100-101z+z^365. P(1)=0, P'(1)=264>0, P''(z)>0.
    // Thus P is negative immediately left of1. At r=100,
    // z=101^(-1/365)<100/101, so P(z)>0: a second root lies in (0,100).
    // Strict convexity permits exactly two positive roots, not arbitrary Unique.
    assert_eq!(100-101+1,0);
    assert_eq!(-101+365,264);
    assert!(BigUint::from(101u32).pow(364)<BigUint::from(100u32).pow(365));
    unavailable(&flows(&[(0,"100"),(1,"-101"),(365,"1")]),
        "irregular_date_polynomial_degree_limit");
}
#[test]
fn no_root_repeated_root_and_undefined_remain_distinct() {
    assert_eq!(strict_xirr::solve_current(&flows(&[(0,"-100"),(365,"50"),(730,"-10")])).status,
        StrictXirrStatus::NoRootInRange);
    unavailable(&flows(&[(0,"-100"),(365,"200"),(730,"-100")]),"non_simple_root");
    assert_eq!(strict_xirr::solve_current(&flows(&[(0,"100"),(0,"-100"),(365,"10"),(365,"-10")])).status,
        StrictXirrStatus::Undefined);
}
#[test]
fn current_capacity_observation_does_not_change_legacy_result_or_metadata() {
    let rows=flows(&[(0,"-100"),(1,"-10"),(365,"120")]);
    let legacy=strict_xirr::solve_legacy(&rows);
    assert_eq!(legacy,strict_xirr::solve(&rows));
    assert_eq!(legacy.algorithm,strict_xirr::VERSION);
    assert_eq!(legacy.maximum_integer_bits,127);
    let current=strict_xirr::solve_endpoints_v2(&rows);
    assert_eq!(current.algorithm,strict_xirr::ENDPOINT_VERSION);
    assert_eq!(current.maximum_integer_bits,65_536);
    assert_eq!(current.status,legacy.status);
    assert_eq!(current.day_basis,"utc_act_365_fixed");
    assert_eq!(current.minimum_rate.to_string(),"-0.9999");
    assert_eq!(current.maximum_rate.to_string(),"100");
}
