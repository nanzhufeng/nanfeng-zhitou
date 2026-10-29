//! Local, append-only market price observations. No provider requests or selection live here.
use crate::decimal::DecimalValue;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interval {
    Tick,
    Minute1,
    Daily,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceStatus {
    OfficialRealtime,
    OfficialDelayed,
    DerivedEstimate,
    LastKnown,
    Stale,
    Missing,
    MarketClosed,
    Halted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceObservation {
    pub id: String,
    pub catalog: String,
    pub listing: String,
    pub listing_revision: u32,
    pub currency: String,
    pub interval: Interval,
    pub effective_ms: i64,
    pub recorded_ms: i64,
    pub source: String,
    pub semantic_version: String,
    /// Raw, unadjusted price only. Corporate-action adjustments remain a later owner.
    pub raw_unadjusted_price: Option<DecimalValue>,
    pub adjustment_factor_version: Option<String>,
    pub status: PriceStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PriceError {
    #[error("价格观察字段无效")]
    Invalid,
    #[error("价格状态与价格值不一致")]
    InvalidStatus,
}

impl PriceObservation {
    pub fn validate(&self) -> Result<(), PriceError> {
        let valid_id = |value: &str| {
            value.len() == 32
                && value
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        };
        let valid_text = |value: &str| !value.is_empty() && value.len() <= 128;
        if !valid_id(&self.id)
            || !valid_id(&self.catalog)
            || !valid_id(&self.listing)
            || !valid_text(&self.source)
            || !valid_text(&self.semantic_version)
            || self.listing_revision == 0
            || self.effective_ms < 0
            || self.recorded_ms < self.effective_ms
            || self.effective_ms > 253_402_300_799_999
            || self.recorded_ms > 253_402_300_799_999
            || self.currency.len() != 3
            || !self.currency.bytes().all(|c| c.is_ascii_uppercase())
            || self
                .adjustment_factor_version
                .as_ref()
                .is_some_and(|value| !valid_text(value))
        {
            return Err(PriceError::Invalid);
        }
        let positive = self.raw_unadjusted_price.as_ref().is_some_and(|value| {
            value
                .to_string()
                .parse::<rust_decimal::Decimal>()
                .is_ok_and(|decimal| decimal > rust_decimal::Decimal::ZERO)
        });
        match self.status {
            PriceStatus::OfficialRealtime
            | PriceStatus::OfficialDelayed
            | PriceStatus::DerivedEstimate
            | PriceStatus::LastKnown
            | PriceStatus::Stale
                if !positive =>
            {
                Err(PriceError::InvalidStatus)
            }
            PriceStatus::Missing | PriceStatus::MarketClosed | PriceStatus::Halted
                if self.raw_unadjusted_price.is_some() =>
            {
                Err(PriceError::InvalidStatus)
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn observation(status: PriceStatus, price: Option<&str>) -> PriceObservation {
        PriceObservation {
            id: format!("{:032x}", 1),
            catalog: format!("{:032x}", 2),
            listing: format!("{:032x}", 3),
            listing_revision: 1,
            currency: "USD".into(),
            interval: Interval::Daily,
            effective_ms: 100,
            recorded_ms: 101,
            source: "fixture".into(),
            semantic_version: "v1".into(),
            raw_unadjusted_price: price.map(|value| value.parse().unwrap()),
            adjustment_factor_version: None,
            status,
        }
    }
    #[test]
    fn absence_and_non_trading_are_not_zero_prices() {
        assert!(observation(PriceStatus::Missing, None).validate().is_ok());
        assert!(observation(PriceStatus::Halted, None).validate().is_ok());
        assert!(
            observation(PriceStatus::Missing, Some("0"))
                .validate()
                .is_err()
        );
        assert!(
            observation(PriceStatus::Stale, Some("0"))
                .validate()
                .is_err()
        );
    }
}
