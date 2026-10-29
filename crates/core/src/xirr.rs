//! Bounded approximate XIRR. The only floating-point boundary is this solver;
//! cash amounts and stored calculation inputs remain exact Decimal strings.
//! Policy, limitations and independent golden answers are fixed in ADR-021.
use crate::decimal::{DecimalOverflow, DecimalValue};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const XIRR_VERSION: &str = "xirr-act365-log-v1";
const LOW_RATE: f64 = -0.9999;
const HIGH_RATE: f64 = 100.0;
const RATE_ERROR: f64 = 1e-8;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatedCashFlow {
    #[serde(with = "crate::integer_text")]
    pub day: i64,
    pub amount: DecimalValue,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum XirrStatus {
    Unique { rate: DecimalValue },
    MultipleRoots { rates: Vec<DecimalValue> },
    NoRootInRange,
    Undefined,
    NumericallyUncertain,
    LimitsExceeded,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XirrResult {
    pub algorithm: String,
    pub status: XirrStatus,
    pub day_basis: String,
    pub minimum_rate: DecimalValue,
    pub maximum_rate: DecimalValue,
    pub absolute_rate_error_budget: DecimalValue,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum XirrError {
    #[error("现金流日期无效")]
    InvalidDate,
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
}
fn result(status: XirrStatus) -> XirrResult {
    XirrResult {
        algorithm: XIRR_VERSION.into(),
        status,
        day_basis: "utc_act_365_fixed".into(),
        minimum_rate: "-0.9999".parse().expect("policy"),
        maximum_rate: "100".parse().expect("policy"),
        absolute_rate_error_budget: "0.00000001".parse().expect("policy"),
    }
}
pub fn solve_xirr(flows: &[DatedCashFlow]) -> Result<XirrResult, XirrError> {
    if flows.len() > 512 {
        return Ok(result(XirrStatus::LimitsExceeded));
    }
    let mut grouped: BTreeMap<i64, Vec<DecimalValue>> = BTreeMap::new();
    for flow in flows {
        if !(0..=2_932_896).contains(&flow.day) {
            return Err(XirrError::InvalidDate);
        }
        grouped.entry(flow.day).or_default().push(flow.amount);
    }
    let mut daily: BTreeMap<_, _> = grouped
        .into_iter()
        .map(|(day, values)| DecimalValue::checked_sum_exact(&values).map(|sum| (day, sum)))
        .collect::<Result<_, _>>()?;
    daily.retain(|_, v| !v.decimal().is_zero());
    if daily.is_empty() {
        return Ok(result(XirrStatus::Undefined));
    }
    let first = *daily.first_key_value().expect("nonempty").0;
    let last = *daily.last_key_value().expect("nonempty").0;
    if daily.len() > 32 || last - first > 36_500 {
        return Ok(result(XirrStatus::LimitsExceeded));
    }
    let terms: Vec<_> = daily
        .iter()
        .map(|(day, value)| Term {
            t: (day - first) as f64 / 365.0,
            c: value.decimal().to_f64().expect("bounded Decimal"),
        })
        .collect();
    let terms = normalize(terms);
    let mut budget = Budget { remaining: 100_000 };
    let roots = isolate(&terms, LOW_RATE.ln_1p(), HIGH_RATE.ln_1p(), &mut budget);
    let status = match roots {
        Err(Failure::Budget) => XirrStatus::LimitsExceeded,
        Err(Failure::Uncertain) => XirrStatus::NumericallyUncertain,
        Ok(roots) => {
            let mut rates = Vec::new();
            for y in roots {
                let value = match evaluate(&terms, y, &mut budget) {
                    Ok(value) => value,
                    Err(Failure::Budget) => return Ok(result(XirrStatus::LimitsExceeded)),
                    Err(Failure::Uncertain) => return Ok(result(XirrStatus::NumericallyUncertain)),
                };
                let condition = value.slope.abs() / value.absolute;
                let residual = value.sum.abs() / value.absolute;
                // Condition-aware engineering error budget, not a formal interval
                // certificate. Flat/near-multiple roots never become Unique.
                let error = (residual + 128.0 * f64::EPSILON * terms.len() as f64) / condition
                    * y.exp()
                    + 1e-13 * y.exp();
                if condition < 1e-9 || residual > 1e-10 || !error.is_finite() || error > RATE_ERROR
                {
                    return Ok(result(XirrStatus::NumericallyUncertain));
                }
                let rate = y.exp_m1();
                if !(LOW_RATE..=HIGH_RATE).contains(&rate) {
                    return Ok(result(XirrStatus::NumericallyUncertain));
                }
                let quantized = format!("{rate:.12}")
                    .parse::<DecimalValue>()
                    .expect("bounded rate");
                if rates.last().is_some_and(|previous: &DecimalValue| {
                    (rate - previous.decimal().to_f64().expect("rate")).abs() <= 2.0 * RATE_ERROR
                }) {
                    return Ok(result(XirrStatus::NumericallyUncertain));
                }
                rates.push(quantized);
            }
            match rates.len() {
                0 => XirrStatus::NoRootInRange,
                1 => XirrStatus::Unique { rate: rates[0] },
                _ => XirrStatus::MultipleRoots { rates },
            }
        }
    };
    Ok(result(status))
}
#[derive(Clone, Copy)]
struct Term {
    t: f64,
    c: f64,
}
fn normalize(mut terms: Vec<Term>) -> Vec<Term> {
    let first = terms.first().map_or(0.0, |p| p.t);
    let maximum = terms.iter().map(|p| p.c.abs()).fold(0.0, f64::max);
    for term in &mut terms {
        term.t -= first;
        term.c /= maximum;
    }
    terms
}
struct Budget {
    remaining: usize,
}
enum Failure {
    Uncertain,
    Budget,
}
struct Evaluation {
    sum: f64,
    absolute: f64,
    slope: f64,
}
fn evaluate(terms: &[Term], y: f64, budget: &mut Budget) -> Result<Evaluation, Failure> {
    budget.remaining = budget.remaining.checked_sub(1).ok_or(Failure::Budget)?;
    let offset = terms
        .iter()
        .map(|p| -p.t * y)
        .fold(f64::NEG_INFINITY, f64::max);
    let mut sum = 0.0;
    let mut correction = 0.0;
    let mut absolute = 0.0;
    let mut slope = 0.0;
    for p in terms {
        let value = p.c * (-p.t * y - offset).exp();
        let adjusted = value - correction;
        let next = sum + adjusted;
        correction = (next - sum) - adjusted;
        sum = next;
        absolute += value.abs();
        slope -= p.t * value;
    }
    if !sum.is_finite() || !absolute.is_finite() || absolute <= 0.0 || !slope.is_finite() {
        return Err(Failure::Uncertain);
    }
    Ok(Evaluation {
        sum,
        absolute,
        slope,
    })
}
fn isolate(terms: &[Term], low: f64, high: f64, budget: &mut Budget) -> Result<Vec<f64>, Failure> {
    if terms.len() <= 1 {
        return Ok(vec![]);
    }
    // Factoring exp(-t_min*y) is positive. Differentiate the factored
    // exponential polynomial, recursively find critical points; between them
    // it is monotonic. This catches even numbers of ordinary crossing roots.
    let derivative = normalize(
        terms
            .iter()
            .skip(1)
            .map(|p| Term {
                t: p.t,
                c: -p.t * p.c,
            })
            .collect(),
    );
    let critical = isolate(&derivative, low, high, budget)?;
    let mut edges = vec![low];
    edges.extend(critical);
    edges.push(high);
    let mut values = Vec::with_capacity(edges.len());
    for &x in &edges {
        let value = evaluate(terms, x, budget)?;
        if value.sum.abs() / value.absolute <= 1e-12 {
            return Err(Failure::Uncertain);
        }
        values.push(value.sum);
    }
    let mut roots = vec![];
    for i in 0..edges.len() - 1 {
        if values[i].signum() == values[i + 1].signum() {
            continue;
        }
        let mut a = edges[i];
        let mut b = edges[i + 1];
        let mut fa = values[i];
        for _ in 0..96 {
            if b - a <= 1e-13 {
                break;
            }
            let mid = a + (b - a) / 2.0;
            if mid == a || mid == b {
                break;
            }
            let fm = evaluate(terms, mid, budget)?.sum;
            if fa.signum() == fm.signum() {
                a = mid;
                fa = fm
            } else {
                b = mid
            }
        }
        if b - a > 1e-13 {
            return Err(Failure::Uncertain);
        }
        roots.push(a + (b - a) / 2.0);
    }
    if roots.windows(2).any(|w| w[1] - w[0] < 2e-10) {
        return Err(Failure::Uncertain);
    }
    Ok(roots)
}
