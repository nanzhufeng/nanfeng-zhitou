//! SQLCipher-backed immutable import review sessions. Raw bodies remain outside routine logs.
use crate::{
    trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    import_duplicate_review::{DuplicateReviewRecord, ReviewDecision, signals},
    import_sessions::{
        ImportError, ImportSession, ImportState, SyntheticTradeTemplate, confirm, map_synthetic_csv,
    },
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("import_sessions.sql");
#[derive(Debug, thiserror::Error)]
pub enum ImportSessionStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ImportError),
    #[error("导入会话事实已损坏或冲突")]
    Invalid,
}
fn hash(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
fn state(v: &ImportState) -> Result<String, ImportSessionStoreError> {
    serde_json::to_value(v)?
        .as_str()
        .map(str::to_owned)
        .ok_or(ImportSessionStoreError::Invalid)
}
pub fn save_preview(
    db: &mut EncryptedDatabase,
    v: &ImportSession,
) -> Result<bool, ImportSessionStoreError> {
    if !matches!(v.state, ImportState::Preview | ImportState::NeedsReview) {
        return Err(ImportSessionStoreError::Invalid);
    }
    save(db, v, 1)
}
fn save(
    db: &mut EncryptedDatabase,
    v: &ImportSession,
    revision: u32,
) -> Result<bool, ImportSessionStoreError> {
    let b = serde_json::to_vec(v)?;
    let h = hash(&b);
    let st = state(&v.state)?;
    db.write(|tx|{let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT session_json,session_sha256 FROM import_session_facts WHERE session_id=?1 AND revision=?2",params![v.id,revision],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if let Some((x,y))=old{return if x==b&&y==h{Ok(false)}else{Err(rusqlite::Error::InvalidQuery)}};tx.execute("INSERT INTO import_session_facts VALUES(?1,?2,?3,?4,?5,?6)",params![v.id,revision,v.raw_sha256,st,b,h])?;Ok(true)}).map_err(Into::into)
}
pub fn confirm_session(
    db: &mut EncryptedDatabase,
    id: &str,
    expected: &str,
    raw: &[u8],
    template: &SyntheticTradeTemplate,
) -> Result<ImportSession, ImportSessionStoreError> {
    let preview = load(db, id, 1)?;
    let confirmed = confirm(&preview, expected)?;
    let executions = map_synthetic_csv(&preview, raw, template)?;
    db.write(|tx|{let reviewed:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_batch_facts')",[],|r|r.get(0))?;if reviewed{return Err(rusqlite::Error::InvalidQuery)}let current:Vec<u8>=tx.query_row("SELECT session_json FROM import_session_facts WHERE session_id=?1 AND revision=1",[id],|r|r.get(0))?;if current!=serde_json::to_vec(&preview).map_err(|_|rusqlite::Error::InvalidQuery)?{return Err(rusqlite::Error::InvalidQuery)}let installed:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_duplicate_review_history')",[],|r|r.get(0))?;let records=if installed{tx.prepare("SELECT record_json FROM import_duplicate_review_history r WHERE r.session_id=?1 AND NOT EXISTS(SELECT 1 FROM import_duplicate_review_history n WHERE n.supersedes=r.id)")?.query_map([id],|r|r.get::<_,Vec<u8>>(0))?.collect::<Result<Vec<_>,_>>()?}else{vec![]};let mapped:Vec<_>=preview.candidates.iter().filter(|c|c.line>1&&c.decision!="duplicate").zip(executions.iter()).collect();for bytes in records{let record:DuplicateReviewRecord=serde_json::from_slice(&bytes).map_err(|_|rusqlite::Error::InvalidQuery)?;let left=mapped.iter().find(|(c,_)|c.id==record.candidate_id).map(|(_,e)|*e).ok_or(rusqlite::Error::InvalidQuery)?;let right=mapped.iter().find(|(c,_)|c.id==record.against_candidate_id).map(|(_,e)|*e).ok_or(rusqlite::Error::InvalidQuery)?;if signals(left,right).map_err(|_|rusqlite::Error::InvalidQuery)?!=record.signals||record.decision!=ReviewDecision::Import{return Err(rusqlite::Error::InvalidQuery)}}for execution in &executions{trade_executions::save_tx(tx,execution).map_err(|_|rusqlite::Error::InvalidQuery)?;}let b=serde_json::to_vec(&confirmed).map_err(|_|rusqlite::Error::InvalidQuery)?;let h=hash(&b);let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT session_json,session_sha256 FROM import_session_facts WHERE session_id=?1 AND revision=2",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if let Some((x,y))=old{return if x==b&&y==h{Ok(())}else{Err(rusqlite::Error::InvalidQuery)}};tx.execute("INSERT INTO import_session_facts VALUES(?1,2,?2,'confirmed',?3,?4)",params![id,confirmed.raw_sha256,b,h])?;Ok(())})?;
    Ok(confirmed)
}

pub fn load(
    db: &EncryptedDatabase,
    id: &str,
    revision: u32,
) -> Result<ImportSession, ImportSessionStoreError> {
    let(b,h):(Vec<u8>,String)=db.read(|cn|cn.query_row("SELECT session_json,session_sha256 FROM import_session_facts WHERE session_id=?1 AND revision=?2",params![id,revision],|r|Ok((r.get(0)?,r.get(1)?))))?;
    if hash(&b) != h {
        return Err(ImportSessionStoreError::Invalid);
    }
    Ok(serde_json::from_slice(&b)?)
}
pub(crate) fn audit_facts(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), ImportSessionStoreError> {
    let rows=cn.prepare("SELECT session_json,session_sha256 FROM import_session_facts ORDER BY session_id,revision")?.query_map([],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, h) in &rows {
        if hash(b) != *h {
            return Err(ImportSessionStoreError::Invalid);
        }
        serde_json::from_slice::<ImportSession>(b)?;
    }
    let mut out = b"nanfeng/import-session-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
