//! Read-only original-currency view. Trade effects remain derived, never cash facts.
use crate::{
    cash_projection::{CashBalanceSpec, project_cash},
    decimal::DecimalValue,
    events::Journal,
    position_projection::{PositionProjection, project_at},
    trade_cash_effects::{TradeCashAmount, amounts_at},
    trade_executions::TradeExecution,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize)]
pub struct LocalLedgerView {
    pub cash: DecimalValue,
    pub cash_fact_balance: DecimalValue,
    pub trade_effects: Vec<TradeCashAmount>,
    pub positions: Vec<PositionProjection>,
}

pub fn read(
    journal: &Journal,
    spec: &CashBalanceSpec,
    trades: &[TradeExecution],
    known_ms: i64,
) -> Result<LocalLedgerView, String> {
    if trades.iter().any(|t| {
        t.owner != spec.context.owner
            || t.account != spec.context.account
            || t.currency != spec.context.currency
            || t.trade_ms <= spec.from.effective_ms
    }) {
        return Err("交易与账户、币种或期初区间不匹配".into());
    }
    let projection = project_cash(journal, spec).map_err(|e| e.to_string())?;
    let effects = amounts_at(trades, spec.to.effective_ms, known_ms).map_err(|e| e.to_string())?;
    let mut amounts = vec![projection.closing];
    amounts.extend(
        effects
            .iter()
            .filter(|e| e.effective_by_cutoff)
            .map(|e| e.amount),
    );
    let cash = DecimalValue::checked_sum_exact(&amounts).map_err(|e| e.to_string())?;
    let mut groups = BTreeMap::new();
    for trade in trades {
        groups
            .entry((&trade.catalog, &trade.instrument))
            .or_insert_with(Vec::new)
            .push(trade.clone());
    }
    let positions = groups
        .values()
        .map(|v| project_at(v, spec.to.effective_ms, known_ms).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(LocalLedgerView {
        cash,
        cash_fact_balance: projection.closing,
        trade_effects: effects,
        positions,
    })
}
