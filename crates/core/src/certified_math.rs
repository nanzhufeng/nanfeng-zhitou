//! Bounded exact rational arithmetic; capacity failures are explicit.
use crate::decimal::DecimalValue;
use serde::{Deserialize, Serialize};
pub(crate) const MAX_BITS: u64 = 127;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rat {
    pub n: i128,
    pub d: i128,
}
pub(crate) type Result<T> = std::result::Result<T, &'static str>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateInterval {
    pub lower: DecimalValue,
    pub upper: DecimalValue,
}
pub(crate) fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}
impl Rat {
    pub fn new(mut n: i128, mut d: i128) -> Result<Self> {
        if d == 0 {
            return Err("division_by_zero");
        }
        if n == i128::MIN || d == i128::MIN {
            return Err("integer_capacity_limit");
        }
        if d < 0 {
            n = -n;
            d = -d;
        }
        let g = gcd(n, d);
        Ok(Self { n: n / g, d: d / g })
    }
    pub fn int(n: i64) -> Self {
        Self { n: n.into(), d: 1 }
    }
    pub fn decimal(v: DecimalValue) -> Self {
        Self::new(v.decimal().mantissa(), 10i128.pow(v.decimal().scale())).expect("bounded Decimal")
    }
    pub fn add(&self, b: &Self) -> Result<Self> {
        let g = gcd(self.d, b.d);
        let n = self
            .n
            .checked_mul(b.d / g)
            .and_then(|n| b.n.checked_mul(self.d / g).and_then(|v| n.checked_add(v)))
            .ok_or("integer_capacity_limit")?;
        Self::new(
            n,
            (self.d / g)
                .checked_mul(b.d)
                .ok_or("integer_capacity_limit")?,
        )
    }
    pub fn sub(&self, b: &Self) -> Result<Self> {
        self.add(&b.neg())
    }
    pub fn mul(&self, b: &Self) -> Result<Self> {
        let a = gcd(self.n, b.d);
        let z = gcd(b.n, self.d);
        Self::new(
            (self.n / a)
                .checked_mul(b.n / z)
                .ok_or("integer_capacity_limit")?,
            (self.d / z)
                .checked_mul(b.d / a)
                .ok_or("integer_capacity_limit")?,
        )
    }
    pub fn div(&self, b: &Self) -> Result<Self> {
        self.mul(&Self::new(b.d, b.n)?)
    }
    pub fn neg(&self) -> Self {
        Self {
            n: -self.n,
            d: self.d,
        }
    }
    pub fn abs(&self) -> Self {
        Self {
            n: self.n.abs(),
            d: self.d,
        }
    }
    pub fn sign(&self) -> i8 {
        self.n.signum() as i8
    }
    // Continued fractions compare without overflowing cross-products.
    pub fn cmp(&self, b: &Self) -> std::cmp::Ordering {
        let (mut an, mut ad, mut bn, mut bd) = (self.n, self.d, b.n, b.d);
        let mut flip = false;
        loop {
            let aq = an.div_euclid(ad);
            let bq = bn.div_euclid(bd);
            if aq != bq {
                return if flip { bq.cmp(&aq) } else { aq.cmp(&bq) };
            }
            let ar = an.rem_euclid(ad);
            let br = bn.rem_euclid(bd);
            if ar == 0 || br == 0 {
                let order = ar.cmp(&br);
                return if flip { order.reverse() } else { order };
            }
            (an, ad, bn, bd) = (ad, ar, bd, br);
            flip = !flip;
        }
    }
    pub fn pow(&self, n: u32) -> Result<Self> {
        Self::new(
            self.n.checked_pow(n).ok_or("integer_capacity_limit")?,
            self.d.checked_pow(n).ok_or("integer_capacity_limit")?,
        )
    }
    pub fn midpoint(&self, b: &Self) -> Result<Self> {
        self.add(b)?.div(&Self::int(2))
    }
    pub fn interval(&self) -> Result<RateInterval> {
        let n = self
            .n
            .checked_mul(1_000_000_000_000)
            .ok_or("integer_capacity_limit")?;
        let lo = n.div_euclid(self.d);
        let hi = lo + i128::from(n.rem_euclid(self.d) != 0);
        Ok(RateInterval {
            lower: DecimalValue::from_decimal(
                rust_decimal::Decimal::try_from_i128_with_scale(lo, 12)
                    .map_err(|_| "decimal_range")?,
            ),
            upper: DecimalValue::from_decimal(
                rust_decimal::Decimal::try_from_i128_with_scale(hi, 12)
                    .map_err(|_| "decimal_range")?,
            ),
        })
    }
}
