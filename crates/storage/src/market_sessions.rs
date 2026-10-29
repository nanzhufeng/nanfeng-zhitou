use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::market_sessions::{MarketSessionObservation, MarketSessionStatus};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("market_sessions.sql");
#[derive(Debug, thiserror::Error)]
pub enum MarketSessionStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("invalid market session observation or listing identity")]
    Invalid,
}
fn status_text(value: MarketSessionStatus) -> Result<String, MarketSessionStoreError> {
    serde_json::from_value(serde_json::to_value(value)?).map_err(Into::into)
}
pub fn save(
    db: &mut EncryptedDatabase,
    value: &MarketSessionObservation,
) -> Result<bool, MarketSessionStoreError> {
    db.write_domain(|tx| save_tx(tx, value))
}
pub(crate) fn save_tx(
    tx: &rusqlite::Transaction<'_>,
    value: &MarketSessionObservation,
) -> Result<bool, MarketSessionStoreError> {
    value
        .validate()
        .map_err(|_| MarketSessionStoreError::Invalid)?;
    let bytes = serde_json::to_vec(value)?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let status = status_text(value.status)?;
    (||{let timezone:Option<String>=tx.query_row("SELECT l.timezone FROM listings l JOIN listing_versions v ON v.catalog=l.catalog AND v.listing=l.id WHERE l.catalog=?1 AND l.id=?2 AND v.revision=?3",params![value.catalog,value.listing,value.listing_revision],|r|r.get(0)).optional()?;if timezone.as_deref()!=Some(value.timezone.as_str()){return Err(rusqlite::Error::InvalidQuery)}let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT observation_json,observation_sha256 FROM market_session_observations WHERE id=?1",[&value.id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if let Some((old_bytes,old_hash))=old{if old_bytes==bytes&&old_hash==hash{return Ok(false)}return Err(rusqlite::Error::InvalidQuery)}tx.execute("INSERT INTO market_session_observations VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",params![value.id,value.catalog,value.listing,value.listing_revision,value.timezone,value.utc_offset_minutes,value.market_date,value.effective_ms,value.recorded_ms,value.source,value.semantic_version,status,bytes,hash])?;Ok(true)})().map_err(Into::into)
}
fn decode(row: &rusqlite::Row<'_>) -> Result<MarketSessionObservation, rusqlite::Error> {
    let id: String = row.get(0)?;
    let catalog: String = row.get(1)?;
    let listing: String = row.get(2)?;
    let revision: u32 = row.get(3)?;
    let timezone: String = row.get(4)?;
    let offset: i16 = row.get(5)?;
    let date: String = row.get(6)?;
    let effective: i64 = row.get(7)?;
    let recorded: i64 = row.get(8)?;
    let source: String = row.get(9)?;
    let semantic: String = row.get(10)?;
    let status: String = row.get(11)?;
    let bytes: Vec<u8> = row.get(12)?;
    let hash: String = row.get(13)?;
    if format!("{:x}", Sha256::digest(&bytes)) != hash {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let value: MarketSessionObservation =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if serde_json::to_vec(&value).map_err(|_| rusqlite::Error::InvalidQuery)? != bytes
        || value.validate_archived().is_err()
        || value.id != id
        || value.catalog != catalog
        || value.listing != listing
        || value.listing_revision != revision
        || value.timezone != timezone
        || value.utc_offset_minutes != offset
        || value.market_date != date
        || value.effective_ms != effective
        || value.recorded_ms != recorded
        || value.source != source
        || value.semantic_version != semantic
        || status_text(value.status).map_err(|_| rusqlite::Error::InvalidQuery)? != status
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(value)
}
pub fn list(
    db: &EncryptedDatabase,
    catalog: &str,
    listing: &str,
    revision: u32,
) -> Result<Vec<MarketSessionObservation>, MarketSessionStoreError> {
    Ok(db.read(|cn| validated_list(cn, catalog, listing, revision))?)
}
pub(crate) fn validated_list(
    cn: &rusqlite::Connection,
    catalog: &str,
    listing: &str,
    revision: u32,
) -> Result<Vec<MarketSessionObservation>, rusqlite::Error> {
    cn.prepare("SELECT id,catalog,listing,listing_revision,timezone,utc_offset_minutes,market_date,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256 FROM market_session_observations WHERE catalog=?1 AND listing=?2 AND listing_revision=?3 ORDER BY market_date,effective_ms,recorded_ms,id")?.query_map(params![catalog,listing,revision],decode)?.collect()
}
pub(crate) fn audit_facts(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), MarketSessionStoreError> {
    let facts=cn.prepare("SELECT id,catalog,listing,listing_revision,timezone,utc_offset_minutes,market_date,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256 FROM market_session_observations ORDER BY catalog,listing,listing_revision,market_date,effective_ms,recorded_ms,id")?.query_map([],decode)?.collect::<Result<Vec<_>,_>>()?;
    let mut out = b"nanfeng/market-session-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&facts)?);
    Ok((facts.len() as u64, out))
}
