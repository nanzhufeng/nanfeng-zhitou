use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::fund_platforms::{
    FundPlatformCapability, FundPlatformError, FundPlatformProfile,
};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("fund_platform_profiles.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] FundPlatformError),
    #[error("基金平台配置无效或未授权")]
    Invalid,
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn save(db: &mut EncryptedDatabase, v: &FundPlatformProfile) -> Result<(), StoreError> {
    db.write_domain(|tx| save_tx(tx, v))
}
pub(crate) fn save_tx(
    tx: &rusqlite::Transaction<'_>,
    v: &FundPlatformProfile,
) -> Result<(), StoreError> {
    v.validate()?;
    let b = serde_json::to_vec(v)?;
    tx.execute(
        "INSERT INTO fund_platform_profiles VALUES(?1,?2,?3,?4)",
        params![v.id, b, hash(&b), v.recorded_ms],
    )?;
    Ok(())
}

pub(crate) fn read_connection(
    cn: &Connection,
    id: &str,
) -> Result<FundPlatformProfile, StoreError> {
    let (b, d, recorded): (Vec<u8>, String, i64) = cn
        .query_row(
            "SELECT profile_json,profile_sha256,recorded_ms FROM fund_platform_profiles WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    if hash(&b) != d {
        return Err(StoreError::Invalid);
    }
    let v: FundPlatformProfile = serde_json::from_slice(&b)?;
    v.validate()?;
    if v.id != id || v.recorded_ms != recorded || serde_json::to_vec(&v)? != b {
        return Err(StoreError::Invalid);
    }
    Ok(v)
}
pub fn authorize(
    db: &EncryptedDatabase,
    id: &str,
    c: FundPlatformCapability,
) -> Result<(), StoreError> {
    let v = db.read(|cn| read_connection(cn, id).map_err(|_| rusqlite::Error::InvalidQuery))?;
    if !v.authorizes(c) {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows=cn.prepare("SELECT id,profile_json,profile_sha256,recorded_ms FROM fund_platform_profiles ORDER BY id")?.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (id, b, d, t) in &rows {
        if *t < 0 || hash(b) != *d {
            return Err(StoreError::Invalid);
        }
        let v: FundPlatformProfile = serde_json::from_slice(b)?;
        if v.id != *id || v.recorded_ms != *t || serde_json::to_vec(&v)? != *b {
            return Err(StoreError::Invalid);
        }
        v.validate()?;
    }
    let mut out = b"nanfeng/fund-platform-profile-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
