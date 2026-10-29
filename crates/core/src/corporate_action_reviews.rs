//! Immutable human decisions over a frozen corporate-action proposal.  This is a gate only: it
//! never applies a split, dividend, cost adjustment, trade, position, or cash effect.
use crate::{corporate_action_proposals::CorporateActionProposal, identity::valid_id};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Approve,
    Reject,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorporateActionReview {
    pub id: String,
    pub action_id: String,
    pub position_id: String,
    pub proposal_input_fingerprint: String,
    pub proposal_output_fingerprint: String,
    pub decision: ReviewDecision,
    pub reviewer: String,
    pub reason: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub supersedes: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReviewError {
    #[error("公司行为审阅与提案不匹配或已过期")]
    Invalid,
}

pub fn proposal_output_fingerprint(proposal: &CorporateActionProposal) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(proposal).expect("serializable proposal"))
    )
}
fn valid_fingerprint(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}
fn proposal_binding(proposal: &CorporateActionProposal) -> Option<(&str, &str, &str)> {
    match proposal {
        CorporateActionProposal::Proposal {
            action_id,
            position_id,
            source_fingerprint,
            ..
        } => Some((action_id, position_id, source_fingerprint)),
        CorporateActionProposal::NoProposal { .. } => None,
    }
}
impl CorporateActionReview {
    pub fn validate_structure(&self) -> Result<(), ReviewError> {
        if !valid_id(&self.id)
            || !valid_id(&self.action_id)
            || !valid_id(&self.position_id)
            || !valid_id(&self.reviewer)
            || !valid_fingerprint(&self.proposal_input_fingerprint)
            || !valid_fingerprint(&self.proposal_output_fingerprint)
            || self.reason.is_empty()
            || self.recorded_ms < 0
            || self.supersedes.as_ref().is_some_and(|id| !valid_id(id))
        {
            return Err(ReviewError::Invalid);
        }
        Ok(())
    }
    pub fn validate_for(&self, proposal: &CorporateActionProposal) -> Result<(), ReviewError> {
        let Some((action_id, position_id, input)) = proposal_binding(proposal) else {
            return Err(ReviewError::Invalid);
        };
        if !valid_id(action_id)
            || !valid_id(position_id)
            || self.action_id != action_id
            || self.position_id != position_id
            || self.proposal_input_fingerprint != input
            || self.proposal_output_fingerprint != proposal_output_fingerprint(proposal)
            || self.validate_structure().is_err()
        {
            return Err(ReviewError::Invalid);
        }
        Ok(())
    }
}

/// Approval needs a current, byte-for-byte equivalent proposal.  A rejection can preserve a
/// decision over the historical frozen proposal, but it never authorizes application.
pub fn authorize_review(
    review: &CorporateActionReview,
    frozen: &CorporateActionProposal,
    current: &CorporateActionProposal,
) -> Result<(), ReviewError> {
    review.validate_for(frozen)?;
    if review.decision == ReviewDecision::Approve && frozen != current {
        return Err(ReviewError::Invalid);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_proposal_and_stale_approval_are_rejected() {
        let none = CorporateActionProposal::NoProposal {
            action_id: None,
            reason: "action_conflict".into(),
            source_fingerprint: "0".repeat(64),
        };
        let review = CorporateActionReview {
            id: format!("{:032x}", 1),
            action_id: format!("{:032x}", 2),
            position_id: format!("{:032x}", 3),
            proposal_input_fingerprint: "0".repeat(64),
            proposal_output_fingerprint: "0".repeat(64),
            decision: ReviewDecision::Approve,
            reviewer: format!("{:032x}", 4),
            reason: "x".into(),
            recorded_ms: 1,
            supersedes: None,
        };
        assert!(review.validate_for(&none).is_err());
    }
}
