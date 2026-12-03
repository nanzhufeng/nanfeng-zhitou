//! Point-in-time PE attribution. Values remain decimal strings at every boundary.
use crate::decimal::DecimalValue as D;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub id: String,
    pub observed_ms: i64,
    pub published_ms: i64,
    pub recorded_ms: i64,
    pub price: D,
    pub eps: D,
    pub currency: String,
    pub basis: String,
    pub fiscal_target: String,
    pub adjustment: String,
    pub provider: String,
    pub methodology: String,
    pub source: String,
    pub source_hash: String,
    pub correction_of: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub baseline: String,
    pub current: String,
    pub known_ms: i64,
    pub near_zero: D,
}
#[derive(Clone, Debug, Serialize)]
pub struct ResultView {
    pub status: String,
    pub reason: String,
    pub baseline: Option<Snapshot>,
    pub current: Option<Snapshot>,
    pub pe0: Option<D>,
    pub pe1: Option<D>,
    pub price_effect: Option<D>,
    pub earnings_effect: Option<D>,
    pub total_change: Option<D>,
    pub change_percent: Option<D>,
    pub price_share_percent: Option<D>,
    pub earnings_label: String,
    pub alerts_allowed: bool,
}
pub fn validate(s: &Snapshot) -> Result<(), String> {
    let text = |v: &str| !v.trim().is_empty() && v.len() <= 512 && !v.chars().any(char::is_control);
    if !crate::identity::valid_id(&s.id)
        || s.observed_ms <= 0
        || s.published_ms <= 0
        || s.recorded_ms < s.observed_ms
        || s.recorded_ms < s.published_ms
        || s.recorded_ms > 253402300799999
        || !["ttm", "fixed_fy", "ntm", "index_implied"].contains(&s.basis.as_str())
        || (s.basis == "fixed_fy" && !text(&s.fiscal_target))
        || s.currency.len() != 3
        || !s.currency.bytes().all(|c| c.is_ascii_uppercase())
        || [&s.adjustment, &s.provider, &s.methodology, &s.source]
            .iter()
            .any(|s| !text(s))
        || s.source_hash.len() != 64
        || !s
            .source_hash
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        || s.correction_of
            .as_ref()
            .is_some_and(|id| !crate::identity::valid_id(id) || id == &s.id)
    {
        return Err("快照身份、时间或来源口径无效".into());
    }
    Ok(())
}
pub fn calculate(points: &[Snapshot], q: &Query) -> Result<ResultView, String> {
    if q.known_ms <= 0 || q.near_zero.decimal() < Decimal::ZERO || points.len() > 4096 {
        return Err("归因查询无效".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for point in points {
        validate(point)?;
        if !ids.insert(&point.id) {
            return Err("快照编号重复".into());
        }
    }
    let find = |id: &str| {
        points
            .iter()
            .find(|s| s.id == id && s.recorded_ms <= q.known_ms && s.published_ms <= q.known_ms)
            .cloned()
    };
    let mut out = ResultView {
        status: "unavailable".into(),
        reason: "历史快照不足或知识时点尚不可见".into(),
        baseline: find(&q.baseline),
        current: find(&q.current),
        pe0: None,
        pe1: None,
        price_effect: None,
        earnings_effect: None,
        total_change: None,
        change_percent: None,
        price_share_percent: None,
        earnings_label: String::new(),
        alerts_allowed: false,
    };
    let (Some(a), Some(b)) = (&out.baseline, &out.current) else {
        return Ok(out);
    };
    if a.observed_ms >= b.observed_ms {
        out.reason = "结束观察日须晚于开始观察日".into();
        return Ok(out);
    }
    if a.currency != b.currency
        || a.basis != b.basis
        || (a.basis == "fixed_fy" && a.fiscal_target != b.fiscal_target)
        || a.adjustment != b.adjustment
        || a.provider != b.provider
        || a.methodology != b.methodology
    {
        out.status = "incomparable".into();
        out.reason = "币种、盈利期间、供应商或复权口径发生变化".into();
        return Ok(out);
    }
    let (p0, p1, e0, e1) = (
        a.price.decimal(),
        b.price.decimal(),
        a.eps.decimal(),
        b.eps.decimal(),
    );
    if p0 <= Decimal::ZERO
        || p1 <= Decimal::ZERO
        || e0 <= q.near_zero.decimal()
        || e1 <= q.near_zero.decimal()
    {
        out.status = "incomparable".into();
        out.reason = "价格须为正，EPS 须高于近零阈值".into();
        return Ok(out);
    }
    let arithmetic = || -> Option<(Decimal, Decimal, Decimal, Decimal, Decimal, Decimal)> {
        let x = p0.checked_div(e0)?;
        let y = p1.checked_div(e1)?;
        let cross0 = p1.checked_div(e0)?;
        let cross1 = p0.checked_div(e1)?;
        let price = cross0
            .checked_sub(x)?
            .checked_add(y.checked_sub(cross1)?)?
            .checked_div(Decimal::from(2))?;
        let earnings = cross1
            .checked_sub(x)?
            .checked_add(y.checked_sub(cross0)?)?
            .checked_div(Decimal::from(2))?;
        Some((
            x,
            y,
            price,
            earnings,
            y.checked_sub(x)?,
            y.checked_div(x)?
                .checked_sub(Decimal::ONE)?
                .checked_mul(Decimal::from(100))?,
        ))
    };
    let (x, y, price, earnings, total, percent) = arithmetic().ok_or("归因十进制运算超限")?;
    let residual = price
        .checked_add(earnings)
        .and_then(|v| v.checked_sub(total))
        .ok_or("归因十进制运算超限")?;
    if residual.abs() > Decimal::new(1, 18) {
        return Err("归因加总精度不足".into());
    }
    let d = |v| Some(D::from_decimal(v));
    out.pe0 = d(x);
    out.pe1 = d(y);
    out.price_effect = d(price);
    out.earnings_effect = d(earnings);
    out.total_change = d(total);
    out.change_percent = d(percent);
    if !total.is_zero()
        && !price.is_zero()
        && !earnings.is_zero()
        && price.is_sign_negative() == earnings.is_sign_negative()
    {
        out.price_share_percent = price
            .checked_div(total)
            .and_then(|v| v.checked_mul(Decimal::from(100)))
            .map(D::from_decimal);
    }
    out.earnings_label = match a.basis.as_str() {
        "ttm" => "过去12个月实际盈利基数变化",
        "fixed_fy" => "同一目标财年盈利预测变化",
        "ntm" => "隐含盈利基数变动，含自然滚动",
        _ => "指数隐含盈利基数变动，结构影响未拆解",
    }
    .into();
    out.status = "provisional".into();
    out.reason = "基于所选来源快照的数学归因".into();
    let price_percent = p1
        .checked_div(p0)
        .and_then(|v| v.checked_sub(Decimal::ONE))
        .and_then(|v| v.checked_mul(Decimal::from(100)))
        .ok_or("归因十进制运算超限")?;
    if b.observed_ms - a.observed_ms <= 4 * 86400000
        && percent.abs() > Decimal::from(8)
        && price_percent.abs() < Decimal::from(2)
    {
        out.status = "review".into();
        out.reason = "PE 短期突变且价格变化较小，需核对盈利事件与来源修订".into();
    }
    Ok(out)
}
