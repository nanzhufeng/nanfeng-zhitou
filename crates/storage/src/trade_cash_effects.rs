//! Derived settlement effects are a read view. They never append cash journal facts.
use crate::{
    events, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    decimal::DecimalValue,
    events::AccountContext,
    trade_cash_effects::{TradeCashEffect, TradeCashError, derive},
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("trade_cash_effects.sql");
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCashEffectView {
    pub opening_amount: DecimalValue,
    pub cash_journal_sha256: String,
    pub cash_journal_known_seq: i64,
    pub effects: Vec<TradeCashEffect>,
}
#[derive(Debug, thiserror::Error)]
pub enum TradeCashEffectStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Trade(#[from] crate::trade_executions::TradeStoreError),
    #[error(transparent)]
    Domain(#[from] TradeCashError),
    #[error(transparent)]
    Journal(#[from] crate::events::JournalError),
    #[error("现金影响派生视图已损坏、过期或与现金账不再一致")]
    Invalid,
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn inputs(
    db: &EncryptedDatabase,
    c: &AccountContext,
) -> Result<
    (
        Vec<nanfeng_core::trade_executions::TradeExecution>,
        String,
        String,
        i64,
    ),
    TradeCashEffectStoreError,
> {
    let trades: Vec<_> = trade_executions::list(db, &c.owner, &c.account)?
        .into_iter()
        .filter(|v| v.currency == c.currency)
        .collect();
    let trade_hash = hash(&serde_json::to_vec(&trades)?);
    let (journal_hash, known_seq) = db.read(|cn| {
        let journal = events::load(cn, c).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let records =
            serde_json::to_vec(journal.records()).map_err(|_| rusqlite::Error::InvalidQuery)?;
        Ok((
            hash(&records),
            journal.records().last().map_or(0, |r| r.seq),
        ))
    })?;
    Ok((trades, trade_hash, journal_hash, known_seq))
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    c: &AccountContext,
    as_of_ms: i64,
    opening_amount: DecimalValue,
) -> Result<TradeCashEffectView, TradeCashEffectStoreError> {
    let (trades, trade_hash, journal_hash, known_seq) = inputs(db, c)?;
    let effects = derive(&trades, as_of_ms, Some(opening_amount))?;
    let value = TradeCashEffectView {
        opening_amount,
        cash_journal_sha256: journal_hash,
        cash_journal_known_seq: known_seq,
        effects,
    };
    let bytes = serde_json::to_vec(&value)?;
    let digest = hash(&bytes);
    db.write(|tx| { tx.execute("INSERT INTO trade_cash_effect_view_cache VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10) ON CONFLICT(owner,account,currency,as_of_ms,opening_amount) DO UPDATE SET trade_input_sha256=excluded.trade_input_sha256,cash_journal_sha256=excluded.cash_journal_sha256,cash_journal_known_seq=excluded.cash_journal_known_seq,effect_json=excluded.effect_json,effect_sha256=excluded.effect_sha256", params![c.owner,c.account,c.currency,as_of_ms,opening_amount.to_string(),trade_hash,value.cash_journal_sha256,value.cash_journal_known_seq,bytes,digest])?; Ok(()) })?;
    Ok(value)
}
pub fn load(
    db: &EncryptedDatabase,
    c: &AccountContext,
    as_of_ms: i64,
    opening_amount: DecimalValue,
) -> Result<TradeCashEffectView, TradeCashEffectStoreError> {
    let (bytes, digest, trade_hash): (Vec<u8>, String, String) = db.read(|cn| cn.query_row("SELECT effect_json,effect_sha256,trade_input_sha256 FROM trade_cash_effect_view_cache WHERE owner=?1 AND account=?2 AND currency=?3 AND as_of_ms=?4 AND opening_amount=?5", params![c.owner,c.account,c.currency,as_of_ms,opening_amount.to_string()], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
    if hash(&bytes) != digest {
        return Err(TradeCashEffectStoreError::Invalid);
    }
    let cached: TradeCashEffectView = serde_json::from_slice(&bytes)?;
    let (trades, actual_trade_hash, journal_hash, known_seq) = inputs(db, c)?;
    if actual_trade_hash != trade_hash
        || cached.cash_journal_sha256 != journal_hash
        || cached.cash_journal_known_seq != known_seq
        || cached.opening_amount != opening_amount
        || cached.effects != derive(&trades, as_of_ms, Some(opening_amount))?
    {
        return Err(TradeCashEffectStoreError::Invalid);
    }
    Ok(cached)
}
pub(crate) fn audit_facts(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), TradeCashEffectStoreError> {
    let rows = cn.prepare("SELECT effect_json,effect_sha256 FROM trade_cash_effect_view_cache ORDER BY owner,account,currency,as_of_ms,opening_amount")?.query_map([], |r| Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (bytes, digest) in &rows {
        if hash(bytes) != *digest {
            return Err(TradeCashEffectStoreError::Invalid);
        }
        serde_json::from_slice::<TradeCashEffectView>(bytes)?;
    }
    let mut all = b"nanfeng/trade-cash-effect-view-audit/v1".to_vec();
    all.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, all))
}
