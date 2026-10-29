//! Derivable moving-average position and cost projection. No market valuation or cash posting.
use crate::{
    decimal::{DecimalOverflow, DecimalValue},
    trade_executions::{MAX_TIME_MS, TradeExecution, TradeSide},
};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub const COST_BASIS_VERSION: &str = "moving-average-v1-scale16";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionProjection {
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub instrument: String,
    pub currency: String,
    pub as_of_ms: i64,
    pub settled_quantity: DecimalValue,
    pub unsettled_quantity: DecimalValue,
    pub book_cost: DecimalValue,
    pub average_cost: Option<DecimalValue>,
    pub realized_pnl: DecimalValue,
    pub input_fingerprint: String,
    pub input_count: u64,
    pub cost_basis_version: String,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProjectionError {
    #[error("投影输入不属于同一账户、标的和币种，或时间无效")]
    Invalid,
    #[error("卖出数量超过可用持仓")]
    InsufficientQuantity,
    #[error("交易净收入为负或数值无法精确表示")]
    Numeric,
}
fn zero() -> DecimalValue {
    DecimalValue::from_decimal(Decimal::ZERO)
}
fn rounded_div(n: Decimal, d: Decimal) -> Option<Decimal> {
    n.checked_div(d)
        .map(|v| v.round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven))
}
fn checked(v: Option<Decimal>) -> Result<Decimal, ProjectionError> {
    v.ok_or(ProjectionError::Numeric)
}
fn exact_add(a: DecimalValue, b: DecimalValue) -> Result<DecimalValue, ProjectionError> {
    a.checked_add_exact(b)
        .map_err(|_: DecimalOverflow| ProjectionError::Numeric)
}
fn fingerprint(values: &[&TradeExecution]) -> String {
    let mut h = Sha256::new();
    h.update(COST_BASIS_VERSION.as_bytes());
    for v in values {
        h.update(serde_json::to_vec(v).expect("serializable trade"));
    }
    format!("{:x}", h.finalize())
}

