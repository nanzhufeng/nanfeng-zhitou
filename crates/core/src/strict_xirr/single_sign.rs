//! Exactly one sign change proves one positive discount root (Descartes).
//! Normalize first coefficient negative. Dividing by the first positive
//! term's power gives a strictly increasing function with opposite limits.
//! All subsequent brackets and rate comparisons use bounded integers.
use super::{Budget, Rat, Result, RateInterval, StrictXirrStatus, ENDPOINT_MAX_BITS, MAX_EVALUATIONS, MAX_ITERATIONS};
use num_bigint::{BigInt, BigUint, Sign};
use std::cmp::Ordering;

const SCALE: i128 = 1_000_000_000_000;
fn lcm(a: &BigUint, b: &BigUint) -> BigUint {
    let (mut x, mut y) = (a.clone(), b.clone());
    while y != BigUint::from(0u8) { let r = &x % &y; x = y; y = r; }
    a / x * b
}
fn capacity(bits: u64) -> Result<()> {
    if bits > ENDPOINT_MAX_BITS { Err("integer_capacity_limit") } else { Ok(()) }
}
fn polynomial_sign(terms: &[(u32, BigInt)], n: &BigUint, d: &BigUint, b: &mut Budget) -> Result<Ordering> {
    let degree = terms.last().unwrap().0;
    b.take(terms.len() as u32 * 2)?;
    // Homogeneous evaluation: sum c_i*n^i*d^(degree-i). Reserve five
    // extra bits for summing at most 32 terms, before any power allocates.
    for (i, c) in terms {
        capacity(c.bits() + n.bits()*u64::from(*i) + d.bits()*u64::from(degree-*i) + 5)?;
    }
    let mut sum = BigInt::from(0);
    for (i,c) in terms { sum += c * BigInt::from(n.pow(*i)*d.pow(degree-*i)); }
    Ok(sum.cmp(&BigInt::from(0)))
}
fn rate_sign(rate: i128, n: &BigUint, d: &BigUint, grid: u32, b: &mut Budget) -> Result<Ordering> {
    b.take(2)?;
    let common = super::gcd(grid as i128, 365) as u32;
    let a = grid / common;
    let z = 365 / common;
    let growth = Rat::new(SCALE+rate, SCALE)?;
    let gn = BigUint::from(growth.n as u128);
    let gd = BigUint::from(growth.d as u128);
    capacity(gn.bits()*u64::from(a) + n.bits()*u64::from(z))?;
    capacity(gd.bits()*u64::from(a) + d.bits()*u64::from(z))?;
    Ok((gn.pow(a)*n.pow(z)).cmp(&(gd.pow(a)*d.pow(z))))
}
fn interval(lo: i128, hi: i128) -> Result<StrictXirrStatus> {
    Ok(StrictXirrStatus::Unique { root: RateInterval {
        lower: Rat::new(lo,SCALE)?.interval()?.lower,
        upper: Rat::new(hi,SCALE)?.interval()?.upper,
    } })
}
pub(super) fn solve(daily: &[(i64,Rat)], first: i64, grid: u32) -> Result<StrictXirrStatus> {
    let mut denominator = BigUint::from(1u8);
    for (_,c) in daily {
        denominator = lcm(&denominator,&BigUint::from(c.d as u128));
        capacity(denominator.bits())?;
    }
    let orientation = if daily[0].1.sign() < 0 { 1 } else { -1 };
    let terms: Vec<_> = daily.iter().map(|(day,c)| {
        let coefficient = BigInt::from(c.n * orientation) * BigInt::from(&denominator/BigUint::from(c.d as u128));
        (((day-first)/i64::from(grid)) as u32,coefficient)
    }).collect();
    let mut budget = Budget(MAX_EVALUATIONS);
    let one = BigUint::from(1u8);
    let zero = BigUint::from(0u8);
    // x=1 means rate=0, independently of the date grid.
    let total: BigInt = terms.iter().map(|(_,c)| c).sum();
    if total.sign() == Sign::NoSign { return interval(0,0); }
    let leading = terms.last().unwrap().1.magnitude();
    let max = terms.iter().take(terms.len()-1).map(|(_,c)| c.magnitude()).max().unwrap();
    // Strict integer Cauchy upper bound; zero is a strict lower bound.
    let (mut xn, mut xz, mut xd) = (zero, max/leading + BigUint::from(2u8), one);
    capacity(xz.bits())?;
    let (low, high) = (-999_900_000_000i128,100_000_000_000_000i128);
    let (mut lo, mut hi) = (low,high);
    for _ in 0..MAX_ITERATIONS {
        let low_lo = rate_sign(low,&xn,&xd,grid,&mut budget)?;
        let high_hi = rate_sign(high,&xz,&xd,grid,&mut budget)?;
        if low_lo.is_gt() || high_hi.is_lt() { return Ok(StrictXirrStatus::NoRootInRange); }
        let low_hi = rate_sign(low,&xz,&xd,grid,&mut budget)?;
        let high_lo = rate_sign(high,&xn,&xd,grid,&mut budget)?;
        if xn == xz {
            if low_lo.is_eq() { return interval(low,low); }
            if high_hi.is_eq() { return interval(high,high); }
        }
        let inside = low_hi.is_le() && high_lo.is_ge();
        if inside && hi-lo <= 90 { return interval(lo,hi); }
        let mid = lo+(hi-lo)/2;
        let a = rate_sign(mid,&xn,&xd,grid,&mut budget)?;
        let z = rate_sign(mid,&xz,&xd,grid,&mut budget)?;
        if inside && a.is_gt() { hi=mid; }
        else if inside && z.is_lt() { lo=mid; }
        else if xn == xz && a.is_eq() { return interval(mid,mid); }
        else {
            capacity(xn.bits().max(xz.bits())+1)?;
            capacity(xd.bits()+1)?;
            let middle = &xn+&xz;
            let denominator = &xd << 1usize;
            match polynomial_sign(&terms,&middle,&denominator,&mut budget)? {
                Ordering::Less => { xn=middle; xz <<= 1usize; }
                Ordering::Greater => { xz=middle; xn <<= 1usize; }
                Ordering::Equal => { xn=middle.clone(); xz=middle; }
            }
            xd=denominator;
        }
    }
    Err("rate_or_boundary_iteration_limit")
}
