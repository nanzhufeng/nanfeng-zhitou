use crate::{
    fund_orders,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::fund_position_projection::{
    FUND_POSITION_VERSION, FundPositionProjectionResult, project_version,
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("fund_position_projection.sql");

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    FundOrders(#[from] fund_orders::StoreError),
    #[error("基金持仓投影缓存已损坏或已过期")]
    Invalid,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn source(
    db: &EncryptedDatabase,
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
    version: &str,
) -> Result<FundPositionProjectionResult, StoreError> {
    let (orders, confirmations) = fund_orders::list(db)?;
    project_version(
        version,
        &orders,
        &confirmations,
        owner,
        account,
        catalog,
        fund,
        as_of_ms,
    )
    .map_err(|_| StoreError::Invalid)
}

pub fn refresh(
    db: &mut EncryptedDatabase,
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
) -> Result<FundPositionProjectionResult, StoreError> {
    let value = source(
        db,
        owner,
        account,
        catalog,
        fund,
        as_of_ms,
        FUND_POSITION_VERSION,
    )?;
    let bytes = serde_json::to_vec(&value)?;
    let digest = hash(&bytes);
    db.write(|tx| {
        tx.execute(
            "INSERT INTO fund_position_projection_cache
             (owner,account,catalog,fund,as_of_ms,projection_json,projection_sha256)
             VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(owner,account,catalog,fund,as_of_ms) DO UPDATE
             SET projection_json=excluded.projection_json,projection_sha256=excluded.projection_sha256",
            params![owner, account, catalog, fund, as_of_ms, bytes, digest],
        )?;
        Ok(())
    })?;
    Ok(value)
}

pub fn load(
    db: &EncryptedDatabase,
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
) -> Result<FundPositionProjectionResult, StoreError> {
    let cached = db.read(|cn| {
        cn.query_row(
            "SELECT projection_json,projection_sha256 FROM fund_position_projection_cache
             WHERE owner=?1 AND account=?2 AND catalog=?3 AND fund=?4 AND as_of_ms=?5",
            params![owner, account, catalog, fund, as_of_ms],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()
    })?;
    let (bytes, digest) = cached.ok_or(StoreError::Invalid)?;
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let cached: FundPositionProjectionResult = serde_json::from_slice(&bytes)?;
    let actual = source(
        db,
        owner,
        account,
        catalog,
        fund,
        as_of_ms,
        cached.version(),
    )?;
    if cached != actual || serde_json::to_vec(&cached)? != bytes {
        return Err(StoreError::Invalid);
    }
    Ok(cached)
}

pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn
        .prepare(
            "SELECT owner,account,catalog,fund,as_of_ms,projection_json,projection_sha256
             FROM fund_position_projection_cache
             ORDER BY owner,account,catalog,fund,as_of_ms",
        )?
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, Vec<u8>>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let (orders, confirmations) = fund_orders::list_connection(cn)?;
    for (owner, account, catalog, fund, as_of_ms, bytes, digest) in &rows {
        if hash(bytes) != *digest {
            return Err(StoreError::Invalid);
        }
        let value: FundPositionProjectionResult = serde_json::from_slice(bytes)?;
        let actual = project_version(
            value.version(),
            &orders,
            &confirmations,
            owner,
            account,
            catalog,
            fund,
            *as_of_ms,
        )
        .map_err(|_| StoreError::Invalid)?;
        if value != actual || serde_json::to_vec(&value)? != *bytes {
            return Err(StoreError::Invalid);
        }
    }
    let mut canonical = b"nanfeng/fund-position-projection-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, canonical))
}
