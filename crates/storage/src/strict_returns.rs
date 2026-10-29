//! Immutable calculation reports and rebuildable caches, never financial writes.
use crate::{
    events,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{events::AccountContext, research::bytes_hash, strict_returns::*};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("strict_returns_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("strict_returns_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] StrictReturnError),
    #[error("strict return source, report or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
fn read<T>(db: &EncryptedDatabase, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let r = f(&tx);
        tx.commit()?;
        Ok(r)
    })?
}
fn calculate(cn: &Connection, s: &StrictReturnSpec) -> Result<StrictReturnReport> {
    let j = events::load(cn, &s.analysis.balance.context).map_err(|_| StoreError::Invalid)?;
    Ok(analyze(&j, s)?)
}
pub fn preview(db: &EncryptedDatabase, s: &StrictReturnSpec) -> Result<StrictReturnReport> {
    read(db, |cn| calculate(cn, s))
}
fn load_fact(cn: &Connection, c: &AccountContext, id: &str) -> Result<Option<StrictReturnReport>> {
    let row=cn.query_row("SELECT currency,known_seq,recorded_ms,report_json,report_sha256 FROM strict_return_reports WHERE id=?1 AND owner=?2 AND account=?3",params![id,c.owner,c.account],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((currency, known, time, b, h)) = row else {
        return Ok(None);
    };
    let r: StrictReturnReport = serde_json::from_slice(&b)?;
    let s = &r.spec.analysis;
    if bytes_hash(&b) != h
        || serde_json::to_vec(&r)? != b
        || s.id != id
        || s.balance.context != *c
        || currency != c.currency
        || s.balance.known_seq != known
        || s.recorded_ms != time
        || calculate(cn, &r.spec)? != r
    {
        return Err(StoreError::Invalid);
    }
    Ok(Some(r))
}
pub fn load(db: &EncryptedDatabase, c: &AccountContext, id: &str) -> Result<StrictReturnReport> {
    read(db, |cn| load_connection(cn, c, id))
}
pub(crate) fn load_connection(
    cn: &Connection,
    c: &AccountContext,
    id: &str,
) -> Result<StrictReturnReport> {
    load_fact(cn, c, id)?.ok_or(StoreError::Invalid)
}
pub fn save(db: &mut EncryptedDatabase, s: &StrictReturnSpec) -> Result<StrictReturnReport> {
    save_with_checkpoint(db, s, || {})
}
#[doc(hidden)]
pub fn save_with_checkpoint(
    db: &mut EncryptedDatabase,
    s: &StrictReturnSpec,
    checkpoint: impl FnOnce(),
) -> Result<StrictReturnReport> {
    db.write_domain(|tx| {
        let c = &s.analysis.balance.context;
        let id = &s.analysis.id;
        if let Some(r) = load_fact(tx, c, id)? {
            return if r.spec == *s {
                Ok(r)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let r = calculate(tx, s)?;
        let b = serde_json::to_vec(&r)?;
        tx.execute(
            "INSERT INTO strict_return_reports VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                id,
                c.owner,
                c.account,
                c.currency,
                s.analysis.balance.known_seq,
                s.analysis.recorded_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        checkpoint();
        Ok(r)
    })
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    c: &AccountContext,
    id: &str,
) -> Result<StrictReturnReport> {
    refresh_with_checkpoint(db, c, id, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &AccountContext,
    id: &str,
    checkpoint: impl FnOnce(),
) -> Result<StrictReturnReport> {
    db.write_domain(|tx|{let r=load_fact(tx,c,id)?.ok_or(StoreError::Invalid)?;let b=serde_json::to_vec(&r)?;tx.execute("INSERT INTO strict_return_cache VALUES(?1,?2,?3,?4,?5) ON CONFLICT(report_id) DO UPDATE SET owner=excluded.owner,account=excluded.account,report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![id,c.owner,c.account,b,bytes_hash(&b)])?;checkpoint();Ok(r)})
}
fn cached(cn: &Connection, c: &AccountContext, id: &str) -> Result<StrictReturnReport> {
    let(b,h)=cn.query_row("SELECT report_json,report_sha256 FROM strict_return_cache WHERE report_id=?1 AND owner=?2 AND account=?3",params![id,c.owner,c.account],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?))).optional()?.ok_or(StoreError::Invalid)?;
    if bytes_hash(&b) != h {
        return Err(StoreError::Invalid);
    }
    let r: StrictReturnReport = serde_json::from_slice(&b)?;
    if serde_json::to_vec(&r)? != b || Some(&r) != load_fact(cn, c, id)?.as_ref() {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load_cache(
    db: &EncryptedDatabase,
    c: &AccountContext,
    id: &str,
) -> Result<StrictReturnReport> {
    read(db, |cn| cached(cn, c, id))
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let keys = cn
        .prepare(
            "SELECT id,owner,account,currency FROM strict_return_reports ORDER BY owner,account,id",
        )?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                AccountContext {
                    owner: r.get(1)?,
                    account: r.get(2)?,
                    currency: r.get(3)?,
                },
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut rows = vec![];
    for (id, c) in &keys {
        rows.push(load_fact(cn, c, id)?.ok_or(StoreError::Invalid)?)
    }
    let mut canonical = b"nanfeng/strict-return-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&rows)?);
    Ok((keys.len() as u64, canonical))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let keys=cn.prepare("SELECT report_id,owner,account FROM strict_return_cache ORDER BY owner,account,report_id")?.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut rows = vec![];
    for (id, owner, account) in &keys {
        let currency: String = cn.query_row(
            "SELECT currency FROM strict_return_reports WHERE id=?1 AND owner=?2 AND account=?3",
            params![id, owner, account],
            |r| r.get(0),
        )?;
        rows.push(cached(
            cn,
            &AccountContext {
                owner: owner.clone(),
                account: account.clone(),
                currency,
            },
            id,
        )?)
    }
    let mut canonical = b"nanfeng/strict-return-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&rows)?);
    Ok((keys.len() as u64, canonical))
}
