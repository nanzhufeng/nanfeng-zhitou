use nanfeng_core::{portfolio_returns::scoped::*, strict_returns::StrictTwrStatus};
fn d(s: &str) -> nanfeng_core::decimal::DecimalValue {
    s.parse().unwrap()
}
fn fixture() -> Input {
    Input {
        from_ms: 0,
        to_ms: 730 * 86400000,
        opening: Some(d("100")),
        closing: Some(d("231")),
        flows: vec![Flow {
            id: "deposit".into(),
            at_ms: 365 * 86400000,
            amount: Some(d("100")),
            external: Some(true),
        }],
        points: vec![Point {
            flow_id: "deposit".into(),
            before: d("110"),
            after: d("210"),
            evidence: "independent complete scope valuation".into(),
        }],
        reviewed: true,
        approximate_requested: true,
        issues: vec![],
        fee_tax_proofs: vec![],
    }
}
#[test]
fn external_deposit_and_missing_twr_grid_do_not_hide_money() {
    let mut q = fixture();
    let r = calculate(&q);
    assert_eq!(r.version, "identity-scope-return-v1");
    assert_eq!(r.money_pnl, Some(d("31")));
    assert!(
        matches!(r.twr,StrictTwrStatus::Certified{numerator,denominator,..} if numerator=="21" && denominator=="100")
    );
    q.points.clear();
    let missing = calculate(&q);
    assert_eq!(missing.money_pnl, Some(d("31")));
    assert!(matches!(missing.twr, StrictTwrStatus::NotAvailable { .. }));
    assert_eq!(missing.xirr, r.xirr);
}

#[test]
fn actual_leap_year_endpoints_are_certified_while_legacy_approximation_is_preserved() {
    use nanfeng_core::{strict_xirr::StrictXirrStatus, xirr::XirrStatus};
    let mut q = fixture();
    q.from_ms = 1704067200000;
    q.to_ms = 1735689600000;
    q.opening = Some(d("100"));
    q.closing = Some(d("110"));
    q.flows.clear();
    q.points.clear();
    let r = calculate(&q);
    assert_eq!(r.money_pnl, Some(d("10")));
    assert!(matches!(r.twr, StrictTwrStatus::Certified { .. }));
    let StrictXirrStatus::Unique { root } = r.xirr.status else { panic!() };
    let lo: rust_decimal::Decimal = root.lower.to_string().parse().unwrap();
    let hi: rust_decimal::Decimal = root.upper.to_string().parse().unwrap();
    assert!(lo > "0.0997135859".parse().unwrap() && hi < "0.0997135860".parse().unwrap());
    assert!(r.approximate.is_none());
    let legacy = calculate_legacy_xirr(&q);
    assert!(matches!(legacy.xirr.status, StrictXirrStatus::NotAvailable { .. }));
    let XirrStatus::Unique { rate } = legacy.approximate.unwrap().status else {
        panic!()
    };
    let v: rust_decimal::Decimal = rate.to_string().parse().unwrap();
    let expected: rust_decimal::Decimal = "0.099713585934".parse().unwrap();
    assert!((v - expected).abs() < "0.00000001".parse().unwrap());
    q.approximate_requested = false;
    assert!(calculate(&q).approximate.is_none());
}
#[test]
fn uncertain_boundary_blocks_money_but_multiple_roots_do_not_trigger_approximation() {
    use nanfeng_core::strict_xirr::StrictXirrStatus;
    let mut q = fixture();
    q.flows[0].external = None;
    assert!(calculate(&q).money_pnl.is_none());
    q.flows = vec![
        Flow {
            id: "withdrawal".into(),
            at_ms: 365 * 86400000,
            amount: Some(d("-230")),
            external: Some(true),
        },
        Flow {
            id: "deposit".into(),
            at_ms: 730 * 86400000,
            amount: Some(d("132")),
            external: Some(true),
        },
    ];
    q.closing = Some(d("0"));
    q.points.clear();
    let r = calculate(&q);
    assert_eq!(r.money_pnl, Some(d("-2")));
    assert!(matches!(
        r.xirr.status,
        StrictXirrStatus::MultipleRoots { .. }
    ));
    assert!(r.approximate.is_none());
}

#[test]
fn explicit_internal_transfer_requires_opposite_same_point_legs() {
    use nanfeng_core::{
        cash_projection::{BusinessPoint, CashStep},
        portfolio_returns::{FlowRef, ObservedFlow, validate_same_currency_pair},
    };
    let flow = |account: &str, id: &str, amount: &str| ObservedFlow {
        reference: FlowRef {
            owner: "owner".into(),
            account: account.into(),
            currency: "CNY".into(),
            event_id: id.into(),
        },
        snapshot_id: "scope".into(),
        step: CashStep {
            event_id: id.into(),
            event_seq: 1,
            at: BusinessPoint {
                effective_ms: 100,
                order: 1,
                order_domain: "explicit transfer order".into(),
            },
            amount: d(amount),
            balance: d("100"),
        },
    };
    let a = flow("a", "debit", "-10");
    let mut b = flow("b", "credit", "10");
    assert!(validate_same_currency_pair(&a, &b, Some(d("-10")), Some(d("10"))).is_ok());
    b.step.at.effective_ms = 101;
    assert!(validate_same_currency_pair(&a, &b, Some(d("-10")), Some(d("10"))).is_err());
}
