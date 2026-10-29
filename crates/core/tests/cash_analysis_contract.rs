use nanfeng_core::cash_analysis::*;
#[path = "../test-support/cash_analysis_fixture.rs"]
mod sample;
use sample::fixture;
#[test]
fn external_flows_and_valuation_points_do_not_become_cash_profit() {
    let (journal, spec) = fixture();
    let result = analyze_cash(&journal, &spec).unwrap();
    assert_eq!(result.input_id, spec.id);
    assert_eq!(result.cash.context, spec.balance.context);
    assert_eq!(result.cash.known_seq, spec.balance.known_seq);
    assert_eq!(result.cash.from, spec.balance.from);
    assert_eq!(result.cash.to, spec.balance.to);
    assert_eq!(result.cash.closing.to_string(), "2310");
    assert_eq!(result.external_flow_total.unwrap().to_string(), "1000");
    assert_eq!(result.money_pnl.unwrap().to_string(), "310");
    match result.twr {
        TwrStatus::Computed { rate } => assert_eq!(rate.to_string(), "0.21"),
        other => panic!("{other:?}"),
    }
    match result.xirr.unwrap().status {
        nanfeng_core::xirr::XirrStatus::Unique { rate } => {
            assert!((rate.to_string().parse::<f64>().unwrap() - 0.1).abs() < 1e-8)
        }
        other => panic!("{other:?}"),
    }
}
#[test]
fn missing_or_uncertain_inputs_report_their_own_unavailable_result() {
    let (journal, mut spec) = fixture();
    spec.valuations
        .retain(|v| !matches!(v.role, ValuationRole::BeforeFlow { .. }));
    let result = analyze_cash(&journal, &spec).unwrap();
    assert_eq!(
        result.twr,
        TwrStatus::Unavailable {
            reason: ReturnProblem::MissingFlowValuation
        }
    );
    assert!(result.xirr.is_some());
    spec.flows[1].kind = FlowKind::Uncertain;
    let result = analyze_cash(&journal, &spec).unwrap();
    assert_eq!(result.cash.closing.to_string(), "2310");
    assert!(result.money_pnl.is_none());
    assert!(result.xirr.is_none());
    assert_eq!(
        result.xirr_unavailable,
        Some(ReturnProblem::UncertainFlowBoundary)
    );
    spec.flows[1].kind = FlowKind::External;
    spec.valuations.retain(|v| v.role != ValuationRole::Closing);
    assert_eq!(
        analyze_cash(&journal, &spec).unwrap().xirr_unavailable,
        Some(ReturnProblem::MissingBoundaryValuation)
    );
}
#[test]
fn mismatched_estimated_nonpositive_and_future_values_are_explicit() {
    let (journal, mut spec) = fixture();
    spec.valuations[2].value = "2000".parse().unwrap();
    assert_eq!(
        analyze_cash(&journal, &spec).unwrap().twr,
        TwrStatus::Unavailable {
            reason: ReturnProblem::FlowValuationMismatch
        }
    );
    spec.valuations[3].confirmed = false;
    assert_eq!(
        analyze_cash(&journal, &spec).unwrap().xirr_unavailable,
        Some(ReturnProblem::EstimatedValuation)
    );
    spec.valuations[3].confirmed = true;
    spec.valuations[0].value = "0".parse().unwrap();
    assert_eq!(
        analyze_cash(&journal, &spec).unwrap().twr,
        TwrStatus::Unavailable {
            reason: ReturnProblem::NonPositiveCapital
        }
    );
    spec.valuations[0].value = "-1".parse().unwrap();
    assert_eq!(
        analyze_cash(&journal, &spec).unwrap().xirr_unavailable,
        Some(ReturnProblem::NonPositiveCapital)
    );
    spec.valuations[3].at.effective_ms += 1;
    assert!(analyze_cash(&journal, &spec).is_err());
}
