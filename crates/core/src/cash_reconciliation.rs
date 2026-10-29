//! Declared balance evidence and deterministic reconciliation; never an adjustment journal.
use crate::{
    decimal::{DecimalOverflow, DecimalValue},
    events::{AccountContext, Evidence},
    identity::valid_id,
    trade_cash_effects::{SettlementStatus, TradeCashEffect},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BalanceConfidence {
    Confirmed,
    Estimated,
    Conflict,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredCashBalance {
    pub id: String,
    pub context: AccountContext,
    pub amount: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub effective_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
    pub confidence: BalanceConfidence,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Reconciliation {
    Matched {
        derived: DecimalValue,
    },
    Difference {
        derived: DecimalValue,
        stated: DecimalValue,
        difference: DecimalValue,
    },
    Unknown {
        reason: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReconciliationError {
    #[error("声明余额或对账范围无效")]
    Invalid,
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
}
impl DeclaredCashBalance {
    pub fn validate(&self) -> Result<(), ReconciliationError> {
        self.context
            .validate()
            .map_err(|_| ReconciliationError::Invalid)?;
        self.evidence
            .validate()
            .map_err(|_| ReconciliationError::Invalid)?;
        if !valid_id(&self.id)
            || !(0..=253_402_300_799_999).contains(&self.effective_ms)
            || !(0..=253_402_300_799_999).contains(&self.recorded_ms)
        {
            return Err(ReconciliationError::Invalid);
        }
        Ok(())
    }
}
pub fn reconcile(
    opening: &DeclaredCashBalance,
    stated: &DeclaredCashBalance,
    cutoff_ms: i64,
    effects: &[TradeCashEffect],
) -> Result<Reconciliation, ReconciliationError> {
    opening.validate()?;
    stated.validate()?;
    if opening.context != stated.context
        || opening.effective_ms > cutoff_ms
        || stated.effective_ms != cutoff_ms
    {
        return Err(ReconciliationError::Invalid);
    }
    if opening.confidence != BalanceConfidence::Confirmed
        || stated.confidence != BalanceConfidence::Confirmed
    {
        return Ok(Reconciliation::Unknown {
            reason: "declared_balance_not_confirmed".into(),
        });
    }
    let mut derived = opening.amount;
    for effect in effects {
        if effect.settlement_ms > cutoff_ms || effect.status != SettlementStatus::Settled {
            return Ok(Reconciliation::Unknown {
                reason: "trade_settlement_not_reconciled".into(),
            });
        }
        derived = derived.checked_add_exact(effect.amount)?;
    }
    compare_derived(derived, stated.amount)
}
pub fn compare_derived(
    derived: DecimalValue,
    stated: DecimalValue,
) -> Result<Reconciliation, ReconciliationError> {
    let difference = derived.checked_sub_exact(stated)?;
    Ok(if difference.decimal().is_zero() {
        Reconciliation::Matched { derived }
    } else {
        Reconciliation::Difference {
            derived,
            stated,
            difference,
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn balance(id: u32, time: i64, amount: &str) -> DeclaredCashBalance {
        DeclaredCashBalance {
            id: format!("{id:032x}"),
            context: AccountContext {
                owner: format!("{:032x}", 1),
                account: format!("{:032x}", 2),
                currency: "USD".into(),
            },
            amount: amount.parse().unwrap(),
            effective_ms: time,
            recorded_ms: time,
            evidence: Evidence {
                source: "golden".into(),
                natural_key: id.to_string(),
                version: "v1".into(),
                raw: vec![1],
            },
            confidence: BalanceConfidence::Confirmed,
        }
    }
    #[test]
    fn reconciliation_reports_difference_without_adjustment() {
        let open = balance(1, 1, "100");
        let stated = balance(2, 10, "90");
        let effect = TradeCashEffect {
            trade_id: format!("{:032x}", 3),
            settlement_ms: 5,
            amount: "-10".parse().unwrap(),
            status: SettlementStatus::Settled,
        };
        assert_eq!(
            reconcile(&open, &stated, 10, &[effect]).unwrap(),
            Reconciliation::Matched {
                derived: "90".parse().unwrap()
            }
        );
        let mut mismatch = stated.clone();
        mismatch.amount = "91".parse().unwrap();
        assert!(matches!(
            reconcile(&open, &mismatch, 10, &[]).unwrap(),
            Reconciliation::Difference { .. }
        ));
        let pending = TradeCashEffect {
            trade_id: format!("{:032x}", 4),
            settlement_ms: 10,
            amount: "0".parse().unwrap(),
            status: SettlementStatus::PendingSettlement,
        };
        assert!(matches!(
            reconcile(&open, &stated, 10, &[pending]).unwrap(),
            Reconciliation::Unknown { .. }
        ));
    }
}
