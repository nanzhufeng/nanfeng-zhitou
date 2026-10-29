//! Cache for a replayed ledger view. This module never writes source facts.
use crate::{
    declared_cash_balances, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    events::AccountContext,
    trade_ledger::{TradeLedger, TradeLedgerError, replay},
};
use rusqlite::params;
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("trade_ledger.sql");
#[derive(Debug, thiserror::Error)]
pub enum TradeLedgerStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Trade(#[from] crate::trade_executions::TradeStoreError),
    #[error(transparent)]
    Balance(#[from] crate::declared_cash_balances::DeclaredBalanceStoreError),
    #[error(transparent)]
    Domain(#[from] TradeLedgerError),
    #[error("交易账本派生缓存已损坏或过期")]
    Invalid,
}
fn hash(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
fn source(
    db: &EncryptedDatabase,
    c: &AccountContext,
    cutoff: i64,
    opening: &str,
    stated: &str,
) -> Result<(TradeLedger, String), TradeLedgerStoreError> {
    let trades = trade_executions::list(db, &c.owner, &c.account)?;
    let balances = declared_cash_balances::list(db, c)?;
    let o = balances
        .iter()
        .find(|v| v.id == opening)
        .ok_or(TradeLedgerStoreError::Invalid)?;
    let s = balances
        .iter()
        .find(|v| v.id == stated)
        .ok_or(TradeLedgerStoreError::Invalid)?;
    let ledger = replay(c, cutoff, &trades, o, s)?;
    let input = hash(&serde_json::to_vec(&(&trades, o, s))?);
    Ok((ledger, input))
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    c: &AccountContext,
    cutoff: i64,
    opening: &str,
    stated: &str,
) -> Result<TradeLedger, TradeLedgerStoreError> {
    let (value, input) = source(db, c, cutoff, opening, stated)?;
    let bytes = serde_json::to_vec(&value)?;
    let digest = hash(&bytes);
    db.write(|tx|{tx.execute("INSERT INTO trade_ledger_view_cache VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(owner,account,currency,cutoff_ms,opening_id,stated_id) DO UPDATE SET input_sha256=excluded.input_sha256,ledger_json=excluded.ledger_json,ledger_sha256=excluded.ledger_sha256",params![c.owner,c.account,c.currency,cutoff,opening,stated,input,bytes,digest])?;Ok(())})?;
    Ok(value)
}
pub fn load(
    db: &EncryptedDatabase,
    c: &AccountContext,
    cutoff: i64,
    opening: &str,
    stated: &str,
) -> Result<TradeLedger, TradeLedgerStoreError> {
    let(b,h,input):(Vec<u8>,String,String)=db.read(|cn|cn.query_row("SELECT ledger_json,ledger_sha256,input_sha256 FROM trade_ledger_view_cache WHERE owner=?1 AND account=?2 AND currency=?3 AND cutoff_ms=?4 AND opening_id=?5 AND stated_id=?6",params![c.owner,c.account,c.currency,cutoff,opening,stated],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
    if hash(&b) != h {
        return Err(TradeLedgerStoreError::Invalid);
    }
    let cached: TradeLedger = serde_json::from_slice(&b)?;
    let (actual, actual_input) = source(db, c, cutoff, opening, stated)?;
    if cached != actual || input != actual_input {
        return Err(TradeLedgerStoreError::Invalid);
    }
    Ok(cached)
}
pub(crate) fn audit_facts(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), TradeLedgerStoreError> {
    let rows=cn.prepare("SELECT ledger_json,ledger_sha256 FROM trade_ledger_view_cache ORDER BY owner,account,currency,cutoff_ms,opening_id,stated_id")?.query_map([],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, h) in &rows {
        if hash(b) != *h {
            return Err(TradeLedgerStoreError::Invalid);
        }
        serde_json::from_slice::<TradeLedger>(b)?;
    }
    let mut out = b"nanfeng/trade-ledger-view-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
