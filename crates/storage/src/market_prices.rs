use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::market_prices::PriceObservation;
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("market_prices.sql");
#[derive(Debug, thiserror::Error)]
pub enum MarketPriceStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("invalid market price observation or listing identity")]
    Invalid,
}

pub fn save(
    db: &mut EncryptedDatabase,
    observation: &PriceObservation,
) -> Result<bool, MarketPriceStoreError> {
    db.write_domain(|tx| save_tx(tx, observation))
}
pub(crate) fn save_tx(
    tx: &rusqlite::Transaction<'_>,
    observation: &PriceObservation,
) -> Result<bool, MarketPriceStoreError> {
    observation
        .validate()
        .map_err(|_| MarketPriceStoreError::Invalid)?;
    let bytes = serde_json::to_vec(observation)?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    (|| { let currency: Option<String>=tx.query_row("SELECT currency FROM listings l JOIN listing_versions v ON v.catalog=l.catalog AND v.listing=l.id WHERE l.catalog=?1 AND l.id=?2 AND v.revision=?3",params![observation.catalog,observation.listing,observation.listing_revision],|row|row.get(0)).optional()?; if currency.as_deref()!=Some(observation.currency.as_str()){return Err(rusqlite::Error::InvalidQuery)}; let existing:Option<(Vec<u8>,String)>=tx.query_row("SELECT observation_json,observation_sha256 FROM market_price_observations WHERE id=?1",[&observation.id],|row|Ok((row.get(0)?,row.get(1)?))).optional()?; if let Some((old,old_hash))=existing {if old==bytes&&old_hash==hash{return Ok(false)} return Err(rusqlite::Error::InvalidQuery)}; tx.execute("INSERT INTO market_price_observations VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",params![observation.id,observation.catalog,observation.listing,observation.listing_revision,observation.currency,serde_json::to_value(observation.interval).map_err(|_|rusqlite::Error::InvalidQuery)?.as_str(),observation.effective_ms,observation.recorded_ms,observation.source,observation.semantic_version,serde_json::to_value(observation.status).map_err(|_|rusqlite::Error::InvalidQuery)?.as_str(),bytes,hash])?; Ok(true) })().map_err(Into::into)
}
fn decode(r: &rusqlite::Row<'_>) -> Result<PriceObservation, rusqlite::Error> {
    let bytes: Vec<u8> = r.get(11)?;
    let hash: String = r.get(12)?;
    let v: PriceObservation =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let text = |x| serde_json::from_value::<String>(x).map_err(|_| rusqlite::Error::InvalidQuery);
    if v.validate().is_err()
        || format!("{:x}", Sha256::digest(&bytes)) != hash
        || serde_json::to_vec(&v).map_err(|_| rusqlite::Error::InvalidQuery)? != bytes
        || v.id != r.get::<_, String>(0)?
        || v.catalog != r.get::<_, String>(1)?
        || v.listing != r.get::<_, String>(2)?
        || v.listing_revision != r.get::<_, u32>(3)?
        || v.currency != r.get::<_, String>(4)?
        || text(serde_json::to_value(v.interval).map_err(|_| rusqlite::Error::InvalidQuery)?)?
            != r.get::<_, String>(5)?
        || v.effective_ms != r.get::<_, i64>(6)?
        || v.recorded_ms != r.get::<_, i64>(7)?
        || v.source != r.get::<_, String>(8)?
        || v.semantic_version != r.get::<_, String>(9)?
        || text(serde_json::to_value(v.status).map_err(|_| rusqlite::Error::InvalidQuery)?)?
            != r.get::<_, String>(10)?
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(v)
}
const COLUMNS: &str = "id,catalog,listing,listing_revision,currency,interval,effective_ms,recorded_ms,source,semantic_version,status,observation_json,observation_sha256";
pub fn list(
    db: &EncryptedDatabase,
    catalog: &str,
    listing: &str,
    revision: u32,
) -> Result<Vec<PriceObservation>, MarketPriceStoreError> {
    Ok(db.read(|cn| validated_list(cn, catalog, listing, revision))?)
}
pub(crate) fn validated_list(
    cn: &rusqlite::Connection,
    catalog: &str,
    listing: &str,
    revision: u32,
) -> Result<Vec<PriceObservation>, rusqlite::Error> {
    cn.prepare(&format!("SELECT {COLUMNS} FROM market_price_observations WHERE catalog=?1 AND listing=?2 AND listing_revision=?3 ORDER BY effective_ms,recorded_ms,id"))?.query_map(params![catalog,listing,revision],decode)?.collect()
}
pub(crate) fn audit_facts(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), MarketPriceStoreError> {
    let values = cn
        .prepare(&format!(
            "SELECT {COLUMNS} FROM market_price_observations ORDER BY effective_ms,recorded_ms,id"
        ))?
        .query_map([], decode)?
        .collect::<Result<Vec<_>, _>>()?;
    // Retain the existing audit byte representation for schemas 1-43.
    let rows = values
        .iter()
        .map(|v| {
            let b = serde_json::to_vec(v)?;
            let h = format!("{:x}", Sha256::digest(&b));
            Ok((v.id.clone(), b, h))
        })
        .collect::<Result<Vec<_>, serde_json::Error>>()?;
    let mut out = b"nanfeng/market-price-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
