//! Derived review proposal cache; never books an action.
use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::{
    corporate_action_proposals::{
        CorporateActionProposal, FrozenPositionSnapshot, ProposalError, plan,
    },
    corporate_actions::CorporateActionResolution,
};
use rusqlite::params;
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("corporate_action_proposals.sql");
#[derive(Debug, thiserror::Error)]
pub enum ProposalStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ProposalError),
    #[error("公司行为提案缓存已损坏或过期")]
    Invalid,
}
fn hash(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
fn action_id(r: &CorporateActionResolution) -> String {
    match r {
        CorporateActionResolution::Pending(v) => v.id.clone(),
        CorporateActionResolution::Conflict => "conflict".into(),
        CorporateActionResolution::Unknown => "unknown".into(),
    }
}
fn source(
    r: &CorporateActionResolution,
    p: &FrozenPositionSnapshot,
) -> Result<(CorporateActionProposal, String), ProposalStoreError> {
    let input = hash(&serde_json::to_vec(&(r, p))?);
    Ok((plan(r, p)?, input))
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    r: &CorporateActionResolution,
    p: &FrozenPositionSnapshot,
) -> Result<CorporateActionProposal, ProposalStoreError> {
    let (v, input) = source(r, p)?;
    let b = serde_json::to_vec(&v)?;
    let h = hash(&b);
    let id = action_id(r);
    db.write(|tx|{tx.execute("INSERT INTO corporate_action_proposal_cache VALUES(?1,?2,?3,?4,?5) ON CONFLICT(action_id,position_id) DO UPDATE SET input_sha256=excluded.input_sha256,proposal_json=excluded.proposal_json,proposal_sha256=excluded.proposal_sha256",params![id,p.id,input,b,h])?;Ok(())})?;
    Ok(v)
}
pub fn load(
    db: &EncryptedDatabase,
    r: &CorporateActionResolution,
    p: &FrozenPositionSnapshot,
) -> Result<CorporateActionProposal, ProposalStoreError> {
    let id = action_id(r);
    let(b,h,input):(Vec<u8>,String,String)=db.read(|cn|cn.query_row("SELECT proposal_json,proposal_sha256,input_sha256 FROM corporate_action_proposal_cache WHERE action_id=?1 AND position_id=?2",params![id,p.id],|x|Ok((x.get(0)?,x.get(1)?,x.get(2)?))))?;
    if hash(&b) != h {
        return Err(ProposalStoreError::Invalid);
    }
    let cached = serde_json::from_slice(&b)?;
    let (actual, actual_input) = source(r, p)?;
    if cached != actual || input != actual_input {
        return Err(ProposalStoreError::Invalid);
    }
    Ok(cached)
}
pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), ProposalStoreError> {
    let rows=cn.prepare("SELECT proposal_json,proposal_sha256 FROM corporate_action_proposal_cache ORDER BY action_id,position_id")?.query_map([],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    for (b, h) in &rows {
        if hash(b) != *h {
            return Err(ProposalStoreError::Invalid);
        }
        serde_json::from_slice::<CorporateActionProposal>(b)?;
    }
    let mut out = b"nanfeng/corporate-action-proposal-cache-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
