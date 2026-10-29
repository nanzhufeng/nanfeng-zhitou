//! Human-confirmed FX context and immutable reports; never writes native financial facts.
use crate::{
    accounts, action_application, events, fx_rates, market_intake, portfolio_projection,
    strict_returns,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    fx_reporting::{self as core, *},
    identity::valid_id,
    portfolio_projection::ProjectionActor,
    research::bytes_hash,
    trade_executions::MAX_TIME_MS,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
pub const FACT_SCHEMA: &str = include_str!("fx_reporting_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("fx_reporting_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] FxReportError),
    #[error("FX source, permission, report or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    fx: i64,
    contexts: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveSnapshot {
    pub id: String,
    pub request: FxReportRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxSnapshot {
    pub command: SaveSnapshot,
    pub report: FxReport,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSnapshot {
    cursor: Cursor,
    snapshot: FxSnapshot,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cache {
    cursor: Cursor,
    id: String,
    report: FxReport,
}
fn read<T>(db: &EncryptedDatabase, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = f(&tx);
        tx.commit()?;
        Ok(result)
    })?
}
fn human(owner: &str, a: &ProjectionActor) -> Result<()> {
    if matches!(a,ProjectionActor::Human{user_id} if user_id==owner) {
        Ok(())
    } else {
        Err(StoreError::Invalid)
    }
}
fn decode<T: serde::de::DeserializeOwned + Serialize>(b: &[u8], h: &str) -> Result<T> {
    let v = serde_json::from_slice(b)?;
    if bytes_hash(b) != h || serde_json::to_vec(&v)? != b {
        return Err(StoreError::Invalid);
    }
    Ok(v)
}
fn cursor(cn: &Connection) -> Result<Cursor> {
    Ok(cn.query_row("SELECT (SELECT COALESCE(MAX(rowid),0) FROM fx_rate_observations),(SELECT COALESCE(MAX(rowid),0) FROM fx_reporting_contexts)",[],|r|Ok(Cursor{fx:r.get(0)?,contexts:r.get(1)?}))?)
}
fn context(cn: &Connection, id: &str) -> Result<Option<FxContext>> {
    let row=cn.query_row("SELECT owner,observation_id,recorded_ms,body_json,body_sha256 FROM fx_reporting_contexts WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((owner, observation, time, b, h)) = row else {
        return Ok(None);
    };
    let v: FxContext = decode(&b, &h)?;
    let rates = fx_rates::validated_list(cn)?;
    let r = rates
        .iter()
        .find(|r| r.id == observation)
        .ok_or(StoreError::Invalid)?;
    if v.id != id
        || v.owner != owner
        || v.observation_id != observation
        || v.recorded_ms != time
        || !v.valid_for(r)
    {
        return Err(StoreError::Invalid);
    }
    Ok(Some(v))
}
pub(crate) fn owned_contexts_since(db:&EncryptedDatabase,owner:&str,since:i64)->Result<Vec<FxContext>> {
    read(db,|cn| {
        let mut statement=cn.prepare("SELECT id FROM fx_reporting_contexts WHERE owner=?1 AND recorded_ms>=?2 ORDER BY recorded_ms,id LIMIT 257")?;
        let ids=statement.query_map(params![owner,since],|row|row.get::<_,String>(0))?.collect::<std::result::Result<Vec<_>,_>>()?;
        if ids.len()>256 {return Err(StoreError::Invalid)}
        ids.into_iter().map(|id|context(cn,&id)?.ok_or(StoreError::Invalid)).collect()
    })
}
pub fn save_context(
    db: &mut EncryptedDatabase,
    c: &FxContext,
    a: &ProjectionActor,
) -> Result<bool> {
    save_context_with_checkpoint(db, c, a, || {})
}
#[doc(hidden)]
pub fn save_context_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &FxContext,
    a: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<bool> {
    human(&c.owner, a)?;
    db.write_domain(|tx| {
        let saved = save_context_tx(tx, c, a)?;
        if saved {
            checkpoint();
        }
        Ok(saved)
    })
}
pub(crate) fn save_context_tx(
    tx: &rusqlite::Transaction<'_>,
    c: &FxContext,
    a: &ProjectionActor,
) -> Result<bool> {
    human(&c.owner, a)?;

    if let Some(old) = context(tx, &c.id)? {
        return if old == *c {
            Ok(false)
        } else {
            Err(StoreError::Invalid)
        };
    }
    let rates = fx_rates::validated_list(tx)?;
    let r = rates
        .iter()
        .find(|r| r.id == c.observation_id)
        .ok_or(StoreError::Invalid)?;
    if !c.valid_for(r) {
        return Err(StoreError::Invalid);
    }
    let b = serde_json::to_vec(c)?;
    tx.execute(
        "INSERT INTO fx_reporting_contexts VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            c.id,
            c.owner,
            c.observation_id,
            c.recorded_ms,
            b,
            bytes_hash(&b)
        ],
    )?;

    Ok(true)
}

