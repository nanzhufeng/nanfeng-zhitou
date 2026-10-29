//! Derivable original-currency settlement cash effects from trade executions; never cash journal facts.
use crate::{
    decimal::{DecimalOverflow, DecimalValue},
    trade_executions::{MAX_TIME_MS, TradeExecution, TradeSide},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettlementStatus {
    Settled,
    PendingSettlement,
    InsufficientCash,
    ReconciliationBlocked,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCashEffect {
    pub trade_id: String,
    pub settlement_ms: i64,
    pub amount: DecimalValue,
    pub status: SettlementStatus,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TradeCashError {
    #[error("交易不属于同一账户和原币种，或结算时点无效")]
    Invalid,
    #[error("缺少明确可用现金，不能生成已结算余额")]
    MissingOpening,
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCashAmount {
    pub trade_id: String,
    pub settlement_ms: i64,
    pub amount: DecimalValue,
    pub effective_by_cutoff: bool,
}
/// Trade settlement effects only; these do not assert an actual cash balance.
pub fn amounts_at(
    executions: &[TradeExecution],
    business_ms: i64,
    known_ms: i64,
) -> Result<Vec<TradeCashAmount>, TradeCashError> {
    let rows = crate::trade_executions::active_at(executions, business_ms, known_ms)
        .map_err(|_| TradeCashError::Invalid)?;
    let mut out = vec![];
    for t in rows {
        let gross = t.quantity.checked_mul_lossless(t.execution_price)?;
        let charges = t.fee.checked_add_exact(t.tax)?;
        let amount = match t.side {
            TradeSide::Buy => zero().checked_sub_exact(gross.checked_add_exact(charges)?)?,
            TradeSide::Sell => {
                let p = gross.checked_sub_exact(charges)?;
                if p.decimal() < rust_decimal::Decimal::ZERO {
                    return Err(TradeCashError::Invalid);
                }
                p
            }
        };
        out.push(TradeCashAmount {
            trade_id: t.id.clone(),
            settlement_ms: t.settlement_ms,
            amount,
            effective_by_cutoff: t.settlement_ms <= business_ms,
        });
    }
    out.sort_by(|a, b| (a.settlement_ms, &a.trade_id).cmp(&(b.settlement_ms, &b.trade_id)));
    Ok(out)
}
pub fn derive(
    executions: &[TradeExecution],
    as_of_ms: i64,
    opening: Option<DecimalValue>,
) -> Result<Vec<TradeCashEffect>, TradeCashError> {
    let Some(first) = executions.first() else {
        return Ok(vec![]);
    };
    if !(0..=MAX_TIME_MS).contains(&as_of_ms) {
        return Err(TradeCashError::Invalid);
    };
    for v in executions {
        v.validate().map_err(|_| TradeCashError::Invalid)?;
        if (v.owner.as_str(), v.account.as_str(), v.currency.as_str())
            != (
                first.owner.as_str(),
                first.account.as_str(),
                first.currency.as_str(),
            )
        {
            return Err(TradeCashError::Invalid);
        }
    }
    let ids: BTreeSet<_> = executions.iter().map(|v| v.id.as_str()).collect();
    let reversed: BTreeSet<_> = executions
        .iter()
        .filter_map(|v| v.reverses.as_deref())
        .collect();
    if !reversed.is_subset(&ids) {
        return Err(TradeCashError::Invalid);
    };
    let mut rows: Vec<_> = executions
        .iter()
        .filter(|v| v.reverses.is_none() && !reversed.contains(v.id.as_str()))
        .collect();
    rows.sort_by_key(|v| (v.settlement_ms, v.recorded_ms, &v.id));
    let mut cash = opening.ok_or(TradeCashError::MissingOpening)?;
    let mut out = vec![];
    let mut blocked = false;
    for v in rows {
        let gross = DecimalValue::from_decimal(
            v.quantity
                .decimal()
                .checked_mul(v.execution_price.decimal())
                .ok_or(TradeCashError::Invalid)?,
        );
        let charges = v.fee.checked_add_exact(v.tax)?;
        let amount = match v.side {
            TradeSide::Buy => zero().checked_sub_exact(gross.checked_add_exact(charges)?)?,
            TradeSide::Sell => gross.checked_sub_exact(charges)?,
        };
        let status = if v.settlement_ms > as_of_ms {
            SettlementStatus::PendingSettlement
        } else if blocked {
            SettlementStatus::ReconciliationBlocked
        } else if cash.checked_add_exact(amount)?.decimal() < rust_decimal::Decimal::ZERO {
            blocked = true;
            SettlementStatus::InsufficientCash
        } else {
            cash = cash.checked_add_exact(amount)?;
            SettlementStatus::Settled
        };
        out.push(TradeCashEffect {
            trade_id: v.id.clone(),
            settlement_ms: v.settlement_ms,
            amount,
            status,
        });
    }
    Ok(out)
}
fn zero() -> DecimalValue {
    DecimalValue::from_decimal(rust_decimal::Decimal::ZERO)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn t(id: u32, side: TradeSide) -> TradeExecution {
        TradeExecution {
            id: format!("{id:032x}"),
            owner: format!("{:032x}", 1),
            account: format!("{:032x}", 2),
            catalog: format!("{:032x}", 3),
            instrument: format!("{:032x}", 4),
            listing: format!("{:032x}", 5),
            listing_revision: 1,
            side,
            quantity: "2".parse().unwrap(),
            execution_price: "10".parse().unwrap(),
            fee: "1".parse().unwrap(),
            tax: "1".parse().unwrap(),
            currency: "USD".into(),
            trade_ms: 1,
            settlement_ms: i64::from(id),
            recorded_ms: 10,
            source: "golden".into(),
            dedup_id: id.to_string(),
            source_version: "v1".into(),
            reverses: None,
        }
    }
    #[test]
    fn golden_settlement_effects_never_create_cash() {
        let b = t(2, TradeSide::Buy);
        let s = t(3, TradeSide::Sell);
        let got = derive(&[b, s], 5, Some("25".parse().unwrap())).unwrap();
        assert_eq!(got[0].amount.to_string(), "-22");
        assert_eq!(got[0].status, SettlementStatus::Settled);
        assert_eq!(got[1].amount.to_string(), "18");
        assert_eq!(got[1].status, SettlementStatus::Settled);
        let insufficient = derive(
            &[t(2, TradeSide::Buy), t(3, TradeSide::Sell)],
            5,
            Some("21".parse().unwrap()),
        )
        .unwrap();
        assert_eq!(insufficient[0].status, SettlementStatus::InsufficientCash);
        assert_eq!(
            insufficient[1].status,
            SettlementStatus::ReconciliationBlocked
        );
    }
    #[test]
    fn replay_orders_by_settlement_and_removes_both_sides_of_a_reversal() {
        let mut late = t(4, TradeSide::Sell);
        late.settlement_ms = 1;
        late.recorded_ms = 99;
        let mut original = t(2, TradeSide::Buy);
        original.settlement_ms = 2;
        let mut reversal = t(3, TradeSide::Buy);
        reversal.settlement_ms = 3;
        reversal.reverses = Some(original.id.clone());
        let pending = t(8, TradeSide::Buy);
        let late_id = late.id.clone();
        let pending_id = pending.id.clone();
        let effects = derive(
            &[original, late, reversal, pending],
            5,
            Some("100".parse().unwrap()),
        )
        .unwrap();
        assert_eq!(
            effects
                .iter()
                .map(|v| v.trade_id.as_str())
                .collect::<Vec<_>>(),
            vec![late_id.as_str(), pending_id.as_str()]
        );
        assert_eq!(effects[0].status, SettlementStatus::Settled);
        assert_eq!(effects[1].status, SettlementStatus::PendingSettlement);
        assert!(matches!(
            derive(&[t(1, TradeSide::Buy)], 5, None),
            Err(TradeCashError::MissingOpening)
        ));
    }
}
