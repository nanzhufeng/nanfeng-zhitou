use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::import_duplicate_review::{
    DuplicateReviewError, DuplicateReviewRecord, ReviewDecision,
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("import_duplicate_reviews.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] DuplicateReviewError),
    #[error("重复审阅记录冲突或损坏")]
    Invalid,
}
fn h(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn d(v: &ReviewDecision) -> Result<String, StoreError> {
    serde_json::to_value(v)?
        .as_str()
        .map(str::to_owned)
        .ok_or(StoreError::Invalid)
}
pub fn save(db: &mut EncryptedDatabase, v: &DuplicateReviewRecord) -> Result<bool, StoreError> {
    v.validate()?;
    let b = serde_json::to_vec(v)?;
    let hash = h(&b);
    let dec = d(&v.decision)?;
    db.write(|tx| {
        let preview:Vec<u8>=tx.query_row("SELECT session_json FROM import_session_facts WHERE session_id=?1 AND revision=1",[&v.session_id],|r|r.get(0))?;
        let session:nanfeng_core::import_sessions::ImportSession=serde_json::from_slice(&preview).map_err(|_|rusqlite::Error::InvalidQuery)?;
        let belongs=session.candidates.iter().any(|x|x.id==v.candidate_id)&&session.candidates.iter().any(|x|x.id==v.against_candidate_id);
        if !belongs { return Err(rusqlite::Error::InvalidQuery); }
        if let Some(parent)=&v.supersedes { let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM import_duplicate_review_history WHERE id=?1 AND session_id=?2 AND candidate_id=?3 AND against_candidate_id=?4)",params![parent,v.session_id,v.candidate_id,v.against_candidate_id],|r|r.get(0))?; if !exists{return Err(rusqlite::Error::InvalidQuery)} }
        let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT record_json,record_sha256 FROM import_duplicate_review_history WHERE id=?1",[&v.id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
        if let Some((x,y))=old { return if x==b&&y==hash {Ok(false)} else {Err(rusqlite::Error::InvalidQuery)}; }
        tx.execute("INSERT INTO import_duplicate_review_history VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![v.id,v.session_id,v.candidate_id,v.against_candidate_id,dec,v.recorded_ms,v.supersedes,b,hash])?; Ok(true)
    }).map_err(Into::into)
}

pub fn current(
    db: &EncryptedDatabase,
    session_id: &str,
) -> Result<Vec<DuplicateReviewRecord>, StoreError> {
    Ok(db.read(|cn|{let rows=cn.prepare("SELECT record_json FROM import_duplicate_review_history r WHERE r.session_id=?1 AND NOT EXISTS(SELECT 1 FROM import_duplicate_review_history n WHERE n.supersedes=r.id) ORDER BY r.recorded_ms,r.id")?.query_map([session_id],|r|r.get::<_,Vec<u8>>(0))?.collect::<Result<Vec<_>,_>>()?;rows.into_iter().map(|b|serde_json::from_slice(&b).map_err(|_|rusqlite::Error::InvalidQuery)).collect()})?)
}

pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let r=cn.prepare("SELECT record_json,record_sha256 FROM import_duplicate_review_history ORDER BY session_id,recorded_ms,id")?.query_map([],|x|Ok((x.get::<_,Vec<u8>>(0)?,x.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, x) in &r {
        if h(b) != *x {
            return Err(StoreError::Invalid);
        }
        serde_json::from_slice::<DuplicateReviewRecord>(b)?.validate()?;
    }
    let mut o = b"nf/import-duplicate-review/v1".to_vec();
    o.extend(serde_json::to_vec(&r)?);
    Ok((r.len() as u64, o))
}
