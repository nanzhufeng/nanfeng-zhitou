use nanfeng_core::{decimal::DecimalValue as D, earnings_revisions::*, research::ResearchScope};
fn d(value: &str) -> D {
    value.parse().unwrap()
}
fn ms(value: &str) -> i64 {
    value.parse::<jiff::Timestamp>().unwrap().as_millisecond()
}
fn query() -> RevisionQuery {
    RevisionQuery {
        series: SeriesKey {
            scope: ResearchScope {
                owner: "1".repeat(32),
                catalog: "2".repeat(32),
                entity: "3".repeat(32),
            },
            metric: Metric::Eps,
            fiscal_year: "FY2025".into(),
            fiscal_end: "2025-12-31".into(),
            fiscal_definition: "calendar year ending December".into(),
            currency: "USD".into(),
            unit: "USD/share".into(),
            accounting_basis: "GAAP diluted".into(),
            share_basis: "unadjusted-v1".into(),
            provider: "isolated-source".into(),
            timezone: "America/New_York".into(),
        },
        as_of_ms: ms("2025-03-31T20:00:00Z"),
        known_ms: ms("2025-03-31T20:01:00Z"),
        window_days: 30,
        maximum_gap_days: 7,
        near_zero: d("0.01"),
        thresholds: Thresholds {
            version: "erm-initial-thresholds-v1".into(),
            mild_percent: d("0.5"),
            significant_percent: d("2"),
        },
    }
}
fn point(q: &RevisionQuery, id: u32, time: &str, value: &str) -> EstimateSnapshot {
    let observed = ms(time);
    EstimateSnapshot {
        id: format!("{id:032x}"),
        series: q.series.clone(),
        observed_ms: observed,
        recorded_ms: observed + 1000,
        published_ms: Some(observed),
        source_record: format!("{:032x}", id + 100),
        document_sha256: "a".repeat(64),
        value: Some(d(value)),
        analyst_count: Some(20),
        quality: Quality::Available,
    }
}
fn comparison(outcome: RevisionOutcome) -> RevisionComparison {
    match outcome {
        RevisionOutcome::Comparable(value) => *value,
        other => panic!("expected comparable revision, got {other:?}"),
    }
}
#[test]
fn golden_revision_uses_source_calendar_across_dst_not_fixed_elapsed_hours() {
    let q = query();
    let old = point(&q, 1, "2025-03-01T21:00:00Z", "8.20");
    let now = point(&q, 2, "2025-03-31T20:00:00Z", "8.61");
    let after_target = point(&q, 3, "2025-03-02T21:00:00Z", "100");
    let result = comparison(read_revision(&q, &[old.clone(), after_target, now.clone()]).unwrap());
    assert_eq!(result.current, now);
    assert_eq!(result.baseline, old);
    assert_eq!(result.target_date, "2025-03-01");
    assert_eq!(result.baseline_date, "2025-03-01");
    assert_eq!(result.baseline_gap_days, 0);
    assert_eq!(result.actual_interval_days, 30);
    assert_eq!(result.absolute_change, d("0.41"));
    assert_eq!(result.percent_change, Some(d("5")));
    assert_eq!(result.label, Some(RevisionLabel::StrongUp));
    assert_eq!(result.algorithm, ALGORITHM);
}

