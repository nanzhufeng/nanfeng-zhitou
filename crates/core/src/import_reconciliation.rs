//! Read-only report over a confirmed synthetic import and ledger snapshot.
use crate::{
    cash_reconciliation::Reconciliation,
    import_duplicate_review::{DuplicateReviewRecord, ReviewDecision},
    import_sessions::{
        ImportError, ImportSession, ImportState, SyntheticTradeTemplate, map_synthetic_csv,
    },
    trade_ledger::TradeLedger,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportReconciliationReport {
    pub session_id: String,
    pub session_fingerprint: String,
    pub raw_sha256: String,
    pub cutoff_ms: i64,
    pub candidate_total: u64,
    pub exact_duplicate_skipped: u64,
    pub current_review_decisions: u64,
    pub unresolved_reviews: u64,
    pub execution_ids: Vec<String>,
    pub ledger: Option<TradeLedger>,
    pub reconciliation_status: ReconciliationStatus,
    /// A non-cash reason why the report needs human review.
    pub review_unknown_reason: Option<String>,
    pub input_fingerprint: String,
}
/// Explicitly report whether a cash conclusion exists, without manufacturing one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ReconciliationStatus {
    LedgerUnavailable {
        reason: String,
    },
    DeclaredBalanceUnavailable {
        reason: String,
    },
    Matched {
        derived: crate::decimal::DecimalValue,
    },
    Difference {
        derived: crate::decimal::DecimalValue,
        stated: crate::decimal::DecimalValue,
        difference: crate::decimal::DecimalValue,
    },
    Unknown {
        reason: String,
    },
}
#[derive(Debug, thiserror::Error)]
pub enum ReportError {
    #[error(transparent)]
    Import(#[from] ImportError),
    #[error("导入会话尚未确认或报告输入不一致")]
    Invalid,
}
fn hash<T: Serialize>(v: &T) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(v).expect("serializable report"))
    )
}
#[allow(clippy::too_many_arguments)]
pub fn report(
    session: &ImportSession,
    raw: &[u8],
    template: &SyntheticTradeTemplate,
    cutoff_ms: i64,
    current: &[DuplicateReviewRecord],
    written_execution_ids: &[String],
    ledger: Option<TradeLedger>,
    declared_balances_available: bool,
) -> Result<ImportReconciliationReport, ReportError> {
    if session.state != ImportState::Confirmed {
        return Err(ReportError::Invalid);
    }
    let executions = map_synthetic_csv(
        &ImportSession {
            state: ImportState::NeedsReview,
            ..session.clone()
        },
        raw,
        template,
    )?;
    let unresolved = current
        .iter()
        .filter(|v| v.decision != ReviewDecision::Import)
        .count() as u64;
    let review_unknown_reason = if unresolved > 0 {
        Some("near_duplicate_review_unresolved".into())
    } else {
        None
    };
    let mut ids: Vec<_> = executions.into_iter().map(|v| v.id).collect();
    ids.sort();
    let mut written = written_execution_ids.to_vec();
    written.sort();
    written.dedup();
    if ids != written {
        return Err(ReportError::Invalid);
    }
    let reconciliation_status = if !declared_balances_available {
        ReconciliationStatus::DeclaredBalanceUnavailable {
            reason: "opening_or_stated_balance_unavailable".into(),
        }
    } else if let Some(value) = &ledger {
        match &value.reconciliation {
            Reconciliation::Matched { derived } => {
                ReconciliationStatus::Matched { derived: *derived }
            }
            Reconciliation::Difference {
                derived,
                stated,
                difference,
            } => ReconciliationStatus::Difference {
                derived: *derived,
                stated: *stated,
                difference: *difference,
            },
            Reconciliation::Unknown { reason } => ReconciliationStatus::Unknown {
                reason: reason.clone(),
            },
        }
    } else {
        ReconciliationStatus::LedgerUnavailable {
            reason: "ledger_cache_unavailable_or_stale".into(),
        }
    };
    let mut out = ImportReconciliationReport {
        session_id: session.id.clone(),
        session_fingerprint: session.fingerprint.clone(),
        raw_sha256: session.raw_sha256.clone(),
        cutoff_ms,
        candidate_total: session.candidates.len() as u64,
        exact_duplicate_skipped: session
            .candidates
            .iter()
            .filter(|v| v.decision == "duplicate")
            .count() as u64,
        current_review_decisions: current.len() as u64,
        unresolved_reviews: unresolved,
        execution_ids: ids,
        ledger,
        reconciliation_status,
        review_unknown_reason,
        input_fingerprint: String::new(),
    };
    out.input_fingerprint = hash(&(
        &out.session_fingerprint,
        &out.raw_sha256,
        out.cutoff_ms,
        &out.execution_ids,
        current,
        &out.reconciliation_status,
        &out.review_unknown_reason,
        &out.ledger,
    ));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import_sessions::preview;
    #[test]
    fn unconfirmed_rejected_and_missing_ledger_is_unknown() {
        let raw=b"id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms\n00000000000000000000000000000031,buy,1,10,0,0,20,21,x-31,22";
        let mut session = preview("s".into(), "synthetic.csv".into(), raw).unwrap();
        let t = SyntheticTradeTemplate {
            owner: format!("{:032x}", 1),
            account: format!("{:032x}", 2),
            catalog: format!("{:032x}", 3),
            instrument: format!("{:032x}", 4),
            listing: format!("{:032x}", 5),
            listing_revision: 1,
            currency: "USD".into(),
            source: "synthetic".into(),
            source_version: "v1".into(),
        };
        let written = vec![format!("{:032x}", 0x31)];
        assert!(report(&session, raw, &t, 30, &[], &written, None, false).is_err());
        session.state = ImportState::Confirmed;
        let got = report(&session, raw, &t, 30, &[], &written, None, false).unwrap();
        assert!(matches!(
            got.reconciliation_status,
            ReconciliationStatus::DeclaredBalanceUnavailable { .. }
        ));
        assert_eq!(got.execution_ids.len(), 1);
        assert!(report(&session, b"bad", &t, 30, &[], &written, None, false).is_err());
    }
}
