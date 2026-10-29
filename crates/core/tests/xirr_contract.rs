use nanfeng_core::xirr::*;
fn flows(rows: &[(i64, &str)]) -> Vec<DatedCashFlow> {
    rows.iter()
        .map(|(day, amount)| DatedCashFlow {
            day: *day,
            amount: amount.parse().unwrap(),
        })
        .collect()
}
fn near(value: &nanfeng_core::decimal::DecimalValue, expected: f64) {
    assert!(
        (value.to_string().parse::<f64>().unwrap() - expected).abs() < 1e-8,
        "{value} vs {expected}"
    )
}
#[test]
fn irregular_dates_match_independent_compounding_identity() {
    // q=1.01 per 73 days, annual 1+r=q^5; terminal 100(q^5+q^4+q^2).
    let result = solve_xirr(&flows(&[
        (0, "-100"),
        (73, "-100"),
        (219, "-100"),
        (365, "311.17140601"),
    ]))
    .unwrap();
    match result.status {
        XirrStatus::Unique { rate } => near(&rate, 0.0510100501),
        other => panic!("{other:?}"),
    }
}
#[test]
fn multiple_no_root_and_tangent_cases_never_choose_an_arbitrary_rate() {
    let result = solve_xirr(&flows(&[(0, "-100"), (365, "230"), (730, "-132")])).unwrap();
    match result.status {
        XirrStatus::MultipleRoots { rates } => {
            assert_eq!(rates.len(), 2);
            near(&rates[0], 0.1);
            near(&rates[1], 0.2)
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        solve_xirr(&flows(&[(0, "-100"), (365, "50"), (730, "-10")]))
            .unwrap()
            .status,
        XirrStatus::NoRootInRange
    );
    assert_eq!(
        solve_xirr(&flows(&[(0, "-100"), (365, "200"), (730, "-100")]))
            .unwrap()
            .status,
        XirrStatus::NumericallyUncertain
    );
    assert_eq!(
        solve_xirr(&flows(&[(0, "-100"), (0, "100")]))
            .unwrap()
            .status,
        XirrStatus::Undefined
    );
}

#[test]
fn zero_negative_outside_range_and_date_limits_are_explicit() {
    for (last, expected) in [("100", 0.0), ("90", -0.1)] {
        let out = solve_xirr(&flows(&[(1000, "-100"), (1365, last)])).unwrap();
        match out.status {
            XirrStatus::Unique { rate } => near(&rate, expected),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(
        solve_xirr(&flows(&[(0, "-100"), (365, "20000")]))
            .unwrap()
            .status,
        XirrStatus::NoRootInRange
    );
    assert_eq!(
        solve_xirr(&flows(&[(0, "1"), (365, "2")])).unwrap().status,
        XirrStatus::NoRootInRange
    );
    assert!(solve_xirr(&flows(&[(-1, "-100"), (365, "110")])).is_err());
    assert_eq!(
        solve_xirr(&flows(&[(0, "-100"), (36501, "110")]))
            .unwrap()
            .status,
        XirrStatus::LimitsExceeded
    );
    let mut reversed = flows(&[
        (365, "311.17140601"),
        (73, "-40"),
        (0, "-100"),
        (219, "-100"),
        (73, "-60"),
    ]);
    let a = solve_xirr(&reversed).unwrap();
    reversed.reverse();
    assert_eq!(solve_xirr(&reversed).unwrap(), a);
    match a.status {
        XirrStatus::Unique { rate } => near(&rate, 0.0510100501),
        other => panic!("{other:?}"),
    }
}

#[test]
fn same_day_offsetting_flows_net_exactly_before_range_checks_regardless_of_order() {
    let max = "79228162514264337593543950335";
    let minus = "-79228162514264337593543950335";
    let mut values = flows(&[(0, minus), (0, "-100"), (0, max), (365, "110")]);
    for _ in 0..values.len() {
        match solve_xirr(&values).unwrap().status {
            XirrStatus::Unique { rate } => near(&rate, 0.1),
            other => panic!("{other:?}"),
        }
        values.rotate_left(1);
    }
    let values = flows(&[
        (0, minus),
        (0, minus),
        (0, max),
        (0, max),
        (0, "-0.000000000000000000000000001"),
        (365, "0.0000000000000000000000000011"),
    ]);
    match solve_xirr(&values).unwrap().status {
        XirrStatus::Unique { rate } => near(&rate, 0.1),
        other => panic!("{other:?}"),
    }
}
