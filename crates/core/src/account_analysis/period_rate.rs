//! Convert certified ACT/365 annual bounds to interval bounds using integer powers.
//! No floating point, approximate XIRR or arbitrary root selection.
use crate::{certified_math::{RateInterval, Rat, gcd}, decimal::DecimalValue as D};
use num_bigint::BigUint;
fn bound(rate: D, days: u32, upper: bool) -> Result<D, &'static str> {
    let factor = Rat::decimal(rate).add(&Rat::int(1))?;
    if factor.n < 0 { return Err("invalid_annual_rate") }
    if factor.n == 0 { return Ok("-1".parse().unwrap()) }
    let common = gcd(days as i128,365) as u32;
    let a=days/common; let b=365/common;
    // Bound allocation before exponentiation, consistent with strict XIRR capacity.
    if a as u64 * 128 + b as u64 * 64 > 65_536 { return Err("period_rate_capacity_limit") }
    let scale: u64=10_000_000_000;
    let target_n=BigUint::from(factor.n as u128).pow(a);
    let target_d=BigUint::from(factor.d as u128).pow(a);
    let rhs=BigUint::from(scale).pow(b)*target_n;
    let compare=|n:u64| (BigUint::from(n).pow(b)*&target_d).cmp(&rhs);
    let mut lo=0u64;let mut hi=scale;
    while compare(hi).is_lt() { hi=hi.checked_mul(2).filter(|v|*v<=10_000_000_000_000_000).ok_or("period_rate_range_limit")?; }
    while hi-lo>1 {let mid=lo+(hi-lo)/2;match compare(mid){std::cmp::Ordering::Less=>lo=mid,std::cmp::Ordering::Greater=>hi=mid,std::cmp::Ordering::Equal=>{lo=mid;hi=mid;break}}}
    if compare(hi).is_eq(){lo=hi;}
    let tick=if upper{hi}else{lo};
    Rat::new(tick as i128-scale as i128,scale as i128)?.interval().map(|v|if upper{v.upper}else{v.lower})
}
pub(super) fn convert(rate: &RateInterval, days: i64) -> Result<RateInterval, &'static str> {
    if days<=0 || days>36_600 { return Err("period_rate_date_range_invalid") }
    Ok(RateInterval{lower:bound(rate.lower,days as u32,false)?,upper:bound(rate.upper,days as u32,true)?})
}
