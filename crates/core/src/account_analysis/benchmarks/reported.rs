//! PA source-label comparison, separate from certified returns and cash-flow shadows.
use super::{Comparison, History, Quote};
use crate::{broker_daily::{self, analysis::Series}, certified_math::RateInterval};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub source_sha256: String,
    pub source_origin_date: String,
    pub origin_ms: Option<i64>,
    pub software_certified: bool,
    pub basis: String,
    pub points: Vec<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_reference: Option<PriceReference>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PriceReference {
    pub from_ms: i64,
    pub to_ms: i64,
    pub rate: RateInterval,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_pp: Option<RateInterval>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Point {
    pub at_ms: i64,
    pub quote_ms: Option<i64>,
    pub origin_quote_ms: Option<i64>,
    pub fx_quote_ms: Option<i64>,
    pub origin_fx_quote_ms: Option<i64>,
    pub rate: Option<RateInterval>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_reference_rate: Option<RateInterval>,
    pub lead_pp: Option<RateInterval>,
    pub period_from_ms: Option<i64>,
    pub period_rate: Option<RateInterval>,
    pub period_issue: Option<String>,
    pub issue: Option<String>,
}
fn stamp(date: &str) -> Result<i64, String> {
    Ok(date.parse::<jiff::civil::Date>().map_err(|_| "原报日期无效")?
        .to_zoned(jiff::tz::TimeZone::UTC).map_err(|_| "原报日期无效")?.timestamp().as_millisecond())
}
fn exact(h: &History, at: i64) -> Result<&Quote, String> {
    h.quotes.binary_search_by_key(&at, |q| q.day_ms).ok()
        .map(|i| &h.quotes[i]).ok_or_else(|| if h.id == "fx_usdcny" {"缺少同日真实汇率"} else {"缺少同日真实指数收盘价"}.into())
}
fn ratio(h: &History, fx: Option<&History>, currency: &str, from: i64, to: i64) -> Result<RateInterval, String> {
    let value = |at| -> Result<super::Units, String> {
        let price = super::Units::decimal(exact(h, at)?.close);
        if h.currency == currency { return Ok(price); }
        let fx = fx.ok_or("缺少同日真实汇率")?;
        let fx = super::Units::decimal(exact(fx, at)?.close);
        match (h.currency.as_str(), currency) {
            ("CNY", "USD") => Ok(price.div(&fx)?),
            ("USD", "CNY") => Ok(price.mul(&fx)?),
            _ => Err("该币种尚无可核对汇率".into()),
        }
    };
    value(to)?.div(&value(from)?)?.add(&super::Units::decimal("-1".parse().unwrap()))?.interval()
}
fn account_close_return(source:&broker_daily::Report, dates:&[i64], from:i64, to:i64) -> Option<RateInterval> {
    let wealth = |at| {
        let point = source.points.get(dates.binary_search(&at).ok()?)?;
        super::Rat::decimal(point.cumulative_percent?).add(&super::Rat::int(100)).ok()
    };
    let opening = wealth(from)?;
    if opening.n<=0 {return None}
    wealth(to)?.div(&opening).and_then(|v|v.sub(&super::Rat::int(1))).and_then(|v|v.interval()).ok()
}
pub fn compare(source: &broker_daily::Report, selected: &Series, h: &History, fx: Option<&History>) -> Result<Comparison, String> {
    // Reuse the owning history validator, without using its carry-forward policy.
    super::compare_with_fx(&source.account, &source.currency, &[], h, fx)?;
    if source.version != broker_daily::VERSION || source.measure != "TWR" || source.authenticity_verified
        || source.sha256 != selected.twr_sha256 || source.points.is_empty()
        || selected.origin_date != source.points[0].date || selected.points.len() > 1200
        || source.points.windows(2).any(|p| p[0].date >= p[1].date)
        || selected.points.windows(2).any(|p| p[0].at_ms >= p[1].at_ms) {
        return Err("原报比较来源或日期不一致".into());
    }
    let dates = source.points.iter().map(|p| stamp(&p.date)).collect::<Result<Vec<_>, _>>()?;
    // Validate the selected source values too, not just their copied physical rows.
    if let (Some(first),Some(last))=(selected.points.first(),selected.points.last()) {
        let from=source.points.iter().find(|p|stamp(&p.date).ok()==Some(first.at_ms)).ok_or("原报比较日期不属于所选来源")?;
        let to=source.points.iter().find(|p|stamp(&p.date).ok()==Some(last.at_ms)).ok_or("原报比较日期不属于所选来源")?;
        let expected=broker_daily::analysis::project(source,None,Some(&from.date),Some(&to.date))?.performance.reported_daily.unwrap();
        if expected.points.len()!=selected.points.len() || expected.points.iter().zip(&selected.points).any(|(a,b)|a.at_ms!=b.at_ms||a.twr!=b.twr||a.daily_twr!=b.daily_twr) {
            return Err("原报比较所选值或连续来源范围不一致".into());
        }
    }
    let first = selected.points.first().map(|p| dates.binary_search(&p.at_ms).map_err(|_| "原报比较日期不属于所选来源".to_owned())).transpose()?;
    let origin = first.and_then(|i| i.checked_sub(1)).map(|i| dates[i]);
    // A price-only series needs an observed closing price and, when applicable, same-day FX.
    let reference_from = selected.points.iter().find_map(|p|
        ratio(h, fx, &source.currency, p.at_ms, p.at_ms).ok().map(|_| p.at_ms));
    let mut points = Vec::new();
    for own in &selected.points {
        let i = dates.binary_search(&own.at_ms).map_err(|_| "原报比较日期不属于所选来源")?;
        if source.points[i] != own.twr_original { return Err("原报比较日期或原值不一致".into()); }
        let period_from_ms = i.checked_sub(1).map(|i| dates[i]);
        let value = origin.ok_or("原报首日收益包含当日收益，缺少首日前源端点，不能以首日收盘替代")
            .map_err(str::to_owned).and_then(|from| ratio(h, fx, &source.currency, from, own.at_ms));
        let (rate, mut issue) = match value { Ok(v) => (Some(v), None), Err(e) => (None, Some(e)) };
        let lead_pp = own.twr.as_ref().zip(rate.as_ref()).map(|(a,b)| super::lead(a,b)).transpose()?;
        if rate.is_some() && own.twr.is_none() { issue = Some("缺少同区间原报TWR，指数仅作价格参考".into()); }
        let period = period_from_ms.ok_or("缺少前一原报日期端点").map_err(str::to_owned)
            .and_then(|from| ratio(h, fx, &source.currency, from, own.at_ms));
        let (period_rate, period_issue) = match period { Ok(v) => (Some(v), None), Err(e) => (None, Some(e)) };
        let cross = h.currency != source.currency;
        let price_reference_rate = reference_from
            .and_then(|from| ratio(h, fx, &source.currency, from, own.at_ms).ok());
        points.push(Point { at_ms: own.at_ms, quote_ms: exact(h,own.at_ms).ok().map(|q|q.day_ms),
            origin_quote_ms: origin.and_then(|at| exact(h,at).ok()).map(|q|q.day_ms),
            fx_quote_ms: cross.then(|| fx.and_then(|f|exact(f,own.at_ms).ok()).map(|q|q.day_ms)).flatten(),
            origin_fx_quote_ms: cross.then(|| origin.and_then(|at|fx.and_then(|f|exact(f,at).ok())).map(|q|q.day_ms)).flatten(),
            rate, price_reference_rate, lead_pp, period_from_ms, period_rate, period_issue, issue });
    }
    let issue = if points.is_empty() { Some("所选日期没有原报收益记录".into()) }
        else if points.iter().all(|p|p.rate.is_none()) { points.iter().find_map(|p|p.issue.clone()) }
        else { None };
    // The original account lead keeps its original base. The separate price
    // reference can compare the two actual close-to-close endpoint returns.
    let price_reference = reference_from.and_then(|from_ms| points.iter().rev()
        .filter(|point| point.at_ms > from_ms)
        .find_map(|point| point.price_reference_rate.clone()
            .map(|rate| {
                let lead_pp=account_close_return(source,&dates,from_ms,point.at_ms)
                    .and_then(|account|super::lead(&account,&rate).ok());
                PriceReference { from_ms, to_ms: point.at_ms, rate, lead_pp }
            })));
    Ok(Comparison { reported_daily: Some(Report { source_sha256: source.sha256.clone(), source_origin_date: selected.origin_date.clone(), origin_ms: origin,
        software_certified: false, basis: "按原报日期标签比较；子区间沿原前一源端点，指数及汇率均须有同日收盘记录。不是跨市场同一时刻收益，不用于软件认证风险、资金加权或本金比较。".into(), points, price_reference }),
        principal_points: vec![], id: h.id.clone(), currency: source.currency.clone(), timezone: h.timezone.clone(),
        source: if h.currency != source.currency { format!("{} · {}换算{} · {}", h.source,h.currency,source.currency,fx.map(|f|f.source.as_str()).unwrap_or("汇率来源缺失")) } else { h.source.clone() },
        price_return: true, points: vec![], daily_points: vec![], issue })
}
