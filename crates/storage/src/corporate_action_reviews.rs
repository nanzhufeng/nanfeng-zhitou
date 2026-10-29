use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::{
    corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{CorporateActionReview, ReviewError, authorize_review},
};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("corporate_action_reviews.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ReviewError),
    #[error("公司行为审阅记录无效或冲突")]
    Invalid,
}
fn hash(value: &[u8]) -> String {
    format!("{:x}", Sha256::digest(value))
}
fn decision(value: nanfeng_core::corporate_action_reviews::ReviewDecision) -> &'static str {
    match value {
        nanfeng_core::corporate_action_reviews::ReviewDecision::Approve => "approve",
        nanfeng_core::corporate_action_reviews::ReviewDecision::Reject => "reject",
    }
}

pub fn save(
    db: &mut EncryptedDatabase,
    review: &CorporateActionReview,
    frozen: &CorporateActionProposal,
    current: &CorporateActionProposal,
) -> Result<(), StoreError> {
    authorize_review(review, frozen, current)?;
    let bytes = serde_json::to_vec(review)?;
    let digest = hash(&bytes);
    db.write(|tx| {
        if let Some(previous)=&review.supersedes {
            let binding: Option<(String,String,String,String)> = tx.query_row("SELECT action_id,position_id,proposal_input_sha256,proposal_output_sha256 FROM corporate_action_review_history WHERE id=?1 AND id NOT IN (SELECT supersedes FROM corporate_action_review_history WHERE supersedes IS NOT NULL)",[previous],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional()?;
            if binding.as_ref()!=Some(&(review.action_id.clone(),review.position_id.clone(),review.proposal_input_fingerprint.clone(),review.proposal_output_fingerprint.clone())) { return Err(rusqlite::Error::InvalidQuery); }
        }
        tx.execute("INSERT INTO corporate_action_review_history VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",params![review.id,review.action_id,review.position_id,review.proposal_input_fingerprint,review.proposal_output_fingerprint,decision(review.decision),review.reviewer,review.reason,review.recorded_ms,review.supersedes,bytes,digest])?; Ok(())
    })?;
    Ok(())
}
pub fn current(
    db: &EncryptedDatabase,
    action_id: &str,
    position_id: &str,
) -> Result<Vec<CorporateActionReview>, StoreError> {
    db.read(|cn| {
        current_connection(cn, action_id, position_id).map_err(|_| rusqlite::Error::InvalidQuery)
    })
    .map_err(Into::into)
}
fn current_connection(
    cn: &Connection,
    action_id: &str,
    position_id: &str,
) -> Result<Vec<CorporateActionReview>, StoreError> {
    let rows=cn.prepare("SELECT review_json,review_sha256 FROM corporate_action_review_history WHERE action_id=?1 AND position_id=?2 AND id NOT IN (SELECT supersedes FROM corporate_action_review_history WHERE supersedes IS NOT NULL) ORDER BY recorded_ms,id")?.query_map(params![action_id,position_id],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    let mut out = vec![];
    for (bytes, digest) in rows {
        if hash(&bytes) != digest {
            return Err(StoreError::Invalid);
        }
        let review: CorporateActionReview = serde_json::from_slice(&bytes)?;
        if review.action_id != action_id
            || review.position_id != position_id
            || review.validate_structure().is_err()
        {
            return Err(StoreError::Invalid);
        }
        out.push(review)
    }
    Ok(out)
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn
        .prepare(
            "SELECT review_json,review_sha256 FROM corporate_action_review_history ORDER BY id",
        )?
        .query_map([], |r| {
            Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (bytes, digest) in &rows {
        if hash(bytes) != *digest {
            return Err(StoreError::Invalid);
        }
        let review: CorporateActionReview = serde_json::from_slice(bytes)?;
        if review.validate_structure().is_err() {
            return Err(StoreError::Invalid);
        }
    }
    let mut out = b"nanfeng/corporate-action-review-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