pub(crate) fn source_fx_connection(
    cn: &Connection,
    owner: &str,
    fx_end: i64,
    context_end: i64,
) -> Result<FxInputs> {
    let c = Cursor {
        fx: fx_end,
        contexts: context_end,
    };
    let end = cursor(cn)?;
    if c.fx < 0 || c.contexts < 0 || c.fx > end.fx || c.contexts > end.contexts {
        return Err(StoreError::Invalid);
    }
    let ids = cn
        .prepare("SELECT id FROM fx_rate_observations WHERE rowid<=?1")?
        .query_map([c.fx], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<std::collections::BTreeSet<_>, _>>()?;
    let rates = fx_rates::validated_list(cn)?
        .into_iter()
        .filter(|r| ids.contains(&r.id))
        .collect::<Vec<_>>();
    let context_ids = cn
        .prepare("SELECT id FROM fx_reporting_contexts WHERE rowid<=?1 AND owner=?2 ORDER BY id")?
        .query_map(params![c.contexts, owner], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut contexts = vec![];
    for id in context_ids {
        let v = context(cn, &id)?.ok_or(StoreError::Invalid)?;
        if !ids.contains(&v.observation_id) {
            return Err(StoreError::Invalid);
        }
        contexts.push(v)
    }
    Ok(FxInputs { rates, contexts })
}
pub(crate) fn current_inputs_connection(cn: &Connection, owner: &str) -> Result<FxInputs> {
    let end = cursor(cn)?;
    source_fx_connection(cn, owner, end.fx, end.contexts)
}

/// Read the current immutable FX fact/context set for one owner. Callers still
/// provide their own `known_ms`; the core converter ignores later-recorded facts.
pub fn current_inputs(db: &EncryptedDatabase, owner: &str) -> Result<FxInputs> {
    if !nanfeng_core::identity::valid_id(owner) {
        return Err(StoreError::Invalid);
    }
    read(db, |cn| {
        let end = cursor(cn)?;
        source_fx_connection(cn, owner, end.fx, end.contexts)
    })
}
pub(crate) fn total_return_inputs(
    db: &EncryptedDatabase,
    owner: &str,
) -> std::result::Result<(FxInputs, [i64; 2]), String> {
    read(db, |cn| {
        let c = cursor(cn)?;
        Ok((
            source_fx_connection(cn, owner, c.fx, c.contexts)?,
            [c.fx, c.contexts],
        ))
    })
    .map_err(|e| e.to_string())
}
pub(crate) fn total_return_inputs_at(
    db: &EncryptedDatabase,
    owner: &str,
    prefix: [i64; 2],
) -> std::result::Result<FxInputs, String> {
    read(db, |cn| {
        source_fx_connection(cn, owner, prefix[0], prefix[1])
    })
    .map_err(|e| e.to_string())
}
fn source(cn: &Connection, q: &FxReportRequest, c: &Cursor) -> Result<FxReportInputs> {
    let fx = source_fx_connection(cn, &q.owner, c.fx, c.contexts)?;
    let mut holdings = vec![];
    for id in &q.holding_snapshots {
        let holding = portfolio_projection::load_snapshot_connection(cn, id)
            .map_err(|_| StoreError::Invalid)?;
        if holding.command.request.context.owner != q.owner {
            return Err(StoreError::Invalid);
        }
        holdings.push(holding);
    }
    let mut action_market_values = vec![];
    for binding in &q.action_market_value_bindings {
        let action = action_application::load_snapshot_connection(cn, &binding.action_snapshot_id)
            .map_err(|_| StoreError::Invalid)?;
        let market = market_intake::load_snapshot_connection(cn, &binding.market_snapshot_id)
            .map_err(|_| StoreError::Invalid)?;
        if action.command.request.scope.context.owner != q.owner
            || market.command.query.owner != q.owner
        {
            return Err(StoreError::Invalid);
        }
        action_market_values.push(ActionMarketValueInput {
            binding: binding.clone(),
            action_snapshot: ActionSnapshotSource {
                id: action.command.id,
                request: action.command.request,
                expected_fingerprint: action.command.expected_fingerprint,
                confirmed_ms: action.command.confirmed_ms,
                reason: action.command.reason,
                report: action.report,
            },
            market_snapshot: market,
        });
    }
    let mut cash = vec![];
    for spec in &q.cash {
        if spec.context.owner != q.owner {
            return Err(StoreError::Invalid);
        }
        let a = accounts::account(cn, &q.owner, &spec.context.account)
            .map_err(|_| StoreError::Invalid)?;
        if a.currency != spec.context.currency {
            return Err(StoreError::Invalid);
        }
        let j = events::load(cn, &spec.context).map_err(|_| StoreError::Invalid)?;
        cash.push(CashFacts {
            spec: spec.clone(),
            records: j
                .records()
                .iter()
                .filter(|r| r.seq <= spec.known_seq)
                .cloned()
                .collect(),
        });
    }
    let mut returns = vec![];
    for r in &q.returns {
        if r.context.owner != q.owner {
            return Err(StoreError::Invalid);
        }
        returns.push(
            strict_returns::load_connection(cn, &r.context, &r.report_id)
                .map_err(|_| StoreError::Invalid)?,
        )
    }
    Ok(FxReportInputs {
        fx,
        holdings,
        action_market_values,
        cash,
        returns,
    })
}
fn calculate(cn: &Connection, q: &FxReportRequest, c: &Cursor) -> Result<FxReport> {
    Ok(core::report(q, &source(cn, q, c)?)?)
}
fn replay(cn: &Connection, version: &str, q: &FxReportRequest, c: &Cursor) -> Result<FxReport> {
    Ok(core::replay(version, q, &source(cn, q, c)?)?)
}
pub fn inspect(db: &EncryptedDatabase, q: &FxReportRequest) -> Result<FxReport> {
    read(db, |cn| calculate(cn, q, &cursor(cn)?))
}
fn valid_command(c: &SaveSnapshot) -> bool {
    valid_id(&c.id)
        && !c.reason.trim().is_empty()
        && c.reason.len() <= 2048
        && c.confirmed_ms >= c.request.known_ms
        && c.confirmed_ms <= MAX_TIME_MS
}
fn snapshot(cn: &Connection, id: &str) -> Result<Option<StoredSnapshot>> {
    let row=cn.query_row("SELECT owner,currency,recorded_ms,body_json,body_sha256 FROM fx_reporting_snapshots WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((owner, currency, time, b, h)) = row else {
        return Ok(None);
    };
    let v: StoredSnapshot = decode(&b, &h)?;
    let c = &v.snapshot.command;
    if !valid_command(c)
        || c.id != id
        || c.request.owner != owner
        || c.request.report_currency != currency
        || c.confirmed_ms != time
        || replay(cn, &v.snapshot.report.version, &c.request, &v.cursor)? != v.snapshot.report
        || c.expected_fingerprint != v.snapshot.report.input_fingerprint
    {
        return Err(StoreError::Invalid);
    }
    Ok(Some(v))
}
pub fn save_snapshot(
    db: &mut EncryptedDatabase,
    c: &SaveSnapshot,
    a: &ProjectionActor,
) -> Result<FxSnapshot> {
    save_snapshot_with_checkpoint(db, c, a, || {})
}
#[doc(hidden)]
pub fn save_snapshot_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &SaveSnapshot,
    a: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<FxSnapshot> {
    human(&c.request.owner, a)?;
    db.write_domain(|tx| {
        if let Some(old) = snapshot(tx, &c.id)? {
            return if old.snapshot.command == *c {
                Ok(old.snapshot)
            } else {
                Err(StoreError::Invalid)
            };
        }
        if !valid_command(c) {
            return Err(StoreError::Invalid);
        }
        let cursor = cursor(tx)?;
        let report = calculate(tx, &c.request, &cursor)?;
        if report.input_fingerprint != c.expected_fingerprint {
            return Err(StoreError::Invalid);
        }
        let v = StoredSnapshot {
            cursor,
            snapshot: FxSnapshot {
                command: c.clone(),
                report,
            },
        };
        let b = serde_json::to_vec(&v)?;
        tx.execute(
            "INSERT INTO fx_reporting_snapshots VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                c.id,
                c.request.owner,
                c.request.report_currency,
                c.confirmed_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        checkpoint();
        Ok(v.snapshot)
    })
}
pub fn load_snapshot(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<FxSnapshot> {
    read(db, |cn| load_snapshot_connection(cn, owner, id))
}
pub(crate) fn load_snapshot_connection(
    cn: &Connection,
    owner: &str,
    id: &str,
) -> Result<FxSnapshot> {
    let v = snapshot(cn, id)?.ok_or(StoreError::Invalid)?;
    if v.snapshot.command.request.owner != owner {
        return Err(StoreError::Invalid);
    }
    Ok(v.snapshot)
}
pub fn refresh(db: &mut EncryptedDatabase, id: &str, q: &FxReportRequest) -> Result<FxReport> {
    refresh_with_checkpoint(db, id, q, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    q: &FxReportRequest,
    checkpoint: impl FnOnce(),
) -> Result<FxReport> {
    if !valid_id(id) {
        return Err(StoreError::Invalid);
    }
    db.write_domain(|tx|{let cursor=cursor(tx)?;let report=calculate(tx,q,&cursor)?;let v=Cache{cursor,id:id.into(),report:report.clone()};let b=serde_json::to_vec(&v)?;
    let old:Option<(String,String)>=tx.query_row("SELECT owner,currency FROM fx_reporting_cache WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if old.is_some_and(|v|v!=(q.owner.clone(),q.report_currency.clone())){return Err(StoreError::Invalid)}
    tx.execute("INSERT INTO fx_reporting_cache VALUES(?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET body_json=excluded.body_json,body_sha256=excluded.body_sha256",params![id,q.owner,q.report_currency,b,bytes_hash(&b)])?;checkpoint();Ok(report)})
}
fn cached(cn: &Connection, owner: &str, id: &str) -> Result<FxReport> {
    let (currency, b, h) = cn.query_row(
        "SELECT currency,body_json,body_sha256 FROM fx_reporting_cache WHERE id=?1 AND owner=?2",
        params![id, owner],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    )?;
    let v: Cache = decode(&b, &h)?;
    if v.id != id
        || v.report.request.owner != owner
        || v.report.request.report_currency != currency
        || v.cursor != cursor(cn)?
        || calculate(cn, &v.report.request, &v.cursor)? != v.report
    {
        return Err(StoreError::Invalid);
    }
    Ok(v.report)
}
pub fn load_cache(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<FxReport> {
    read(db, |cn| cached(cn, owner, id))
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id FROM fx_reporting_contexts ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut contexts = vec![];
    for id in ids {
        contexts.push(context(cn, &id)?.ok_or(StoreError::Invalid)?)
    }
    let ids = cn
        .prepare("SELECT id FROM fx_reporting_snapshots ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut snapshots = vec![];
    for id in ids {
        snapshots.push(snapshot(cn, &id)?.ok_or(StoreError::Invalid)?)
    }
    Ok((
        contexts.len() as u64,
        snapshots.len() as u64,
        serde_json::to_vec(&(VERSION, contexts, snapshots))?,
    ))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id,owner FROM fx_reporting_cache ORDER BY id")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (id, owner) in ids {
        reports.push(cached(cn, &owner, &id)?)
    }
    Ok((
        reports.len() as u64,
        serde_json::to_vec(&(VERSION, reports))?,
    ))
}
