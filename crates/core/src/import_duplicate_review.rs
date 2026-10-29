//! Deterministic near-duplicate signals; human decisions are separate immutable facts.
use crate::{decimal::DecimalValue, trade_executions::TradeExecution};
use serde::{Deserialize, Serialize};
pub const SIGNAL_VERSION: &str = "import-near-duplicate-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NearDuplicateSignals {
    pub same_identity: bool,
    pub trade_time_delta_ms: i64,
    pub quantity_delta: DecimalValue,
    pub price_delta: DecimalValue,
    pub near: bool,
    pub version: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Keep,
    Import,
    Reject,
    MergeNotSupported,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuplicateReviewRecord {
    pub id: String,
    pub session_id: String,
    pub candidate_id: String,
    pub against_candidate_id: String,
    pub signals: NearDuplicateSignals,
    pub decision: ReviewDecision,
    pub reviewer_reason: String,
    pub recorded_ms: i64,
    pub supersedes: Option<String>,
}
impl DuplicateReviewRecord {
    pub fn validate(&self) -> Result<(), DuplicateReviewError> {
        if self.id.is_empty()
            || self.session_id.is_empty()
            || self.candidate_id.is_empty()
            || self.against_candidate_id.is_empty()
            || self.candidate_id == self.against_candidate_id
            || self.reviewer_reason.trim().is_empty()
            || self.recorded_ms < 0
            || self.signals.version != SIGNAL_VERSION
            || !self.signals.same_identity
            || !self.signals.near
            || self.signals.trade_time_delta_ms < 0
            || self.signals.trade_time_delta_ms > 86_400_000
            || self.signals.quantity_delta.decimal().abs() > rust_decimal::Decimal::new(1, 6)
            || self.signals.price_delta.decimal().abs() > rust_decimal::Decimal::new(1, 6)
        {
            return Err(DuplicateReviewError::Invalid);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DuplicateReviewError {
    #[error("候选不属于可比较的导入范围")]
    Invalid,
}
pub fn signals(
    a: &TradeExecution,
    b: &TradeExecution,
) -> Result<NearDuplicateSignals, DuplicateReviewError> {
    a.validate().map_err(|_| DuplicateReviewError::Invalid)?;
    b.validate().map_err(|_| DuplicateReviewError::Invalid)?;
    let same = a.owner == b.owner
        && a.account == b.account
        && a.instrument == b.instrument
        && a.side == b.side
        && a.currency == b.currency;
    let time = a.trade_ms.abs_diff(b.trade_ms);
    let time = i64::try_from(time).map_err(|_| DuplicateReviewError::Invalid)?;
    let quantity = a
        .quantity
        .checked_sub_exact(b.quantity)
        .map_err(|_| DuplicateReviewError::Invalid)?;
    let price = a
        .execution_price
        .checked_sub_exact(b.execution_price)
        .map_err(|_| DuplicateReviewError::Invalid)?;
    let near = same
        && time <= 86_400_000
        && quantity.decimal().abs() <= rust_decimal::Decimal::new(1, 6)
        && price.decimal().abs() <= rust_decimal::Decimal::new(1, 6);
    Ok(NearDuplicateSignals {
        same_identity: same,
        trade_time_delta_ms: time,
        quantity_delta: quantity,
        price_delta: price,
        near,
        version: SIGNAL_VERSION.into(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::trade_executions::{TradeExecution, TradeSide};
    fn t(id: u32) -> TradeExecution {
        TradeExecution {
            id: format!("{id:032x}"),
            owner: format!("{:032x}", 1),
            account: format!("{:032x}", 2),
            catalog: format!("{:032x}", 3),
            instrument: format!("{:032x}", 4),
            listing: format!("{:032x}", 5),
            listing_revision: 1,
            side: TradeSide::Buy,
            quantity: "1".parse().unwrap(),
            execution_price: "10".parse().unwrap(),
            fee: "0".parse().unwrap(),
            tax: "0".parse().unwrap(),
            currency: "USD".into(),
            trade_ms: 1,
            settlement_ms: 2,
            recorded_ms: 3,
            source: "synthetic".into(),
            dedup_id: format!("order-{id}"),
            source_version: "v1".into(),
            reverses: None,
        }
    }
    #[test]
    fn near_never_means_auto_drop() {
        assert!(signals(&t(1), &t(2)).unwrap().near);
        let mut far = t(3);
        far.trade_ms = 86_400_002;
        far.settlement_ms = 86_400_003;
        far.recorded_ms = 86_400_004;
        assert!(!signals(&t(1), &far).unwrap().near)
    }
}
