//! Extend the amount and NAV timeline with independently reconciled Flex days.
use super::{amounts, Report};
use crate::account_analysis::{
    calendar::{self, Calendar, Cell},
    performance::{Performance, Point},
};
use crate::decimal::DecimalValue;
use jiff::{civil::Date, tz::TimeZone};
use std::collections::BTreeMap;

pub struct Source {
    amounts: amounts::Amounts,
    previous_dates: BTreeMap<String, i64>,
    covered_dates: Vec<String>,
}

fn stamp(date: &str) -> Result<i64, String> {
    date.parse::<Date>()
        .ok()
        .and_then(|date| date.to_zoned(TimeZone::UTC).ok())
        .map(|date| date.timestamp().as_millisecond())
        .ok_or_else(|| "日报日期无效".into())
}

pub fn read(
    report: &Report,
    currency: &str,
    after: &str,
    from: Option<&str>,
    to: Option<&str>,
) -> Result<Source, String> {
    let days: Vec<_> = report
        .days
        .iter()
        .filter(|day| {
            let date = day.date.as_str();
            date > after && from.is_none_or(|from| date >= from) && to.is_none_or(|to| date <= to)
        })
        .collect();
    let dates: Vec<_> = days.iter().map(|day| day.date.clone()).collect();
    let mut amounts = amounts::calculate(report, currency, &dates)?;
    let mut previous_dates = BTreeMap::new();
    for day in days {
        let current = day.date.replace('-', "");
        if let Some(previous) = day
            .rows
            .iter()
            .filter(|row| {
                row.section == "EquitySummaryInBase"
                    && row.kind == "EquitySummaryByReportDateInBase"
                    && row
                        .attributes
                        .get("currency")
                        .is_some_and(|code| code == currency)
            })
            .filter_map(|row| row.attributes.get("reportDate"))
            .find(|date| **date != current)
        {
            if let Ok(date) = super::day(previous).and_then(|date| stamp(&date)) {
                previous_dates.insert(day.date.clone(), date);
            }
        }
    }
    amounts
        .days
        .retain(|day| day.profit.is_some() && previous_dates.contains_key(&day.date));
    Ok(Source {
        amounts,
        previous_dates,
        covered_dates: dates,
    })
}

fn next_total(
    previous: &Point,
    prior_at: i64,
    opening: Option<DecimalValue>,
    accumulated: Option<DecimalValue>,
    profit: DecimalValue,
) -> Option<DecimalValue> {
    if previous.at_ms != prior_at || previous.net_assets != opening {
        return None;
    }
    accumulated?.checked_add_exact(profit).ok()
}

pub fn append(
    sources: Vec<Source>,
    performance: &mut Performance,
    calendar: &mut Calendar,
) -> Result<(), String> {
    let mut date_counts = BTreeMap::new();
    for source in &sources {
        for date in &source.covered_dates {
            *date_counts.entry(date.clone()).or_insert(0usize) += 1;
        }
    }
    let series = performance
        .reported_daily
        .as_mut()
        .ok_or("金额须附属于已选PA日源")?;
    let mut days = BTreeMap::new();
    for mut source in sources {
        // Competing originals require an explicit selection.
        source
            .amounts
            .days
            .retain(|day| date_counts[&day.date] == 1);
        if source.amounts.days.is_empty() {
            continue;
        }
        for day in &source.amounts.days {
            if let Some(profit) = day.profit {
                days.insert(
                    stamp(&day.date)?,
                    (
                        format!("{}:{}", source.amounts.sha256, day.date),
                        profit,
                        day.opening,
                        day.closing,
                        source.previous_dates[&day.date],
                    ),
                );
            }
        }
        series.recent_flex_amounts.push(source.amounts);
    }
    let pa_bridge = performance.points.last().is_some_and(|point| {
        series
            .flex_amounts
            .as_ref()
            .and_then(|amounts| amounts.days.last())
            .is_some_and(|day| {
                stamp(&day.date).ok() == Some(point.at_ms) && day.closing == point.net_assets
            })
    });
    let mut can_bridge = pa_bridge;
    for (at, (source, profit, opening, closing, prior_at)) in days {
        let previous = performance.points.last();
        let total = match previous {
            Some(previous) if can_bridge => {
                next_total(previous, prior_at, opening, previous.profit, profit)
            }
            Some(_) => None,
            None => Some(profit),
        };
        let stage_start = performance.from_ms.unwrap_or(at);
        for (kind, cells) in [
            (Some(0), &mut calendar.days),
            (Some(1), &mut calendar.weeks),
            (Some(2), &mut calendar.months),
            (Some(3), &mut calendar.years),
            (None, &mut calendar.stage),
        ] {
            let (key, start, end) = match kind {
                Some(kind) => calendar::boundary(at, kind)?,
                None => ("阶段".into(), stage_start, at),
            };
            if let Some(cell) = cells.last_mut().filter(|cell| cell.key == key) {
                cell.profit = previous
                    .filter(|point| can_bridge && point.at_ms == cell.to_ms)
                    .and_then(|point| next_total(point, prior_at, opening, cell.profit, profit));
                cell.source_profit_display = None;
                cell.to_ms = at;
                cell.bucket_to_ms = end;
                cell.partial = cell.from_ms != start || at != end || cell.profit.is_none();
                cell.source_dates.push(at);
                // PA rate evidence remains on its original dates.
                cell.twr = None;
                cell.mwr = None;
                cell.principal = None;
            } else {
                cells.push(Cell {
                    fx_split: None,
                    key,
                    bucket_from_ms: start,
                    bucket_to_ms: end,
                    from_ms: at,
                    to_ms: at,
                    profit: Some(profit),
                    source_profit_display: None,
                    twr: None,
                    mwr: None,
                    principal: None,
                    source_dates: vec![at],
                    partial: at != start || at != end,
                    issues: vec![],
                    contributions: vec![],
                });
            }
        }
        can_bridge = true;
        performance.from_ms = Some(stage_start);
        performance.points.push(Point {
            at_ms: at,
            source,
            net_assets: closing,
            profit: total,
            source_profit_display: None,
            twr: crate::strict_returns::StrictTwrStatus::NotAvailable {
                reason: "该日报未提供所选PA收益率".into(),
            },
            mwr_annualized: crate::strict_xirr::solve(&[]),
            mwr_period: None,
            mwr_period_issue: None,
            principal_return: None,
            external_flows: vec![],
            issues: vec![],
        });
    }
    Ok(())
}
