//! Immutable trade executions. These are source facts, not position or cash projections.
use crate::{accounts::valid_currency_code, decimal::DecimalValue, identity::valid_id};
use serde::{Deserialize, Serialize};

pub const MAX_TIME_MS: i64 = 253_402_300_799_999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeSide {
    Buy,
    Sell,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeExecution {
    pub id: String,
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub side: TradeSide,
    pub quantity: DecimalValue,
    pub execution_price: DecimalValue,
    pub fee: DecimalValue,
    pub tax: DecimalValue,
    pub currency: String,
    pub trade_ms: i64,
    pub settlement_ms: i64,
    pub recorded_ms: i64,
    pub source: String,
    pub dedup_id: String,
    pub source_version: String,
    pub reverses: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TradeError {
    #[error("交易执行字段无效")]
    Invalid,
}

/// Complete visible cancellation history; a reversal is a marker, never a new trade.
pub fn active_at(
    executions: &[TradeExecution],
    business_ms: i64,
    known_ms: i64,
) -> Result<Vec<&TradeExecution>, TradeError> {
    use std::collections::{BTreeMap, BTreeSet};
    if !(0..=MAX_TIME_MS).contains(&business_ms) || !(business_ms..=MAX_TIME_MS).contains(&known_ms)
    {
        return Err(TradeError::Invalid);
    }
    let mut known = BTreeMap::new();
    let mut dedup = BTreeSet::new();
    for t in executions.iter().filter(|t| t.recorded_ms <= known_ms) {
        t.validate()?;
        if known.insert(t.id.as_str(), t).is_some()
            || !dedup.insert((&t.owner, &t.account, &t.source, &t.dedup_id))
        {
            return Err(TradeError::Invalid);
        }
    }
    let mut reversed = BTreeSet::new();
    for t in known.values() {
        if let Some(id) = &t.reverses {
            let target = known.get(id.as_str()).ok_or(TradeError::Invalid)?;
            if target.reverses.is_some()
                || target.recorded_ms > t.recorded_ms
                || target.trade_ms > t.trade_ms
                || (
                    target.owner.as_str(),
                    target.account.as_str(),
                    target.catalog.as_str(),
                    target.instrument.as_str(),
                    target.listing.as_str(),
                    target.currency.as_str(),
                    target.listing_revision,
                    target.side,
                    target.quantity,
                    target.execution_price,
                    target.fee,
                    target.tax,
                ) != (
                    t.owner.as_str(),
                    t.account.as_str(),
                    t.catalog.as_str(),
                    t.instrument.as_str(),
                    t.listing.as_str(),
                    t.currency.as_str(),
                    t.listing_revision,
                    t.side,
                    t.quantity,
                    t.execution_price,
                    t.fee,
                    t.tax,
                )
                || !reversed.insert(id.as_str())
            {
                return Err(TradeError::Invalid);
            }
        }
    }
    let mut active: Vec<_> = known
        .values()
        .copied()
        .filter(|t| {
            t.trade_ms <= business_ms && t.reverses.is_none() && !reversed.contains(t.id.as_str())
        })
        .collect();
    active.sort_by_key(|t| (t.trade_ms, t.recorded_ms, &t.id));
    // A source timestamp alone does not establish order for simultaneous buy/sell.
    let mut sides = BTreeMap::new();
    for t in &active {
        let k = (&t.owner, &t.account, &t.catalog, &t.instrument, t.trade_ms);
        if sides.insert(k, t.side).is_some_and(|s| s != t.side) {
            return Err(TradeError::Invalid);
        }
    }
    Ok(active)
}

fn text(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

fn decimal(value: &DecimalValue) -> Option<rust_decimal::Decimal> {
    value.to_string().parse().ok()
}

impl TradeExecution {
    pub fn validate(&self) -> Result<(), TradeError> {
        let Some(quantity) = decimal(&self.quantity) else {
            return Err(TradeError::Invalid);
        };
        let Some(price) = decimal(&self.execution_price) else {
            return Err(TradeError::Invalid);
        };
        let Some(fee) = decimal(&self.fee) else {
            return Err(TradeError::Invalid);
        };
        let Some(tax) = decimal(&self.tax) else {
            return Err(TradeError::Invalid);
        };
        if !valid_id(&self.id)
            || !valid_id(&self.owner)
            || !valid_id(&self.account)
            || !valid_id(&self.catalog)
            || !valid_id(&self.instrument)
            || !valid_id(&self.listing)
            || self.listing_revision == 0
            || quantity <= rust_decimal::Decimal::ZERO
            || price <= rust_decimal::Decimal::ZERO
            || fee < rust_decimal::Decimal::ZERO
            || tax < rust_decimal::Decimal::ZERO
            || !valid_currency_code(&self.currency)
            || !(0..=MAX_TIME_MS).contains(&self.trade_ms)
            || !(self.trade_ms..=MAX_TIME_MS).contains(&self.settlement_ms)
            || !(self.trade_ms..=MAX_TIME_MS).contains(&self.recorded_ms)
            || !text(&self.source, 128)
            || !text(&self.dedup_id, 256)
            || !text(&self.source_version, 128)
            || self
                .reverses
                .as_ref()
                .is_some_and(|id| !valid_id(id) || id == &self.id)
        {
            return Err(TradeError::Invalid);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn execution() -> TradeExecution {
        TradeExecution {
            id: format!("{:032x}", 1),
            owner: format!("{:032x}", 2),
            account: format!("{:032x}", 3),
            catalog: format!("{:032x}", 4),
            instrument: format!("{:032x}", 5),
            listing: format!("{:032x}", 6),
            listing_revision: 1,
            side: TradeSide::Buy,
            quantity: "1.25".parse().unwrap(),
            execution_price: "12.50".parse().unwrap(),
            fee: "0".parse().unwrap(),
            tax: "0".parse().unwrap(),
            currency: "USD".into(),
            trade_ms: 10,
            settlement_ms: 11,
            recorded_ms: 12,
            source: "synthetic".into(),
            dedup_id: "order-1".into(),
            source_version: "v1".into(),
            reverses: None,
        }
    }
    #[test]
    fn execution_price_and_market_price_are_different_required_positive_fields() {
        let mut trade = execution();
        assert!(trade.validate().is_ok());
        trade.execution_price = "0".parse().unwrap();
        assert!(trade.validate().is_err());
        trade.execution_price = "12.50".parse().unwrap();
        trade.quantity = "-1".parse().unwrap();
        assert!(trade.validate().is_err());
    }
    #[test]
    fn fees_taxes_and_times_do_not_silently_coerce_or_reorder() {
        let mut trade = execution();
        trade.fee = "-0.01".parse().unwrap();
        assert!(trade.validate().is_err());
        trade.fee = "0".parse().unwrap();
        trade.settlement_ms = 9;
        assert!(trade.validate().is_err());
    }
}
