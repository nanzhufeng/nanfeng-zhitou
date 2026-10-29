//! Immutable manual associations between liability cash effects and existing cash facts.
use crate::{
    accounts, events, liabilities,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    accounts::AccountState,
    cash_projection::BusinessPoint,
    events::AccountContext,
    liabilities::{LiabilityAction, LiabilityKind, LiabilitySpec},
    liability_cash_reconciliation::{
        self as core, BindingAction, BindingEvent, ReconciliationError, Report,
    },
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("liability_cash_bindings.sql");
const SELECT: &str = "SELECT id,owner,account,currency,recorded_ms,action_kind,liability_event,cash_root,target,event_json,event_sha256 FROM liability_cash_binding_events";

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
    Liability(#[from] liabilities::LiabilityStoreError),
    #[error(transparent)]
    Projection(#[from] nanfeng_core::liabilities::ProjectionError),
    #[error("负债现金配对的身份、目标或正文无效")]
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
    pub report: Option<Report>,
    pub blocked_reason: Option<String>,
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
    let liability_event: Option<String> = row.get(6)?;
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
            liability_event: expected_liability,
            cash_root: expected_cash,
        } => {
            action_kind == "pair"
                && liability_event.as_deref() == Some(expected_liability.as_str())
                && cash_root.as_deref() == Some(expected_cash.as_str())
                && target.is_none()
        }
        BindingAction::Revoke {
            target: expected, ..
        } => {
            action_kind == "revoke"
                && liability_event.is_none()
                && cash_root.is_none()
                && target.as_deref() == Some(expected.as_str())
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
                "SELECT event_json,event_sha256 FROM liability_cash_binding_events WHERE id=?1",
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
        let (kind, liability_id, cash_root, target) = match &event.action {
            BindingAction::Pair {
                liability_event,
                cash_root,
            } => {
                let liability =
                    liabilities::find_tx(connection, &event.context.owner, liability_event)?
                        .ok_or(rusqlite::Error::InvalidQuery)?;
                let LiabilityAction::Record { fact } = liability.action else {
                    return Err(rusqlite::Error::InvalidQuery);
                };
                if liability.context != event.context
                    || fact.kind == LiabilityKind::InterestAccrual
                    || liability.recorded_ms > event.recorded_ms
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
                    Some(liability_event.as_str()),
                    Some(cash_root.as_str()),
                    None,
                )
            }
            BindingAction::Revoke { target, .. } => ("revoke", None, None, Some(target.as_str())),
        };
        connection.execute(
            "INSERT INTO liability_cash_binding_events VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                event.id,
                event.context.owner,
                event.context.account,
                event.context.currency,
                event.recorded_ms,
                kind,
                liability_id,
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
    let history = liabilities::active_history(db, context, now)?.ok_or(StoreError::Invalid)?;
    let liability_events = liabilities::list(db, context)?;
    let projection = nanfeng_core::liabilities::project(
        &liability_events,
        &LiabilitySpec {
            context: context.clone(),
            history: Some(history),
            to: BusinessPoint {
                effective_ms: now,
                order: u32::MAX,
                order_domain: "liability-cash-reconciliation-v1".into(),
            },
            known_ms: now,
        },
    )?;
    let journal = db.read(|connection| {
        events::load(connection, context).map_err(|_| rusqlite::Error::InvalidQuery)
    })?;
    Ok(core::reconcile(
        &projection,
        &journal,
        binding_events,
        i64::MAX,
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
    let active_history = liabilities::active_history(db, context, now)?;
    let (report, blocked_reason) = if active_history.is_some() {
        (
            Some(report_with_bindings(db, context, &binding_events, now)?),
            None,
        )
    } else {
        (
            None,
            Some("缺少有效的零负债历史声明，现金配对结果不可计算".into()),
        )
    };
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
        blocked_reason,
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
    let mut bytes = b"nanfeng/liability-cash-binding-audit/v1".to_vec();
    bytes.extend(serde_json::to_vec(&events)?);
    Ok((events.len() as u64, bytes))
}

pub(crate) fn audit_facts(connection: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    canonical_audit(audit_events(connection)?)
}

pub fn audit(db: &EncryptedDatabase) -> Result<(u64, Vec<u8>), StoreError> {
    canonical_audit(db.read(audit_events)?)
}