#[test]
fn current_value_survives_missing_baseline_without_bypassing_pit_or_quality() {
    let q=query();let current=point(&q,2,"2025-03-31T20:00:00Z","8.61");
    assert!(matches!(read_revision(&q,&[current.clone()]).unwrap(),RevisionOutcome::Unavailable(UnavailableReason::HistoryInsufficient)));
    match read_current(&q,&[current.clone()]).unwrap(){CurrentOutcome::Available(value)=>{assert_eq!(value.snapshot,current);assert_eq!(value.date,"2025-03-31");assert_eq!(value.gap_days,0)},_=>panic!("current source must remain available")}
    for value in ["0","-1.25"]{let mut known=current.clone();known.value=Some(d(value));match read_current(&q,&[known.clone()]).unwrap(){CurrentOutcome::Available(result)=>assert_eq!(result.snapshot,known),_=>panic!("zero and negative current observations are still known")}}
    let mut late=current.clone();late.recorded_ms=q.known_ms+1;assert!(matches!(read_current(&q,&[late]).unwrap(),CurrentOutcome::Unavailable(UnavailableReason::CurrentMissing)));
    for (quality,reason) in [(Quality::Stale,UnavailableReason::Stale),(Quality::Conflict,UnavailableReason::Conflict),(Quality::Missing,UnavailableReason::MissingValue)]{let mut bad=current.clone();bad.quality=quality;if quality==Quality::Missing{bad.value=None}assert_eq!(read_current(&q,&[bad]).unwrap(),CurrentOutcome::Unavailable(reason));}
    let stale=point(&q,3,"2025-03-23T20:00:00Z","8.0");assert!(matches!(read_current(&q,&[stale]).unwrap(),CurrentOutcome::Unavailable(UnavailableReason::CurrentMissing)));
}

