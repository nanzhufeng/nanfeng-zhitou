#[path = "support/strict_returns_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{cash_analysis::*, events::*, strict_returns::*, strict_xirr::StrictXirrStatus};
fn rate(r: &StrictReturnReport, expected: &str) {
    match &r.twr {
        StrictTwrStatus::Certified { interval, .. } => {
            assert_eq!(interval.lower.to_string(), expected);
            assert_eq!(interval.upper.to_string(), expected)
        }
        v => panic!("{v:?}"),
    }
}
#[test]
fn exact_multi_period_twr_and_xirr_do_not_treat_deposits_as_profit() {
    let (j, s) = fixture();
    let r = analyze(&j, &s).unwrap();
    rate(&r, "0.21");
    assert_eq!(r.money_pnl.unwrap().to_string(), "310");
    assert_eq!(r.external_flow_total.unwrap().to_string(), "1000");
    assert_eq!(r.cash.as_ref().unwrap().closing.to_string(), "2310");
    match r.xirr.status {
        StrictXirrStatus::Unique { root } => {
            let lo: rust_decimal::Decimal = root.lower.to_string().parse().unwrap();
            let hi: rust_decimal::Decimal = root.upper.to_string().parse().unwrap();
            let v: rust_decimal::Decimal = "0.1".parse().unwrap();
            assert!(lo <= v && hi >= v)
        }
        v => panic!("{v:?}"),
    };
    assert!(!r.writes_financial_facts);
    let (mut j, mut s) = fixture();
    j.push(event(17103, 731, "-500"), 4, 731 * DAY + 10)
        .unwrap();
    s.analysis.balance.known_seq = 4;
    s.analysis.balance.to = point(1095, 2);
    s.analysis.recorded_ms = 1095 * DAY + 20;
    s.analysis.flows.push(FlowExplanation {
        event_id: id(17103),
        kind: FlowKind::External,
        evidence: evidence(17103),
    });
    for v in &mut s.analysis.valuations {
        v.recorded_ms = s.analysis.recorded_ms;
        if v.role == ValuationRole::Closing {
            v.at = point(1095, 2);
            v.value = "2222".parse().unwrap();
        }
    }
    for (n, role, value) in [
        (
            17204,
            ValuationRole::BeforeFlow {
                event_id: id(17103),
            },
            "2520",
        ),
        (
            17205,
            ValuationRole::AfterFlow {
                event_id: id(17103),
            },
            "2020",
        ),
    ] {
        s.analysis.valuations.push(ValuationPoint {
            id: id(n),
            role,
            at: point(731, 1),
            value: value.parse().unwrap(),
            confirmed: true,
            recorded_ms: s.analysis.recorded_ms,
            evidence: evidence(n),
        });
    }
    rate(&analyze(&j, &s).unwrap(), "0.452");
}
#[test]
fn complete_loss_is_exact_but_zero_negative_leveraged_or_short_capital_is_unavailable() {
    let (_, mut s) = fixture();
    let mut j = Journal::new(context()).unwrap();
    j.push(event(17110, 364, "-1000"), 1, 364 * DAY + 10)
        .unwrap();
    s.analysis.balance.known_seq = 1;
    s.analysis.flows = vec![FlowExplanation {
        event_id: id(17110),
        kind: FlowKind::Internal,
        evidence: evidence(17110),
    }];
    s.analysis
        .valuations
        .retain(|v| matches!(v.role, ValuationRole::Opening | ValuationRole::Closing));
    s.analysis
        .valuations
        .iter_mut()
        .find(|v| v.role == ValuationRole::Closing)
        .unwrap()
        .value = "0".parse().unwrap();
    let r = analyze(&j, &s).unwrap();
    rate(&r, "-1");
    assert!(matches!(
        r.xirr.status,
        StrictXirrStatus::NotAvailable { .. }
    ));
    for regime in [
        CapitalRegime::Leveraged,
        CapitalRegime::Short,
        CapitalRegime::Unknown,
    ] {
        let (j, mut s) = fixture();
        s.capital_regime = regime;
        assert!(matches!(
            analyze(&j, &s).unwrap().twr,
            StrictTwrStatus::NotAvailable { .. }
        ));
    }
    for value in ["0", "-1"] {
        let (j, mut s) = fixture();
        s.analysis.valuations[0].value = value.parse().unwrap();
        assert!(matches!(
            analyze(&j, &s).unwrap().twr,
            StrictTwrStatus::NotAvailable { .. }
        ));
    }
}
#[test]
fn missing_estimated_fx_unknown_flow_and_zero_capital_gap_are_not_strict_returns() {
    for case in [
        "missing", "estimate", "fx", "flow", "fees", "future", "zero_gap",
    ] {
        let (mut j, mut s) = fixture();
        match case {
            "missing" => {
                s.analysis.valuations.remove(1);
            }
            "estimate" => s.analysis.valuations[0].confirmed = false,
            "fx" => s.report_currency = "EUR".into(),
            "flow" => s.analysis.flows[0].kind = FlowKind::Uncertain,
            "fees" => s.fees_taxes_in_values_confirmed = false,
            "future" => s.analysis.valuations[0].recorded_ms = s.analysis.recorded_ms + 1,
            _ => {
                j = Journal::new(context()).unwrap();
                j.push(event(17100, 364, "100"), 1, 364 * DAY + 10).unwrap();
                j.push(event(17101, 365, "-1100"), 2, 365 * DAY + 10)
                    .unwrap();
                j.push(event(17102, 730, "210"), 3, 730 * DAY + 10).unwrap();
                s.analysis.valuations[2].value = "0".parse().unwrap();
            }
        }
        let r = analyze(&j, &s).unwrap();
        if case == "zero_gap" {
            assert!(
                matches!(&r.twr, StrictTwrStatus::NotAvailable { reason } if reason == "zero_capital_gap")
            );
        }
        assert!(
            matches!(r.twr, StrictTwrStatus::NotAvailable { .. }),
            "{case}"
        );
    }
}
#[test]
fn later_cash_revision_does_not_change_frozen_knowledge_and_stale_meanings_are_rejected() {
    let (mut j, mut s) = fixture();
    let before = analyze(&j, &s).unwrap();
    let mut e = event(17120, 364, "150");
    e.action = Action::Revise {
        target: id(17100),
        fact: e.action.fact().unwrap().clone(),
        reason: "synthetic correction".into(),
    };
    j.push(e, 4, 730 * DAY + 15).unwrap();
    assert_eq!(analyze(&j, &s).unwrap(), before);
    s.analysis.id = id(17301);
    s.analysis.balance.known_seq = 4;
    assert!(matches!(
        analyze(&j, &s).unwrap().twr,
        StrictTwrStatus::NotAvailable { .. }
    ));
    s.analysis.flows[0].event_id = id(17120);
    let after = analyze(&j, &s).unwrap();
    assert_ne!(after.input_fingerprint, before.input_fingerprint);
    assert_eq!(after.cash.unwrap().closing.to_string(), "2360");
    assert_eq!(before.records.len(), 3);
}
