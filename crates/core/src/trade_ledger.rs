//! Unified deterministic trade ledger state; facts remain in their source journals.
use crate::{
    cash_reconciliation::{DeclaredCashBalance, Reconciliation, ReconciliationError, reconcile},
    events::AccountContext,
    position_projection::{PositionProjection, ProjectionError, project},
    trade_cash_effects::{TradeCashEffect, TradeCashError, derive},
    trade_executions::TradeExecution,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
pub const TRADE_LEDGER_VERSION: &str = "trade-ledger-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeLedger {
    pub version: String,
    pub context: AccountContext,
    #[serde(with = "crate::integer_text")]
    pub cutoff_ms: i64,
    pub positions: Vec<PositionProjection>,
    pub cash_effects: Vec<TradeCashEffect>,
    pub reconciliation: Reconciliation,
    pub input_fingerprint: String,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TradeLedgerError {
    #[error("交易账本账户、币种、截点或余额事实不一致")]
    Invalid,
    #[error(transparent)]
    Position(#[from] ProjectionError),
    #[error(transparent)]
    Cash(#[from] TradeCashError),
    #[error(transparent)]
    Reconciliation(#[from] ReconciliationError),
}
fn hash<T: Serialize>(v: &T) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(v).expect("serializable ledger"))
    )
}
pub fn replay(
    context: &AccountContext,
    cutoff_ms: i64,
    trades: &[TradeExecution],
    opening: &DeclaredCashBalance,
    stated: &DeclaredCashBalance,
) -> Result<TradeLedger, TradeLedgerError> {
    context.validate().map_err(|_| TradeLedgerError::Invalid)?;
    opening.validate()?;
    stated.validate()?;
    if &opening.context != context
        || &stated.context != context
        || opening.effective_ms > cutoff_ms
        || stated.effective_ms != cutoff_ms
    {
        return Err(TradeLedgerError::Invalid);
    }
    if trades.iter().any(|v| {
        v.owner != context.owner || v.account != context.account || v.currency != context.currency
    }) {
        return Err(TradeLedgerError::Invalid);
    }
    let mut groups: BTreeMap<(String, String), Vec<TradeExecution>> = BTreeMap::new();
    for t in trades {
        groups
            .entry((t.catalog.clone(), t.instrument.clone()))
            .or_default()
            .push(t.clone())
    }
    let mut positions = vec![];
    for (_, rows) in groups {
        positions.push(project(&rows, cutoff_ms)?)
    }
    let cash_effects = derive(trades, cutoff_ms, Some(opening.amount))?;
    let reconciliation = reconcile(opening, stated, cutoff_ms, &cash_effects)?;
    let input_fingerprint = hash(&(
        TRADE_LEDGER_VERSION,
        context,
        cutoff_ms,
        trades,
        opening,
        stated,
    ));
    Ok(TradeLedger {
        version: TRADE_LEDGER_VERSION.into(),
        context: context.clone(),
        cutoff_ms,
        positions,
        cash_effects,
        reconciliation,
        input_fingerprint,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        cash_reconciliation::BalanceConfidence, events::Evidence, trade_executions::TradeSide,
    };
    fn id(n: u32) -> String {
        format!("{n:032x}")
    }
    fn b(n: u32, time: i64, amount: &str) -> DeclaredCashBalance {
        DeclaredCashBalance {
            id: id(n),
            context: AccountContext {
                owner: id(1),
                account: id(2),
                currency: "USD".into(),
            },
            amount: amount.parse().unwrap(),
            effective_ms: time,
            recorded_ms: time,
            evidence: Evidence {
                source: "golden".into(),
                natural_key: n.to_string(),
                version: "v1".into(),
                raw: vec![1],
            },
            confidence: BalanceConfidence::Confirmed,
        }
    }
    fn t() -> TradeExecution {
        TradeExecution {
            id: id(3),
            owner: id(1),
            account: id(2),
            catalog: id(4),
            instrument: id(5),
            listing: id(6),
            listing_revision: 1,
            side: TradeSide::Buy,
            quantity: "1".parse().unwrap(),
            execution_price: "10".parse().unwrap(),
            fee: "0".parse().unwrap(),
            tax: "0".parse().unwrap(),
            currency: "USD".into(),
            trade_ms: 2,
            settlement_ms: 3,
            recorded_ms: 4,
            source: "golden".into(),
            dedup_id: "x".into(),
            source_version: "v1".into(),
            reverses: None,
        }
    }
    #[test]
    fn golden_replay_is_repeatable() {
        let c = b(1, 1, "100").context;
        let first = replay(&c, 10, &[t()], &b(1, 1, "100"), &b(2, 10, "90")).unwrap();
        let second = replay(&c, 10, &[t()], &b(1, 1, "100"), &b(2, 10, "90")).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.positions.len(), 1);
        assert!(matches!(
            first.reconciliation,
            Reconciliation::Matched { .. }
        ));
    }
}
