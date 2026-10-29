use nanfeng_core::{strict_xirr::{self, StrictXirrStatus}, xirr::DatedCashFlow};
use num_bigint::BigUint;
use rust_decimal::Decimal;

fn flows(rows: &[(i64, &str)]) -> Vec<DatedCashFlow> {
    rows.iter().map(|(day, amount)| DatedCashFlow { day: *day, amount: amount.parse().unwrap() }).collect()
}
// Independent terminal-value identity: H=120-100a-10a^(364/365).
// H strictly decreases; within this bracket 12-10a>0, so its sign
// equals that of (12q-10p)^365-p^364*q, where a=p/q.
fn terminal_sign(rate: &str) -> std::cmp::Ordering {
    let r: Decimal = rate.parse().unwrap();
    let q = 10u128.pow(r.scale());
    let p = (q as i128 + r.mantissa()) as u128;
    assert!(12*q > 10*p);
    BigUint::from(12*q-10*p).pow(365)
        .cmp(&(BigUint::from(p).pow(364)*BigUint::from(q)))
}
#[test]
fn three_irregular_dates_nonzero_root_has_an_independent_strict_certificate() {
    let result = strict_xirr::solve_current(&flows(&[(0,"-100"),(1,"-10"),(365,"120")]));
    let StrictXirrStatus::Unique { root } = &result.status else { panic!("{result:?}") };
    let lo: Decimal = root.lower.to_string().parse().unwrap();
    let hi: Decimal = root.upper.to_string().parse().unwrap();
    assert!(lo > "0.09".parse().unwrap() && hi < "0.10".parse().unwrap());
    assert!(hi-lo <= Decimal::new(1,10));
    assert!(terminal_sign(&root.lower.to_string()).is_ge());
    assert!(terminal_sign(&root.upper.to_string()).is_le());
    assert_eq!(result.algorithm, "xirr-act365-bounded-single-sign-v3");
}
fn unique(rows: &[(i64,&str)]) -> strict_xirr::RateInterval {
    let result=strict_xirr::solve_current(&flows(rows));
    let StrictXirrStatus::Unique {root}=result.status else {panic!("{result:?}")};
    root
}
#[test]
fn zero_negative_shift_reverse_and_exact_netting_preserve_the_root() {
    let zero=unique(&[(0,"-100"),(1,"-10"),(365,"110")]);
    assert_eq!(zero.lower.to_string(),"0"); assert_eq!(zero.upper,zero.lower);
    let root=unique(&[(0,"-100"),(1,"-10"),(365,"120")]);
    assert_eq!(unique(&[(1000,"100"),(1001,"10"),(1365,"-120")]),root);
    assert_eq!(unique(&[(0,"-70"),(0,"-30"),(1,"-12"),(1,"2"),(365,"120"),(90,"3"),(90,"-3")]),root);
    let negative=unique(&[(0,"-100"),(1,"-10"),(365,"100")]);
    let lo:Decimal=negative.lower.to_string().parse().unwrap();
    let hi:Decimal=negative.upper.to_string().parse().unwrap();
    assert!(lo>"-0.1".parse().unwrap() && hi<Decimal::ZERO);
    assert!(hi-lo<=Decimal::new(1,10));
    // Independent H=100-100a-10a^(364/365), B=10-10a>0.
    for (bound,lower) in [(&negative.lower,true),(&negative.upper,false)] {
        let r:Decimal=bound.to_string().parse().unwrap(); let q=10u128.pow(r.scale());
        let p=(q as i128+r.mantissa()) as u128;
        let sign=BigUint::from(10*q-10*p).pow(365).cmp(&(BigUint::from(p).pow(364)*BigUint::from(q)));
        assert!(if lower {sign.is_ge()} else {sign.is_le()});
    }
}
#[test]
fn four_date_additions_and_high_degree_negative_rate_are_certified() {
    let root=unique(&[(0,"-100"),(1,"-10"),(37,"-5"),(365,"130")]);
    let lo:Decimal=root.lower.to_string().parse().unwrap();
    let hi:Decimal=root.upper.to_string().parse().unwrap();
    // H(1.13)>130-115*1.13=.05, H(1.15)<130-115-10-5=0.
    assert!(lo>"0.13".parse().unwrap() && hi<"0.15".parse().unwrap());
    assert!(hi-lo<=Decimal::new(1,10));
    // P(x)=-2^33-2^32*x+2*x^33 has one positive root x=2;
    // grid365 gives r=-.5. This uses the new high-degree branch.
    let root=unique(&[(0,"-8589934592"),(365,"-4294967296"),(12045,"2")]);
    let golden:Decimal="-0.5".parse().unwrap();
    assert!(root.lower.to_string().parse::<Decimal>().unwrap()<=golden);
    assert!(root.upper.to_string().parse::<Decimal>().unwrap()>=golden);
}
#[test]
fn outside_range_and_capacity_failures_never_become_unique() {
    for close in ["0.001","12000"] {
        assert_eq!(strict_xirr::solve_current(&flows(&[(0,"-100"),(1,"-10"),(365,close)])).status,StrictXirrStatus::NoRootInRange);
    }
    for (rows,reason) in [
        (flows(&[(0,"100"),(1,"-101"),(365,"1")]),"irregular_date_polynomial_degree_limit"),
        (flows(&[(0,"-100"),(1,"-10"),(36500,"120")]),"integer_capacity_limit"),
        (flows(&[(0,"-100"),(1,"-10"),(36501,"120")]),"day_span_limit"),
        ((0..33).map(|day|DatedCashFlow{day,amount:if day==32{"100"}else{"-1"}.parse().unwrap()}).collect(),"dated_flow_limit"),
        (vec![DatedCashFlow{day:0,amount:"1".parse().unwrap()};513],"flow_count_limit"),
    ] {
        assert_eq!(strict_xirr::solve_current(&rows).status,StrictXirrStatus::NotAvailable{reason:reason.into()});
    }
}
#[test]
fn v1_and_v2_original_public_bytes_and_failures_stay_fixed() {
    let rows=flows(&[(0,"-100"),(1,"-10"),(365,"120")]);
    for (result,algorithm,bits) in [(strict_xirr::solve_legacy(&rows),strict_xirr::VERSION,127),
        (strict_xirr::solve_endpoints_v2(&rows),strict_xirr::ENDPOINT_VERSION,65536)] {
        let expected=format!("{{\"algorithm\":\"{algorithm}\",\"day_basis\":\"utc_act_365_fixed\",\"minimum_rate\":\"-0.9999\",\"maximum_rate\":\"100\",\"absolute_rate_interval_width\":\"0.0000000001\",\"maximum_iterations\":256,\"maximum_evaluations\":100000,\"maximum_integer_bits\":{bits},\"status\":{{\"status\":\"not_available\",\"reason\":\"irregular_date_polynomial_degree_limit\"}}}}");
        assert_eq!(serde_json::to_string(&result).unwrap(),expected);
    }
    assert_eq!(strict_xirr::solve(&rows),strict_xirr::solve_legacy(&rows));
}
#[test]
fn high_degree_exact_range_endpoints_are_certified_or_explicitly_unavailable() {
    // gcd5, x=(1+r)^(-1/73): (1+x)(x^73-10000) and
    // (1+x)(101*x^73-1), respectively. Degree74 enters v3.
    // Irrational x at an exact rate boundary may exhaust the bracket budget.
    for (rows,bound) in [
        ([(0,"-10000"),(5,"-10000"),(365,"1"),(370,"1")],"-0.9999"),
        ([(0,"-1"),(5,"-1"),(365,"101"),(370,"101")],"100"),
    ] {
        match strict_xirr::solve_current(&flows(&rows)).status {
            StrictXirrStatus::Unique {root} => {
                assert_eq!(root.lower.to_string(),bound); assert_eq!(root.upper,root.lower);
            }
            StrictXirrStatus::NotAvailable {reason} => assert!(matches!(reason.as_str(),"rate_or_boundary_iteration_limit"|"integer_capacity_limit")),
            other => panic!("exact endpoint cannot become {other:?}"),
        }
    }
}
