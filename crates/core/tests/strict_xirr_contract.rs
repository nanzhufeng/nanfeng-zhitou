use nanfeng_core::{
    strict_xirr::{StrictXirrStatus, solve},
    xirr::DatedCashFlow,
};
fn flows(v: &[(i64, &str)]) -> Vec<DatedCashFlow> {
    v.iter()
        .map(|(day, a)| DatedCashFlow {
            day: *day,
            amount: a.parse().unwrap(),
        })
        .collect()
}
#[test]
fn simple_nineteen_day_cash_endpoints_have_a_certified_unique_rate() {
    match nanfeng_core::strict_xirr::solve_current(&flows(&[(0, "-10000"), (19, "10300")])).status {
        StrictXirrStatus::Unique { root } => {
            let lo: rust_decimal::Decimal = root.lower.to_string().parse().unwrap();
            let hi: rust_decimal::Decimal = root.upper.to_string().parse().unwrap();
            assert!(lo > "0.76".parse().unwrap() && hi < "0.77".parse().unwrap());
            assert!(hi - lo <= "0.0000000001".parse().unwrap());
            // Independently check the exact rational boundary signs:
            // (1+r)^19 brackets (103/100)^365.
            use num_bigint::BigUint;
            let scale = BigUint::from(1_000_000_000_000u64);
            let check = |v: rust_decimal::Decimal| {
                let units: i128 = (v * rust_decimal::Decimal::from(1_000_000_000_000u64)).normalize().to_string().parse().unwrap();
                (BigUint::from((1_000_000_000_000i128 + units) as u128).pow(19)
                    * BigUint::from(100u32).pow(365))
                    .cmp(&(scale.pow(19) * BigUint::from(103u32).pow(365)))
            };
            assert!(check(lo).is_le() && check(hi).is_ge());
        }
        other => panic!("{other:?}"),
    }
}
#[test]
fn endpoint_upgrade_retains_immutable_legacy_failure_and_range_contracts() {
    use nanfeng_core::strict_xirr::{solve_endpoints_v2 as solve_current, VERSION, ENDPOINT_VERSION};
    let old = solve(&flows(&[(0, "-10000"), (19, "10300")]));
    assert_eq!(old.algorithm, VERSION);
    assert_eq!(old.status, StrictXirrStatus::NotAvailable { reason: "integer_capacity_limit".into() });
    for (days, end, expected) in [(365, "110", "0.1"), (730, "121", "0.1"), (19, "100", "0"), (365, "90", "-0.1"), (365, "0.01", "-0.9999"), (365, "10100", "100")] {
        let r = solve_current(&flows(&[(0, "-100"), (days, end)]));
        assert_eq!(r.algorithm, ENDPOINT_VERSION);
        match r.status {
            StrictXirrStatus::Unique { root } => {
                let lo: rust_decimal::Decimal = root.lower.to_string().parse().unwrap();
                let hi: rust_decimal::Decimal = root.upper.to_string().parse().unwrap();
                let golden: rust_decimal::Decimal = expected.parse().unwrap();
                assert!(lo <= golden && hi >= golden);
                assert!(hi-lo <= "0.0000000001".parse().unwrap());
            }
            s => panic!("{s:?}"),
        }
    }
    for end in ["-110", "0", "0.009", "10101"] {
        assert_eq!(solve_current(&flows(&[(0, "-100"), (365, end)])).status, StrictXirrStatus::NoRootInRange);
    }
    assert!(matches!(solve_current(&flows(&[(0,"-100"),(36499,"110")])).status, StrictXirrStatus::NotAvailable { .. }));
    assert!(matches!(solve_current(&flows(&[(0,"-100"),(1,"-10"),(365,"120")])).status, StrictXirrStatus::NotAvailable { .. }));
}
#[test]
fn certified_annual_root_interval_contains_the_exact_golden_rate() {
    let r = solve(&flows(&[(0, "-100"), (365, "110")]));
    match r.status {
        StrictXirrStatus::Unique { root } => {
            assert!(
                root.lower
                    .to_string()
                    .parse::<rust_decimal::Decimal>()
                    .unwrap()
                    <= rust_decimal::Decimal::new(1, 1)
            );
            assert!(
                root.upper
                    .to_string()
                    .parse::<rust_decimal::Decimal>()
                    .unwrap()
                    >= rust_decimal::Decimal::new(1, 1)
            );
        }
        other => panic!("{other:?}"),
    }
}
#[test]
fn multiple_no_root_and_repeated_root_never_choose_an_arbitrary_rate() {
    let v = solve(&flows(&[(0, "-100"), (365, "230"), (730, "-132")]));
    match v.status {
        StrictXirrStatus::MultipleRoots { roots } => {
            assert_eq!(roots.len(), 2);
            for (root, rate) in roots.iter().zip(["0.1", "0.2"]) {
                let expected: rust_decimal::Decimal = rate.parse().unwrap();
                assert!(
                    root.lower
                        .to_string()
                        .parse::<rust_decimal::Decimal>()
                        .unwrap()
                        <= expected
                        && root
                            .upper
                            .to_string()
                            .parse::<rust_decimal::Decimal>()
                            .unwrap()
                            >= expected
                )
            }
        }
        s => panic!("{s:?}"),
    };
    assert_eq!(
        solve(&flows(&[(0, "-100"), (365, "50"), (730, "-10")])).status,
        StrictXirrStatus::NoRootInRange
    );
    assert!(matches!(
        solve(&flows(&[(0, "-100"), (365, "200"), (730, "-100")])).status,
        StrictXirrStatus::NotAvailable { .. }
    ));
}
#[test]
fn irregular_linear_date_grid_negative_zero_and_outside_range_are_explicit() {
    for (day, end, expected) in [
        (73, "110", "0.61051"),
        (365, "90", "-0.1"),
        (365, "100", "0"),
    ] {
        match solve(&flows(&[(0, "-100"), (day, end)])).status {
            StrictXirrStatus::Unique { root } => {
                assert_eq!(root.lower.to_string(), expected);
                assert_eq!(root.upper.to_string(), expected)
            }
            s => panic!("{s:?}"),
        }
    }
    assert_eq!(
        solve(&flows(&[(0, "-100"), (365, "20000")])).status,
        StrictXirrStatus::NoRootInRange
    );
    assert!(matches!(
        solve(&flows(&[(0, "-100"), (1, "-10"), (365, "120")])).status,
        StrictXirrStatus::NotAvailable { .. }
    ));
    assert!(matches!(
        solve(&flows(&[(-1, "-100"), (365, "110")])).status,
        StrictXirrStatus::NotAvailable { .. }
    ));
}
#[test]
fn same_day_netting_is_exact_order_independent_and_limits_are_visible() {
    let max = "79228162514264337593543950335";
    let minus = "-79228162514264337593543950335";
    let mut rows = flows(&[(0, minus), (0, "-100"), (0, max), (365, "110")]);
    let expected = solve(&rows);
    rows.reverse();
    assert_eq!(solve(&rows), expected);
    assert_eq!(
        solve(&flows(&[(0, "100"), (0, "-100")])).status,
        StrictXirrStatus::Undefined
    );
    assert!(matches!(
        solve(&vec![
            DatedCashFlow {
                day: 0,
                amount: "1".parse().unwrap()
            };
            513
        ])
        .status,
        StrictXirrStatus::NotAvailable { .. }
    ));
    assert!(matches!(
        solve(&flows(&[(0, "-100"), (36501, "110")])).status,
        StrictXirrStatus::NotAvailable { .. }
    ));
}
