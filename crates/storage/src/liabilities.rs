use crate::{
    accounts,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    accounts::AccountState,
    events::AccountContext,
    liabilities::{
        self as core, LiabilityAction, LiabilityEvent, LiabilityHistory, LiabilityHistoryAction,
        LiabilityHistoryEvent, LiabilityProjection, LiabilitySpec,
    },
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("liabilities.sql");
pub const HISTORY_SCHEMA: &str = include_str!("liability_history.sql");

#[derive(Clone, Debug, serde::Serialize)]
pub struct View {
    pub context: AccountContext,
    pub events: Vec<LiabilityEvent>,
    pub history_events: Vec<LiabilityHistoryEvent>,
    pub active_history: Option<LiabilityHistory>,
    pub active_history_event_id: Option<String>,
    pub projection: Option<LiabilityProjection>,
    pub blocked_reason: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum LiabilityStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] core::ProjectionError),
    #[error("负债事件存储身份、正文或冲销链无效")]
    Invalid,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

const SELECT: &str = "SELECT id,owner,account,currency,recorded_ms,action_kind,effective_ms,business_order,order_domain,amount,target,event_json,event_sha256 FROM liability_events";
const HISTORY_SELECT: &str = "SELECT id,owner,account,currency,recorded_ms,action_kind,flat_effective_ms,flat_order,order_domain,target,event_json,event_sha256 FROM liability_history_events";

fn decode(row: &rusqlite::Row<'_>) -> rusqlite::Result<LiabilityEvent> {
    let id: String = row.get(0)?;
    let owner: String = row.get(1)?;
    let account: String = row.get(2)?;
    let currency: String = row.get(3)?;
    let recorded_ms: i64 = row.get(4)?;
    let action_kind: String = row.get(5)?;
    let effective_ms: Option<i64> = row.get(6)?;
    let business_order: Option<u32> = row.get(7)?;
    let order_domain: Option<String> = row.get(8)?;
    let amount: Option<String> = row.get(9)?;
    let target: Option<String> = row.get(10)?;
    let bytes: Vec<u8> = row.get(11)?;
    let digest: String = row.get(12)?;
    if hash(&bytes) != digest {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let event: LiabilityEvent =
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
    let columns_match = match &event.action {
        LiabilityAction::Record { fact } => {
            action_kind == "record"
                && effective_ms == Some(fact.at.effective_ms)
                && business_order == Some(fact.at.order)
                && order_domain.as_deref() == Some(fact.at.order_domain.as_str())
                && amount.as_deref() == Some(fact.amount.to_string().as_str())
                && target.is_none()
        }
        LiabilityAction::Reverse {
            target: expected, ..
        } => {
            action_kind == "reverse"
                && effective_ms.is_none()
                && business_order.is_none()
                && order_domain.is_none()
                && amount.is_none()
                && target.as_deref() == Some(expected.as_str())
        }
    };
    if !columns_match {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(event)
}

pub(crate) fn find_tx(
    connection: &rusqlite::Connection,
    owner: &str,
    id: &str,
) -> rusqlite::Result<Option<LiabilityEvent>> {
    connection
        .query_row(
            &format!("{SELECT} WHERE owner=?1 AND id=?2"),
            params![owner, id],
            decode,
        )
        .optional()
}

fn decode_history(row: &rusqlite::Row<'_>) -> rusqlite::Result<LiabilityHistoryEvent> {
    let id: String = row.get(0)?;
    let owner: String = row.get(1)?;
    let account: String = row.get(2)?;
    let currency: String = row.get(3)?;
    let recorded_ms: i64 = row.get(4)?;
    let action_kind: String = row.get(5)?;
    let flat_effective_ms: Option<i64> = row.get(6)?;
    let flat_order: Option<u32> = row.get(7)?;
    let order_domain: Option<String> = row.get(8)?;
    let target: Option<String> = row.get(9)?;
    let bytes: Vec<u8> = row.get(10)?;
    let digest: String = row.get(11)?;
    if hash(&bytes) != digest {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let event: LiabilityHistoryEvent =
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
    let columns_match = match &event.action {
        LiabilityHistoryAction::Declare { history } => {
            action_kind == "declare"
                && flat_effective_ms == Some(history.flat_at.effective_ms)
                && flat_order == Some(history.flat_at.order)
                && order_domain.as_deref() == Some(history.flat_at.order_domain.as_str())
                && target.is_none()
        }
        LiabilityHistoryAction::Revise {
            target: expected,
            history,
            ..
        } => {
            action_kind == "revise"
                && flat_effective_ms == Some(history.flat_at.effective_ms)
                && flat_order == Some(history.flat_at.order)
                && order_domain.as_deref() == Some(history.flat_at.order_domain.as_str())
                && target.as_deref() == Some(expected.as_str())
        }
        LiabilityHistoryAction::Withdraw {
            target: expected, ..
        } => {
            action_kind == "withdraw"
                && flat_effective_ms.is_none()
                && flat_order.is_none()
                && order_domain.is_none()
                && target.as_deref() == Some(expected.as_str())
        }
    };
    if !columns_match {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(event)
}

pub fn save_history(
    db: &mut EncryptedDatabase,
    event: &LiabilityHistoryEvent,
) -> Result<bool, LiabilityStoreError> {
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
                "SELECT event_json,event_sha256 FROM liability_history_events WHERE id=?1",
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
        let mut candidate = connection
            .prepare(&format!(
                "{HISTORY_SELECT} WHERE owner=?1 AND account=?2 AND currency=?3 ORDER BY recorded_ms,id"
            ))?
            .query_map(
                params![event.context.owner, event.context.account, event.context.currency],
                decode_history,
            )?
            .collect::<Result<Vec<_>, _>>()?;
        candidate.push(event.clone());
        core::resolve_history(&candidate, &event.context, 253_402_300_799_999)
            .map_err(|_| rusqlite::Error::InvalidQuery)?;

        let (kind, flat_effective_ms, flat_order, order_domain, target) = match &event.action {
            LiabilityHistoryAction::Declare { history } => (
                "declare",
                Some(history.flat_at.effective_ms),
                Some(history.flat_at.order),
                Some(history.flat_at.order_domain.as_str()),
                None,
            ),
            LiabilityHistoryAction::Revise {
                target, history, ..
            } => (
                "revise",
                Some(history.flat_at.effective_ms),
                Some(history.flat_at.order),
                Some(history.flat_at.order_domain.as_str()),
                Some(target.as_str()),
            ),
            LiabilityHistoryAction::Withdraw { target, .. } => {
                ("withdraw", None, None, None, Some(target.as_str()))
            }
        };
        connection.execute(
            "INSERT INTO liability_history_events VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                event.id,
                event.context.owner,
                event.context.account,
                event.context.currency,
                event.recorded_ms,
                kind,
                flat_effective_ms,
                flat_order,
                order_domain,
                target,
                bytes,
                digest
            ],
        )?;
        Ok(true)
    })?)
}

