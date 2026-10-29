use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{fmt, str::FromStr};

/// Exact base-10 value on the domain boundary; JSON numbers are never accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecimalValue(Decimal);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("数值必须是精度范围内的十进制文本")]
pub struct InvalidDecimal;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("十进制运算超出可精确表示范围")]
pub struct DecimalOverflow;

impl DecimalValue {
    pub fn is_positive(self) -> bool {
        self.0.is_sign_positive() && !self.0.is_zero()
    }
    pub(crate) fn decimal(self) -> Decimal {
        self.0
    }
    pub(crate) fn from_decimal(value: Decimal) -> Self {
        Self(value)
    }
    /// Align integer coefficients explicitly. rust_decimal checked_add may
    /// otherwise lower scale to fit its coefficient, silently losing money.
    pub fn checked_add_exact(self, other: Self) -> Result<Self, DecimalOverflow> {
        let left = self.0.normalize();
        let right = other.0.normalize();
        let mut scale = left.scale().max(right.scale());
        let align = |v: Decimal| {
            v.mantissa()
                .checked_mul(10_i128.checked_pow(scale - v.scale())?)
        };
        let mut coefficient = align(left)
            .and_then(|a| align(right).and_then(|b| a.checked_add(b)))
            .ok_or(DecimalOverflow)?;
        while scale > 0 && coefficient % 10 == 0 {
            coefficient /= 10;
            scale -= 1;
        }
        Decimal::try_from_i128_with_scale(coefficient, scale)
            .map(Self)
            .map_err(|_| DecimalOverflow)
    }
    pub fn checked_sub_exact(self, other: Self) -> Result<Self, DecimalOverflow> {
        self.checked_add_exact(Self(-other.0))
    }
    pub fn checked_mul_exact(self, other: Self) -> Result<Self, DecimalOverflow> {
        self.0.checked_mul(other.0).map(Self).ok_or(DecimalOverflow)
    }
    /// Strict product for versioned calculations: never lower scale to fit Decimal.
    pub fn checked_mul_lossless(self, other: Self) -> Result<Self, DecimalOverflow> {
        let a = self.0.normalize();
        let b = other.0.normalize();
        let mut digits = [0u32; 60];
        for (i, x) in a
            .mantissa()
            .unsigned_abs()
            .to_string()
            .bytes()
            .rev()
            .enumerate()
        {
            for (j, y) in b
                .mantissa()
                .unsigned_abs()
                .to_string()
                .bytes()
                .rev()
                .enumerate()
            {
                digits[i + j] += u32::from(x - b'0') * u32::from(y - b'0');
            }
        }
        for i in 0..59 {
            digits[i + 1] += digits[i] / 10;
            digits[i] %= 10;
        }
        let mut text: String = digits
            .iter()
            .rev()
            .skip_while(|v| **v == 0)
            .map(|v| char::from(b'0' + *v as u8))
            .collect();
        if text.is_empty() {
            return Ok(Self(Decimal::ZERO));
        }
        let mut scale = a.scale() + b.scale();
        while scale > 0 && text.ends_with('0') {
            text.pop();
            scale -= 1;
        }
        if scale > 28 || text.len() > 29 {
            return Err(DecimalOverflow);
        }
        let mut coefficient = text.parse::<i128>().map_err(|_| DecimalOverflow)?;
        if a.is_sign_negative() != b.is_sign_negative() {
            coefficient = -coefficient;
        }
        Decimal::try_from_i128_with_scale(coefficient, scale)
            .map(Self)
            .map_err(|_| DecimalOverflow)
    }
    /// Bounded exact batch netting. Up to 4096 inputs are accumulated at scale
    /// 28 with 64 base-10 digits before reducing to Decimal. Unlike a cash
    /// running balance, a same-day net has no meaningful intermediate balance.
    pub fn checked_sum_exact(values: &[Self]) -> Result<Self, DecimalOverflow> {
        if values.len() > 4096 {
            return Err(DecimalOverflow);
        }
        let mut positive = [0u32; 64];
        let mut negative = [0u32; 64];
        for value in values {
            let number = value.0;
            let target = if number.is_sign_negative() {
                &mut negative
            } else {
                &mut positive
            };
            let offset = (28 - number.scale()) as usize;
            for (index, digit) in number
                .mantissa()
                .unsigned_abs()
                .to_string()
                .bytes()
                .rev()
                .enumerate()
            {
                target[offset + index] += u32::from(digit - b'0');
            }
        }
        for digits in [&mut positive, &mut negative] {
            for index in 0..63 {
                digits[index + 1] += digits[index] / 10;
                digits[index] %= 10;
            }
            if digits[63] >= 10 {
                return Err(DecimalOverflow);
            }
        }
        let is_negative = positive.iter().rev().cmp(negative.iter().rev()).is_lt();
        let (larger, smaller) = if is_negative {
            (negative, positive)
        } else {
            (positive, negative)
        };
        let mut difference = [0u8; 64];
        let mut borrow = 0i32;
        for index in 0..64 {
            let mut value = larger[index] as i32 - smaller[index] as i32 - borrow;
            borrow = if value < 0 {
                value += 10;
                1
            } else {
                0
            };
            difference[index] = value as u8;
        }
        let mut coefficient: String = difference
            .iter()
            .rev()
            .skip_while(|d| **d == 0)
            .map(|d| char::from(b'0' + *d))
            .collect();
        if coefficient.is_empty() {
            return Ok(Self(Decimal::ZERO));
        }
        let mut scale = 28;
        while scale > 0 && coefficient.ends_with('0') {
            coefficient.pop();
            scale -= 1;
        }
        if coefficient.len() > 29 {
            return Err(DecimalOverflow);
        }
        let mut coefficient = coefficient.parse::<i128>().map_err(|_| DecimalOverflow)?;
        if is_negative {
            coefficient = -coefficient
        }
        Decimal::try_from_i128_with_scale(coefficient, scale)
            .map(Self)
            .map_err(|_| DecimalOverflow)
    }
}

impl FromStr for DecimalValue {
    type Err = InvalidDecimal;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let unsigned = input.strip_prefix('-').unwrap_or(input);
        let mut parts = unsigned.split('.');
        let integer = parts.next().unwrap_or("");
        let fraction = parts.next();
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(integer) || fraction.is_some_and(|s| !digits(s)) || parts.next().is_some() {
            return Err(InvalidDecimal);
        }
        Decimal::from_str_exact(input)
            .map(Self)
            .map_err(|_| InvalidDecimal)
    }
}

impl fmt::Display for DecimalValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.normalize().fmt(f)
    }
}

impl Serialize for DecimalValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for DecimalValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        value.parse().map_err(serde::de::Error::custom)
    }
}
