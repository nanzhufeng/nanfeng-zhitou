//! Append-only declared balance evidence; reconciliation never emits cash events.
use crate::{
    events,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    cash_reconciliation::{BalanceConfidence, DeclaredCashBalance, ReconciliationError},
    events::AccountContext,
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("declared_cash_balances.sql");
#[derive(Debug, thiserror::Error)]
pub enum DeclaredBalanceStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Domain(#[from] ReconciliationError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("声明余额事实已损坏或冲突")]
    Invalid,
}
fn hash(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
fn confidence(v: BalanceConfidence) -> Result<String, DeclaredBalanceStoreError> {
    serde_json::to_value(v)?
        .as_str()
        .map(str::to_owned)
        .ok_or(DeclaredBalanceStoreError::Invalid)
}
pub fn save(
    db: &mut EncryptedDatabase,
    v: &DeclaredCashBalance,
) -> Result<bool, DeclaredBalanceStoreError> {
    v.validate()?;
    db.write(|tx| save_tx(tx,v))
    .map_err(Into::into)
}
pub(crate) fn save_tx(tx:&rusqlite::Transaction<'_>,v:&DeclaredCashBalance)->Result<bool,rusqlite::Error>{
        v.validate().map_err(|_|rusqlite::Error::InvalidQuery)?;
        let bytes=serde_json::to_vec(v).map_err(|_|rusqlite::Error::InvalidQuery)?;
        let digest=hash(&bytes);
        let state=confidence(v.confidence.clone()).map_err(|_|rusqlite::Error::InvalidQuery)?;
        crate::fund_account_cash::audit_record(tx,v).map_err(|_|rusqlite::Error::InvalidQuery)?;
        events::load(tx, &v.context).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let old: Option<(Vec<u8>, String)> = tx
            .query_row(
                "SELECT payload,payload_sha256 FROM declared_cash_balances WHERE id=?1",
                [&v.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((b, h)) = old {
            return if b == bytes && h == digest {
                Ok(false)
            } else {
                Err(rusqlite::Error::InvalidQuery)
            };
        };
        tx.execute(
            "INSERT INTO declared_cash_balances VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                v.id,
                v.context.owner,
                v.context.account,
                v.context.currency,
                v.amount.to_string(),
                v.effective_ms,
                v.recorded_ms,
                state,
                bytes,
                digest
            ],
        )?;
        Ok(true)
}
pub fn list(
    db: &EncryptedDatabase,
    c: &AccountContext,
) -> Result<Vec<DeclaredCashBalance>, DeclaredBalanceStoreError> {
    Ok(db.read(|cn| {
        events::load(cn, c).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let rows = cn.prepare("SELECT id,amount,effective_ms,recorded_ms,confidence,payload,payload_sha256 FROM declared_cash_balances WHERE owner=?1 AND account=?2 AND currency=?3 ORDER BY effective_ms,recorded_ms,id")?.query_map(params![c.owner,c.account,c.currency],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,i64>(3)?,r.get::<_,String>(4)?,r.get::<_,Vec<u8>>(5)?,r.get::<_,String>(6)?)))?.collect::<Result<Vec<_>,_>>()?;
        let mut out=vec![];
        for (id,amount,effective,recorded,state,b,h) in rows {
            if hash(&b)!=h{return Err(rusqlite::Error::InvalidQuery)}
            let v:DeclaredCashBalance=serde_json::from_slice(&b).map_err(|_|rusqlite::Error::InvalidQuery)?;
            if v.id!=id||v.context!=*c||v.amount.to_string()!=amount||v.effective_ms!=effective||v.recorded_ms!=recorded||confidence(v.confidence.clone()).map_err(|_|rusqlite::Error::InvalidQuery)?!=state||v.validate().is_err(){return Err(rusqlite::Error::InvalidQuery)}
            crate::fund_account_cash::audit_record(cn,&v).map_err(|_|rusqlite::Error::InvalidQuery)?;
            out.push(v)
        }
        Ok(out)
    })?)
}
pub(crate) fn audit_facts(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), DeclaredBalanceStoreError> {
    let rows = cn.prepare("SELECT id,owner,account,currency,amount,effective_ms,recorded_ms,confidence,payload,payload_sha256 FROM declared_cash_balances ORDER BY owner,account,currency,effective_ms,recorded_ms,id")?.query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,i64>(5)?,r.get::<_,i64>(6)?,r.get::<_,String>(7)?,r.get::<_,Vec<u8>>(8)?,r.get::<_,String>(9)?)))?.collect::<Result<Vec<_>,_>>()?;
    let mut canonical = vec![];
    for (id, owner, account, currency, amount, effective, recorded, state, b, h) in rows {
        if hash(&b) != h {
            return Err(DeclaredBalanceStoreError::Invalid);
        }
        let v: DeclaredCashBalance = serde_json::from_slice(&b)?;
        v.validate()?;
        crate::fund_account_cash::audit_record(cn,&v).map_err(|_|DeclaredBalanceStoreError::Invalid)?;
        if v.id != id
            || v.context.owner != owner
            || v.context.account != account
            || v.context.currency != currency
            || v.amount.to_string() != amount
            || v.effective_ms != effective
            || v.recorded_ms != recorded
            || confidence(v.confidence.clone())? != state
        {
            return Err(DeclaredBalanceStoreError::Invalid);
        }
        canonical.push((b, h));
    }
    let mut bytes = b"nanfeng/declared-cash-balance-audit/v1".to_vec();
    bytes.extend(serde_json::to_vec(&canonical)?);
    Ok((canonical.len() as u64, bytes))
}
