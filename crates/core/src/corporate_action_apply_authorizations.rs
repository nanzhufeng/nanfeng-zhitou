//! Immutable permission for a future explicit application service; this module performs no application.
use crate::{
    corporate_action_reviews::{CorporateActionReview, ReviewDecision},
    identity::valid_id,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorporateActionApplyAuthorization {
    pub id: String,
    pub review_id: String,
    pub action_id: String,
    pub position_id: String,
    pub proposal_input_fingerprint: String,
    pub proposal_output_fingerprint: String,
    pub operator: String,
    pub reason: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AuthorizationError {
    #[error("公司行为应用许可无效")]
    Invalid,
}
fn fingerprint(v: &str) -> bool {
    v.len() == 64
        && v.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
impl CorporateActionApplyAuthorization {
    pub fn validate_for(&self, review: &CorporateActionReview) -> Result<(), AuthorizationError> {
        if !valid_id(&self.id)
            || !valid_id(&self.review_id)
            || !valid_id(&self.operator)
            || self.review_id != review.id
            || self.action_id != review.action_id
            || self.position_id != review.position_id
            || self.proposal_input_fingerprint != review.proposal_input_fingerprint
            || self.proposal_output_fingerprint != review.proposal_output_fingerprint
            || !fingerprint(&self.proposal_input_fingerprint)
            || !fingerprint(&self.proposal_output_fingerprint)
            || self.reason.is_empty()
            || self.recorded_ms < 0
            || review.decision != ReviewDecision::Approve
        {
            return Err(AuthorizationError::Invalid);
        }
        Ok(())
    }
}
