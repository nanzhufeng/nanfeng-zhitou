use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::trade_executions::{TradeError, TradeExecution, TradeSide};
use rusqlite::{OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("trade_executions.sql");

#[derive(Debug, thiserror::Error)]
pub enum TradeStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] TradeError),
    #[error("invalid trade account, currency, listing identity, or reversal")]
    Invalid,
}

fn side_text(value: TradeSide) -> Result<String, TradeStoreError> {
    serde_json::to_value(value)?
        .as_str()
        .map(str::to_owned)
        .ok_or(TradeStoreError::Invalid)
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn save(db: &mut EncryptedDatabase, value: &TradeExecution) -> Result<bool, TradeStoreError> {
    db.write(|tx| save_tx(tx, value).map_err(|_| rusqlite::Error::InvalidQuery))
        .map_err(Into::into)
}

pub(crate) fn save_tx(
    tx: &Transaction<'_>,
    value: &TradeExecution,
) -> Result<bool, TradeStoreError> {
    value.validate()?;
    let bytes = serde_json::to_vec(value)?;
    let digest = hash(&bytes);
    let side = side_text(value.side)?;
    {
        let active: Option<bool> = tx.query_row("SELECT EXISTS(SELECT 1 FROM cash_accounts WHERE owner=?1 AND account=?2 AND state='active')", params![value.owner,value.account], |row| row.get(0)).optional()?;
        let currency: Option<String> = tx.query_row("SELECT l.currency FROM listings l JOIN listing_versions v ON v.catalog=l.catalog AND v.listing=l.id WHERE l.catalog=?1 AND l.id=?2 AND v.revision=?3", params![value.catalog,value.listing,value.listing_revision], |row| row.get(0)).optional()?;
        let instrument: Option<String> = tx
            .query_row(
                "SELECT instrument FROM listings WHERE catalog=?1 AND id=?2",
                params![value.catalog, value.listing],
                |row| row.get(0),
            )
            .optional()?;
        let currency_enabled: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM currency_registry WHERE owner=?1 AND code=?2 AND enabled=1)", params![value.owner,value.currency], |row| row.get(0))?;
        if active != Some(true)
            || currency.as_deref() != Some(value.currency.as_str())
            || instrument.as_deref() != Some(value.instrument.as_str())
            || !currency_enabled
        {
            return Err(TradeStoreError::Invalid);
        }
        if let Some(target) = &value.reverses {
            let target_context: Option<(String,String,String,String,i64)> = tx.query_row("SELECT owner,account,catalog,instrument,recorded_ms FROM trade_executions WHERE id=?1", [target], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?))).optional()?;
            if !matches!(target_context, Some((ref owner,ref account,ref catalog,ref instrument,recorded)) if owner==&value.owner && account==&value.account && catalog==&value.catalog && instrument==&value.instrument && recorded<=value.recorded_ms)
            {
                return Err(TradeStoreError::Invalid);
            }
        }
        let old: Option<(Vec<u8>, String)> = tx
            .query_row(
                "SELECT execution_json,execution_sha256 FROM trade_executions WHERE id=?1",
                [&value.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((old_bytes, old_digest)) = old {
            return if old_bytes == bytes && old_digest == digest {
                Ok(false)
            } else {
                Err(TradeStoreError::Invalid)
            };
        }
        tx.execute("INSERT INTO trade_executions VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22)", params![value.id,value.owner,value.account,value.catalog,value.instrument,value.listing,value.listing_revision,side,value.quantity.to_string(),value.execution_price.to_string(),value.fee.to_string(),value.tax.to_string(),value.currency,value.trade_ms,value.settlement_ms,value.recorded_ms,value.source,value.dedup_id,value.source_version,value.reverses,bytes,digest])?;
        Ok(true)
    }
}

const SELECT: &str = "SELECT id,owner,account,catalog,instrument,listing,listing_revision,side,quantity,execution_price,fee,tax,currency,trade_ms,settlement_ms,recorded_ms,source,dedup_id,source_version,reverses,execution_json,execution_sha256 FROM trade_executions";
fn decode(row: &rusqlite::Row<'_>) -> Result<TradeExecution, rusqlite::Error> {
    let id: String = row.get(0)?;
    let owner: String = row.get(1)?;
    let account: String = row.get(2)?;
    let catalog: String = row.get(3)?;
    let instrument: String = row.get(4)?;
    let listing: String = row.get(5)?;
    let revision: u32 = row.get(6)?;
    let side: String = row.get(7)?;
    let quantity: String = row.get(8)?;
    let price: String = row.get(9)?;
    let fee: String = row.get(10)?;
    let tax: String = row.get(11)?;
    let currency: String = row.get(12)?;
    let trade: i64 = row.get(13)?;
    let settlement: i64 = row.get(14)?;
    let recorded: i64 = row.get(15)?;
    let source: String = row.get(16)?;
    let dedup: String = row.get(17)?;
    let version: String = row.get(18)?;
    let reverses: Option<String> = row.get(19)?;
    let bytes: Vec<u8> = row.get(20)?;
    let digest: String = row.get(21)?;
    if hash(&bytes) != digest {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let value: TradeExecution =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if value.validate().is_err()
        || value.id != id
        || value.owner != owner
        || value.account != account
        || value.catalog != catalog
        || value.instrument != instrument
        || value.listing != listing
        || value.listing_revision != revision
        || side_text(value.side).map_err(|_| rusqlite::Error::InvalidQuery)? != side
        || value.quantity.to_string() != quantity
        || value.execution_price.to_string() != price
        || value.fee.to_string() != fee
        || value.tax.to_string() != tax
        || value.currency != currency
        || value.trade_ms != trade
        || value.settlement_ms != settlement
        || value.recorded_ms != recorded
        || value.source != source
        || value.dedup_id != dedup
        || value.source_version != version
        || value.reverses != reverses
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(value)
}
pub fn list(
    db: &EncryptedDatabase,
    owner: &str,
    account: &str,
) -> Result<Vec<TradeExecution>, TradeStoreError> {
    Ok(db.read(|cn| validated_list(cn, owner, account))?)
}
pub(crate) fn validated_list(
    cn: &rusqlite::Connection,
    owner: &str,
    account: &str,
) -> Result<Vec<TradeExecution>, rusqlite::Error> {
    cn.prepare(&format!(
        "{SELECT} WHERE owner=?1 AND account=?2 ORDER BY trade_ms,recorded_ms,id"
    ))?
    .query_map(params![owner, account], decode)?
    .collect::<Result<Vec<_>, _>>()
}
pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), TradeStoreError> {
    let facts = cn
        .prepare(&format!(
            "{SELECT} ORDER BY owner,account,catalog,instrument,trade_ms,recorded_ms,id"
        ))?
        .query_map([], decode)?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = b"nanfeng/trade-execution-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&facts)?);
    Ok((facts.len() as u64, out))
}
