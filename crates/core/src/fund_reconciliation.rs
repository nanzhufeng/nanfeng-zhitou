//! Read-only comparison of a scoped statement with confirmed fund-order facts.
use crate::{
    decimal::DecimalValue,
    fund_platforms::{FundPlatformCapability, MAX_TIME_MS},
    fund_position_projection::FundPositionProjectionResult,
    identity::valid_id,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundSnapshotStatus {
    Confirmed,
    Estimated,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundStatementSnapshot {
    pub id: String,
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub fund: String,
    pub currency: String,
    pub profile_id: String,
    pub capability: FundPlatformCapability,
    pub reviewer: Option<String>,
    pub source: String,
    /// Identifies this statement line within its platform and account.
    pub source_dedup: String,
    pub evidence_fingerprint: String,
    /// Explicit position cutoff, independent of NAV/disclosure/collection time.
    pub as_of_ms: i64,
    pub shares: DecimalValue,
    /// Remaining book cost in `currency`, never market value or lifetime cash paid.
    /// Absent in legacy snapshots; preserve their serialized evidence bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_cost: Option<DecimalValue>,
    pub nav: DecimalValue,
    pub nav_date_ms: i64,
    pub disclosure_date_ms: i64,
    pub recorded_ms: i64,
    pub status: FundSnapshotStatus,
}
#[derive(Debug, thiserror::Error)]
#[error("基金快照身份、权限声明、数值、日期或来源证据无效")]
pub struct SnapshotError;
impl FundStatementSnapshot {
    pub fn validate(&self) -> Result<(), SnapshotError> {
        let ids = [
            &self.id,
            &self.owner,
            &self.account,
            &self.catalog,
            &self.fund,
            &self.profile_id,
        ];
        let times = [
            self.as_of_ms,
            self.nav_date_ms,
            self.disclosure_date_ms,
            self.recorded_ms,
        ];
        if ids.iter().any(|id| !valid_id(id))
            || self.currency.len() != 3
            || !self.currency.bytes().all(|b| b.is_ascii_uppercase())
            || !matches!(
                self.capability,
                FundPlatformCapability::ImportFile | FundPlatformCapability::ManualConfirmation
            )
            || (self.capability == FundPlatformCapability::ManualConfirmation
                && self.reviewer.is_none())
            || self.reviewer.as_ref().is_some_and(|r| !valid_id(r))
            || [&self.source, &self.source_dedup]
                .iter()
                .any(|s| s.is_empty() || s.len() > 256 || s.chars().any(char::is_control))
            || self.evidence_fingerprint.len() != 64
            || !self
                .evidence_fingerprint
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || times.iter().any(|t| !(0..=MAX_TIME_MS).contains(t))
            || self.nav_date_ms > self.as_of_ms
            || self.as_of_ms > self.disclosure_date_ms
            || self.disclosure_date_ms > self.recorded_ms
            || self.shares.decimal().is_sign_negative()
            || self.book_cost.is_some_and(|v| v.decimal().is_sign_negative())
            || self.nav.decimal() <= rust_decimal::Decimal::ZERO
        {
            return Err(SnapshotError);
        }
        Ok(())
    }
}

/// Additive current assessment: does not change legacy reconciliation receipts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum FundCostComparison {
    Compared {
        source_cost: DecimalValue,
        local_cost: DecimalValue,
        /// Source minus local. Exact decimal; no tolerance silently hides a gap.
        difference: DecimalValue,
        shares_match: bool,
    },
    Unknown { reason: String },
}
pub fn reconcile_cost(
    p: &FundPositionProjectionResult,
    s: &FundStatementSnapshot,
    projection_currency: Option<&str>,
) -> FundCostComparison {
    let unknown = |reason: &str| FundCostComparison::Unknown { reason: reason.into() };
    match reconcile(p, s, projection_currency) {
        FundReconciliation::Unknown { reason } => return FundCostComparison::Unknown { reason },
        _ => {}
    }
    let Some(source_cost) = s.book_cost else { return unknown("source_cost_missing"); };
    let FundPositionProjectionResult::Ready { projection } = p else {
        return unknown("projection_not_ready");
    };
    let Ok(difference) = source_cost.checked_sub_exact(projection.book_cost) else {
        return unknown("cost_numeric_overflow");
    };
    FundCostComparison::Compared {
        source_cost, local_cost: projection.book_cost, difference,
        shares_match: projection.confirmed_shares == s.shares,
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum FundReconciliation {
    Matched,
    Difference {
        shares: bool,
        nav: bool,
        nav_date: bool,
    },
    Unknown {
        reason: String,
    },
}
/// Currency comes from the same frozen order set that produced the projection.
pub fn reconcile(
    p: &FundPositionProjectionResult,
    s: &FundStatementSnapshot,
    projection_currency: Option<&str>,
) -> FundReconciliation {
    let unknown = |reason: &str| FundReconciliation::Unknown {
        reason: reason.into(),
    };
    if s.validate().is_err() {
        return unknown("invalid_snapshot");
    }
    if s.status == FundSnapshotStatus::Estimated {
        return unknown("estimated_snapshot");
    }
    let FundPositionProjectionResult::Ready { projection } = p else {
        return unknown("projection_not_ready");
    };
    if (
        projection.owner.as_str(),
        projection.account.as_str(),
        projection.catalog.as_str(),
        projection.fund.as_str(),
        projection.as_of_ms,
    ) != (
        s.owner.as_str(),
        s.account.as_str(),
        s.catalog.as_str(),
        s.fund.as_str(),
        s.as_of_ms,
    ) || projection_currency != Some(s.currency.as_str())
    {
        return unknown("identity_currency_or_cutoff_mismatch");
    }
    let shares = projection.confirmed_shares != s.shares;
    let nav = projection.confirmed_nav != s.nav;
    let nav_date = projection.nav_date_ms != s.nav_date_ms;
    if shares || nav || nav_date {
        FundReconciliation::Difference {
            shares,
            nav,
            nav_date,
        }
    } else {
        FundReconciliation::Matched
    }
}
