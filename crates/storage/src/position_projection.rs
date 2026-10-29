use crate::{
    trade_executions,
    trade_executions::TradeStoreError,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::position_projection::{PositionProjection, ProjectionError, project};
use rusqlite::params;
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("position_projection.sql");
#[derive(Debug, thiserror::Error)]
pub enum PositionStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Projection(#[from] ProjectionError),
    #[error(transparent)]
    Trade(#[from] TradeStoreError),
    #[error("持仓投影缓存已损坏或已过期")]
    Invalid,
}
fn hash(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    owner: &str,
    account: &str,
    catalog: &str,
    instrument: &str,
    currency: &str,
    as_of_ms: i64,
) -> Result<PositionProjection, PositionStoreError> {
    let all = trade_executions::list(db, owner, account)?;
    let rows: Vec<_> = all
        .into_iter()
        .filter(|v| v.catalog == catalog && v.instrument == instrument && v.currency == currency)
        .collect();
    let value = project(&rows, as_of_ms)?;
    let bytes = serde_json::to_vec(&value)?;
    let digest = hash(&bytes);
    db.write(|tx|{tx.execute("INSERT INTO position_projection_cache VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11) ON CONFLICT(owner,account,catalog,instrument,currency,as_of_ms) DO UPDATE SET input_fingerprint=excluded.input_fingerprint,input_count=excluded.input_count,cost_basis_version=excluded.cost_basis_version,projection_json=excluded.projection_json,projection_sha256=excluded.projection_sha256",params![owner,account,catalog,instrument,currency,as_of_ms,value.input_fingerprint,i64::try_from(value.input_count).map_err(|_|rusqlite::Error::InvalidQuery)?,value.cost_basis_version,bytes,digest])?;Ok(())})?;
    Ok(value)
}
pub fn load(
    db: &EncryptedDatabase,
    owner: &str,
    account: &str,
    catalog: &str,
    instrument: &str,
    currency: &str,
    as_of_ms: i64,
) -> Result<PositionProjection, PositionStoreError> {
    let(bytes,digest):(Vec<u8>,String)=db.read(|cn|cn.query_row("SELECT projection_json,projection_sha256 FROM position_projection_cache WHERE owner=?1 AND account=?2 AND catalog=?3 AND instrument=?4 AND currency=?5 AND as_of_ms=?6",params![owner,account,catalog,instrument,currency,as_of_ms],|r|Ok((r.get(0)?,r.get(1)?))) )?;
    if hash(&bytes) != digest {
        return Err(PositionStoreError::Invalid);
    }
    let cached: PositionProjection = serde_json::from_slice(&bytes)?;
    let all = trade_executions::list(db, owner, account)?;
    let rows: Vec<_> = all
        .into_iter()
        .filter(|v| v.catalog == catalog && v.instrument == instrument && v.currency == currency)
        .collect();
    let actual = project(&rows, as_of_ms)?;
    if cached != actual {
        return Err(PositionStoreError::Invalid);
    }
    Ok(cached)
}
pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), PositionStoreError> {
    let rows=cn.prepare("SELECT projection_json,projection_sha256 FROM position_projection_cache ORDER BY owner,account,catalog,instrument,currency,as_of_ms")?.query_map([],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, h) in &rows {
        if hash(b) != *h {
            return Err(PositionStoreError::Invalid);
        }
        serde_json::from_slice::<PositionProjection>(b)?;
    }
    let mut out = b"nanfeng/position-projection-cache-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
