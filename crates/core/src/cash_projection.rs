//! Exact single-currency cash projection from immutable facts. No implicit zero
//! opening, wall-clock ordering, settlement categories or security valuation.
use crate::{
    decimal::{DecimalOverflow, DecimalValue},
    events::{AccountContext, EventError, Evidence, Journal},
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
pub const CASH_BALANCE_VERSION: &str = "cash-balance-v1";
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CashCalculationError {
    #[error(transparent)]
    Event(#[from] EventError),
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
    #[error("缺少明确期初余额及依据")]
    MissingOpening,
    #[error("现金计算上下文或区间无效")]
    InvalidScope,
    #[error("不能使用尚未提交的知识序列")]
    FutureKnowledge,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BusinessPoint {
    #[serde(with = "crate::integer_text")]
    pub effective_ms: i64,
    pub order: u32,
    pub order_domain: String,
}
impl BusinessPoint {
    pub fn validate(&self) -> Result<(), CashCalculationError> {
        if !(0..=253_402_300_799_999).contains(&self.effective_ms)
            || self.order_domain.is_empty()
            || self.order_domain.len() > 256
            || self.order_domain.trim() != self.order_domain
            || self.order_domain.chars().any(char::is_control)
        {
            return Err(CashCalculationError::InvalidScope);
        }
        Ok(())
    }
    pub fn compare(&self, other: &Self) -> Result<Ordering, CashCalculationError> {
        self.validate()?;
        other.validate()?;
        if self.effective_ms != other.effective_ms {
            return Ok(self.effective_ms.cmp(&other.effective_ms));
        }
        if self.order_domain != other.order_domain {
            return Err(EventError::AmbiguousOrder.into());
        }
        Ok(self.order.cmp(&other.order))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningCash {
    pub amount: DecimalValue,
    pub evidence: Evidence,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashBalanceSpec {
    pub context: AccountContext,
    #[serde(with = "crate::integer_text")]
    pub known_seq: i64,
    pub from: BusinessPoint,
    pub to: BusinessPoint,
    pub opening: Option<OpeningCash>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashStep {
    pub event_id: String,
    #[serde(with = "crate::integer_text")]
    pub event_seq: i64,
    pub at: BusinessPoint,
    pub amount: DecimalValue,
    pub balance: DecimalValue,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashProjection {
    pub algorithm: String,
    pub context: AccountContext,
    pub from: BusinessPoint,
    pub to: BusinessPoint,
    #[serde(with = "crate::integer_text")]
    pub known_seq: i64,
    pub opening: DecimalValue,
    pub closing: DecimalValue,
    pub steps: Vec<CashStep>,
}
pub fn project_cash(
    journal: &Journal,
    spec: &CashBalanceSpec,
) -> Result<CashProjection, CashCalculationError> {
    spec.context.validate()?;
    if journal.context() != &spec.context || spec.from.compare(&spec.to)? != Ordering::Less {
        return Err(CashCalculationError::InvalidScope);
    }
    if spec.known_seq < 0 || spec.known_seq > journal.records().last().map_or(0, |r| r.seq) {
        return Err(CashCalculationError::FutureKnowledge);
    }
    let opening = spec
        .opening
        .as_ref()
        .ok_or(CashCalculationError::MissingOpening)?;
    opening.evidence.validate()?;
    let mut result = CashProjection {
        algorithm: CASH_BALANCE_VERSION.into(),
        context: spec.context.clone(),
        from: spec.from.clone(),
        to: spec.to.clone(),
        known_seq: spec.known_seq,
        opening: opening.amount,
        closing: opening.amount,
        steps: vec![],
    };
    for record in journal.active_at(spec.known_seq)? {
        let f = record.event.action.fact().ok_or(EventError::Corrupt)?;
        let at = BusinessPoint {
            effective_ms: f.effective_ms,
            order: f.order,
            order_domain: f.order_domain.clone(),
        };
        if at.compare(&spec.from)? != Ordering::Greater
            || at.compare(&spec.to)? == Ordering::Greater
        {
            continue;
        }
        result.closing = result.closing.checked_add_exact(f.amount)?;
        result.steps.push(CashStep {
            event_id: record.event.id.clone(),
            event_seq: record.seq,
            at,
            amount: f.amount,
            balance: result.closing,
        });
    }
    Ok(result)
}
