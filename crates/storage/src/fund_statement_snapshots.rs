use crate::{
    fund_platform_profiles,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::fund_reconciliation::{FundStatementSnapshot, SnapshotError};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("fund_statement_snapshots.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] SnapshotError),
    #[error(transparent)]
    Profile(#[from] fund_platform_profiles::StoreError),
    #[error("基金快照不存在、被篡改、来源冲突或未授权")]
    Invalid,
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub(crate) fn load_connection(
    cn: &Connection,
    id: &str,
) -> Result<FundStatementSnapshot, StoreError> {
    let row = cn.query_row(
        "SELECT owner,account,catalog,fund,currency,profile_id,source,source_dedup,snapshot_json,snapshot_sha256
         FROM fund_statement_snapshots WHERE id=?1", [id],
        |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,
            r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,
            r.get::<_,String>(6)?,r.get::<_,String>(7)?,r.get::<_,Vec<u8>>(8)?,r.get::<_,String>(9)?)),
    ).optional()?.ok_or(StoreError::Invalid)?;
    let (owner, account, catalog, fund, currency, profile_id, source, dedup, b, d) = row;
    if hash(&b) != d {
        return Err(StoreError::Invalid);
    }
    let v: FundStatementSnapshot = serde_json::from_slice(&b)?;
    v.validate()?;
    if v.id != id
        || serde_json::to_vec(&v)? != b
        || (
            &v.owner,
            &v.account,
            &v.catalog,
            &v.fund,
            &v.currency,
            &v.profile_id,
            &v.source,
            &v.source_dedup,
        ) != (
            &owner,
            &account,
            &catalog,
            &fund,
            &currency,
            &profile_id,
            &source,
            &dedup,
        )
    {
        return Err(StoreError::Invalid);
    }
    authorize(cn, &v)?;
    Ok(v)
}
fn authorize(cn: &Connection, v: &FundStatementSnapshot) -> Result<(), StoreError> {
    let profile = fund_platform_profiles::read_connection(cn, &v.profile_id)?;
    if profile.account_reference != v.account
        || profile.recorded_ms > v.recorded_ms
        || !profile.authorizes(v.capability)
    {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
pub fn save(db: &mut EncryptedDatabase, v: &FundStatementSnapshot) -> Result<(), StoreError> {
    save_with_checkpoint(db, v, || {})
}
/// Synchronous checkpoint after insertion and before commit for recovery probes.
#[doc(hidden)]
pub fn save_with_checkpoint(
    db: &mut EncryptedDatabase,
    v: &FundStatementSnapshot,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    db.write_domain(|tx| {
        let saved = save_tx(tx, v)?;
        if saved {
            checkpoint();
        }
        Ok(())
    })
}
pub(crate) fn save_tx(
    tx: &rusqlite::Transaction<'_>,
    v: &FundStatementSnapshot,
) -> Result<bool, StoreError> {
    v.validate()?;
    authorize(tx, v)?;
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM fund_statement_snapshots WHERE id=?1)",
        [&v.id],
        |r| r.get(0),
    )?;
    if exists {
        return if load_connection(tx, &v.id)? == *v {
            Ok(false)
        } else {
            Err(StoreError::Invalid)
        };
    }
    let bytes = serde_json::to_vec(v)?;
    tx.execute("INSERT INTO fund_statement_snapshots
            (id,owner,account,catalog,fund,currency,profile_id,source,source_dedup,snapshot_json,snapshot_sha256)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![v.id,v.owner,v.account,v.catalog,v.fund,v.currency,v.profile_id,v.source,v.source_dedup,
                bytes,hash(&bytes)])?;
    Ok(true)
}

pub fn load(db: &EncryptedDatabase, id: &str) -> Result<FundStatementSnapshot, StoreError> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = load_connection(&tx, id);
        tx.commit()?;
        Ok(result)
    })?
}
pub fn list(
    db: &EncryptedDatabase,
    owner: &str,
    account: &str,
) -> Result<Vec<FundStatementSnapshot>, StoreError> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = (|| {
            let ids = tx.prepare("SELECT id FROM fund_statement_snapshots WHERE owner=?1 AND account=?2 ORDER BY id")?
                .query_map(params![owner,account], |r| r.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;
            ids.iter().map(|id| load_connection(&tx,id)).collect()
        })();
        tx.commit()?;
        Ok(result)
    })?
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let ids = cn
        .prepare("SELECT id FROM fund_statement_snapshots ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let facts = ids
        .iter()
        .map(|id| load_connection(cn, id))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = b"nanfeng/fund-statement-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&facts)?);
    Ok((facts.len() as u64, out))
}