#[test]
fn gaps_only_look_backward_and_stop_after_seven_natural_days() {
    let q = query();
    let now = point(&q, 2, "2025-03-31T20:00:00Z", "8.61");
    let future = point(&q, 3, "2025-03-02T21:00:00Z", "100");
    let last = point(&q, 1, "2025-02-22T21:00:00Z", "8.20");
    let result = comparison(read_revision(&q, &[last, future.clone(), now.clone()]).unwrap());
    assert_eq!(result.baseline_date, "2025-02-22");
    assert_eq!(result.baseline_gap_days, 7);
    assert_eq!(result.actual_interval_days, 37);
    let old = point(&q, 1, "2025-02-21T21:00:00Z", "8.20");
    assert_eq!(
        read_revision(&q, &[old, future, now]).unwrap(),
        RevisionOutcome::Unavailable(UnavailableReason::HistoryInsufficient)
    );
}
#[test]
fn knowledge_and_observation_cutoffs_ignore_future_data_even_if_it_reuses_an_id() {
    let q = query();
    let old = point(&q, 1, "2025-03-01T21:00:00Z", "8.20");
    let now = point(&q, 2, "2025-03-31T20:00:00Z", "8.61");
    let expected = read_revision(&q, &[old.clone(), now.clone()]).unwrap();
    let mut late = old.clone();
    late.value = Some(d("100"));
    late.recorded_ms = q.known_ms + 1;
    let future = point(&q, 3, "2025-04-01T20:00:00Z", "999");
    assert_eq!(
        read_revision(&q, &[old.clone(), now.clone(), late.clone(), future]).unwrap(),
        expected
    );
    assert_eq!(
        read_revision(&q, &[late.clone(), now.clone()]).unwrap(),
        RevisionOutcome::Unavailable(UnavailableReason::HistoryInsufficient)
    );
    let mut later = q.clone();
    later.known_ms += 2;
    assert_eq!(
        read_revision(&later, &[old, late, now]),
        Err(RevisionError::ConflictingRecord)
    );
}
#[test]
fn different_identity_fiscal_target_currency_provider_or_basis_is_never_compared() {
    let q = query();
    let now = point(&q, 2, "2025-03-31T20:00:00Z", "8.61");
    let old = point(&q, 1, "2025-03-01T21:00:00Z", "8.20");
    for change in 0..8 {
        let mut wrong = old.clone();
        match change {
            0 => wrong.series.scope.entity = "4".repeat(32),
            1 => wrong.series.fiscal_year = "FY2026".into(),
            2 => wrong.series.fiscal_end = "2026-12-31".into(),
            3 => wrong.series.currency = "EUR".into(),
            4 => wrong.series.provider = "other".into(),
            5 => wrong.series.accounting_basis = "adjusted".into(),
            6 => wrong.series.share_basis = "split-adjusted-v2".into(),
            _ => wrong.series.unit = "USD thousand/share".into(),
        };
        assert_eq!(
            read_revision(&q, &[wrong, now.clone()]).unwrap(),
            RevisionOutcome::Unavailable(UnavailableReason::HistoryInsufficient)
        );
    }
}
#[test]
fn zero_negative_near_zero_and_positive_to_negative_use_absolute_changes() {
    for (base, current, kind, delta) in [
        ("0", "2", ChangeKind::ZeroToPositive, "2"),
        ("-2", "-1", ChangeKind::NegativeNarrowed, "1"),
        ("-2", "-3", ChangeKind::NegativeExpanded, "-1"),
        ("-1", "2", ChangeKind::NegativeToPositive, "3"),
        ("2", "-1", ChangeKind::PositiveToNegative, "-3"),
        ("0.01", "0.02", ChangeKind::NearZeroBase, "0.01"),
        ("-1", "0", ChangeKind::NegativeToZero, "1"),
        ("0", "0", ChangeKind::Unchanged, "0"),
    ] {
        let q = query();
        let result = comparison(
            read_revision(
                &q,
                &[
                    point(&q, 1, "2025-03-01T21:00:00Z", base),
                    point(&q, 2, "2025-03-31T20:00:00Z", current),
                ],
            )
            .unwrap(),
        );
        assert_eq!(result.absolute_change, d(delta));
        assert_eq!(result.percent_change, None);
        assert_eq!(result.label, None);
        assert_eq!(result.change_kind, kind);
    }
}
#[test]
fn threshold_boundaries_use_exact_ratios_and_never_the_rounded_display_value() {
    for (current, percent, label) in [
        ("102.1", "2.1", RevisionLabel::StrongUp),
        ("102", "2", RevisionLabel::MildUp),
        ("100.5", "0.5", RevisionLabel::Stable),
        ("99.5", "-0.5", RevisionLabel::Stable),
        ("98", "-2", RevisionLabel::MildDown),
        ("97.9", "-2.1", RevisionLabel::StrongDown),
        ("100.500000004", "0.5", RevisionLabel::MildUp),
        ("102.000000004", "2", RevisionLabel::StrongUp),
        ("99.499999996", "-0.5", RevisionLabel::MildDown),
        ("97.999999996", "-2", RevisionLabel::StrongDown),
    ] {
        let q = query();
        let result = comparison(
            read_revision(
                &q,
                &[
                    point(&q, 1, "2025-03-01T21:00:00Z", "100"),
                    point(&q, 2, "2025-03-31T20:00:00Z", current),
                ],
            )
            .unwrap(),
        );
        assert_eq!(result.percent_change, Some(d(percent)));
        assert_eq!(result.label, Some(label));
    }
    let mut q = query();
    q.thresholds.version = "custom-v2".into();
    q.thresholds.mild_percent = d("1");
    q.thresholds.significant_percent = d("3");
    let result = comparison(
        read_revision(
            &q,
            &[
                point(&q, 1, "2025-03-01T21:00:00Z", "100"),
                point(&q, 2, "2025-03-31T20:00:00Z", "102.5"),
            ],
        )
        .unwrap(),
    );
    assert_eq!(result.label, Some(RevisionLabel::MildUp));
    assert_eq!(result.query, q);
}
#[test]
fn quality_conflict_and_immutable_record_conflict_do_not_fall_back_to_old_normal_values() {
    let q = query();
    let old = point(&q, 1, "2025-03-01T21:00:00Z", "8.20");
    let now = point(&q, 2, "2025-03-31T20:00:00Z", "8.61");
    let prior = point(&q, 3, "2025-03-30T20:00:00Z", "8.50");
    for (status, reason) in [
        (Quality::Stale, UnavailableReason::Stale),
        (Quality::Conflict, UnavailableReason::Conflict),
        (Quality::Missing, UnavailableReason::MissingValue),
        (Quality::Unavailable, UnavailableReason::UnavailableSource),
    ] {
        let mut bad = now.clone();
        bad.quality = status;
        bad.value = None;
        assert_eq!(
            read_revision(&q, &[old.clone(), prior.clone(), bad]).unwrap(),
            RevisionOutcome::Unavailable(reason)
        );
    }
    let mut duplicate = now.clone();
    duplicate.value = Some(d("9"));
    assert_eq!(
        read_revision(&q, &[old.clone(), now.clone(), duplicate.clone()]),
        Err(RevisionError::ConflictingRecord)
    );
    duplicate.id = "9".repeat(32);
    assert_eq!(
        read_revision(&q, &[old.clone(), now.clone(), duplicate]).unwrap(),
        RevisionOutcome::Unavailable(UnavailableReason::Conflict)
    );
    assert_eq!(
        read_revision(&q, &[old.clone(), now.clone(), now.clone()]),
        read_revision(&q, &[old, now])
    );
}
#[test]
fn other_windows_and_metrics_keep_percentages_but_do_not_inherit_eps_30_day_labels() {
    for (days, baseline) in [(7, "2025-03-24T20:00:00Z"), (90, "2024-12-31T21:00:00Z")] {
        let mut q = query();
        q.window_days = days;
        let result = comparison(
            read_revision(
                &q,
                &[
                    point(&q, 1, baseline, "8.20"),
                    point(&q, 2, "2025-03-31T20:00:00Z", "8.61"),
                ],
            )
            .unwrap(),
        );
        assert_eq!(result.percent_change, Some(d("5")));
        assert_eq!(result.label, None);
    }
    let mut q = query();
    q.series.metric = Metric::Revenue;
    q.series.unit = "USD".into();
    let result = comparison(
        read_revision(
            &q,
            &[
                point(&q, 1, "2025-03-01T21:00:00Z", "8.20"),
                point(&q, 2, "2025-03-31T20:00:00Z", "8.61"),
            ],
        )
        .unwrap(),
    );
    assert_eq!(result.percent_change, Some(d("5")));
    assert_eq!(result.label, None);
}
#[test]
fn exact_fraction_rounding_invalid_data_and_overflow_remain_explicit() {
    for (base, current, percent) in [
        ("3", "4", "33.33333333"),
        ("100", "100.123456785", "0.12345679"),
        ("100", "99.876543215", "-0.12345679"),
    ] {
        let q = query();
        let result = comparison(
            read_revision(
                &q,
                &[
                    point(&q, 1, "2025-03-01T21:00:00Z", base),
                    point(&q, 2, "2025-03-31T20:00:00Z", current),
                ],
            )
            .unwrap(),
        );
        assert_eq!(result.percent_change, Some(d(percent)));
        assert_eq!(result.percent_scale, 8);
    }
    let mut q = query();
    q.series.timezone = "+08:00".into();
    assert_eq!(read_revision(&q, &[]), Err(RevisionError::InvalidQuery));
    q = query();
    q.maximum_gap_days = 8;
    assert_eq!(read_revision(&q, &[]), Err(RevisionError::InvalidQuery));
    q = query();
    q.thresholds.mild_percent = d("3");
    assert_eq!(read_revision(&q, &[]), Err(RevisionError::InvalidQuery));
    q = query();
    let mut bad = point(&q, 1, "2025-03-31T20:00:00Z", "8.61");
    bad.value = None;
    assert_eq!(
        read_revision(&q, &[bad.clone()]),
        Err(RevisionError::InvalidSnapshot)
    );
    bad.value = Some(d("8.61"));
    bad.document_sha256 = "bad".into();
    assert_eq!(
        read_revision(&q, &[bad]),
        Err(RevisionError::InvalidSnapshot)
    );
    q = query();
    q.near_zero = d("0");
    assert_eq!(
        read_revision(
            &q,
            &[
                point(
                    &q,
                    1,
                    "2025-03-01T21:00:00Z",
                    "0.0000000000000000000000000001"
                ),
                point(&q, 2, "2025-03-31T20:00:00Z", "1")
            ]
        ),
        Err(RevisionError::Arithmetic)
    );
    let mut json = serde_json::to_value(point(&q, 2, "2025-03-31T20:00:00Z", "8.61")).unwrap();
    json["value"] = serde_json::json!(8.61);
    assert!(serde_json::from_value::<EstimateSnapshot>(json).is_err());
}

#[test]
fn one_snapshot_cannot_fill_both_ends_of_a_revision_window() {
    let mut q = query();
    q.window_days = 7;
    let only = point(&q, 1, "2025-03-24T20:00:00Z", "8.20");
    assert!(matches!(
        read_revision(&q, &[only]).unwrap(),
        RevisionOutcome::Unavailable(UnavailableReason::HistoryInsufficient)
    ));
}
