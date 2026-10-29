//! Human decision declarations remain separate from canonical execution facts.
pub mod staged_purchase;
use crate::{
    decimal::DecimalValue as D,
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    research::DecisionStage,
    trade_executions::{TradeExecution, TradeSide},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Buy,
    Add,
    Hold,
    Reduce,
    Sell,
    Watch,
    Pass,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub currency: String,
    pub listing: String,
    pub listing_revision: u32,
    pub title: String,
    pub stage: DecisionStage,
    pub action: Action,
    pub planned_price: Option<D>,
    pub planned_quantity: Option<D>,
    pub planned_amount: Option<D>,
    pub target_weight: Option<D>,
    pub missing_values: String,
    pub reason: String,
    pub assumptions: String,
    pub risks: String,
    pub invalidation: String,
    pub alternatives: String,
    pub opportunity_cost: String,
    pub validation_ms: i64,
    pub validation_metric: String,
    pub confidence: u8,
    pub revision_reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged_purchase: Option<staged_purchase::Rule>,
}
pub fn validate_body(b: &Body, decision_ms: i64) -> Result<(), String> {
    validate_body_mode(b, decision_ms, false)
}
pub fn validate_ordinary_body(b: &Body, decision_ms: i64) -> Result<(), String> {
    validate_body_mode(b, decision_ms, true)
}
fn validate_body_mode(b: &Body, decision_ms: i64, ordinary: bool) -> Result<(), String> {
    if !crate::accounts::valid_currency_code(&b.currency)
        || if ordinary { !b.listing.is_empty() || b.listing_revision != 0 } else { !crate::identity::valid_id(&b.listing) || b.listing_revision == 0 }
    {
        return Err("计划币种或上市线版本无效".into());
    }
    let text = |s: &str, max| !s.trim().is_empty() && s.len() <= max;
    if !text(&b.title, 480)
        || [
            &b.reason,
            &b.assumptions,
            &b.risks,
            &b.invalidation,
            &b.alternatives,
            &b.opportunity_cost,
            &b.validation_metric,
            &b.revision_reason,
        ]
        .iter()
        .any(|s| !text(s, 8192))
        || b.stage == DecisionStage::ExecutionFact
        || b.confidence > 100
        || decision_ms < 1
        || b.validation_ms <= decision_ms
        || b.validation_ms > crate::trade_executions::MAX_TIME_MS
    {
        return Err("决定正文、阶段、信心度或验证时点无效".into());
    }
    if [b.planned_price, b.planned_quantity, b.planned_amount]
        .iter()
        .flatten()
        .any(|d| d.decimal() <= rust_decimal::Decimal::ZERO)
        || b.target_weight.is_some_and(|d| {
            d.decimal() < rust_decimal::Decimal::ZERO || d.decimal() > rust_decimal::Decimal::ONE
        })
    {
        return Err("计划价格/数量/金额须为正；目标仓位须在0至1之间".into());
    }
    if [
        b.planned_price,
        b.planned_quantity,
        b.planned_amount,
        b.target_weight,
    ]
    .iter()
    .any(Option::is_none)
        && !text(&b.missing_values, 2048)
    {
        return Err("缺失或不适用的计划量值须说明".into());
    }
    if b.missing_values.len() > 2048 {
        return Err("计划量值说明过长".into());
    }
    staged_purchase::budgets(b)?;
    Ok(())
}
pub fn validate_execution(
    b: &Body,
    owner: &str,
    account: &str,
    catalog: &str,
    instrument: &str,
    recorded_ms: i64,
    trades: &[TradeExecution],
    retrospective: bool,
) -> Result<(), String> {
    let side = direction(&b.action).ok_or("持有/观察/放弃不能关联成交")?;
    if b.stage != DecisionStage::Decision || trades.is_empty() || trades.len() > 100 {
        return Err("仅已记录的决定可关联1至100笔规范成交".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    let currency = &trades[0].currency;
    for t in trades {
        t.validate().map_err(|e| e.to_string())?;
        if t.owner != owner
            || t.account != account
            || t.catalog != catalog
            || t.instrument != instrument
            || t.side != side
            || t.currency != *currency
            || t.currency != b.currency
            || t.listing != b.listing
            || t.listing_revision != b.listing_revision
            || t.reverses.is_some()
            || !ids.insert(&t.id)
        {
            return Err("成交身份、账户、证券、方向或重复标识不符".into());
        }
        if t.trade_ms < recorded_ms && !retrospective {
            return Err("成交早于本版日志记录，必须明确确认事后关联".into());
        }
    }
    Ok(())
}
/// Validates a manually linked, independently confirmed fund execution without
/// turning it into a securities trade.  Fund subscriptions and redemptions have
/// different source semantics, so reinvested and cash dividends deliberately do
/// not satisfy a discretionary investment decision.
pub fn validate_fund_execution(
    b: &Body,
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    recorded_ms: i64,
    executions: &[(FundOrder, FundOrderConfirmation)],
    retrospective: bool,
) -> Result<(), String> {
    let expected_kind = match direction(&b.action) {
        Some(TradeSide::Buy) => FundOrderKind::Subscribe,
        Some(TradeSide::Sell) => FundOrderKind::Redeem,
        None => return Err("持有/观察/放弃不能关联基金执行".into()),
    };
    if b.stage != DecisionStage::Decision || executions.is_empty() || executions.len() > 100 {
        return Err("仅已记录的决定可关联1至100笔已确认基金执行".into());
    }
    let mut confirmation_ids = std::collections::BTreeSet::new();
    for (order, confirmation) in executions {
        order.validate().map_err(|error| error.to_string())?;
        confirmation
            .validate_for(order)
            .map_err(|error| error.to_string())?;
        if order.owner != owner
            || order.account != account
            || order.catalog != catalog
            || order.fund != fund
            || order.currency != b.currency
            || order.kind != expected_kind
            || order.reverses.is_some()
            || confirmation.confirmed_shares.is_none()
            || confirmation.confirmed_value.is_none()
            || !confirmation_ids.insert(confirmation.id.clone())
        {
            return Err("基金执行身份、账户、基金、方向、金额或重复标识不符".into());
        }
        if confirmation.confirmation_date_ms < recorded_ms && !retrospective {
            return Err("基金执行早于本版日志记录，必须明确确认事后关联".into());
        }
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actual {
    pub currency: String,
    pub quantity: D,
    pub gross: D,
    pub fee: D,
    pub tax: D,
}
/// Confirmed fund shares and value are intentionally separate from a trade's
/// gross, fee and tax fields.  This prevents an order confirmation from being
/// represented as a synthetic exchange execution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FundActual {
    pub currency: String,
    pub shares: D,
    pub value: D,
}
pub fn summarize(trades: &[TradeExecution], currency: &str) -> Result<Actual, String> {
    if !crate::accounts::valid_currency_code(currency)
        || trades.iter().any(|t| t.currency != currency)
    {
        return Err("实际累计不得混合币种".into());
    }
    let sum = |xs: Vec<D>| D::checked_sum_exact(&xs).map_err(|e| e.to_string());
    let gross = trades
        .iter()
        .map(|t| {
            t.quantity
                .checked_mul_lossless(t.execution_price)
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Actual {
        currency: currency.into(),
        quantity: sum(trades.iter().map(|t| t.quantity).collect())?,
        gross: sum(gross)?,
        fee: sum(trades.iter().map(|t| t.fee).collect())?,
        tax: sum(trades.iter().map(|t| t.tax).collect())?,
    })
}
pub fn summarize_fund_execution(
    executions: &[(FundOrder, FundOrderConfirmation)],
) -> Result<FundActual, String> {
    let Some((first, _)) = executions.first() else {
        return Err("基金执行为空".into());
    };
    if !crate::accounts::valid_currency_code(&first.currency) {
        return Err("基金执行币种无效".into());
    }
    let mut shares = vec![];
    let mut values = vec![];
    for (order, confirmation) in executions {
        order.validate().map_err(|error| error.to_string())?;
        confirmation
            .validate_for(order)
            .map_err(|error| error.to_string())?;
        if order.currency != first.currency {
            return Err("基金执行不得混合币种".into());
        }
        shares.push(
            confirmation
                .confirmed_shares
                .ok_or("基金执行缺已确认份额")?,
        );
        values.push(
            confirmation
                .confirmed_value
                .ok_or("基金执行缺已确认金额")?,
        );
    }
    Ok(FundActual {
        currency: first.currency.clone(),
        shares: D::checked_sum_exact(&shares).map_err(|error| error.to_string())?,
        value: D::checked_sum_exact(&values).map_err(|error| error.to_string())?,
    })
}
pub fn direction(action: &Action) -> Option<TradeSide> {
    match action {
        Action::Buy | Action::Add => Some(TradeSide::Buy),
        Action::Reduce | Action::Sell => Some(TradeSide::Sell),
        _ => None,
    }
}
