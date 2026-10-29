//! Explicit monthly/quarterly UTC-bound periods, independent of the host clock.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Monthly,
    Quarterly,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub frequency: Frequency,
    pub start_month: String,
    pub offset_minutes: i16,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Period {
    pub index: u32,
    pub label: String,
    pub calendar_start_ms: i64,
    pub from_ms: i64,
    pub to_ms: i64,
    pub due_ms: i64,
}
#[derive(Clone, Debug, Serialize)]
pub struct Page {
    pub total: u32,
    pub due: u32,
    pub start: u32,
    pub next: Option<u32>,
    pub periods: Vec<Period>,
}
pub const ALGORITHM: &str = "calendar-meeting-v1";
const MAX: i64 = 253402300799999;
fn basis(s: &Spec) -> Result<(i32, i32), String> {
    let b = s.start_month.as_bytes();
    if b.len() != 7
        || b[4] != b'-'
        || !b[..4].iter().chain(&b[5..]).all(u8::is_ascii_digit)
        || !(-840..=840).contains(&s.offset_minutes)
    {
        return Err("起始年月或固定时差无效".into());
    }
    let y: i32 = s.start_month[..4].parse().map_err(|_| "年份无效")?;
    let m: i32 = s.start_month[5..].parse().map_err(|_| "月份无效")?;
    if !(1970..=9999).contains(&y)
        || !(1..=12).contains(&m)
        || s.frequency == Frequency::Quarterly && !matches!(m, 1 | 4 | 7 | 10)
    {
        return Err("月度或日历季度起点无效".into());
    }
    Ok((
        y * 12 + m - 1,
        if s.frequency == Frequency::Monthly {
            1
        } else {
            3
        },
    ))
}
pub fn period(s: &Spec, index: u32) -> Result<Period, String> {
    use crate::market_sessions::days_from_civil;
    let (base, step) = basis(s)?;
    let month = i64::from(base) + i64::from(index) * i64::from(step);
    let next = month + i64::from(step);
    if next >= 120000 {
        return Err("会议期间超过支持日期".into());
    }
    let y = (month / 12) as i32;
    let m = (month % 12 + 1) as i32;
    let ny = (next / 12) as i32;
    let nm = (next % 12 + 1) as i32;
    let start = days_from_civil(y, m, 1) * 86400000 - i64::from(s.offset_minutes) * 60000;
    let due = days_from_civil(ny, nm, 1) * 86400000 - i64::from(s.offset_minutes) * 60000;
    if start < 1 || due > MAX || due <= start {
        return Err("会议金融查询边界无效".into());
    }
    Ok(Period {
        index,
        label: if s.frequency == Frequency::Monthly {
            format!("{y:04}-{m:02}")
        } else {
            format!("{y:04}-Q{}", (m - 1) / 3 + 1)
        },
        calendar_start_ms: start,
        from_ms: start - 1,
        to_ms: due - 1,
        due_ms: due,
    })
}
pub fn page(s: &Spec, now: i64, start: u32, limit: u32) -> Result<Page, String> {
    use crate::market_sessions::civil_from_days;
    if !(0..=MAX).contains(&now) || !(1..=48).contains(&limit) {
        return Err("会议读取时点或页大小无效".into());
    }
    period(s, 0)?;
    let (base, step) = basis(s)?;
    let (y, m, _) =
        civil_from_days((now + i64::from(s.offset_minutes) * 60000).div_euclid(86400000));
    let delta = (y * 12 + m - 1 - base).max(0);
    let max_count = ((119999 - base) / step) as u32;
    let total = ((delta / step + 1) as u32).min(max_count);
    let due = ((delta / step) as u32).min(max_count);
    if start > total {
        return Err("会议页超出全部期间".into());
    }
    let end = start.saturating_add(limit).min(total);
    let periods = (start..end)
        .map(|i| period(s, i))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Page {
        total,
        due,
        start,
        next: (end < total).then_some(end),
        periods,
    })
}
pub fn candidate_id(plan: &str, p: &Period) -> Result<String, String> {
    if !crate::identity::valid_id(plan) || p.from_ms < 0 || p.to_ms <= p.from_ms {
        return Err("会议候选身份无效".into());
    }
    Ok(
        super::bytes_hash(format!("{ALGORITHM}:{plan}:{}:{}", p.from_ms, p.to_ms).as_bytes())[..32]
            .into(),
    )
}
