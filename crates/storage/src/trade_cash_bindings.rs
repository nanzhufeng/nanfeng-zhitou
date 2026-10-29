//! Immutable manual associations between settled trade cash effects and existing cash facts.
use crate::{
    accounts, events, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    accounts::AccountState,
    events::AccountContext,
    trade_cash_reconciliation::{
        self as core, BindingAction, BindingEvent, ReconciliationError, Report,
    },
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("trade_cash_bindings.sql");
const SELECT: &str = "SELECT id,owner,account,currency,recorded_ms,action_kind,trade_event,cash_root,target,event_json,event_sha256 FROM trade_cash_binding_events";

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ReconciliationError),
    #[error(transparent)]
    Trade(#[from] trade_executions::TradeStoreError),
    #[error(transparent)]
    Fx(#[from] crate::fx_reporting::StoreError),
    #[error("成交现金配对的身份、目标或正文无效")]
    Invalid,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct CashCandidate {
    pub root: String,
    pub event_id: String,
    pub amount: nanfeng_core::decimal::DecimalValue,
    pub effective_ms: i64,
    pub revision: u32,
    pub evidence: nanfeng_core::events::Evidence,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct View {
    pub report: Report,
    pub binding_events: Vec<BindingEvent>,
    pub cash_candidates: Vec<CashCandidate>,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn decode(row: &rusqlite::Row<'_>) -> rusqlite::Result<BindingEvent> {
    let id: String = row.get(0)?;
    let owner: String = row.get(1)?;
    let account: String = row.get(2)?;
    let currency: String = row.get(3)?;
    let recorded_ms: i64 = row.get(4)?;
    let action_kind: String = row.get(5)?;
    let trade_event: Option<String> = row.get(6)?;
    let cash_root: Option<String> = row.get(7)?;
    let target: Option<String> = row.get(8)?;
    let bytes: Vec<u8> = row.get(9)?;
    let digest: String = row.get(10)?;
    if hash(&bytes) != digest {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let event: BindingEvent =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if event.validate().is_err()
        || event.id != id
        || event.context.owner != owner
        || event.context.account != account
        || event.context.currency != currency
        || event.recorded_ms != recorded_ms
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let matches = match &event.action {
        BindingAction::Pair {
            trade_event: expected_trade,
            cash_root: expected_cash,
        }
        | BindingAction::PairFx {
            trade_event: expected_trade,
            cash_root: expected_cash,
            ..
        } => {
            action_kind == "pair"
                && trade_event.as_deref() == Some(expected_trade)
                && cash_root.as_deref() == Some(expected_cash)
                && target.is_none()
        }
        BindingAction::Revoke {
            target: expected, ..
        } => {
            action_kind == "revoke"
                && trade_event.is_none()
                && cash_root.is_none()
                && target.as_deref() == Some(expected)
        }
    };
    if !matches {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(event)
}

fn list_tx(
    connection: &rusqlite::Connection,
    context: &AccountContext,
) -> rusqlite::Result<Vec<BindingEvent>> {
    connection
        .prepare(&format!(
            "{SELECT} WHERE owner=?1 AND account=?2 AND currency=?3 ORDER BY recorded_ms,id"
        ))?
        .query_map(
            params![context.owner, context.account, context.currency],
            decode,
        )?
        .collect()
}

pub fn save(db: &mut EncryptedDatabase, event: &BindingEvent) -> Result<bool, StoreError> {
    event.validate()?;
    if matches!(event.action, BindingAction::PairFx { .. }) {
        let mut candidate = list(db, &event.context)?;
        candidate.push(event.clone());
        let report = report_with_bindings(db, &event.context, &candidate, event.recorded_ms)?;
        let item = report
            .items
            .iter()
            .find(|item| item.binding_event.as_deref() == Some(event.id.as_str()))
            .ok_or(StoreError::Invalid)?;
        if item.expected_cash.is_none()
            || !item.fx.as_ref().is_some_and(|fx| {
                matches!(
                    fx.status,
                    nanfeng_core::fx_reporting::ConversionStatus::Direct
                        | nanfeng_core::fx_reporting::ConversionStatus::ExplicitPath
                )
            })
        {
            return Err(StoreError::Invalid);
        }
    }
    let bytes = serde_json::to_vec(event)?;
    let digest = hash(&bytes);
    Ok(db.write(|connection| {
        let account = accounts::account(connection, &event.context.owner, &event.context.account)
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        if account.currency != event.context.currency || account.state != AccountState::Active {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let old: Option<(Vec<u8>, String)> = connection
            .query_row(
                "SELECT event_json,event_sha256 FROM trade_cash_binding_events WHERE id=?1",
                [&event.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((old_bytes, old_digest)) = old {
            return if old_bytes == bytes && old_digest == digest {
                Ok(false)
            } else {
                Err(rusqlite::Error::InvalidQuery)
            };
        }
        let mut candidate = list_tx(connection, &event.context)?;
        candidate.push(event.clone());
        core::validate_bindings(&candidate, &event.context, 253_402_300_799_999)
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let (kind, trade_id, cash_root, target) = match &event.action {
            BindingAction::Pair {
                trade_event,
                cash_root,
            }
            | BindingAction::PairFx {
                trade_event,
                cash_root,
                ..
            } => {
                let trades = trade_executions::validated_list(
                    connection,
                    &event.context.owner,
                    &event.context.account,
                )?;
                let active = nanfeng_core::trade_executions::active_at(
                    &trades,
                    event.recorded_ms,
                    event.recorded_ms,
                )
                .map_err(|_| rusqlite::Error::InvalidQuery)?;
                let trade = active
                    .into_iter()
                    .find(|trade| trade.id == *trade_event)
                    .ok_or(rusqlite::Error::InvalidQuery)?;
                if trade.recorded_ms > event.recorded_ms || trade.settlement_ms > event.recorded_ms
                {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                if matches!(event.action, BindingAction::Pair { .. })
                    && trade.currency != event.context.currency
                {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                let journal = events::load(connection, &event.context)
                    .map_err(|_| rusqlite::Error::InvalidQuery)?;
                let cash = journal
                    .records()
                    .iter()
                    .find(|record| {
                        record.root == *cash_root
                            && record.revision == 1
                            && record.event.action.fact().is_some()
                    })
                    .ok_or(rusqlite::Error::InvalidQuery)?;
                if cash.recorded_ms > event.recorded_ms {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                (
                    "pair",
                    Some(trade_event.as_str()),
                    Some(cash_root.as_str()),
                    None,
                )
            }
            BindingAction::Revoke { target, .. } => ("revoke", None, None, Some(target.as_str())),
        };
        connection.execute(
            "INSERT INTO trade_cash_binding_events VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                event.id,
                event.context.owner,
                event.context.account,
                event.context.currency,
                event.recorded_ms,
                kind,
                trade_id,
                cash_root,
                target,
                bytes,
                digest
            ],
        )?;
        Ok(true)
    })?)
}

pub fn list(
    db: &EncryptedDatabase,
    context: &AccountContext,
) -> Result<Vec<BindingEvent>, StoreError> {
    context.validate().map_err(|_| StoreError::Invalid)?;
    Ok(db.read(|connection| list_tx(connection, context))?)
}
pub fn find(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<Option<BindingEvent>, StoreError> {
    Ok(db.read(|connection| {
        connection
            .query_row(
                &format!("{SELECT} WHERE owner=?1 AND id=?2"),
                params![owner, id],
                decode,
            )
            .optional()
    })?)
}

pub(crate) fn report_with_bindings(
    db: &EncryptedDatabase,
    context: &AccountContext,
    binding_events: &[BindingEvent],
    now: i64,
) -> Result<Report, StoreError> {
    let trades = trade_executions::list(db, &context.owner, &context.account)?;
    let journal = db.read(|connection| {
        events::load(connection, context).map_err(|_| rusqlite::Error::InvalidQuery)
    })?;
    let fx = if trades
        .iter()
        .any(|trade| trade.currency != context.currency)
    {
        crate::fx_reporting::current_inputs(db, &context.owner)?
    } else {
        nanfeng_core::fx_reporting::FxInputs {
            rates: vec![],
            contexts: vec![],
        }
    };
    Ok(core::reconcile_with_fx(
        &trades,
        &journal,
        binding_events,
        &fx,
        i64::MAX,
        now,
        now,
    )?)
}
pub fn report(
    db: &EncryptedDatabase,
    context: &AccountContext,
    now: i64,
) -> Result<Report, StoreError> {
    report_with_bindings(db, context, &list(db, context)?, now)
}
pub fn view(
    db: &EncryptedDatabase,
    context: &AccountContext,
    now: i64,
) -> Result<View, StoreError> {
    let binding_events = list(db, context)?;
    let report = report_with_bindings(db, context, &binding_events, now)?;
    let journal = db.read(|connection| {
        events::load(connection, context).map_err(|_| rusqlite::Error::InvalidQuery)
    })?;
    let cash_candidates = journal
        .active_at(i64::MAX)
        .map_err(|_| StoreError::Invalid)?
        .into_iter()
        .filter_map(|record| {
            record.event.action.fact().map(|fact| CashCandidate {
                root: record.root.clone(),
                event_id: record.event.id.clone(),
                amount: fact.amount,
                effective_ms: fact.effective_ms,
                revision: record.revision,
                evidence: record.event.evidence.clone(),
            })
        })
        .collect();
    Ok(View {
        report,
        binding_events,
        cash_candidates,
    })
}

fn audit_events(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<BindingEvent>> {
    connection
        .prepare(&format!(
            "{SELECT} ORDER BY owner,account,currency,recorded_ms,id"
        ))?
        .query_map([], decode)?
        .collect()
}
fn canonical_audit(events: Vec<BindingEvent>) -> Result<(u64, Vec<u8>), StoreError> {
    let mut groups: std::collections::BTreeMap<(String, String, String), Vec<BindingEvent>> =
        std::collections::BTreeMap::new();
    for event in &events {
        groups
            .entry((
                event.context.owner.clone(),
                event.context.account.clone(),
                event.context.currency.clone(),
            ))
            .or_default()
            .push(event.clone());
    }
    for group in groups.values() {
        core::validate_bindings(group, &group[0].context, 253_402_300_799_999)?;
    }
    let mut bytes = b"nanfeng/trade-cash-binding-audit/v1".to_vec();
    bytes.extend(serde_json::to_vec(&events)?);
    Ok((events.len() as u64, bytes))
}
pub(crate) fn audit_facts(connection: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    canonical_audit(audit_events(connection)?)
}
pub fn audit(db: &EncryptedDatabase) -> Result<(u64, Vec<u8>), StoreError> {
    canonical_audit(db.read(audit_events)?)
}
