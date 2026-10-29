use nanfeng_core::research::meeting_calendar::*;
fn spec(frequency: Frequency, start: &str, offset: i16) -> Spec {
    Spec {
        frequency,
        start_month: start.into(),
        offset_minutes: offset,
    }
}
#[test]
fn exact_month_quarter_leap_and_fixed_offset_boundaries() {
    let p = period(&spec(Frequency::Monthly, "2024-02", 0), 0).unwrap();
    assert_eq!(
        (p.calendar_start_ms, p.from_ms, p.to_ms, p.due_ms),
        (1706745600000, 1706745599999, 1709251199999, 1709251200000)
    );
    let shifted = period(&spec(Frequency::Monthly, "2024-02", 480), 0).unwrap();
    assert_eq!(shifted.from_ms, p.from_ms - 28800000);
    assert_eq!(shifted.due_ms, p.due_ms - 28800000);
    let q = period(&spec(Frequency::Quarterly, "2024-01", 0), 0).unwrap();
    assert_eq!(q.label, "2024-Q1");
    assert_eq!((q.from_ms, q.to_ms), (1704067199999, 1711929599999));
    let next = period(&spec(Frequency::Monthly, "2024-02", 0), 1).unwrap();
    assert_eq!(p.to_ms, next.from_ms);
    let contains = |p: &Period, t| t > p.from_ms && t <= p.to_ms;
    for t in [p.calendar_start_ms, p.to_ms, next.calendar_start_ms] {
        assert_eq!([&p, &next].iter().filter(|p| contains(p, t)).count(), 1)
    }
    assert!(period(&spec(Frequency::Quarterly, "2024-02", 0), 0).is_err());
    assert!(period(&spec(Frequency::Monthly, "2024-13", 0), 0).is_err());
    assert!(period(&spec(Frequency::Monthly, "1970-01", 480), 0).is_err());
    assert!(period(&spec(Frequency::Quarterly, "9999-10", 0), 0).is_err());
}
#[test]
fn missed_years_all_accessible_and_current_period_not_due() {
    let s = spec(Frequency::Monthly, "1970-02", 0);
    let first = page(&s, 1788998400000, 0, 24).unwrap();
    assert_eq!((first.total, first.due, first.next), (680, 679, Some(24)));
    let late = page(&s, 1788998400000, 650, 24).unwrap();
    assert_eq!(late.periods[0].index, 650);
    assert_eq!(late.next, Some(674));
    let current = page(&s, 1788998400000, 679, 24).unwrap();
    assert_eq!(current.periods.len(), 1);
    assert!(current.periods[0].due_ms > 1788998400000);
    assert_eq!(current.next, None);
    assert!(page(&s, 1788998400000, 682, 24).is_err());
    assert!(page(&s, 1788998400000, 0, 49).is_err());
}
#[test]
fn stable_identity_is_bound_to_exact_period() {
    let s = spec(Frequency::Monthly, "2024-01", 0);
    let a = period(&s, 0).unwrap();
    let b = period(&s, 1).unwrap();
    let id = "11111111111111111111111111111111";
    assert_eq!(candidate_id(id, &a).unwrap(), candidate_id(id, &a).unwrap());
    assert_ne!(candidate_id(id, &a).unwrap(), candidate_id(id, &b).unwrap());
    assert!(candidate_id("bad", &a).is_err());
}
