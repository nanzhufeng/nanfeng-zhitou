use crate::{
    corporate_action_reviews,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    corporate_action_apply_authorizations::{
        AuthorizationError, CorporateActionApplyAuthorization,
    },
    corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{CorporateActionReview, authorize_review},
};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("corporate_action_apply_authorizations.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Review(#[from] nanfeng_core::corporate_action_reviews::ReviewError),
    #[error(transparent)]
    ReviewStore(#[from] crate::corporate_action_reviews::StoreError),
    #[error(transparent)]
    Domain(#[from] AuthorizationError),
    #[error("公司行为应用许可无效或冲突")]
    Invalid,
}
fn h(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
pub fn save(
    db: &mut EncryptedDatabase,
    value: &CorporateActionApplyAuthorization,
    review: &CorporateActionReview,
    frozen: &CorporateActionProposal,
    current: &CorporateActionProposal,
) -> Result<(), StoreError> {
    authorize_review(review, frozen, current)?;
    value.validate_for(review)?;
    let leaves = corporate_action_reviews::current(db, &review.action_id, &review.position_id)?;
    if !leaves.iter().any(|v| v.id == review.id) {
        return Err(StoreError::Invalid);
    }
    let b = serde_json::to_vec(value)?;
    let digest = h(&b);
    db.write(|tx|{let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT authorization_json,authorization_sha256 FROM corporate_action_apply_authorizations WHERE id=?1",[&value.id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if let Some((old,oldh))=old{return if old==b&&oldh==digest{Ok(())}else{Err(rusqlite::Error::InvalidQuery)}}tx.execute("INSERT INTO corporate_action_apply_authorizations VALUES(?1,?2,?3,?4,?5,?6)",params![value.id,value.review_id,value.action_id,value.position_id,b,digest])?;Ok(())})?;
    Ok(())
}
pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows=cn.prepare("SELECT authorization_json,authorization_sha256 FROM corporate_action_apply_authorizations ORDER BY id")?.query_map([],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, d) in &rows {
        if h(b) != *d {
            return Err(StoreError::Invalid);
        }
        serde_json::from_slice::<CorporateActionApplyAuthorization>(b)?;
    }
    let mut out = b"nanfeng/corporate-action-apply-authorization-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
