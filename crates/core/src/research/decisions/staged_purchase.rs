//! User-declared price/budget stages; never executable orders or inferred trade allocations.
use super::{Action, Body, D, DecisionStage};
use crate::certified_math::Rat;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

pub const VERSION: &str = "price-budget-tranches-v1";
/// Compare original-currency prices exactly; a breach is review information, not a write veto.
pub fn exceeds_price_cap(price: D, cap: D) -> bool {
    price.decimal() > cap.decimal()
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tranche {
    pub allocation: D,
    pub max_price: D,
    pub condition: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub version: String,
    pub tranches: Vec<Tranche>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub allocation: D,
    /// Same currency as the decision's gross planned amount; excludes fees and tax.
    pub amount: D,
    pub max_price: D,
    pub condition: String,
}
pub fn budgets(body: &Body) -> Result<Option<Vec<Budget>>, String> {
    let Some(rule) = &body.staged_purchase else { return Ok(None) };
    if rule.version != VERSION || !(2..=10).contains(&rule.tranches.len())
        || !matches!(body.action, Action::Buy | Action::Add)
        || !matches!(body.stage, DecisionStage::Plan | DecisionStage::Decision)
    {
        return Err("分批规则仅支持2至10批的买入或加仓计划／决定及明确版本".into());
    }
    let total = body.planned_amount.filter(|value| value.decimal() > Decimal::ZERO)
        .ok_or("分批规则须声明正的不含费税总计划金额")?;
    let capacity = |_| "分批预算超出精确算术容量，不允许舍入补差".to_string();
    let mut allocation = Rat::int(0);
    let mut allocated = Rat::int(0);
    let mut rows = Vec::with_capacity(rule.tranches.len());
    for row in &rule.tranches {
        if row.allocation.decimal() <= Decimal::ZERO || row.allocation.decimal() > Decimal::ONE
            || row.max_price.decimal() <= Decimal::ZERO
            || row.condition.trim().is_empty() || row.condition.len() > 2048
        {
            return Err("每批须有正的预算比例、同币种价格上限及验证条件".into());
        }
        let ratio = Rat::decimal(row.allocation);
        allocation = allocation.add(&ratio).map_err(capacity)?;
        let expected = Rat::decimal(total).mul(&ratio).map_err(capacity)?;
        let amount = total.decimal().checked_mul(row.allocation.decimal())
            .map(D::from_decimal).ok_or_else(|| capacity("decimal_capacity"))?;
        if amount.decimal() <= Decimal::ZERO || Rat::decimal(amount) != expected {
            return Err(capacity("decimal_rounding"));
        }
        allocated = allocated.add(&expected).map_err(capacity)?;
        rows.push(Budget { allocation: row.allocation, amount, max_price: row.max_price, condition: row.condition.clone() });
    }
    if allocation != Rat::int(1) || allocated != Rat::decimal(total) {
        return Err("各批预算比例必须精确合计1，预算必须回勾总计划金额".into());
    }
    Ok(Some(rows))
}
