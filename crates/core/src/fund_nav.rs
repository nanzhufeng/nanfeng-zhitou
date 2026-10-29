use crate::{decimal::DecimalValue, identity::valid_id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_TIME_MS: i64 = 253_402_300_799_999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundNavKind {
    OfficialDisclosed,
    Estimate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundNavObservation {
    pub id: String,
    pub catalog: String,
    pub fund: String,
    pub currency: String,
    pub kind: FundNavKind,
    pub nav: DecimalValue,
    pub nav_date_ms: Option<i64>,
    pub disclosure_date_ms: Option<i64>,
    pub collected_ms: i64,
    pub qdii: bool,
    pub source: String,
    pub raw_fingerprint: String,
    pub confidence: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FundNavResolution {
    Official {
        observation_id: String,
        nav: DecimalValue,
        nav_date_ms: i64,
        disclosure_date_ms: i64,
    },
    Estimate {
        observation_id: String,
        nav: DecimalValue,
        collected_ms: i64,
    },
    Unknown {
        reason: String,
    },
}

fn positive(value: &DecimalValue) -> bool {
    value
        .to_string()
        .parse::<rust_decimal::Decimal>()
        .is_ok_and(|v| v > rust_decimal::Decimal::ZERO)
}
fn hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
impl FundNavObservation {
    pub fn validate(&self) -> bool {
        valid_id(&self.id)
            && valid_id(&self.catalog)
            && valid_id(&self.fund)
            && self.currency.len() == 3
            && self.currency.bytes().all(|b| b.is_ascii_uppercase())
            && positive(&self.nav)
            && self.collected_ms >= 0
            && self.collected_ms <= MAX_TIME_MS
            && !self.source.is_empty()
            && !self.confidence.is_empty()
            && hash(&self.raw_fingerprint)
            && match self.kind {
                FundNavKind::OfficialDisclosed => {
                    self.nav_date_ms.is_some()
                        && self.disclosure_date_ms.is_some()
                        && self
                            .nav_date_ms
                            .is_some_and(|v| (0..=MAX_TIME_MS).contains(&v))
                        && self.disclosure_date_ms.is_some_and(|v| {
                            v >= self.nav_date_ms.unwrap_or(i64::MAX) && v <= MAX_TIME_MS
                        })
                }
                FundNavKind::Estimate => {
                    self.nav_date_ms.is_none() && self.disclosure_date_ms.is_none()
                }
            }
    }
}
pub fn resolve(
    observations: &[FundNavObservation],
    catalog: &str,
    fund: &str,
    currency: &str,
    as_of_ms: i64,
) -> FundNavResolution {
    if !(0..=MAX_TIME_MS).contains(&as_of_ms) {
        return FundNavResolution::Unknown {
            reason: "invalid_as_of".into(),
        };
    }
    let rows: Vec<_> = observations
        .iter()
        .filter(|v| {
            v.catalog == catalog
                && v.fund == fund
                && v.currency == currency
                && v.collected_ms <= as_of_ms
        })
        .collect();
    if rows.iter().any(|v| !v.validate()) {
        return FundNavResolution::Unknown {
            reason: "invalid_observation".into(),
        };
    }
    let mut official: Vec<_> = rows
        .iter()
        .copied()
        .filter(|v| {
            v.kind == FundNavKind::OfficialDisclosed
                && v.disclosure_date_ms.is_some_and(|d| d <= as_of_ms)
        })
        .collect();
    official.sort_by_key(|v| (v.nav_date_ms, v.disclosure_date_ms, &v.id));
    if let Some(latest) = official.last() {
        let date = latest.nav_date_ms.unwrap();
        let values: BTreeSet<_> = official
            .iter()
            .filter(|v| v.nav_date_ms == Some(date))
            .map(|v| v.nav.to_string())
            .collect();
        if values.len() != 1 {
            return FundNavResolution::Unknown {
                reason: "conflicting_official_nav".into(),
            };
        }
        return FundNavResolution::Official {
            observation_id: latest.id.clone(),
            nav: latest.nav,
            nav_date_ms: date,
            disclosure_date_ms: latest.disclosure_date_ms.unwrap(),
        };
    }
    let mut estimates: Vec<_> = rows
        .iter()
        .copied()
        .filter(|v| v.kind == FundNavKind::Estimate)
        .collect();
    estimates.sort_by_key(|v| (v.collected_ms, &v.id));
    estimates
        .last()
        .map(|v| FundNavResolution::Estimate {
            observation_id: v.id.clone(),
            nav: v.nav,
            collected_ms: v.collected_ms,
        })
        .unwrap_or(FundNavResolution::Unknown {
            reason: "missing_nav".into(),
        })
}

/// A source-dated, standalone position value. Never an account total or a cash posting.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DatedFundValue {
    pub confirmed_value: Option<DecimalValue>,
    pub estimated_value: Option<DecimalValue>,
    pub reason: Option<String>,
}
pub fn value_at_statement(
    projection: &crate::fund_position_projection::FundPositionProjectionResult,
    statement: &crate::fund_reconciliation::FundStatementSnapshot,
    nav: &FundNavResolution,
    currency: Option<&str>,
    pending_orders: usize,
    statements_conflict: bool,
) -> DatedFundValue {
    use crate::{
        fund_position_projection::FundPositionProjectionResult as P,
        fund_reconciliation::{FundReconciliation as R, FundSnapshotStatus as S, reconcile},
    };
    let unknown = |reason: &str| DatedFundValue {
        confirmed_value: None,
        estimated_value: None,
        reason: Some(reason.into()),
    };
    if statements_conflict {
        return unknown("conflicting_statements");
    }
    if pending_orders > 0 {
        return unknown("unconfirmed_orders_at_cutoff");
    }
    if statement.validate().is_err() {
        return unknown("invalid_statement_dates_or_values");
    }
    let P::Ready { projection: p } = projection else {
        return unknown("projection_not_ready");
    };
    // Estimated statements still require the same confirmed units and exact identity.
    let mut confirmed = statement.clone();
    confirmed.status = S::Confirmed;
    match reconcile(projection, &confirmed, currency) {
        R::Unknown { .. } => return unknown("identity_currency_or_cutoff_mismatch"),
        R::Difference { shares: true, .. } => return unknown("shares_difference"),
        _ => {}
    }
    let (price, estimated) = match nav {
        FundNavResolution::Official {
            nav, nav_date_ms, ..
        } if statement.status == S::Confirmed
            && *nav == statement.nav
            && *nav_date_ms == statement.nav_date_ms =>
        {
            (*nav, false)
        }
        FundNavResolution::Estimate { nav, .. }
            if statement.status == S::Estimated && *nav == statement.nav =>
        {
            (*nav, true)
        }
        FundNavResolution::Unknown { reason } => return unknown(reason),
        _ => return unknown("selected_nav_not_resolved"),
    };
    let Some(value) = position_value(p.confirmed_shares, price) else {
        return unknown("numeric_overflow");
    };
    DatedFundValue {
        confirmed_value: (!estimated).then_some(value),
        estimated_value: estimated.then_some(value),
        reason: None,
    }
}

fn position_value(shares: DecimalValue, nav: DecimalValue) -> Option<DecimalValue> {
    shares.checked_mul_lossless(nav).ok()
}
/// Portfolio v3: one exact fund value at the explicit business cutoff. Source shares must
/// have been reconciled separately; estimates never become a complete confirmed value.
pub fn value_at_cutoff(
    projection: &crate::fund_position_projection::FundPositionProjectionResult,
    nav: &FundNavResolution,
    at_ms: i64,
    max_age_ms: i64,
) -> DatedFundValue {
    let unknown = |reason: &str| DatedFundValue {
        confirmed_value: None,
        estimated_value: None,
        reason: Some(reason.into()),
    };
    let crate::fund_position_projection::FundPositionProjectionResult::Ready { projection: p } =
        projection
    else {
        return unknown("projection_not_ready");
    };
    if p.as_of_ms != at_ms
        || !(1..=MAX_TIME_MS).contains(&at_ms)
        || !(0..=31 * 86400000).contains(&max_age_ms)
    {
        return unknown("invalid_valuation_cutoff");
    }
    if p.confirmed_shares.to_string() == "0" {
        return DatedFundValue {
            confirmed_value: Some(p.confirmed_shares),
            estimated_value: None,
            reason: None,
        };
    }
    match nav {
        FundNavResolution::Official {
            nav, nav_date_ms, ..
        } if *nav_date_ms <= at_ms && at_ms - *nav_date_ms <= max_age_ms => {
            match position_value(p.confirmed_shares, *nav) {
                Some(value) => DatedFundValue {
                    confirmed_value: Some(value),
                    estimated_value: None,
                    reason: None,
                },
                None => unknown("numeric_overflow"),
            }
        }
        FundNavResolution::Official { .. } => unknown("nav_outside_effective_window"),
        FundNavResolution::Estimate { .. } => unknown("estimated_nav_not_complete"),
        FundNavResolution::Unknown { reason } => unknown(reason),
    }
}
