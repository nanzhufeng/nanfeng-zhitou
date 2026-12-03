use nanfeng_core::valuation_attribution::*;
fn point(id: &str, day: i64, p: &str, e: &str) -> Snapshot {
    Snapshot {
        id: id.repeat(32),
        observed_ms: day * 86400000,
        published_ms: day * 86400000,
        recorded_ms: day * 86400000,
        price: p.parse().unwrap(),
        eps: e.parse().unwrap(),
        currency: "USD".into(),
        basis: "fixed_fy".into(),
        fiscal_target: "FY2027".into(),
        adjustment: "split-v1".into(),
        provider: "fixture".into(),
        methodology: "v1".into(),
        source: "synthetic original".into(),
        source_hash: "a".repeat(64),
        correction_of: None,
    }
}
#[test]
fn shapley_goldens_and_opposite_directions() {
    for (p, e, total, price) in [
        ("90", "5", "-2", "-2"),
        ("100", "6", "-3.333333333333333333333333333", "0"),
        ("90", "6", "-5", "-1.833333333333333333333333333"),
        ("90", "4", "2.5", "-2.25"),
    ] {
        let a = point("1", 1, "100", "5");
        let b = point("2", 31, p, e);
        let r = calculate(
            &[a, b],
            &Query {
                baseline: "1".repeat(32),
                current: "2".repeat(32),
                known_ms: 40 * 86400000,
                near_zero: "0.001".parse().unwrap(),
            },
        )
        .unwrap();
        assert_eq!(r.total_change.unwrap().to_string(), total);
        assert!(
            (r.price_effect.unwrap().to_string().parse::<f64>().unwrap()
                - price.parse::<f64>().unwrap())
            .abs()
                < 1e-12
        );
        if e == "4" {
            assert!(r.price_share_percent.is_none());
        }
        assert!(!r.alerts_allowed);
    }
}
#[test]
fn mismatched_and_future_sources_never_produce_attribution() {
    let a = point("1", 1, "100", "5");
    let b = point("2", 31, "90", "6");
    let mut q = Query {
        baseline: a.id.clone(),
        current: b.id.clone(),
        known_ms: 40 * 86400000,
        near_zero: "0.001".parse().unwrap(),
    };
    for field in [
        "currency",
        "basis",
        "fiscal_target",
        "adjustment",
        "provider",
        "methodology",
    ] {
        let mut v = serde_json::to_value(&b).unwrap();
        v[field] = serde_json::json!(if field == "currency" {
            "HKD"
        } else if field == "basis" {
            "ttm"
        } else {
            "other"
        });
        let changed: Snapshot = serde_json::from_value(v).unwrap();
        let r = calculate(&[a.clone(), changed], &q).unwrap();
        assert_eq!(r.status, "incomparable");
        assert!(r.total_change.is_none());
    }
    q.known_ms = 30 * 86400000;
    assert!(
        calculate(&[a.clone(), b], &q)
            .unwrap()
            .total_change
            .is_none()
    );
    q.known_ms = 40 * 86400000;
    assert_eq!(
        calculate(&[a, point("2", 31, "90", "0")], &q)
            .unwrap()
            .status,
        "incomparable"
    );
}
