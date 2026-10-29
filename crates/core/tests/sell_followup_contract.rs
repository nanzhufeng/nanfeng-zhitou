use nanfeng_core::research::sell_followup::*;
#[test]
fn independent_natural_months_leap_clamp_and_midnight() {
    let ds = schedule(1706659200000, 0).unwrap(); // 2024-01-31
    assert_eq!(
        ds.iter().map(|d| d.months).collect::<Vec<_>>(),
        vec![1, 3, 6, 12]
    );
    assert_eq!(
        ds.iter().map(|d| d.local_date.as_str()).collect::<Vec<_>>(),
        vec!["2024-02-29", "2024-04-30", "2024-07-31", "2025-01-31"]
    );
    assert_eq!(
        ds.iter().map(|d| d.due_ms).collect::<Vec<_>>(),
        vec![1709164800000, 1714435200000, 1722384000000, 1738281600000]
    );
    assert_eq!(schedule(1675123200000, 0).unwrap()[0].due_ms, 1677542400000); // 2023-01-31 -> Feb 28
    let shifted = schedule(1706659200000 + 20 * 3600000, 480).unwrap(); // local Feb 1
    assert_eq!(shifted[0].local_date, "2024-03-01");
    assert_eq!(shifted[0].due_ms, 1709251200000 - 8 * 3600000);
}
#[test]
fn schedule_bounds_and_stable_candidate_identity() {
    assert!(schedule(-1, 0).is_err());
    assert!(schedule(0, 841).is_err());
    assert!(schedule(0, -60).is_err());
    assert!(schedule(253402300799999, 0).is_err());
    let id = "11111111111111111111111111111111";
    assert_eq!(candidate_id(id, 1).unwrap(), candidate_id(id, 1).unwrap());
    assert_ne!(candidate_id(id, 1).unwrap(), candidate_id(id, 3).unwrap());
    assert_ne!(
        candidate_id(id, 1).unwrap(),
        candidate_id("11111111111111111111111111111112", 1).unwrap()
    );
    assert!(candidate_id(id, 2).is_err());
    assert!(candidate_id("bad", 1).is_err());
}
#[test]
fn completion_requires_due_date_and_explicit_performance_gaps() {
    let mut b = ReportBody {
        reason_assessment: "original reason still applies".into(),
        information_vs_outcome: "use contemporaneous information".into(),
        short_term_volatility: "not price alone".into(),
        rule_review: "proposal only".into(),
        absolute_performance_gap: "no canonical price observation".into(),
        benchmark_performance_gap: "no benchmark source".into(),
        data_gaps: "market coverage incomplete".into(),
        revision_reason: "human review".into(),
    };
    assert!(validate_report(&b, 100, 99).is_err());
    assert!(validate_report(&b, 100, 100).is_ok());
    b.benchmark_performance_gap.clear();
    assert!(validate_report(&b, 100, 101).is_err());
}
