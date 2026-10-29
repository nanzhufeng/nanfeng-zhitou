use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::fx_rates::{FxRateObservation, FxStatus};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("fx_rates.sql");

#[derive(Debug, thiserror::Error)]
pub enum FxStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("invalid fx observation")]
    Invalid,
}

fn status_text(status: FxStatus) -> Result<String, FxStoreError> {
    serde_json::from_value(serde_json::to_value(status)?).map_err(Into::into)
}

pub fn save(
    db: &mut EncryptedDatabase,
    observation: &FxRateObservation,
) -> Result<bool, FxStoreError> {
    db.write_domain(|tx| save_tx(tx, observation))
}
pub(crate) fn save_tx(
    tx: &rusqlite::Transaction<'_>,
    observation: &FxRateObservation,
) -> Result<bool, FxStoreError> {
    if !observation.validate() {
        return Err(FxStoreError::Invalid);
    }
    let bytes = serde_json::to_vec(observation)?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let status = status_text(observation.status)?;
    (||->Result<bool,rusqlite::Error>{
        let existing: Option<(Vec<u8>, String)> = tx
            .query_row(
                "SELECT observation_json,observation_sha256 FROM fx_rate_observations WHERE id=?1",
                [&observation.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((old_bytes, old_hash)) = existing {
            if old_bytes == bytes && old_hash == hash {
                return Ok(false);
            }
            return Err(rusqlite::Error::InvalidQuery);
        }
        tx.execute(
            "INSERT INTO fx_rate_observations(id,base_currency,quote_currency,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                observation.id,
                observation.base_currency,
                observation.quote_currency,
                observation.effective_ms,
                observation.recorded_ms,
                observation.source,
                observation.semantic_version,
                status,
                bytes,
                hash,
            ],
        )?;
        Ok(true)
    })().map_err(Into::into)
}

pub fn list(db: &EncryptedDatabase) -> Result<Vec<FxRateObservation>, FxStoreError> {
    Ok(db.read(validated_list)?)
}
pub(crate) fn find(db: &EncryptedDatabase, id: &str) -> Result<Option<FxRateObservation>, FxStoreError> {
    Ok(db.read(|cn| cn.query_row("SELECT id,base_currency,quote_currency,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256 FROM fx_rate_observations WHERE id=?1", [id], decode_row).optional())?)
}
pub(crate) fn validated_list(
    cn: &rusqlite::Connection,
) -> Result<Vec<FxRateObservation>, rusqlite::Error> {
    cn.prepare("SELECT id,base_currency,quote_currency,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256 FROM fx_rate_observations ORDER BY effective_ms,recorded_ms,id")?.query_map([],decode_row)?.collect()
}

fn decode_row(row: &rusqlite::Row<'_>) -> Result<FxRateObservation, rusqlite::Error> {
    let id: String = row.get(0)?;
    let base_currency: String = row.get(1)?;
    let quote_currency: String = row.get(2)?;
    let effective_ms: i64 = row.get(3)?;
    let recorded_ms: i64 = row.get(4)?;
    let source: String = row.get(5)?;
    let semantic_version: String = row.get(6)?;
    let status: String = row.get(7)?;
    let bytes: Vec<u8> = row.get(8)?;
    let hash: String = row.get(9)?;
    if format!("{:x}", Sha256::digest(&bytes)) != hash {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let value: FxRateObservation =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if !value.validate()
        || value.id != id
        || value.base_currency != base_currency
        || value.quote_currency != quote_currency
        || value.effective_ms != effective_ms
        || value.recorded_ms != recorded_ms
        || value.source != source
        || value.semantic_version != semantic_version
        || status_text(value.status).map_err(|_| rusqlite::Error::InvalidQuery)? != status
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(value)
}

pub(crate) fn audit_facts(
    connection: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), FxStoreError> {
    let rows = connection
        .prepare("SELECT id,base_currency,quote_currency,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256 FROM fx_rate_observations ORDER BY effective_ms,recorded_ms,id")?
        .query_map([], decode_row)?
        .collect::<Result<Vec<_>, _>>()?;
    let canonical = serde_json::to_vec(&rows)?;
    let mut bytes = b"nanfeng/fx-rate-audit/v1".to_vec();
    bytes.extend(canonical);
    Ok((rows.len() as u64, bytes))
}
