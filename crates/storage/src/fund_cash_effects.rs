use crate::{
    fund_orders,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::fund_cash_effects::{FundCashEffects, derive};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("fund_cash_effects.sql");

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
    #[error("基金现金影响缓存已损坏或过期")]
    Invalid,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn source(db: &EncryptedDatabase, cutoff_ms: i64) -> Result<FundCashEffects, StoreError> {
    let (orders, confirmations) = fund_orders::list(db)?;
    Ok(derive(&orders, &confirmations, cutoff_ms))
}

pub fn refresh(db: &mut EncryptedDatabase, cutoff_ms: i64) -> Result<FundCashEffects, StoreError> {
    let value = source(db, cutoff_ms)?;
    let bytes = serde_json::to_vec(&value)?;
    let digest = hash(&bytes);
    db.write(|tx| {
        tx.execute(
            "INSERT INTO fund_cash_effect_view_cache(cutoff_ms,effect_json,effect_sha256)
             VALUES(?1,?2,?3)
             ON CONFLICT(cutoff_ms) DO UPDATE
             SET effect_json=excluded.effect_json,effect_sha256=excluded.effect_sha256",
            params![cutoff_ms, bytes, digest],
        )?;
        Ok(())
    })?;
    Ok(value)
}

pub fn load(db: &EncryptedDatabase, cutoff_ms: i64) -> Result<FundCashEffects, StoreError> {
    let row = db.read(|cn| {
        cn.query_row(
            "SELECT effect_json,effect_sha256 FROM fund_cash_effect_view_cache WHERE cutoff_ms=?1",
            [cutoff_ms],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()
    })?;
    let (bytes, digest) = row.ok_or(StoreError::Invalid)?;
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let value: FundCashEffects = serde_json::from_slice(&bytes)?;
    if value != source(db, cutoff_ms)? || serde_json::to_vec(&value)? != bytes {
        return Err(StoreError::Invalid);
    }
    Ok(value)
}

pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn.prepare("SELECT cutoff_ms,effect_json,effect_sha256 FROM fund_cash_effect_view_cache ORDER BY cutoff_ms")?
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?, r.get::<_, String>(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    let (orders, confirmations) = fund_orders::list_connection(cn)?;
    for (cutoff, bytes, digest) in &rows {
        if hash(bytes) != *digest {
            return Err(StoreError::Invalid);
        }
        let value: FundCashEffects = serde_json::from_slice(bytes)?;
        if value != derive(&orders, &confirmations, *cutoff)
            || serde_json::to_vec(&value)? != *bytes
        {
            return Err(StoreError::Invalid);
        }
    }
    let mut out = b"nanfeng/fund-cash-effect-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
