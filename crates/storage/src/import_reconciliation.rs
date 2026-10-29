use crate::{
    declared_cash_balances, import_duplicate_reviews, import_sessions, trade_executions,
    trade_ledger,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    events::AccountContext,
    import_reconciliation::{ImportReconciliationReport, ReportError, report},
    import_sessions::SyntheticTradeTemplate,
};
use rusqlite::params;
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("import_reconciliation.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ReportError),
    #[error(transparent)]
    Session(#[from] crate::import_sessions::ImportSessionStoreError),
    #[error(transparent)]
    Review(#[from] crate::import_duplicate_reviews::StoreError),
    #[error(transparent)]
    Import(#[from] nanfeng_core::import_sessions::ImportError),
    #[error(transparent)]
    Trade(#[from] crate::trade_executions::TradeStoreError),
    #[error(transparent)]
    Balance(#[from] crate::declared_cash_balances::DeclaredBalanceStoreError),
    #[error("导入对账缓存已损坏或过期")]
    Invalid,
}
fn h(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
#[allow(clippy::too_many_arguments)]
fn source(
    db: &EncryptedDatabase,
    c: &AccountContext,
    session_id: &str,
    raw: &[u8],
    t: &SyntheticTradeTemplate,
    cutoff: i64,
    opening: &str,
    stated: &str,
) -> Result<ImportReconciliationReport, StoreError> {
    let session = import_sessions::load(db, session_id, 2)?;
    let reviews = import_duplicate_reviews::current(db, session_id)?;
    let mapped =
        nanfeng_core::import_sessions::map_synthetic_csv(&session_for_mapping(&session), raw, t)?;
    let mapped_ids: std::collections::BTreeSet<_> = mapped.into_iter().map(|v| v.id).collect();
    let written: Vec<_> = trade_executions::list(db, &c.owner, &c.account)?
        .into_iter()
        .filter(|v| mapped_ids.contains(&v.id))
        .map(|v| v.id)
        .collect();
    let balances = declared_cash_balances::list(db, c)?;
    let declared_balances_available =
        balances.iter().any(|v| v.id == opening) && balances.iter().any(|v| v.id == stated);
    let ledger = if declared_balances_available {
        trade_ledger::load(db, c, cutoff, opening, stated).ok()
    } else {
        None
    };
    report(
        &session,
        raw,
        t,
        cutoff,
        &reviews,
        &written,
        ledger,
        declared_balances_available,
    )
    .map_err(StoreError::from)
}

fn session_for_mapping(
    session: &nanfeng_core::import_sessions::ImportSession,
) -> nanfeng_core::import_sessions::ImportSession {
    nanfeng_core::import_sessions::ImportSession {
        state: nanfeng_core::import_sessions::ImportState::NeedsReview,
        ..session.clone()
    }
}
#[allow(clippy::too_many_arguments)]
pub fn refresh(
    db: &mut EncryptedDatabase,
    c: &AccountContext,
    session_id: &str,
    raw: &[u8],
    t: &SyntheticTradeTemplate,
    cutoff: i64,
    opening: &str,
    stated: &str,
) -> Result<ImportReconciliationReport, StoreError> {
    let value = source(db, c, session_id, raw, t, cutoff, opening, stated)?;
    let b = serde_json::to_vec(&value)?;
    let hash = h(&b);
    db.write(|tx|{tx.execute("INSERT INTO import_reconciliation_cache VALUES(?1,?2,?3,?4) ON CONFLICT(session_id,cutoff_ms) DO UPDATE SET report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![session_id,cutoff,b,hash])?;Ok(())})?;
    Ok(value)
}
#[allow(clippy::too_many_arguments)]
pub fn load(
    db: &EncryptedDatabase,
    c: &AccountContext,
    session_id: &str,
    raw: &[u8],
    t: &SyntheticTradeTemplate,
    cutoff: i64,
    opening: &str,
    stated: &str,
) -> Result<ImportReconciliationReport, StoreError> {
    let(b,x):(Vec<u8>,String)=db.read(|cn|cn.query_row("SELECT report_json,report_sha256 FROM import_reconciliation_cache WHERE session_id=?1 AND cutoff_ms=?2",params![session_id,cutoff],|r|Ok((r.get(0)?,r.get(1)?))))?;
    if h(&b) != x {
        return Err(StoreError::Invalid);
    }
    let cached = serde_json::from_slice(&b)?;
    let actual = source(db, c, session_id, raw, t, cutoff, opening, stated)?;
    if cached != actual {
        return Err(StoreError::Invalid);
    }
    Ok(cached)
}

pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows=cn.prepare("SELECT report_json,report_sha256 FROM import_reconciliation_cache ORDER BY session_id,cutoff_ms")?.query_map([],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, h) in &rows {
        if h != &crate::import_reconciliation::h(b) {
            return Err(StoreError::Invalid);
        }
        serde_json::from_slice::<ImportReconciliationReport>(b)?;
    }
    let mut out = b"nf/import-reconciliation/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
