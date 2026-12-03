//! ACT/365 XIRR with exact rational Sturm counts and certified rate intervals.
//! Unsupported degree, repeated roots and exhausted budgets never use the legacy solver.
pub use crate::certified_math::RateInterval;
use crate::certified_math::gcd;
use crate::{
    certified_math::{Rat, Result},
    decimal::DecimalValue,
    xirr::DatedCashFlow,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod single_sign;
pub const VERSION: &str = "xirr-act365-sturm-rational-v1";
pub const ENDPOINT_VERSION: &str = "xirr-act365-bounded-endpoints-v2";
pub const SINGLE_SIGN_VERSION: &str = "xirr-act365-bounded-single-sign-v3";
const ENDPOINT_MAX_BITS: u64 = 65_536;
const MAX_EVALUATIONS: u32 = 100_000;
const MAX_ITERATIONS: u32 = 256;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum StrictXirrStatus {
    Unique { root: RateInterval },
    MultipleRoots { roots: Vec<RateInterval> },
    NoRootInRange,
    Undefined,
    NotAvailable { reason: String },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrictXirrResult {
    pub algorithm: String,
    pub day_basis: String,
    pub minimum_rate: DecimalValue,
    pub maximum_rate: DecimalValue,
    pub absolute_rate_interval_width: DecimalValue,
    pub maximum_iterations: u32,
    pub maximum_evaluations: u32,
    pub maximum_integer_bits: u64,
    pub status: StrictXirrStatus,
}
type Poly = Vec<Rat>;
struct Budget(u32);
impl Budget {
    fn take(&mut self, n: u32) -> Result<()> {
        self.0 = self.0.checked_sub(n).ok_or("evaluation_limit")?;
        Ok(())
    }
}
fn trim(p: &mut Poly) {
    while p.last().is_some_and(|r| r.sign() == 0) {
        p.pop();
    }
}
fn evaluate(p: &Poly, x: &Rat, b: &mut Budget) -> Result<Rat> {
    b.take(p.len() as u32)?;
    let mut sum = Rat::int(0);
    for c in p.iter().rev() {
        sum = sum.mul(x)?.add(c)?;
    }
    Ok(sum)
}
fn derivative(p: &Poly) -> Result<Poly> {
    p.iter()
        .enumerate()
        .skip(1)
        .map(|(i, c)| c.mul(&Rat::int(i as i64)))
        .collect()
}
fn remainder(a: &Poly, b: &Poly, budget: &mut Budget) -> Result<Poly> {
    let mut r = a.clone();
    while !r.is_empty() && r.len() >= b.len() {
        budget.take(r.len() as u32)?;
        let shift = r.len() - b.len();
        let q = r.last().unwrap().div(b.last().unwrap())?;
        for (i, c) in b.iter().enumerate() {
            r[i + shift] = r[i + shift].sub(&q.mul(c)?)?;
        }
        trim(&mut r);
    }
    Ok(r)
}
fn sturm(p: &Poly, b: &mut Budget) -> Result<Vec<Poly>> {
    let mut chain = vec![p.clone(), derivative(p)?];
    while !chain.last().unwrap().is_empty() {
        let n = chain.len();
        let rem = remainder(&chain[n - 2], &chain[n - 1], b)?;
        if rem.is_empty() {
            if chain.last().unwrap().len() > 1 {
                return Err("non_simple_root");
            }
            break;
        }
        let norm = rem.last().unwrap().abs();
        chain.push(
            rem.into_iter()
                .map(|v| v.neg().div(&norm))
                .collect::<Result<_>>()?,
        );
    }
    Ok(chain)
}
fn variations(chain: &[Poly], x: &Rat, b: &mut Budget) -> Result<i32> {
    let (mut previous, mut changes) = (0, 0);
    for p in chain {
        let sign = evaluate(p, x, b)?.sign();
        if sign != 0 {
            if previous != 0 && sign != previous {
                changes += 1;
            }
            previous = sign;
        }
    }
    Ok(changes)
}
fn count_open(chain: &[Poly], lo: &Rat, hi: &Rat, b: &mut Budget) -> Result<i32> {
    let count = variations(chain, lo, b)?
        - variations(chain, hi, b)?
        - i32::from(evaluate(&chain[0], hi, b)?.sign() == 0);
    if count < 0 {
        return Err("root_count_uncertain");
    }
    Ok(count)
}
fn isolate(chain: &[Poly], lo: Rat, hi: Rat, b: &mut Budget) -> Result<Vec<(Rat, Rat)>> {
    let n = count_open(chain, &lo, &hi, b)?;
    let mut pending = vec![(lo, hi, n, 0u32)];
    let mut roots = vec![];
    while let Some((lo, hi, count, depth)) = pending.pop() {
        if count == 0 {
            continue;
        }
        if depth >= MAX_ITERATIONS {
            return Err("isolation_iteration_limit");
        }
        if count == 1 {
            roots.push((lo, hi));
            continue;
        }
        let mid = lo.midpoint(&hi)?;
        let left = count_open(chain, &lo, &mid, b)?;
        let right = count_open(chain, &mid, &hi, b)?;
        let at = evaluate(&chain[0], &mid, b)?.sign() == 0;
        if left + right + i32::from(at) != count {
            return Err("root_count_uncertain");
        }
        if at {
            roots.push((mid.clone(), mid.clone()));
        }
        pending.push((lo, mid.clone(), left, depth + 1));
        pending.push((mid, hi, right, depth + 1));
    }
    roots.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(roots)
}
fn refine(chain: &[Poly], lo: &mut Rat, hi: &mut Rat, b: &mut Budget) -> Result<()> {
    if lo == hi {
        return Ok(());
    }
    let mid = lo.midpoint(hi)?;
    if evaluate(&chain[0], &mid, b)?.sign() == 0 {
        *lo = mid.clone();
        *hi = mid;
        return Ok(());
    }
    if count_open(chain, lo, &mid, b)? == 1 {
        *hi = mid
    } else {
        *lo = mid
    }
    Ok(())
}
// x=(1+r)^(-gcd_days/365). Raising positive rationals avoids ln/pow approximations.
fn rate_sign(rate: &Rat, x: &Rat, days: u32, b: &mut Budget) -> Result<i8> {
    b.take(2)?;
    let g = gcd(days as i128, 365) as u32;
    Ok(rate
        .add(&Rat::int(1))?
        .pow(days / g)?
        .mul(&x.pow(365 / g)?)?
        .sub(&Rat::int(1))?
        .sign())
}
fn rate_interval(
    chain: &[Poly],
    mut xlo: Rat,
    mut xhi: Rat,
    days: u32,
    b: &mut Budget,
) -> Result<Option<RateInterval>> {
    let low = Rat::decimal("-0.9999".parse().unwrap());
    let high = Rat::int(100);
    let mut lo = low.clone();
    let mut hi = high.clone();
    let tolerance = Rat::decimal("0.00000000009".parse().unwrap());
    for _ in 0..MAX_ITERATIONS {
        if rate_sign(&low, &xlo, days, b)? > 0 || rate_sign(&high, &xhi, days, b)? < 0 {
            return Ok(None);
        }
        let low_inside = rate_sign(&low, &xhi, days, b)? <= 0;
        let high_inside = rate_sign(&high, &xlo, days, b)? >= 0;
        if low_inside && high_inside && hi.sub(&lo)?.cmp(&tolerance).is_le() {
            let lower = lo.interval()?.lower;
            let upper = hi.interval()?.upper;
            return Ok(Some(RateInterval { lower, upper }));
        }
        let mid = lo.midpoint(&hi)?;
        let a = rate_sign(&mid, &xlo, days, b)?;
        let z = rate_sign(&mid, &xhi, days, b)?;
        if a > 0 {
            hi = mid
        } else if z < 0 {
            lo = mid
        } else if xlo == xhi && a == 0 {
            let r = mid.interval()?;
            return Ok(Some(r));
        } else {
            refine(chain, &mut xlo, &mut xhi, b)?;
        }
    }
    Err("rate_or_boundary_iteration_limit")
}
fn solve_inner(flows: &[DatedCashFlow], endpoints: bool, single_sign: bool, account_single_sign: bool) -> Result<StrictXirrStatus> {
    if flows.len() > 512 {
        return Err("flow_count_limit");
    }
    let mut grouped = BTreeMap::<i64, Vec<DecimalValue>>::new();
    for f in flows {
        if !(0..=2_932_896).contains(&f.day) {
            return Err("invalid_utc_day");
        }
        grouped.entry(f.day).or_default().push(f.amount);
    }
    let mut daily = vec![];
    for (day, values) in grouped {
        let amount =
            DecimalValue::checked_sum_exact(&values).map_err(|_| "decimal_netting_limit")?;
        if amount.decimal().is_zero() {
            continue;
        }
        daily.push((day, Rat::decimal(amount)));
    }
    if daily.is_empty() {
        return Ok(StrictXirrStatus::Undefined);
    }
    if daily.len() == 1 {
        return Ok(StrictXirrStatus::NoRootInRange);
    }
    if daily.len() > 32 {
        return Err("dated_flow_limit");
    }
    let first = daily[0].0;
    let span = daily.last().unwrap().0 - first;
    if span > 36_500 {
        return Err("day_span_limit");
    }
    if endpoints && daily.len() == 2 {
        return solve_endpoints(&daily[0].1, &daily[1].1, span as u32);
    }
    let grid = daily
        .iter()
        .skip(1)
        .fold(0i64, |g, (d, _)| gcd(g as i128, (d - first) as i128) as i64);
    let degree = span / grid;
    if account_single_sign && daily.windows(2).filter(|v| v[0].1.sign() != v[1].1.sign()).count() == 1 {
        return single_sign::solve(&daily, first, grid as u32);
    }
    if degree > 32 {
        if single_sign && daily.windows(2).filter(|v| v[0].1.sign() != v[1].1.sign()).count() == 1 {
            return single_sign::solve(&daily, first, grid as u32);
        }
        return Err("irregular_date_polynomial_degree_limit");
    }
    let mut p = vec![Rat::int(0); degree as usize + 1];
    for (day, amount) in daily {
        p[((day - first) / grid) as usize] = amount;
    }
    // Linear polynomial has an exact rational discount root.
    if p.len() == 2 {
        let x = p[0].neg().div(&p[1])?;
        if x.sign() <= 0 {
            return Ok(StrictXirrStatus::NoRootInRange);
        }
        if 365 % grid == 0 {
            let rate = Rat::int(1)
                .div(&x)?
                .pow((365 / grid) as u32)?
                .sub(&Rat::int(1))?;
            if rate.cmp(&Rat::decimal("-0.9999".parse().unwrap())).is_lt()
                || rate.cmp(&Rat::int(100)).is_gt()
            {
                return Ok(StrictXirrStatus::NoRootInRange);
            }
            return Ok(StrictXirrStatus::Unique {
                root: rate.interval()?,
            });
        }
    }
    let mut b = Budget(MAX_EVALUATIONS);
    let chain = sturm(&p, &mut b)?;
    let max = p
        .iter()
        .take(p.len() - 1)
        .map(|v| v.abs().div(&p.last().unwrap().abs()))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .max_by(|a, b| a.cmp(b))
        .unwrap();
    let hi = Rat::int(1).add(&max)?;
    let max = p
        .iter()
        .skip(1)
        .map(|v| v.abs().div(&p[0].abs()))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .max_by(|a, b| a.cmp(b))
        .unwrap();
    let lo = Rat::int(1).div(&Rat::int(1).add(&max)?)?;
    let mut roots = vec![];
    for (a, z) in isolate(&chain, lo, hi, &mut b)? {
        if let Some(r) = rate_interval(&chain, a, z, grid as u32, &mut b)? {
            roots.push(r)
        }
    }
    roots.sort_by_key(|r| r.lower.decimal());
    if roots
        .windows(2)
        .any(|v| v[0].upper.decimal() >= v[1].lower.decimal())
    {
        return Err("root_intervals_overlap");
    }
    Ok(match roots.len() {
        0 => StrictXirrStatus::NoRootInRange,
        1 => StrictXirrStatus::Unique {
            root: roots.remove(0),
        },
        _ => StrictXirrStatus::MultipleRoots { roots },
    })
}
// Opposite-sign endpoints have exactly one positive growth factor. Compare
// (1+r)^(days/g) with (-closing/opening)^(365/g) using bounded integers;
// no logarithm, floating-point value or approximate root enters the proof.
fn endpoint_sign(rate_units: i128, ratio: &Rat, days: u32) -> Result<std::cmp::Ordering> {
    use num_bigint::BigUint;
    const SCALE: i128 = 1_000_000_000_000;
    let growth = Rat::new(SCALE + rate_units, SCALE)?;
    let g = gcd(days as i128, 365) as u32;
    let a = days / g;
    let z = 365 / g;
    let gn = BigUint::from(growth.n as u128);
    let gd = BigUint::from(growth.d as u128);
    let rn = BigUint::from(ratio.n as u128);
    let rd = BigUint::from(ratio.d as u128);
    // Check allocation bounds before exponentiation, including both factors.
    if gn.bits() * u64::from(a) + rd.bits() * u64::from(z) > ENDPOINT_MAX_BITS
        || gd.bits() * u64::from(a) + rn.bits() * u64::from(z) > ENDPOINT_MAX_BITS
    {
        return Err("integer_capacity_limit");
    }
    Ok((gn.pow(a) * rd.pow(z)).cmp(&(gd.pow(a) * rn.pow(z))))
}
fn solve_endpoints(opening: &Rat, closing: &Rat, days: u32) -> Result<StrictXirrStatus> {
    use std::cmp::Ordering;
    let ratio = closing.neg().div(opening)?;
    if ratio.sign() <= 0 {
        return Ok(StrictXirrStatus::NoRootInRange);
    }
    let (mut lo, mut hi) = (-999_900_000_000i128, 100_000_000_000_000i128);
    let interval = |lo, hi| -> Result<StrictXirrStatus> {
        Ok(StrictXirrStatus::Unique { root: RateInterval {
            lower: Rat::new(lo, 1_000_000_000_000)?.interval()?.lower,
            upper: Rat::new(hi, 1_000_000_000_000)?.interval()?.upper,
        } })
    };
    match endpoint_sign(lo, &ratio, days)? {
        Ordering::Greater => return Ok(StrictXirrStatus::NoRootInRange),
        Ordering::Equal => return interval(lo, lo),
        Ordering::Less => {}
    }
    match endpoint_sign(hi, &ratio, days)? {
        Ordering::Less => return Ok(StrictXirrStatus::NoRootInRange),
        Ordering::Equal => return interval(hi, hi),
        Ordering::Greater => {}
    }
    for _ in 0..MAX_ITERATIONS {
        if hi - lo <= 90 { return interval(lo, hi); }
        let mid = lo + (hi - lo) / 2;
        match endpoint_sign(mid, &ratio, days)? {
            Ordering::Less => lo = mid,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return interval(mid, mid),
        }
    }
    Err("rate_or_boundary_iteration_limit")
}
pub fn solve(flows: &[DatedCashFlow]) -> StrictXirrResult {
    solve_versioned(flows, true, false, false)
}
/// New previews use v3; saved v2 freezes retain solve_endpoints_v2.
pub fn solve_current(flows: &[DatedCashFlow]) -> StrictXirrResult {
    solve_versioned(flows, false, true, false)
}
/// Immutable v2 replay preserves both its old failures and metadata.
pub fn solve_endpoints_v2(flows: &[DatedCashFlow]) -> StrictXirrResult {
    solve_versioned(flows, false, false, false)
}
/// Immutable historical freeze replay retains the original v1 algorithm.
pub fn solve_legacy(flows: &[DatedCashFlow]) -> StrictXirrResult {
    solve_versioned(flows, true, false, false)
}
/// Account analytics v4 extends certified single-sign solving to regular dates.
/// v1-v3 immutable frozen reports retain their exact historical replay behavior.
pub fn solve_account_v4(flows: &[DatedCashFlow]) -> StrictXirrResult {
    solve_versioned(flows, false, true, true)
}
fn solve_versioned(flows: &[DatedCashFlow], legacy: bool, single_sign: bool, account_single_sign: bool) -> StrictXirrResult {
    StrictXirrResult {
        algorithm: if account_single_sign { "xirr-act365-account-single-sign-v4" } else if legacy { VERSION } else if single_sign { SINGLE_SIGN_VERSION } else { ENDPOINT_VERSION }.into(),
        day_basis: "utc_act_365_fixed".into(),
        minimum_rate: "-0.9999".parse().unwrap(),
        maximum_rate: "100".parse().unwrap(),
        absolute_rate_interval_width: "0.0000000001".parse().unwrap(),
        maximum_iterations: MAX_ITERATIONS,
        maximum_evaluations: MAX_EVALUATIONS,
        maximum_integer_bits: if legacy { crate::certified_math::MAX_BITS } else { ENDPOINT_MAX_BITS },
        status: solve_inner(flows, !legacy, single_sign, account_single_sign).unwrap_or_else(|reason| StrictXirrStatus::NotAvailable {
            reason: reason.into(),
        }),
    }
}
