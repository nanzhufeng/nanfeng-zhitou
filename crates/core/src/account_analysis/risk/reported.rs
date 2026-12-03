//! Statistics of explicitly reported daily TWR values, separate from certified returns.
use super::{I, mean, variance};
use crate::{broker_daily::analysis::Series, certified_math::{RateInterval, Rat}};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportedDaily {
    pub source_sha256: String,
    pub origin_date: String,
    pub source_dates: Vec<i64>,
    pub samples: usize,
    pub annualized: bool,
    pub mean_return: Option<RateInterval>,
    pub volatility: Option<RateInterval>,
    pub issues: Vec<String>,
}
/// No interval reconstruction, annualization, source concatenation, or certification.
/// Gaps in source dates are left as gaps; this describes the reported values only.
pub fn reported_daily(series: &Series) -> ReportedDaily {
    let mut out = ReportedDaily {
        source_sha256: series.twr_sha256.clone(), origin_date: series.origin_date.clone(),
        source_dates: series.points.iter().map(|p| p.at_ms).collect(),
        samples: series.points.len(), annualized: false,
        mean_return: None, volatility: None, issues: vec![],
    };
    let values = (|| -> Result<Vec<I>, &'static str> {
        if !(20..=1200).contains(&series.points.len()) {
            return Err("至少需要20个原报每日TWR，且本次不超过1200个");
        }
        if series.twr_sha256.len()!=64 || !series.twr_sha256.bytes().all(|b|b.is_ascii_hexdigit()) {
            return Err("券商日源指纹缺失或无效");
        }
        if series.points.windows(2).any(|w|w[0].at_ms>=w[1].at_ms) {
            return Err("券商日源日期重复或顺序无效");
        }
        series.points.iter().map(|p| {
            let date = p.twr_original.date.parse::<jiff::civil::Date>().map_err(|_|"券商日源日期无效")?;
            let at = date.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"券商日源日期无效")?.timestamp().as_millisecond();
            if at!=p.at_ms || p.twr_original.daily_percent.is_none() || p.twr_original.daily_line==0 {
                return Err("原报每日TWR或对应日期不完整，未补零或跳过");
            }
            let value=I::rate(p.daily_twr.as_ref().ok_or("原报每日TWR缺失，未补零或跳过")?)?;
            let original=Rat::decimal(p.twr_original.daily_percent.unwrap()).div(&Rat::int(100))?;
            if value.lo.cmp(&original).is_gt() || value.hi.cmp(&original).is_lt() {
                return Err("每日收益与原报日值不一致");
            }
            Ok(value)
        }).collect()
    })();
    match values.and_then(|v| Ok((mean(&v)?.interval()?, variance(&v)?.sqrt()?.interval()?))) {
        Ok((m, v)) => { out.mean_return=Some(m); out.volatility=Some(v); }
        Err(e) => out.issues.push(e.into()),
    }
    out
}
