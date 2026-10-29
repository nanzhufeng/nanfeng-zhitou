#[path = "support/valuation_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{research::fingerprint, valuation::*};

fn priced_history() -> Vec<ValuationFact> {
    let mut c = candidate();
    c.model = ValuationModel::PriceEarnings;
    c.monetary_unit = None;
    c.share_unit = None;
    c.excess_cash = None;
    c.interest_bearing_debt = None;
    c.basic_shares = None;
    c.incremental_dilution = None;
    c.scenarios = std::array::from_fn(|_| Scenario { fcff: None, multiple: None });
    c.per_share_scenarios = Some(["4", "6", "8"].map(|value| PerShareScenario {
        value: Some(d(value)), multiple: Some(d("10")),
    }));
    let calculation = calculate(&c, &research(), &book()).unwrap();
    let mut h = vec![ValuationFact::Candidate(c)];
    let mut cmd = command(&h);
    cmd.expected_calculation_fingerprint = fingerprint(&calculation);
    let p = prepare_publication(&h, &research(), &book(), &cmd, &human()).unwrap();
    let mut o = observation();
    o.valuation = VersionAnchor { id: p.id.clone(), fingerprint: fingerprint(&p) };
    o.price = Some(d("50"));
    h.push(ValuationFact::Publication(p));
    h.push(ValuationFact::Observation(o));
    h
}

#[test]
fn sourced_price_compares_frozen_scenarios_with_signed_exact_rates() {
    let h = priced_history();
    let before = serde_json::to_vec(&h).unwrap();
    let comparison = price_comparison(&h, &research(), &book(), &request()).unwrap();
    let PriceComparisonStatus::Computed(values) = comparison.status else { panic!("computed comparison required") };
    assert_eq!(values.price, d("50"));
    assert_eq!(values.scenarios[0].value, d("40"));
    assert_eq!(values.scenarios[1].safety_margin.percent, d("16.666667"));
    assert_eq!((&values.scenarios[1].safety_margin.numerator, &values.scenarios[1].safety_margin.denominator), (&"1".into(), &"6".into()));
    assert_eq!(values.scenarios[0].safety_margin.percent, d("-25"));
    assert_eq!(values.scenarios[0].price_change.percent, d("-20"));
    assert_eq!(values.scenarios[1].price_change.percent, d("20"));
    assert_eq!(values.scenarios[2].price_change.percent, d("60"));
    assert_eq!(values.upside_to_bull.percent, d("60"));
    assert_eq!(values.drawdown_to_bear.percent, d("20"));
    assert_eq!(serde_json::to_vec(&h).unwrap(), before);
    assert_eq!(comparison.observed_ms, 80);
}

#[test]
fn missing_mismatched_expired_or_superseded_prices_are_unavailable() {
    for case in 0..5 {
        let mut h = priced_history();
        let ValuationFact::Observation(o) = h.last_mut().unwrap() else { panic!() };
        let expected = match case {
            0 => { o.price = None; "sourced_price_required" }
            1 => { o.price_evidence = None; "sourced_price_required" }
            2 => { o.currency = Some("EUR".into()); "sourced_price_required" }
            3 => { o.valid_until_ms = 85; "price_or_valuation_expired" }
            _ => {
                let mut newer = o.clone();
                newer.id = id(8021);
                newer.recorded_ms = 81;
                h.push(ValuationFact::Observation(newer));
                "version_review_required"
            }
        };
        assert_eq!(price_comparison(&h, &research(), &book(), &request()).unwrap().status,
            PriceComparisonStatus::Unavailable(expected.into()), "case {case}");
    }
}

#[test]
fn scenario_changes_remain_signed_and_do_not_imply_permission_to_buy() {
    for (price, bear_change, bull_upside, bear_drawdown) in [
        ("100", "-60", "0", "60"),
        ("20", "100", "300", "0"),
    ] {
        let mut h = priced_history();
        let ValuationFact::Observation(o) = h.last_mut().unwrap() else { panic!() };
        o.price = Some(d(price));
        o.thesis_health = ThesisHealth::Invalid;
        let report = report(&h, &research(), &book(), &request()).unwrap();
        let PriceComparisonStatus::Computed(values) = report.price_comparison().status else { panic!() };
        assert_eq!(values.scenarios[0].price_change.percent, d(bear_change));
        assert_eq!(values.upside_to_bull.percent, d(bull_upside));
        assert_eq!(values.drawdown_to_bear.percent, d(bear_drawdown));
        assert_eq!(report.status, OpportunityStatus::Review);
        assert!(!report.blocks_execution_record);
    }
}

#[test]
fn extreme_prices_report_capacity_without_changing_published_bytes() {
    let mut h = priced_history();
    let ValuationFact::Observation(o) = h.last_mut().unwrap() else { panic!() };
    o.price = Some(d("0.0000000000000000000000000001"));
    let original = serde_json::to_vec(&h).unwrap();
    assert!(matches!(price_comparison(&h, &research(), &book(), &request()).unwrap().status,
        PriceComparisonStatus::Unavailable(_)));
    assert_eq!(serde_json::to_vec(&h).unwrap(), original);
}

#[test]
fn query_time_rebinds_report_fingerprint_without_changing_price_values() {
    let h = priced_history();
    let first = price_comparison(&h, &research(), &book(), &request()).unwrap();
    let mut later_query = request();
    later_query.as_of_ms += 1;
    let later_report = report(&h, &research(), &book(), &later_query).unwrap();
    let later = later_report.price_comparison();
    assert_ne!(first.report_fingerprint, later.report_fingerprint);
    assert_eq!(later.report_fingerprint, later_report.input_fingerprint);
    assert_eq!(first.status, later.status);
    assert_eq!(first.price_evidence, later.price_evidence);
    assert_eq!(first.valuation, later.valuation);
    assert_eq!(first.observed_ms, later.observed_ms);
}

#[test]
fn percentage_midpoints_round_away_from_zero_once() {
    // Bear = 40. A 0.0000002 difference is exactly 0.0000005 percent.
    for (price, expected, numerator) in [
        ("39.9999998", "0.000001", "1"),
        ("40.0000002", "-0.000001", "-1"),
    ] {
        let mut h = priced_history();
        let ValuationFact::Observation(o) = h.last_mut().unwrap() else { panic!() };
        o.price = Some(d(price));
        let PriceComparisonStatus::Computed(values) = price_comparison(&h, &research(), &book(), &request()).unwrap().status else { panic!() };
        let rate = &values.scenarios[0].safety_margin;
        assert_eq!(rate.percent, d(expected));
        assert_eq!(rate.numerator, numerator);
        assert_eq!(rate.denominator, "200000000");
    }
}
