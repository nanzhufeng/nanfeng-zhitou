//! Confirmed term-deposit principal and settlement. No speculative interest accrual.
use crate::{
    decimal::{DecimalOverflow, DecimalValue},
    events::{AccountContext, Evidence, valid_id},
};
use serde::{Deserialize, Serialize};

const MAX_TIME_MS: i64 = 253_402_300_799_999;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    pub id: String,
    pub context: AccountContext,
    pub principal: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub opened_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub maturity_ms: i64,
    pub funding_cash_root: String,
    pub evidence: Evidence,
}

/// An append-only correction of the contract date; cash and principal are unchanged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaturityRevision {
    pub id: String,
    pub deposit_id: String,
    pub previous_revision: String,
    #[serde(with = "crate::integer_text")]
    pub previous_maturity_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub maturity_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
}

/// A reviewed, append-only replacement of an unsettled deposit's manual cash funding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundingRevision {
    pub id: String,
    pub deposit_id: String,
    pub previous_revision: String,
    pub previous_principal: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub previous_opened_ms: i64,
    pub previous_cash_root: String,
    pub principal: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub opened_ms: i64,
    pub funding_cash_root: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
}

/// One reviewed replacement of both cash roots for a settled manual deposit.
/// Interest, tax, penalty, maturity and settlement kind remain in their own histories.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettledCashCorrection {
    pub id: String,
    pub deposit_id: String,
    pub previous_revision: String,
    pub previous_principal: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub previous_opened_ms: i64,
    pub previous_funding_cash_root: String,
    #[serde(with = "crate::integer_text")]
    pub previous_settled_ms: i64,
    pub previous_receipt_cash_root: String,
    pub principal: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub opened_ms: i64,
    pub funding_cash_root: String,
    #[serde(with = "crate::integer_text")]
    pub settled_ms: i64,
    pub receipt_cash_root: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
}

/// A root resolved from the active, confirmed cash journal by the storage layer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashRoot {
    pub id: String,
    pub context: AccountContext,
    pub amount: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub effective_ms: i64,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettlementKind {
    Matured,
    EarlyWithdrawal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settlement {
    pub id: String,
    pub deposit_id: String,
    pub kind: SettlementKind,
    #[serde(with = "crate::integer_text")]
    pub settled_ms: i64,
    pub interest: DecimalValue,
    pub tax: DecimalValue,
    pub penalty: DecimalValue,
    pub receipt_cash_root: String,
    pub evidence: Evidence,
}

/// Append-only correction of gross interest, tax, and penalty against one receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementAllocationRevision {
    pub id: String,
    pub deposit_id: String,
    pub previous_revision: String,
    pub previous_interest: DecimalValue,
    pub previous_tax: DecimalValue,
    pub previous_penalty: DecimalValue,
    pub interest: DecimalValue,
    pub tax: DecimalValue,
    pub penalty: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepositStatus {
    Active,
    MaturedAwaitingReceipt,
    ClosedMatured,
    ClosedEarly,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    pub status: DepositStatus,
    pub outstanding_principal: DecimalValue,
    pub actual_interest: Option<DecimalValue>,
    pub net_interest: Option<DecimalValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DepositError {
    #[error("定期存款与现金证据不一致或字段无效")]
    Invalid,
    #[error("定期存款金额运算超出精确范围")]
    Overflow,
}

impl From<DecimalOverflow> for DepositError {
    fn from(_: DecimalOverflow) -> Self {
        Self::Overflow
    }
}

fn valid_time(ms: i64) -> bool {
    (0..=MAX_TIME_MS).contains(&ms)
}

fn nonnegative(value: DecimalValue) -> bool {
    !value.decimal().is_sign_negative() || value.decimal().is_zero()
}

/// Storage must resolve both roots from the confirmed journal, not caller-supplied claims.
pub fn project(
    terms: &Terms,
    funding: &CashRoot,
    settlement: Option<&Settlement>,
    receipt: Option<&CashRoot>,
    as_of_ms: i64,
) -> Result<Projection, DepositError> {
    let zero: DecimalValue = "0".parse().expect("static decimal");
    if !valid_id(&terms.id)
        || !valid_id(&terms.funding_cash_root)
        || terms.context.validate().is_err()
        || terms.evidence.validate().is_err()
        || !terms.principal.is_positive()
        || !valid_time(terms.opened_ms)
        || !valid_time(terms.maturity_ms)
        || !valid_time(as_of_ms)
        || terms.maturity_ms <= terms.opened_ms
        || as_of_ms < terms.opened_ms
        || !valid_id(&funding.id)
        || funding.context != terms.context
        || funding.id != terms.funding_cash_root
        || !funding.active
        || funding.effective_ms != terms.opened_ms
        || funding.amount != zero.checked_sub_exact(terms.principal)?
    {
        return Err(DepositError::Invalid);
    }

    match (settlement, receipt) {
        (None, None) => Ok(Projection {
            status: if as_of_ms >= terms.maturity_ms {
                DepositStatus::MaturedAwaitingReceipt
            } else {
                DepositStatus::Active
            },
            outstanding_principal: terms.principal,
            actual_interest: None,
            net_interest: None,
        }),
        (Some(end), Some(cash)) => {
            if !valid_id(&end.id)
                || end.id == terms.id
                || end.deposit_id != terms.id
                || end.evidence.validate().is_err()
                || !valid_time(end.settled_ms)
                || end.settled_ms < terms.opened_ms
                || end.settled_ms > as_of_ms
                || !nonnegative(end.interest)
                || !nonnegative(end.tax)
                || !nonnegative(end.penalty)
                || !valid_id(&end.receipt_cash_root)
                || end.receipt_cash_root == funding.id
                || !valid_id(&cash.id)
                || cash.id != end.receipt_cash_root
                || cash.context != terms.context
                || !cash.active
                || cash.effective_ms != end.settled_ms
                || matches!(end.kind, SettlementKind::Matured) && end.settled_ms < terms.maturity_ms
                || matches!(end.kind, SettlementKind::EarlyWithdrawal)
                    && end.settled_ms >= terms.maturity_ms
            {
                return Err(DepositError::Invalid);
            }
            let net = end
                .interest
                .checked_sub_exact(end.tax)?
                .checked_sub_exact(end.penalty)?;
            let expected = terms.principal.checked_add_exact(net)?;
            if !expected.is_positive() || cash.amount != expected {
                return Err(DepositError::Invalid);
            }
            Ok(Projection {
                status: match end.kind {
                    SettlementKind::Matured => DepositStatus::ClosedMatured,
                    SettlementKind::EarlyWithdrawal => DepositStatus::ClosedEarly,
                },
                outstanding_principal: zero,
                actual_interest: Some(end.interest),
                net_interest: Some(net),
            })
        }
        _ => Err(DepositError::Invalid),
    }
}
