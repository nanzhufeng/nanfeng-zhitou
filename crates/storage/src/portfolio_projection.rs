//! Rebuildable cost reports and immutable acknowledgements. Never writes trade/cash facts.
use crate::{
    accounts, corporate_actions, fx_rates, market_intake, securities, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{portfolio_projection::*, research::bytes_hash};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
pub const FACT_SCHEMA: &str = include_str!("portfolio_projection_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("portfolio_projection_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ProjectionError),
    #[error("projection source, snapshot or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceCursor {
    trades: i64,
    actions: i64,
    fx: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSnapshot {
    cursor: SourceCursor,
    snapshot: ProjectionSnapshot,
}
fn cursor(cn: &Connection) -> Result<SourceCursor> {
    Ok(cn.query_row("SELECT (SELECT COALESCE(MAX(rowid),0) FROM trade_executions),(SELECT COALESCE(MAX(rowid),0) FROM corporate_action_observations),(SELECT COALESCE(MAX(rowid),0) FROM fx_rate_observations)",[],|r|Ok(SourceCursor{trades:r.get(0)?,actions:r.get(1)?,fx:r.get(2)?}))?)
}
fn prefix(cn: &Connection, table: &str, cursor: i64) -> Result<std::collections::BTreeSet<String>> {
    Ok(cn
        .prepare(&format!("SELECT id FROM {table} WHERE rowid<=?1"))?
        .query_map([cursor], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?)
}
fn source(cn: &Connection, q: &ProjectionRequest, c: &SourceCursor) -> Result<ProjectionInputs> {
    let end = cursor(cn)?;
    if c.trades < 0
        || c.actions < 0
        || c.fx < 0
        || c.trades > end.trades
        || c.actions > end.actions
        || c.fx > end.fx
    {
        return Err(StoreError::Invalid);
    }
    let account = accounts::account(cn, &q.context.owner, &q.context.account)
        .map_err(|_| StoreError::Invalid)?;
    if account.currency != q.context.currency {
        return Err(StoreError::Invalid);
    }
    let b = securities::load_book(cn, &q.catalog)
        .map_err(|_| StoreError::Invalid)?
        .snapshot();
    let instrument = b
        .instruments
        .into_iter()
        .find(|v| v.id == q.instrument)
        .ok_or(StoreError::Invalid)?;
    let listing = b
        .listing_versions
        .into_iter()
        .find(|v| v.id == q.listing && v.revision == q.listing_revision)
        .ok_or(StoreError::Invalid)?;
    let ids = prefix(cn, "trade_executions", c.trades)?;
    let trades = trade_executions::validated_list(cn, &q.context.owner, &q.context.account)?
        .into_iter()
        .filter(|v| v.catalog == q.catalog && v.instrument == q.instrument && ids.contains(&v.id))
        .collect();
    let ids = prefix(cn, "corporate_action_observations", c.actions)?;
    let actions = corporate_actions::validated_instrument(cn, &q.catalog, &q.instrument)?
        .into_iter()
        .filter(|v| ids.contains(&v.id))
        .collect();
    let ids = prefix(cn, "fx_rate_observations", c.fx)?;
    let fx = fx_rates::validated_list(cn)?
        .into_iter()
        .filter(|v| {
            ids.contains(&v.id)
                && ((v.base_currency == q.context.currency
                    && v.quote_currency == q.report_currency)
                    || (v.base_currency == q.report_currency
                        && v.quote_currency == q.context.currency))
        })
        .collect();
    let market = q
        .market_snapshot_id
        .as_ref()
        .map(|id| market_intake::load_snapshot_connection(cn, id).map_err(|_| StoreError::Invalid))
        .transpose()?;
    Ok(ProjectionInputs {
        trades,
        instrument,
        listing,
        actions,
        market,
        fx,
    })
}
fn current(cn: &Connection, q: &ProjectionRequest) -> Result<ProjectionReport> {
    Ok(replay(q, &source(cn, q, &cursor(cn)?)?)?)
}
fn read<T>(db: &EncryptedDatabase, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let r = f(&tx);
        tx.commit()?;
        Ok(r)
    })?
}
pub fn inspect(db: &EncryptedDatabase, q: &ProjectionRequest) -> Result<ProjectionReport> {
    read(db, |cn| current(cn, q))
}
fn load_saved(cn: &Connection, id: &str) -> Result<Option<StoredSnapshot>> {
    let row=cn.query_row("SELECT owner,account,catalog,recorded_ms,snapshot_json,snapshot_sha256 FROM portfolio_projection_snapshots WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?))).optional()?;
    let Some((owner, account, catalog, time, b, h)) = row else {
        return Ok(None);
    };
    let s: StoredSnapshot = serde_json::from_slice(&b)?;
    let cmd = &s.snapshot.command;
    if bytes_hash(&b) != h
        || serde_json::to_vec(&s)? != b
        || cmd.id != id
        || cmd.request.context.owner != owner
        || cmd.request.context.account != account
        || cmd.request.catalog != catalog
        || cmd.confirmed_ms != time
    {
        return Err(StoreError::Invalid);
    }
    let actual = confirm(
        &source(cn, &cmd.request, &s.cursor)?,
        cmd,
        &ProjectionActor::Human { user_id: owner },
    )?;
    if actual != s.snapshot {
        return Err(StoreError::Invalid);
    }
    Ok(Some(s))
}
pub fn load_snapshot(db: &EncryptedDatabase, id: &str) -> Result<ProjectionSnapshot> {
    read(db, |cn| load_snapshot_connection(cn, id))
}
pub(crate) fn load_snapshot_connection(cn: &Connection, id: &str) -> Result<ProjectionSnapshot> {
    load_saved(cn, id)?
        .map(|v| v.snapshot)
        .ok_or(StoreError::Invalid)
}
pub fn save_snapshot(
    db: &mut EncryptedDatabase,
    cmd: &SaveProjection,
    actor: &ProjectionActor,
) -> Result<ProjectionSnapshot> {
    save_with_checkpoint(db, cmd, actor, || {})
}
#[doc(hidden)]
pub fn save_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &SaveProjection,
    actor: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<ProjectionSnapshot> {
    require_human(actor, &cmd.request.context.owner)?;
    db.write_domain(|tx| {
        if let Some(s) = load_saved(tx, &cmd.id)? {
            return if s.snapshot.command == *cmd {
                Ok(s.snapshot)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let c = cursor(tx)?;
        let snapshot = confirm(&source(tx, &cmd.request, &c)?, cmd, actor)?;
        let saved = StoredSnapshot {
            cursor: c,
            snapshot: snapshot.clone(),
        };
        let b = serde_json::to_vec(&saved)?;
        tx.execute(
            "INSERT INTO portfolio_projection_snapshots VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![
                cmd.id,
                cmd.request.context.owner,
                cmd.request.context.account,
                cmd.request.catalog,
                cmd.confirmed_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        checkpoint();
        Ok(snapshot)
    })
}
pub fn refresh(db: &mut EncryptedDatabase, q: &ProjectionRequest) -> Result<ProjectionReport> {
    refresh_with_checkpoint(db, q, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    q: &ProjectionRequest,
    checkpoint: impl FnOnce(),
) -> Result<ProjectionReport> {
    db.write_domain(|tx|{let v=current(tx,q)?;let qb=serde_json::to_vec(q)?;let b=serde_json::to_vec(&v)?;tx.execute("INSERT INTO portfolio_projection_cache VALUES(?1,?2,?3,?4) ON CONFLICT(query_key) DO UPDATE SET query_json=excluded.query_json,report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![bytes_hash(&qb),qb,b,bytes_hash(&b)])?;checkpoint();Ok(v)})
}
fn load_cache(cn: &Connection, q: &ProjectionRequest) -> Result<ProjectionReport> {
    let qb = serde_json::to_vec(q)?;
    let(qbytes,b,h)=cn.query_row("SELECT query_json,report_json,report_sha256 FROM portfolio_projection_cache WHERE query_key=?1",[bytes_hash(&qb)],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?))).optional()?.ok_or(StoreError::Invalid)?;
    if qbytes != qb || bytes_hash(&b) != h {
        return Err(StoreError::Invalid);
    }
    let r: ProjectionReport = serde_json::from_slice(&b)?;
    if serde_json::to_vec(&r)? != b || r != current(cn, q)? {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load(db: &EncryptedDatabase, q: &ProjectionRequest) -> Result<ProjectionReport> {
    read(db, |cn| load_cache(cn, q))
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id FROM portfolio_projection_snapshots ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut values = vec![];
    for id in &ids {
        values.push(load_saved(cn, id)?.ok_or(StoreError::Invalid)?)
    }
    let mut canonical = b"nanfeng/portfolio-projection-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&values)?);
    Ok((ids.len() as u64, canonical))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let rows = cn
        .prepare("SELECT query_key,query_json FROM portfolio_projection_cache ORDER BY query_key")?
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut values = vec![];
    for (k, b) in &rows {
        let q: ProjectionRequest = serde_json::from_slice(b)?;
        if bytes_hash(b) != *k || serde_json::to_vec(&q)? != *b {
            return Err(StoreError::Invalid);
        }
        values.push(load_cache(cn, &q)?)
    }
    let mut canonical = b"nanfeng/portfolio-projection-cache/v1".to_vec();
    canonical.extend(serde_json::to_vec(&values)?);
    Ok((rows.len() as u64, canonical))
}
