//! Immutable consensus-revision reading. No storage, provider, UI or financial writer.
use crate::{decimal::DecimalValue as D, research::ResearchScope};
use serde::{Deserialize, Serialize};
pub const ALGORITHM: &str = "estimate-revision-v1";
pub const PERCENT_SCALE: u32 = 8;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Eps,
    Revenue,
    Fcf,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeriesKey {
    pub scope: ResearchScope,
    pub metric: Metric,
    pub fiscal_year: String,
    pub fiscal_end: String,
    pub fiscal_definition: String,
    pub currency: String,
    pub unit: String,
    pub accounting_basis: String,
    pub share_basis: String,
    pub provider: String,
    pub timezone: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Available,
    Missing,
    Stale,
    Conflict,
    Unavailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimateSnapshot {
    pub id: String,
    pub series: SeriesKey,
    pub observed_ms: i64,
    pub recorded_ms: i64,
    pub published_ms: Option<i64>,
    pub source_record: String,
    pub document_sha256: String,
    pub value: Option<D>,
    pub analyst_count: Option<u32>,
    pub quality: Quality,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    pub version: String,
    pub mild_percent: D,
    pub significant_percent: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionQuery {
    pub series: SeriesKey,
    pub as_of_ms: i64,
    pub known_ms: i64,
    pub window_days: u16,
    pub maximum_gap_days: u16,
    pub near_zero: D,
    pub thresholds: Thresholds,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Percentage,
    NearZeroBase,
    Unchanged,
    NegativeToPositive,
    PositiveToNegative,
    NegativeNarrowed,
    NegativeExpanded,
    NegativeToZero,
    ZeroToPositive,
    ZeroToNegative,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionLabel {
    StrongUp,
    MildUp,
    Stable,
    MildDown,
    StrongDown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnavailableReason {
    CurrentMissing,
    HistoryInsufficient,
    MissingValue,
    Stale,
    Conflict,
    UnavailableSource,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionComparison {
    pub algorithm: String,
    pub query: RevisionQuery,
    pub current: EstimateSnapshot,
    pub baseline: EstimateSnapshot,
    pub target_date: String,
    pub current_date: String,
    pub baseline_date: String,
    pub current_gap_days: u16,
    pub baseline_gap_days: u16,
    pub actual_interval_days: u16,
    pub absolute_change: D,
    pub percent_change: Option<D>,
    pub percent_scale: u32,
    pub change_kind: ChangeKind,
    pub label: Option<RevisionLabel>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "detail", rename_all = "snake_case")]
pub enum RevisionOutcome {
    Comparable(Box<RevisionComparison>),
    Unavailable(UnavailableReason),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentEstimate {
    pub snapshot: EstimateSnapshot,
    pub date: String,
    pub gap_days: u16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "detail", rename_all = "snake_case")]
pub enum CurrentOutcome {
    Available(Box<CurrentEstimate>),
    Unavailable(UnavailableReason),
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RevisionError {
    #[error("预期修正查询口径无效")]
    InvalidQuery,
    #[error("预期快照或来源字段无效")]
    InvalidSnapshot,
    #[error("同一快照记录号对应不同内容")]
    ConflictingRecord,
    #[error("预期修正十进制运算超限")]
    Arithmetic,
}

use crate::{identity::valid_id, market_sessions::iana_market_date_at};
use num_bigint::BigInt;
use rust_decimal::Decimal;
use std::{cmp::Ordering, collections::BTreeMap};
const MAX_MS: i64 = 253402300799999;
fn text(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value.trim() == value
        && !value.chars().any(char::is_control)
}
fn time(value: i64) -> bool {
    (0..=MAX_MS).contains(&value)
}
fn date_at(value: i64, zone: &str) -> Result<jiff::civil::Date, RevisionError> {
    iana_market_date_at(value, zone)
        .map_err(|_| RevisionError::InvalidQuery)?
        .0
        .parse()
        .map_err(|_| RevisionError::InvalidQuery)
}
fn days_before(date: jiff::civil::Date, days: u16) -> Result<jiff::civil::Date, RevisionError> {
    date.checked_sub(jiff::Span::new().days(i64::from(days)))
        .map_err(|_| RevisionError::InvalidQuery)
}
fn valid_series(s: &SeriesKey) -> bool {
    let fiscal = s.fiscal_end.parse::<jiff::civil::Date>();
    valid_id(&s.scope.owner)
        && valid_id(&s.scope.catalog)
        && valid_id(&s.scope.entity)
        && text(&s.fiscal_year, 64)
        && text(&s.fiscal_definition, 256)
        && fiscal.is_ok_and(|d| d.year() >= 1970 && d.to_string() == s.fiscal_end)
        && s.currency.len() == 3
        && s.currency.bytes().all(|b| b.is_ascii_uppercase())
        && text(&s.unit, 64)
        && text(&s.accounting_basis, 128)
        && text(&s.share_basis, 128)
        && text(&s.provider, 128)
        && text(&s.timezone, 128)
}
fn valid_query(q: &RevisionQuery) -> bool {
    let s = &q.series;
    valid_series(s)
        && time(q.as_of_ms)
        && time(q.known_ms)
        && q.known_ms >= q.as_of_ms
        && matches!(q.window_days, 7 | 30 | 90)
        && (s.metric != Metric::Fcf || q.window_days != 7)
        && q.maximum_gap_days <= 7
        && q.near_zero.decimal() >= Decimal::ZERO
        && text(&q.thresholds.version, 96)
        && q.thresholds.mild_percent.is_positive()
        && q.thresholds.significant_percent.decimal() > q.thresholds.mild_percent.decimal()
}
fn valid_point(p: &EstimateSnapshot) -> bool {
    valid_id(&p.id)
        && valid_id(&p.source_record)
        && p.document_sha256.len() == 64
        && p.document_sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && time(p.observed_ms)
        && time(p.recorded_ms)
        && p.recorded_ms >= p.observed_ms
        && p.published_ms.is_none_or(|v| time(v) && v <= p.recorded_ms)
        && (p.quality != Quality::Available || p.value.is_some())
}
pub fn validate_estimate_snapshot(point: &EstimateSnapshot) -> Result<(), RevisionError> {
    if !valid_series(&point.series) || !valid_point(point) {
        return Err(RevisionError::InvalidSnapshot);
    }
    date_at(point.observed_ms, &point.series.timezone)
        .map_err(|_| RevisionError::InvalidSnapshot)?;
    Ok(())
}

type Dated<'a> = (&'a EstimateSnapshot, jiff::civil::Date);
enum Selected<'a> {
    Missing,
    Conflict,
    Found(&'a EstimateSnapshot, jiff::civil::Date, u16),
}
fn nearest<'a>(
    points: &[Dated<'a>],
    end: jiff::civil::Date,
    gap: u16,
) -> Result<Selected<'a>, RevisionError> {
    let floor = days_before(end, gap)?;
    let Some((best, date)) = points
        .iter()
        .filter(|(_, date)| *date >= floor && *date <= end)
        .max_by_key(|(p, _)| (p.observed_ms, p.recorded_ms))
    else {
        return Ok(Selected::Missing);
    };
    if points.iter().any(|(p, _)| {
        p.id != best.id && p.observed_ms == best.observed_ms && p.recorded_ms == best.recorded_ms
    }) {
        return Ok(Selected::Conflict);
    }
    for distance in 0..=gap {
        if days_before(end, distance)? == *date {
            return Ok(Selected::Found(best, *date, distance));
        }
    }
    Err(RevisionError::InvalidSnapshot)
}
fn quality(p: &EstimateSnapshot) -> Option<UnavailableReason> {
    match p.quality {
        Quality::Available => None,
        Quality::Missing => Some(UnavailableReason::MissingValue),
        Quality::Stale => Some(UnavailableReason::Stale),
        Quality::Conflict => Some(UnavailableReason::Conflict),
        Quality::Unavailable => Some(UnavailableReason::UnavailableSource),
    }
}
fn abs(value: BigInt) -> BigInt {
    if value < BigInt::from(0) {
        -value
    } else {
        value
    }
}
fn pow10(scale: u32) -> BigInt {
    BigInt::from(10).pow(scale)
}
// Decimal coefficients keep the fraction exact, including a non-terminating quotient.
fn percent_fraction(delta: D, base: D) -> (BigInt, BigInt) {
    let a = delta.decimal();
    let b = base.decimal();
    (
        BigInt::from(a.mantissa()) * BigInt::from(100) * pow10(b.scale()),
        BigInt::from(b.mantissa()) * pow10(a.scale()),
    )
}
fn rounded_percent(n: &BigInt, d: &BigInt) -> Result<D, RevisionError> {
    let scaled = n * pow10(PERCENT_SCALE);
    let mut coefficient = &scaled / d;
    let remainder = &scaled % d;
    if abs(remainder) * BigInt::from(2) >= abs(d.clone()) {
        coefficient += if scaled < BigInt::from(0) {
            BigInt::from(-1)
        } else {
            BigInt::from(1)
        };
    }
    let mut scale = PERCENT_SCALE;
    while scale > 0 && &coefficient % BigInt::from(10) == BigInt::from(0) {
        coefficient /= BigInt::from(10);
        scale -= 1;
    }
    let integer = coefficient
        .to_string()
        .parse::<i128>()
        .map_err(|_| RevisionError::Arithmetic)?;
    Decimal::try_from_i128_with_scale(integer, scale)
        .map(D::from_decimal)
        .map_err(|_| RevisionError::Arithmetic)
}
fn ratio_cmp(n: &BigInt, d: &BigInt, threshold: D) -> Ordering {
    let v = threshold.decimal();
    (n * pow10(v.scale())).cmp(&(d * BigInt::from(v.mantissa())))
}
fn classify(n: &BigInt, d: &BigInt, rule: &Thresholds) -> RevisionLabel {
    if ratio_cmp(n, d, rule.significant_percent) == Ordering::Greater {
        RevisionLabel::StrongUp
    } else if ratio_cmp(n, d, rule.mild_percent) == Ordering::Greater {
        RevisionLabel::MildUp
    } else if ratio_cmp(n, d, D::from_decimal(-rule.mild_percent.decimal())) != Ordering::Less {
        RevisionLabel::Stable
    } else if ratio_cmp(n, d, D::from_decimal(-rule.significant_percent.decimal()))
        != Ordering::Less
    {
        RevisionLabel::MildDown
    } else {
        RevisionLabel::StrongDown
    }
}
fn absolute_kind(base: D, current: D, delta: D) -> ChangeKind {
    let b = base.decimal();
    let c = current.decimal();
    let z = Decimal::ZERO;
    if b < z && c > z {
        ChangeKind::NegativeToPositive
    } else if b > z && c < z {
        ChangeKind::PositiveToNegative
    } else if b < z && c == z {
        ChangeKind::NegativeToZero
    } else if b == z && c > z {
        ChangeKind::ZeroToPositive
    } else if b == z && c < z {
        ChangeKind::ZeroToNegative
    } else if delta.decimal() == z {
        ChangeKind::Unchanged
    } else if b < z && delta.decimal() > z {
        ChangeKind::NegativeNarrowed
    } else if b < z {
        ChangeKind::NegativeExpanded
    } else {
        ChangeKind::NearZeroBase
    }
}
fn dated_points<'a>(q: &RevisionQuery, snapshots: &'a [EstimateSnapshot]) -> Result<Vec<Dated<'a>>, RevisionError> {
    if !valid_query(q) { return Err(RevisionError::InvalidQuery); }
    let mut unique = BTreeMap::new();
    // Unknown future records cannot affect a past query, including its error state.
    for p in snapshots.iter().filter(|p| {
        p.series == q.series && p.observed_ms <= q.as_of_ms && p.recorded_ms <= q.known_ms
    }) {
        validate_estimate_snapshot(p)?;
        if let Some(previous) = unique.insert(p.id.as_str(), p) {
            if previous != p {
                return Err(RevisionError::ConflictingRecord);
            }
        }
    }
    let points = unique
        .values()
        .map(|p| Ok((*p, date_at(p.observed_ms, &q.series.timezone)?)))
        .collect::<Result<Vec<_>, RevisionError>>()?;
    Ok(points)
}
/// Selects the current observation even when no comparison baseline exists.
/// Uses the same PIT, source-calendar, conflict and quality rules as revisions.
pub fn read_current(q: &RevisionQuery, snapshots: &[EstimateSnapshot]) -> Result<CurrentOutcome, RevisionError> {
    let points = dated_points(q, snapshots)?;
    let today = date_at(q.as_of_ms, &q.series.timezone)?;
    match nearest(&points, today, q.maximum_gap_days)? {
        Selected::Missing => Ok(CurrentOutcome::Unavailable(UnavailableReason::CurrentMissing)),
        Selected::Conflict => Ok(CurrentOutcome::Unavailable(UnavailableReason::Conflict)),
        Selected::Found(point, date, gap_days) => {
            if let Some(reason) = quality(point) { return Ok(CurrentOutcome::Unavailable(reason)); }
            Ok(CurrentOutcome::Available(Box::new(CurrentEstimate { snapshot: point.clone(), date: date.to_string(), gap_days })))
        }
    }
}
pub fn read_revision(
    q: &RevisionQuery,
    snapshots: &[EstimateSnapshot],
) -> Result<RevisionOutcome, RevisionError> {
    if !valid_query(q) {
        return Err(RevisionError::InvalidQuery);
    }
    let today = date_at(q.as_of_ms, &q.series.timezone)?;
    let target = days_before(today, q.window_days)?;
    let points = dated_points(q, snapshots)?;
    let (current, current_date, current_gap) = match nearest(&points, today, q.maximum_gap_days)? {
        Selected::Missing => {
            return Ok(RevisionOutcome::Unavailable(
                UnavailableReason::CurrentMissing,
            ))
        }
        Selected::Conflict => return Ok(RevisionOutcome::Unavailable(UnavailableReason::Conflict)),
        Selected::Found(p, d, g) => (p, d, g),
    };
    if let Some(reason) = quality(current) {
        return Ok(RevisionOutcome::Unavailable(reason));
    }
    let (baseline, baseline_date, baseline_gap) =
        match nearest(&points, target, q.maximum_gap_days)? {
            Selected::Missing => {
                return Ok(RevisionOutcome::Unavailable(
                    UnavailableReason::HistoryInsufficient,
                ))
            }
            Selected::Conflict => {
                return Ok(RevisionOutcome::Unavailable(UnavailableReason::Conflict))
            }
            Selected::Found(p, d, g) => (p, d, g),
        };
    if let Some(reason) = quality(baseline) {
        return Ok(RevisionOutcome::Unavailable(reason));
    }
    let actual_interval_days = q.window_days + baseline_gap - current_gap;
    if current.observed_ms <= baseline.observed_ms || actual_interval_days == 0 {
        return Ok(RevisionOutcome::Unavailable(
            UnavailableReason::HistoryInsufficient,
        ));
    }
    let base = baseline.value.ok_or(RevisionError::InvalidSnapshot)?;
    let now = current.value.ok_or(RevisionError::InvalidSnapshot)?;
    let delta = now
        .checked_sub_exact(base)
        .map_err(|_| RevisionError::Arithmetic)?;
    let normal = base.decimal() > q.near_zero.decimal() && now.decimal() >= Decimal::ZERO;
    let (percent, kind, label) = if normal {
        let (n, d) = percent_fraction(delta, base);
        (
            Some(rounded_percent(&n, &d)?),
            ChangeKind::Percentage,
            if q.series.metric == Metric::Eps && q.window_days == 30 {
                Some(classify(&n, &d, &q.thresholds))
            } else {
                None
            },
        )
    } else {
        (None, absolute_kind(base, now, delta), None)
    };
    Ok(RevisionOutcome::Comparable(Box::new(RevisionComparison {
        algorithm: ALGORITHM.into(),
        query: q.clone(),
        current: current.clone(),
        baseline: baseline.clone(),
        target_date: target.to_string(),
        current_date: current_date.to_string(),
        baseline_date: baseline_date.to_string(),
        current_gap_days: current_gap,
        baseline_gap_days: baseline_gap,
        actual_interval_days,
        absolute_change: delta,
        percent_change: percent,
        percent_scale: PERCENT_SCALE,
        change_kind: kind,
        label,
    })))
}
