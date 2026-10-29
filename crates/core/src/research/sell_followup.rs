//! Natural-month sell review candidates; no host clock, timezone, or notification side effects.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Due {
    pub months: u8,
    pub local_date: String,
    pub due_ms: i64,
}
pub const ALGORITHM: &str = "sell-natural-month-v1";
pub fn schedule(trade_ms: i64, offset: i16) -> Result<Vec<Due>, String> {
    use crate::market_sessions::{civil_from_days, days_from_civil};
    if !(0..=253402300799999).contains(&trade_ms) || !(-840..=840).contains(&offset) {
        return Err("成交时点或固定时差无效".into());
    }
    let (y, m, d) = civil_from_days((trade_ms + i64::from(offset) * 60000).div_euclid(86400000));
    if !(1970..=9999).contains(&y) {
        return Err("锚点本地日期超出范围".into());
    }
    [1u8, 3, 6, 12]
        .into_iter()
        .map(|months| {
            let total = y * 12 + m - 1 + i32::from(months);
            let year = total.div_euclid(12);
            let month = total.rem_euclid(12) + 1;
            if year > 9999 {
                return Err("跟踪目标超过9999年".into());
            }
            let next = if month == 12 {
                days_from_civil(year + 1, 1, 1)
            } else {
                days_from_civil(year, month + 1, 1)
            };
            let last = (next - days_from_civil(year, month, 1)) as i32;
            let day = d.min(last);
            let due_ms = days_from_civil(year, month, day) * 86400000 - i64::from(offset) * 60000;
            if !(0..=253402300799999).contains(&due_ms) {
                return Err("目标UTC时点超出范围".into());
            }
            Ok(Due {
                months,
                local_date: format!("{year:04}-{month:02}-{day:02}"),
                due_ms,
            })
        })
        .collect()
}
pub fn candidate_id(plan: &str, months: u8) -> Result<String, String> {
    if !crate::identity::valid_id(plan) || ![1, 3, 6, 12].contains(&months) {
        return Err("跟踪计划或月份无效".into());
    }
    Ok(super::bytes_hash(format!("{ALGORITHM}:{plan}:{months}").as_bytes())[..32].into())
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    ThesisInvalidated,
    Overvaluation,
    PositionControl,
    CashNeed,
    AlternativeOpportunity,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Extent {
    All,
    Partial,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanBody {
    pub reason: Reason,
    pub extent: Extent,
    pub rationale: String,
    pub known_information: String,
    pub after_sale_plan: String,
    pub offset_minutes: i16,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportBody {
    pub reason_assessment: String,
    pub information_vs_outcome: String,
    pub short_term_volatility: String,
    pub rule_review: String,
    pub absolute_performance_gap: String,
    pub benchmark_performance_gap: String,
    pub data_gaps: String,
    pub revision_reason: String,
}
fn text(v: &str) -> Result<(), String> {
    if v.trim().is_empty() || v.len() > 12000 || v.contains('\0') {
        Err("跟踪正文必填且最多12000字节".into())
    } else {
        Ok(())
    }
}
pub fn validate_plan(b: &PlanBody) -> Result<(), String> {
    for t in [&b.rationale, &b.known_information, &b.after_sale_plan] {
        text(t)?
    }
    if !(-840..=840).contains(&b.offset_minutes) {
        return Err("固定时差无效".into());
    }
    Ok(())
}
pub fn validate_report(b: &ReportBody, due: i64, now: i64) -> Result<(), String> {
    if due < 0 || now < due || now > 253402300799999 {
        return Err("尚未到期，不能确认到期复盘".into());
    }
    for t in [
        &b.reason_assessment,
        &b.information_vs_outcome,
        &b.short_term_volatility,
        &b.rule_review,
        &b.absolute_performance_gap,
        &b.benchmark_performance_gap,
        &b.data_gaps,
        &b.revision_reason,
    ] {
        text(t)?
    }
    Ok(())
}