pub const COST_BASIS_V2: &str = "moving-average-v2-scale16-final-residual";
pub const COST_BASIS_V3: &str = "moving-average-v3-authorized-integer-actions";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SplitEffect {
    pub id: String,
    pub effective_ms: i64,
    pub numerator: DecimalValue,
    pub denominator: DecimalValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained_cost_numerator: Option<DecimalValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained_cost_denominator: Option<DecimalValue>,
}
pub(crate) fn exact_ratio(
    q: DecimalValue,
    n: DecimalValue,
    d: DecimalValue,
) -> Result<DecimalValue, ProjectionError> {
    if n.decimal() <= Decimal::ZERO || d.decimal() <= Decimal::ZERO {
        return Err(ProjectionError::Numeric);
    }
    let product = q
        .checked_mul_lossless(n)
        .map_err(|_| ProjectionError::Numeric)?;
    let result = DecimalValue::from_decimal(
        product
            .decimal()
            .checked_div(d.decimal())
            .ok_or(ProjectionError::Numeric)?,
    );
    if result
        .checked_mul_lossless(d)
        .map_err(|_| ProjectionError::Numeric)?
        != product
    {
        return Err(ProjectionError::Numeric);
    }
    Ok(result)
}
pub(crate) fn project_actions_at(
    executions: &[TradeExecution],
    business_ms: i64,
    known_ms: i64,
    effects: &[SplitEffect],
) -> Result<PositionProjection, ProjectionError> {
    project_versioned(executions, business_ms, Some(known_ms), Some(effects))
}
pub fn project(
    executions: &[TradeExecution],
    as_of_ms: i64,
) -> Result<PositionProjection, ProjectionError> {
    project_versioned(executions, as_of_ms, None, None)
}
pub fn project_at(
    executions: &[TradeExecution],
    business_ms: i64,
    known_ms: i64,
) -> Result<PositionProjection, ProjectionError> {
    project_versioned(executions, business_ms, Some(known_ms), None)
}
fn project_versioned(
    executions: &[TradeExecution],
    as_of_ms: i64,
    known_ms: Option<i64>,
    effects: Option<&[SplitEffect]>,
) -> Result<PositionProjection, ProjectionError> {
    let Some(first) = executions.first() else {
        return Err(ProjectionError::Invalid);
    };
    if !(0..=MAX_TIME_MS).contains(&as_of_ms) {
        return Err(ProjectionError::Invalid);
    };
    for v in executions {
        v.validate().map_err(|_| ProjectionError::Invalid)?;
        if (
            v.owner.as_str(),
            v.account.as_str(),
            v.catalog.as_str(),
            v.instrument.as_str(),
            v.currency.as_str(),
        ) != (
            first.owner.as_str(),
            first.account.as_str(),
            first.catalog.as_str(),
            first.instrument.as_str(),
            first.currency.as_str(),
        ) {
            return Err(ProjectionError::Invalid);
        }
    }
    let values = if let Some(known) = known_ms {
        crate::trade_executions::active_at(executions, as_of_ms, known)
            .map_err(|_| ProjectionError::Invalid)?
    } else {
        let ids: BTreeSet<_> = executions.iter().map(|v| v.id.as_str()).collect();
        let reversed: BTreeSet<_> = executions
            .iter()
            .filter_map(|v| v.reverses.as_deref())
            .collect();
        if !reversed.is_subset(&ids) {
            return Err(ProjectionError::Invalid);
        };
        let mut values: Vec<_> = executions
            .iter()
            .filter(|v| {
                v.trade_ms <= as_of_ms && !reversed.contains(v.id.as_str()) && v.reverses.is_none()
            })
            .collect();
        values.sort_by_key(|v| (v.trade_ms, v.recorded_ms, &v.id));
        values
    };
    let mut quantity = zero();
    let mut cost = zero();
    let mut realized = zero();
    enum Step<'a> {
        Trade(&'a TradeExecution),
        Split(&'a SplitEffect),
    }
    let mut steps: Vec<_> = values
        .iter()
        .map(|v| (v.trade_ms, Step::Trade(v)))
        .collect();
    let mut seen = BTreeSet::new();
    for e in effects
        .unwrap_or_default()
        .iter()
        .filter(|e| e.effective_ms <= as_of_ms)
    {
        if e.effective_ms < 0
            || !seen.insert(e.effective_ms)
            || values.iter().any(|v| {
                v.trade_ms == e.effective_ms
                    || (v.trade_ms < e.effective_ms && v.settlement_ms >= e.effective_ms)
            })
        {
            return Err(ProjectionError::Invalid);
        }
        steps.push((e.effective_ms, Step::Split(e)));
    }
    steps.sort_by_key(|(time, _)| *time);
    let mut split_delta = zero();
    for (_, step) in steps {
        let v = match step {
            Step::Trade(v) => v,
            Step::Split(e) => {
                let after = if e.numerator == zero() && e.denominator.decimal() > Decimal::ZERO {
                    zero()
                } else {
                    exact_ratio(quantity, e.numerator, e.denominator)?
                };
                if after.decimal().fract() != Decimal::ZERO
                    || quantity.decimal().fract() != Decimal::ZERO
                    || quantity.decimal() <= Decimal::ZERO
                {
                    return Err(ProjectionError::Numeric);
                }
                split_delta = exact_add(
                    split_delta,
                    after
                        .checked_sub_exact(quantity)
                        .map_err(|_| ProjectionError::Numeric)?,
                )?;
                quantity = after;
                match (e.retained_cost_numerator, e.retained_cost_denominator) {
                    (Some(numerator), Some(denominator)) => {
                        if numerator.decimal() < Decimal::ZERO
                            || numerator.decimal() >= denominator.decimal()
                        {
                            return Err(ProjectionError::Numeric);
                        }
                        cost = if numerator == zero() && denominator.decimal() > Decimal::ZERO {
                            zero()
                        } else {
                            exact_ratio(cost, numerator, denominator)?
                        };
                    }
                    (None, None) => {}
                    _ => return Err(ProjectionError::Invalid),
                }
                continue;
            }
        };
        let gross = if known_ms.is_some() {
            v.quantity
                .checked_mul_lossless(v.execution_price)
                .map_err(|_| ProjectionError::Numeric)?
        } else {
            DecimalValue::from_decimal(checked(
                v.quantity
                    .decimal()
                    .checked_mul(v.execution_price.decimal()),
            )?)
        };
        let charges = exact_add(v.fee, v.tax)?;
        match v.side {
            TradeSide::Buy => {
                quantity = exact_add(quantity, v.quantity)?;
                cost = exact_add(cost, exact_add(gross, charges)?)?
            }
            TradeSide::Sell => {
                if v.quantity.decimal() > quantity.decimal() {
                    return Err(ProjectionError::InsufficientQuantity);
                }
                let average = rounded_div(cost.decimal(), quantity.decimal())
                    .ok_or(ProjectionError::Numeric)?;
                let allocated = if known_ms.is_some() {
                    if v.quantity == quantity {
                        cost
                    } else {
                        DecimalValue::from_decimal(average)
                            .checked_mul_lossless(v.quantity)
                            .map_err(|_| ProjectionError::Numeric)?
                    }
                } else {
                    DecimalValue::from_decimal(checked(average.checked_mul(v.quantity.decimal()))?)
                };
                if known_ms.is_some()
                    && (allocated.decimal() < Decimal::ZERO || allocated.decimal() > cost.decimal())
                {
                    return Err(ProjectionError::Numeric);
                }
                let proceeds = exact_add(
                    gross,
                    zero()
                        .checked_sub_exact(charges)
                        .map_err(|_| ProjectionError::Numeric)?,
                )?;
                if proceeds.decimal() < Decimal::ZERO {
                    return Err(ProjectionError::Numeric);
                }
                quantity = quantity
                    .checked_sub_exact(v.quantity)
                    .map_err(|_| ProjectionError::Numeric)?;
                cost = cost
                    .checked_sub_exact(allocated)
                    .map_err(|_| ProjectionError::Numeric)?;
                realized = exact_add(
                    realized,
                    proceeds
                        .checked_sub_exact(allocated)
                        .map_err(|_| ProjectionError::Numeric)?,
                )?
            }
        }
    }
    let mut settled = zero();
    let mut unsettled = zero();
    for v in &values {
        let target = if v.settlement_ms <= as_of_ms {
            &mut settled
        } else {
            &mut unsettled
        };
        *target = match v.side {
            TradeSide::Buy => exact_add(*target, v.quantity)?,
            TradeSide::Sell => target
                .checked_sub_exact(v.quantity)
                .map_err(|_| ProjectionError::Numeric)?,
        };
    }
    settled = exact_add(settled, split_delta)?;
    Ok(PositionProjection {
        owner: first.owner.clone(),
        account: first.account.clone(),
        catalog: first.catalog.clone(),
        instrument: first.instrument.clone(),
        currency: first.currency.clone(),
        as_of_ms,
        settled_quantity: settled,
        unsettled_quantity: unsettled,
        book_cost: cost,
        average_cost: if quantity.decimal().is_zero() {
            None
        } else {
            Some(DecimalValue::from_decimal(
                rounded_div(cost.decimal(), quantity.decimal()).ok_or(ProjectionError::Numeric)?,
            ))
        },
        realized_pnl: realized,
        input_fingerprint: if let Some(effects) = effects {
            crate::research::fingerprint(&(COST_BASIS_V3, as_of_ms, known_ms, &values, effects))
        } else if let Some(known) = known_ms {
            let mut visible: Vec<_> = executions
                .iter()
                .filter(|v| v.recorded_ms <= known)
                .collect();
            visible.sort_by_key(|v| &v.id);
            format!(
                "{:x}",
                Sha256::digest(
                    serde_json::to_vec(&(COST_BASIS_V2, as_of_ms, known, visible))
                        .expect("serializable trades")
                )
            )
        } else {
            fingerprint(&values)
        },
        input_count: values.len() as u64,
        cost_basis_version: if effects.is_some() {
            COST_BASIS_V3
        } else if known_ms.is_some() {
            COST_BASIS_V2
        } else {
            COST_BASIS_VERSION
        }
        .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(clippy::too_many_arguments)]
    fn trade(
        id: u32,
        side: TradeSide,
        qty: &str,
        price: &str,
        fee: &str,
        tax: &str,
        at: i64,
        settlement: i64,
    ) -> TradeExecution {
        TradeExecution {
            id: format!("{id:032x}"),
            owner: format!("{:032x}", 1),
            account: format!("{:032x}", 2),
            catalog: format!("{:032x}", 3),
            instrument: format!("{:032x}", 4),
            listing: format!("{:032x}", 5),
            listing_revision: 1,
            side,
            quantity: qty.parse().unwrap(),
            execution_price: price.parse().unwrap(),
            fee: fee.parse().unwrap(),
            tax: tax.parse().unwrap(),
            currency: "USD".into(),
            trade_ms: at,
            settlement_ms: settlement,
            recorded_ms: at + 100,
            source: "golden".into(),
            dedup_id: format!("{id}"),
            source_version: "v1".into(),
            reverses: None,
        }
    }
    #[test]
    fn golden_moving_average_buy_sell_and_charges() {
        let rows = [
            trade(1, TradeSide::Buy, "100", "100", "10", "0", 10, 11),
            trade(2, TradeSide::Buy, "100", "120", "10", "0", 20, 21),
            trade(3, TradeSide::Sell, "50", "130", "5", "5", 30, 40),
        ];
        let out = project(&rows, 50).unwrap();
        assert_eq!(out.book_cost.to_string(), "16515");
        assert_eq!(out.average_cost.unwrap().to_string(), "110.1");
        assert_eq!(out.realized_pnl.to_string(), "985");
        assert_eq!(out.settled_quantity.to_string(), "150");
        assert_eq!(out.unsettled_quantity.to_string(), "0");
    }
    #[test]
    fn oversell_reversal_and_late_records_are_explicit() {
        let buy = trade(1, TradeSide::Buy, "1", "10", "0", "0", 10, 11);
        let sell = trade(2, TradeSide::Sell, "2", "10", "0", "0", 20, 21);
        assert_eq!(
            project(&[buy.clone(), sell], 30),
            Err(ProjectionError::InsufficientQuantity)
        );
        let mut reversal = trade(3, TradeSide::Buy, "1", "10", "0", "0", 30, 31);
        reversal.reverses = Some(buy.id.clone());
        let late = trade(4, TradeSide::Buy, "2", "20", "0", "0", 5, 6);
        let out = project(&[buy, reversal, late], 40).unwrap();
        assert_eq!(out.book_cost.to_string(), "40");
        assert_eq!(out.input_count, 1);
    }
}