pub fn list_history(
    db: &EncryptedDatabase,
    context: &AccountContext,
) -> Result<Vec<LiabilityHistoryEvent>, LiabilityStoreError> {
    context
        .validate()
        .map_err(|_| LiabilityStoreError::Invalid)?;
    Ok(db.read(|connection| {
        connection
            .prepare(&format!(
                "{HISTORY_SELECT} WHERE owner=?1 AND account=?2 AND currency=?3 ORDER BY recorded_ms,id"
            ))?
            .query_map(
                params![context.owner, context.account, context.currency],
                decode_history,
            )?
            .collect::<Result<Vec<_>, _>>()
    })?)
}

pub fn find_history(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<Option<LiabilityHistoryEvent>, LiabilityStoreError> {
    Ok(db.read(|connection| {
        connection
            .query_row(
                &format!("{HISTORY_SELECT} WHERE owner=?1 AND id=?2"),
                params![owner, id],
                decode_history,
            )
            .optional()
    })?)
}

pub fn active_history(
    db: &EncryptedDatabase,
    context: &AccountContext,
    known_ms: i64,
) -> Result<Option<LiabilityHistory>, LiabilityStoreError> {
    Ok(core::resolve_history(
        &list_history(db, context)?,
        context,
        known_ms,
    )?)
}

pub fn save(
    db: &mut EncryptedDatabase,
    event: &LiabilityEvent,
) -> Result<bool, LiabilityStoreError> {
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
                "SELECT event_json,event_sha256 FROM liability_events WHERE id=?1",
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

        let (kind, effective, order, domain, amount, target) = match &event.action {
            LiabilityAction::Record { fact } => (
                "record",
                Some(fact.at.effective_ms),
                Some(fact.at.order),
                Some(fact.at.order_domain.as_str()),
                Some(fact.amount.to_string()),
                None,
            ),
            LiabilityAction::Reverse { target, .. } => {
                let original: LiabilityEvent = connection
                    .query_row(&format!("{SELECT} WHERE id=?1"), [target], decode)
                    .optional()?
                    .ok_or(rusqlite::Error::InvalidQuery)?;
                if original.context != event.context
                    || original.recorded_ms >= event.recorded_ms
                    || !matches!(original.action, LiabilityAction::Record { .. })
                {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                ("reverse", None, None, None, None, Some(target.as_str()))
            }
        };
        connection.execute(
            "INSERT INTO liability_events VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![
                event.id,
                event.context.owner,
                event.context.account,
                event.context.currency,
                event.recorded_ms,
                kind,
                effective,
                order,
                domain,
                amount,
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
) -> Result<Vec<LiabilityEvent>, LiabilityStoreError> {
    context
        .validate()
        .map_err(|_| LiabilityStoreError::Invalid)?;
    Ok(db.read(|connection| {
        connection
            .prepare(&format!(
                "{SELECT} WHERE owner=?1 AND account=?2 AND currency=?3 ORDER BY recorded_ms,id"
            ))?
            .query_map(
                params![context.owner, context.account, context.currency],
                decode,
            )?
            .collect::<Result<Vec<_>, _>>()
    })?)
}

pub fn find(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<Option<LiabilityEvent>, LiabilityStoreError> {
    Ok(db.read(|connection| find_tx(connection, owner, id))?)
}

pub fn project(
    db: &EncryptedDatabase,
    spec: &LiabilitySpec,
) -> Result<LiabilityProjection, LiabilityStoreError> {
    Ok(core::project(&list(db, &spec.context)?, spec)?)
}

pub fn view(
    db: &EncryptedDatabase,
    context: AccountContext,
    history: Option<nanfeng_core::liabilities::LiabilityHistory>,
    now: i64,
) -> Result<View, LiabilityStoreError> {
    let all = list(db, &context)?;
    let all_history = list_history(db, &context)?;
    let events = all
        .iter()
        .filter(|event| event.recorded_ms <= now)
        .cloned()
        .collect();
    let history_events: Vec<LiabilityHistoryEvent> = all_history
        .iter()
        .filter(|event| event.recorded_ms <= now)
        .cloned()
        .collect();
    let persisted = core::resolve_history(&all_history, &context, now)?;
    let active_history_event_id = persisted.as_ref().and_then(|_| {
        history_events
            .last()
            .map(|event: &LiabilityHistoryEvent| event.id.clone())
    });
    let selected = match (history, persisted.clone()) {
        (Some(provided), Some(saved)) if provided != saved => {
            return Err(LiabilityStoreError::Invalid);
        }
        (Some(provided), _) => Some(provided),
        (None, saved) => saved,
    };
    let Some(history) = selected else {
        return Ok(View {
            context,
            events,
            history_events,
            active_history: persisted,
            active_history_event_id,
            projection: None,
            blocked_reason: Some("缺少本人明确提供的零负债历史起点，余额不可计算".into()),
        });
    };
    let projection = core::project(
        &all,
        &LiabilitySpec {
            context: context.clone(),
            history: Some(history.clone()),
            to: nanfeng_core::cash_projection::BusinessPoint {
                effective_ms: now,
                order: u32::MAX,
                order_domain: "liability-current-read-v1".into(),
            },
            known_ms: now,
        },
    )?;
    Ok(View {
        context,
        events,
        history_events,
        active_history: persisted.or_else(|| Some(history.clone())),
        active_history_event_id,
        projection: Some(projection),
        blocked_reason: None,
    })
}

fn audit_events(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<LiabilityEvent>> {
    connection
        .prepare(&format!(
            "{SELECT} ORDER BY owner,account,currency,recorded_ms,id"
        ))?
        .query_map([], decode)?
        .collect()
}

fn audit_history_events(
    connection: &rusqlite::Connection,
) -> rusqlite::Result<Vec<LiabilityHistoryEvent>> {
    connection
        .prepare(&format!(
            "{HISTORY_SELECT} ORDER BY owner,account,currency,recorded_ms,id"
        ))?
        .query_map([], decode_history)?
        .collect()
}

fn canonical_audit(events: Vec<LiabilityEvent>) -> Result<(u64, Vec<u8>), LiabilityStoreError> {
    let mut bytes = b"nanfeng/liability-event-audit/v1".to_vec();
    bytes.extend(serde_json::to_vec(&events)?);
    Ok((events.len() as u64, bytes))
}

pub(crate) fn audit_facts(
    connection: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), LiabilityStoreError> {
    canonical_audit(audit_events(connection)?)
}

pub fn audit(db: &EncryptedDatabase) -> Result<(u64, Vec<u8>), LiabilityStoreError> {
    canonical_audit(db.read(audit_events)?)
}

fn canonical_history_audit(
    events: Vec<LiabilityHistoryEvent>,
) -> Result<(u64, Vec<u8>), LiabilityStoreError> {
    let mut groups: std::collections::BTreeMap<
        (String, String, String),
        Vec<LiabilityHistoryEvent>,
    > = std::collections::BTreeMap::new();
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
        core::resolve_history(group, &group[0].context, 253_402_300_799_999)?;
    }
    let mut bytes = b"nanfeng/liability-history-event-audit/v1".to_vec();
    bytes.extend(serde_json::to_vec(&events)?);
    Ok((events.len() as u64, bytes))
}

pub(crate) fn audit_history_facts(
    connection: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), LiabilityStoreError> {
    canonical_history_audit(audit_history_events(connection)?)
}

pub fn audit_history(db: &EncryptedDatabase) -> Result<(u64, Vec<u8>), LiabilityStoreError> {
    canonical_history_audit(db.read(audit_history_events)?)
}

/// Whole-store prefix identity, never an independent trusted anchor.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SourcePrefix {
    pub events: i64,
    pub history: i64,
    pub canonical_sha256: String,
}

#[cfg(test)]
#[path = "liabilities_prefix_tests.rs"]
mod prefix_tests;

pub(crate) struct Sources {
    pub prefix: SourcePrefix,
    pub events: Vec<LiabilityEvent>,
    pub history: Vec<LiabilityHistoryEvent>,
    pub max_recorded_ms: i64,
}

pub(crate) fn sources(
    cn: &rusqlite::Connection,
    owner: &str,
    saved: Option<(&SourcePrefix, i64)>,
) -> Result<Sources, LiabilityStoreError> {
    // Decode the entire current store before selecting the frozen prefix.
    let events: Vec<(i64, LiabilityEvent)> = cn.prepare(&format!("{} ORDER BY rowid",
        SELECT.replace(" FROM liability_events", ",rowid FROM liability_events")))?
        .query_map([], |row| {
            let event = decode(row)?;
            if serde_json::to_vec(&event).map_err(|_| rusqlite::Error::InvalidQuery)? != row.get::<_, Vec<u8>>(11)? {
                return Err(rusqlite::Error::InvalidQuery);
            }
            Ok((row.get(13)?, event))
        })?.collect::<Result<_, _>>()?;
    let history: Vec<(i64, LiabilityHistoryEvent)> = cn.prepare(&format!("{} ORDER BY rowid",
        HISTORY_SELECT.replace(" FROM liability_history_events", ",rowid FROM liability_history_events")))?
        .query_map([], |row| {
            let event = decode_history(row)?;
            if serde_json::to_vec(&event).map_err(|_| rusqlite::Error::InvalidQuery)? != row.get::<_, Vec<u8>>(10)? {
                return Err(rusqlite::Error::InvalidQuery);
            }
            Ok((row.get(12)?, event))
        })?.collect::<Result<_, _>>()?;
    for context in events.iter().map(|(_, e)| &e.context).chain(history.iter().map(|(_, e)| &e.context)) {
        let account = accounts::account(cn, owner, &context.account).map_err(|_| LiabilityStoreError::Invalid)?;
        if context.owner != owner || context.currency != account.currency { return Err(LiabilityStoreError::Invalid); }
    }
    canonical_history_audit(history.iter().map(|(_, e)| e.clone()).collect())?;
    let end_events = events.last().map_or(0, |(id, _)| *id);
    let end_history = history.last().map_or(0, |(id, _)| *id);
    let (event_end, history_end) = saved.map_or((end_events, end_history), |(p, _)| (p.events, p.history));
    if event_end < 0 || history_end < 0 || event_end > end_events || history_end > end_history {
        return Err(LiabilityStoreError::Invalid);
    }
    if let Some((_, floor)) = saved {
        if events.iter().any(|(id, e)| *id > event_end && e.recorded_ms < floor)
            || history.iter().any(|(id, e)| *id > history_end && e.recorded_ms < floor) {
            return Err(LiabilityStoreError::Invalid);
        }
    }
    let selected_events: Vec<_> = events.into_iter().filter(|(id, _)| *id <= event_end).collect();
    let selected_history: Vec<_> = history.into_iter().filter(|(id, _)| *id <= history_end).collect();
    let digest = hash(&serde_json::to_vec(&(&selected_events, &selected_history))?);
    let prefix = SourcePrefix { events: event_end, history: history_end, canonical_sha256: digest };
    if saved.is_some_and(|(p, _)| *p != prefix) { return Err(LiabilityStoreError::Invalid); }
    let max_recorded_ms = selected_events.iter().map(|(_, e)| e.recorded_ms)
        .chain(selected_history.iter().map(|(_, e)| e.recorded_ms)).max().unwrap_or(0);
    Ok(Sources { prefix, events: selected_events.into_iter().map(|(_, e)| e).collect(),
        history: selected_history.into_iter().map(|(_, e)| e).collect(), max_recorded_ms })
}
