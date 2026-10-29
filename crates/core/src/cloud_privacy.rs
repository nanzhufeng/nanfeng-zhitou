//! Local policy gate for any future cloud or model request.
//!
//! This module never transports data.  It classifies a proposed request before
//! a provider adapter can see it and intentionally retains no rejected body.

use crate::identity::valid_id;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutboundClass {
    CashEvent,
    Account,
    Principal,
    Session,
    RecoveryMaterial,
    RawFile,
    RawOcr,
    Portfolio,
    ReidentifiableData,
    SanitizedResearchSummary,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PrivacyError {
    #[error("远端数据类别默认拒绝")]
    Denied,
    #[error("研究摘要不满足脱敏、聚合或版本约束")]
    Summary,
    #[error("授权记录无效")]
    Authorization,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SanitizedResearchSummary {
    redaction_version: u16,
    aggregate_only: bool,
    text: String,
}

impl SanitizedResearchSummary {
    pub fn new(
        redaction_version: u16,
        aggregate_only: bool,
        text: String,
    ) -> Result<Self, PrivacyError> {
        if redaction_version == 0
            || !aggregate_only
            || text.is_empty()
            || text.len() > 32_768
            || has_forbidden_marker(&text)
        {
            return Err(PrivacyError::Summary);
        }
        Ok(Self {
            redaction_version,
            aggregate_only,
            text,
        })
    }
    pub fn fingerprint(&self) -> String {
        hex(&Sha256::digest(
            serde_json::to_vec(self).expect("serializable"),
        ))
    }
    pub fn redaction_version(&self) -> u16 {
        self.redaction_version
    }
}

fn has_forbidden_marker(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    [
        "cash_event",
        "account_id",
        "principal",
        "session",
        "recovery",
        "csv",
        "ocr_raw",
        "portfolio",
    ]
    .iter()
    .any(|term| lower.contains(term))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchAuthorization {
    policy_id: String,
    authorized_at_ms: i64,
    expires_at_ms: i64,
}
impl ResearchAuthorization {
    pub fn grant(
        policy_id: String,
        authorized_at_ms: i64,
        expires_at_ms: i64,
    ) -> Result<Self, PrivacyError> {
        if !valid_id(&policy_id) || authorized_at_ms < 0 || expires_at_ms <= authorized_at_ms {
            return Err(PrivacyError::Authorization);
        }
        Ok(Self {
            policy_id,
            authorized_at_ms,
            expires_at_ms,
        })
    }
    pub fn permits(&self, now_ms: i64) -> bool {
        (self.authorized_at_ms..=self.expires_at_ms).contains(&now_ms)
    }
    pub fn policy_id(&self) -> &str {
        &self.policy_id
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboundPermit {
    policy_id: String,
    summary_fingerprint: String,
    redaction_version: u16,
    authorized_at_ms: i64,
}
impl OutboundPermit {
    pub fn policy_id(&self) -> &str {
        &self.policy_id
    }
    pub fn summary_fingerprint(&self) -> &str {
        &self.summary_fingerprint
    }
    pub fn redaction_version(&self) -> u16 {
        self.redaction_version
    }
    pub fn authorized_at_ms(&self) -> i64 {
        self.authorized_at_ms
    }
}

pub fn authorize(
    class: OutboundClass,
    summary: Option<&SanitizedResearchSummary>,
    authorization: Option<&ResearchAuthorization>,
    now_ms: i64,
) -> Result<OutboundPermit, PrivacyError> {
    if class != OutboundClass::SanitizedResearchSummary {
        return Err(PrivacyError::Denied);
    }
    let (summary, authorization) = (
        summary.ok_or(PrivacyError::Summary)?,
        authorization.ok_or(PrivacyError::Authorization)?,
    );
    if !authorization.permits(now_ms) {
        return Err(PrivacyError::Authorization);
    }
    Ok(OutboundPermit {
        policy_id: authorization.policy_id().to_owned(),
        summary_fingerprint: summary.fingerprint(),
        redaction_version: summary.redaction_version(),
        authorized_at_ms: now_ms,
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_classes_and_unredacted_text_never_get_a_permit() {
        let summary =
            SanitizedResearchSummary::new(1, true, "industry demand is aggregate".into()).unwrap();
        let auth = ResearchAuthorization::grant("00000000000000000000000000000001".into(), 10, 20)
            .unwrap();
        assert_eq!(
            authorize(OutboundClass::CashEvent, Some(&summary), Some(&auth), 11),
            Err(PrivacyError::Denied)
        );
        assert!(SanitizedResearchSummary::new(1, true, "account_id=private".into()).is_err());
        assert!(
            authorize(
                OutboundClass::SanitizedResearchSummary,
                Some(&summary),
                Some(&auth),
                21
            )
            .is_err()
        );
    }
    #[test]
    fn authorized_aggregate_summary_has_a_stable_auditable_fingerprint() {
        let summary =
            SanitizedResearchSummary::new(2, true, "sector margin direction: improving".into())
                .unwrap();
        let auth = ResearchAuthorization::grant("00000000000000000000000000000002".into(), 10, 20)
            .unwrap();
        let permit = authorize(
            OutboundClass::SanitizedResearchSummary,
            Some(&summary),
            Some(&auth),
            11,
        )
        .unwrap();
        assert_eq!(permit.redaction_version(), 2);
        assert_eq!(permit.summary_fingerprint().len(), 64);
    }
}
