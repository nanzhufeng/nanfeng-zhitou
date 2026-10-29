use nanfeng_core::{
    fund_cash_effects::{FundCashEffectKind, FundCashEffectReason, FundCashEffects, derive},
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn order(n: u32, kind: FundOrderKind) -> FundOrder {
    FundOrder {
        id: id(n),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        fund: id(4),
        currency: "CNY".into(),
        profile_id: None,
        profile_capability: None,
        kind,
        requested_amount: Some("10".parse().unwrap()),
        requested_shares: Some("1".parse().unwrap()),
        estimated_value: Some("999".parse().unwrap()),
        estimate_as_of_ms: Some(1),
        order_date_ms: 1,
        disclosure_date_ms: Some(1),
        source: "fixture".into(),
        source_dedup: n.to_string(),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    }
}

fn confirmation(n: u32, order: &FundOrder) -> FundOrderConfirmation {
    FundOrderConfirmation {
        id: id(n),
        order_id: order.id.clone(),
        confirmed_shares: Some("1".parse().unwrap()),
        confirmed_value: Some("10".parse().unwrap()),
        confirmed_nav: Some("10".parse().unwrap()),
        confirmation_date_ms: i64::from(n),
        nav_date_ms: Some(i64::from(n) - 1),
        disclosure_date_ms: i64::from(n),
        evidence_fingerprint: "b".repeat(64),
        official: true,
        reviewer: None,
    }
}

#[test]
fn full_redemption_after_reinvestment_consumes_all_cost() {
    let a = order(10, FundOrderKind::Subscribe);
    let b = order(11, FundOrderKind::ReinvestDividend);
    let c = order(12, FundOrderKind::Redeem);
    let mut ac = confirmation(20, &a);
    ac.confirmed_shares = Some("1".parse().unwrap());
    ac.confirmed_value = Some("0.5".parse().unwrap());
    ac.confirmed_nav = Some("0.5".parse().unwrap());
    let mut bc = confirmation(21, &b);
    bc.confirmed_shares = Some("2".parse().unwrap());
    bc.confirmed_value = Some("0.5".parse().unwrap());
    bc.confirmed_nav = Some("0.25".parse().unwrap());
    let mut cc = confirmation(22, &c);
    cc.confirmed_shares = Some("3".parse().unwrap());
    cc.confirmed_value = Some("1".parse().unwrap());
    cc.confirmed_nav = Some("0.3333333333333333".parse().unwrap());
    let result = nanfeng_core::fund_position_projection::project(
        &[a.clone(), b, c],
        &[ac, bc, cc],
        &a.owner,
        &a.account,
        &a.catalog,
        &a.fund,
        30,
    );
    if let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready {
        projection: p,
    } = result
    {
        println!(
            "shares={} cost={} realized={} version={}",
            p.confirmed_shares, p.book_cost, p.realized_pnl, p.version
        );
        assert_eq!(
            p.book_cost.to_string(),
            "0",
            "full redemption after reinvestment must allocate all remaining cost"
        );
    } else {
        panic!("projection not ready: {:?}", result)
    }
}

#[test]
fn fixed_v1_ready_unknown_blocked_bytes_and_versions() {
    use nanfeng_core::fund_position_projection::{
        FUND_POSITION_VERSION as V2, FundPositionProjectionResult as P,
        LEGACY_FUND_POSITION_VERSION as V1, project, project_version,
    };
    use sha2::{Digest, Sha256};
    let raw = include_bytes!("fixtures/fund-position-v1.json");
    assert_eq!(
        format!("{:x}", Sha256::digest(raw)),
        "d2ecc3c16a43669a007925cef2ffd65fa943115763a7277f80506063da70aa63"
    );
    let frozen: Vec<P> = serde_json::from_slice(raw).unwrap();
    assert_eq!(serde_json::to_vec(&frozen).unwrap(), raw);
    let a = order(10, FundOrderKind::Subscribe);
    let c = confirmation(20, &a);
    for (i, (orders, confirmations, at)) in [
        (vec![a.clone()], vec![c], 30),
        (vec![], vec![], 30),
        (vec![], vec![], -1),
    ]
    .into_iter()
    .enumerate()
    {
        let old = project_version(
            V1,
            &orders,
            &confirmations,
            &a.owner,
            &a.account,
            &a.catalog,
            &a.fund,
            at,
        )
        .unwrap();
        assert_eq!(old, frozen[i]);
        let new = project(
            &orders,
            &confirmations,
            &a.owner,
            &a.account,
            &a.catalog,
            &a.fund,
            at,
        );
        assert_eq!(new.version(), V2);
        let bytes = serde_json::to_vec(&new).unwrap();
        assert!(String::from_utf8_lossy(&bytes).contains(V2));
        assert_eq!(serde_json::from_slice::<P>(&bytes).unwrap().version(), V2);
        let mut bad = serde_json::to_value(&old).unwrap();
        if i == 0 {
            bad["projection"]["version"] = "future-v999".into()
        } else {
            bad["version"] = "future-v999".into()
        };
        let bad: P = serde_json::from_value(bad).unwrap();
        assert!(
            project_version(
                bad.version(),
                &orders,
                &confirmations,
                &a.owner,
                &a.account,
                &a.catalog,
                &a.fund,
                at
            )
            .is_err()
        );
    }
}
#[test]
fn partial_redemption_keeps_rounding_last_redemption_consumes_remainder() {
    use nanfeng_core::fund_position_projection::{
        FUND_POSITION_VERSION as V2, FundPositionProjectionResult as P,
        LEGACY_FUND_POSITION_VERSION as V1, project_version,
    };
    let a = order(10, FundOrderKind::ReinvestDividend);
    let b = order(11, FundOrderKind::Redeem);
    let c = order(12, FundOrderKind::Redeem);
    let mut ac = confirmation(20, &a);
    ac.confirmed_shares = Some("3".parse().unwrap());
    ac.confirmed_value = Some("1".parse().unwrap());
    let mut bc = confirmation(21, &b);
    bc.confirmed_shares = Some("1".parse().unwrap());
    bc.confirmed_value = Some("0.5".parse().unwrap());
    let mut cc = confirmation(22, &c);
    cc.confirmed_shares = Some("2".parse().unwrap());
    cc.confirmed_value = Some("0.5".parse().unwrap());
    for version in [V1, V2] {
        let P::Ready { projection: p } = project_version(
            version,
            &[a.clone(), b.clone()],
            &[ac.clone(), bc.clone()],
            &a.owner,
            &a.account,
            &a.catalog,
            &a.fund,
            21,
        )
        .unwrap() else {
            panic!("ready")
        };
        assert_eq!(p.confirmed_shares.to_string(), "2");
        assert_eq!(p.book_cost.to_string(), "0.6666666666666667");
        assert_eq!(p.realized_pnl.to_string(), "0.1666666666666667");
    }
    let P::Ready { projection: p } = project_version(
        V2,
        &[a.clone(), b.clone(), c.clone()],
        &[ac.clone(), bc.clone(), cc.clone()],
        &a.owner,
        &a.account,
        &a.catalog,
        &a.fund,
        30,
    )
    .unwrap() else {
        panic!("ready")
    };
    assert_eq!(p.confirmed_shares.to_string(), "0");
    assert_eq!(p.book_cost.to_string(), "0");
    assert_eq!(p.realized_pnl.to_string(), "0");
    let P::Ready { projection: old } = project_version(
        V1,
        &[a.clone(), b, c],
        &[ac, bc, cc],
        &a.owner,
        &a.account,
        &a.catalog,
        &a.fund,
        30,
    )
    .unwrap() else {
        panic!("ready")
    };
    assert_eq!(old.book_cost.to_string(), "-0.0000000000000001");
}

#[test]
fn full_redemption_does_not_compute_unrepresentable_average() {
    use nanfeng_core::fund_position_projection::{
        FUND_POSITION_VERSION as V2, FundPositionProjectionResult as P,
        LEGACY_FUND_POSITION_VERSION as V1, project_version,
    };
    let a = order(10, FundOrderKind::Subscribe);
    let b = order(11, FundOrderKind::Redeem);
    let mut ac = confirmation(20, &a);
    let mut bc = confirmation(21, &b);
    ac.confirmed_shares = Some("0.0000000000000000000000000001".parse().unwrap());
    bc.confirmed_shares = ac.confirmed_shares;
    let orders = [a.clone(), b];
    let confirmations = [ac, bc];
    let old = project_version(
        V1,
        &orders,
        &confirmations,
        &a.owner,
        &a.account,
        &a.catalog,
        &a.fund,
        30,
    )
    .unwrap();
    assert!(matches!(
        old,
        P::Blocked {
            reason: nanfeng_core::fund_position_projection::FundProjectionBlocked::Numeric,
            ..
        }
    ));
    let P::Ready { projection: p } = project_version(
        V2,
        &orders,
        &confirmations,
        &a.owner,
        &a.account,
        &a.catalog,
        &a.fund,
        30,
    )
    .unwrap() else {
        panic!("v2 must skip average")
    };
    assert_eq!(p.book_cost.to_string(), "0");
    assert_eq!(p.realized_pnl.to_string(), "0");
}
