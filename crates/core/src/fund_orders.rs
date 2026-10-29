//! Immutable fund-order facts. A pending request never changes holdings, cost or cash.
use crate::{decimal::DecimalValue, fund_platforms::FundPlatformCapability, identity::valid_id};
use serde::{Deserialize, Serialize};

pub const MAX_TIME_MS: i64 = 253_402_300_799_999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundOrderKind {
    /// A reviewed starting balance, not a purchase or an external cash movement.
    OpeningPosition,
    Subscribe,
    Redeem,
    CashDividend,
    ReinvestDividend,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundOrder {
    pub id: String,
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub fund: String,
    pub currency: String,
    #[serde(default)]
    pub profile_id: Option<String>,
    #[serde(default)]
    pub profile_capability: Option<FundPlatformCapability>,
    pub kind: FundOrderKind,
    pub requested_amount: Option<DecimalValue>,
    pub requested_shares: Option<DecimalValue>,
    /// A displayed estimate is evidence only and cannot be treated as a confirmation.
    pub estimated_value: Option<DecimalValue>,
    pub estimate_as_of_ms: Option<i64>,
    pub order_date_ms: i64,
    pub disclosure_date_ms: Option<i64>,
    pub source: String,
    pub source_dedup: String,
    pub source_fingerprint: String,
    /// A correction is a new fact referring to the original request; neither row mutates.
    pub reverses: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundOrderConfirmation {
    pub id: String,
    pub order_id: String,
    pub confirmed_shares: Option<DecimalValue>,
    /// Confirmed monetary value, kept separate from a request amount and from an estimate.
    pub confirmed_value: Option<DecimalValue>,
    pub confirmed_nav: Option<DecimalValue>,
    pub confirmation_date_ms: i64,
    /// Required whenever a NAV is present. It is supplied by source evidence, never device time.
    pub nav_date_ms: Option<i64>,
    pub disclosure_date_ms: i64,
    pub evidence_fingerprint: String,
    pub official: bool,
    pub reviewer: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FundOrderError {
    #[error("基金订单或确认无效")]
    Invalid,
}

fn id(v: &str) -> bool {
    valid_id(v)
}

fn fingerprint(v: &str) -> bool {
    v.len() == 64
        && v.bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn positive(v: &DecimalValue) -> bool {
    v.to_string()
        .parse::<rust_decimal::Decimal>()
        .is_ok_and(|value| value > rust_decimal::Decimal::ZERO)
}

fn currency(value: &str) -> bool {
    value.len() == 3 && value.bytes().all(|byte| byte.is_ascii_uppercase())
}

fn valid_time(value: i64) -> bool {
    (0..=MAX_TIME_MS).contains(&value)
}

impl FundOrder {
    pub fn validate(&self) -> Result<(), FundOrderError> {
        let estimate_complete = self.estimated_value.is_some() == self.estimate_as_of_ms.is_some();
        if !id(&self.id)
            || !id(&self.owner)
            || !id(&self.account)
            || !id(&self.catalog)
            || !id(&self.fund)
            || !currency(&self.currency)
            || (self.profile_id.is_some() != self.profile_capability.is_some())
            || self.profile_id.as_ref().is_some_and(|profile| !id(profile))
            || !fingerprint(&self.source_fingerprint)
            || self.source.is_empty()
            || self.source_dedup.is_empty()
            || !valid_time(self.order_date_ms)
            || self
                .disclosure_date_ms
                .is_some_and(|date| !valid_time(date) || date < self.order_date_ms)
            || !estimate_complete
            || self
                .estimated_value
                .as_ref()
                .is_some_and(|value| !positive(value))
            || self.estimate_as_of_ms.is_some_and(|date| !valid_time(date))
            || self
                .reverses
                .as_ref()
                .is_some_and(|target| !id(target) || target == &self.id)
            || self
                .requested_amount
                .as_ref()
                .is_some_and(|value| !positive(value))
            || self
                .requested_shares
                .as_ref()
                .is_some_and(|value| !positive(value))
            || self.requested_amount.is_none() && self.requested_shares.is_none()
            || self.kind == FundOrderKind::OpeningPosition
                && (self.requested_amount.is_none()
                    || self.requested_shares.is_none()
                    || self.estimated_value.is_some())
        {
            return Err(FundOrderError::Invalid);
        }
        Ok(())
    }
}

/// A reviewed opening correction replaces its target only when the exact holding and
/// original business date/quantity agree. It changes cost evidence, not cash or shares.
pub fn same_opening_correction_target(order: &FundOrder, target: &FundOrder) -> bool {
    order.kind == FundOrderKind::OpeningPosition
        && target.kind == FundOrderKind::OpeningPosition
        && order.reverses.as_deref() == Some(target.id.as_str())
        && order.owner == target.owner
        && order.account == target.account
        && order.catalog == target.catalog
        && order.fund == target.fund
        && order.currency == target.currency
        && order.order_date_ms == target.order_date_ms
        && order.requested_shares == target.requested_shares
}

impl FundOrderConfirmation {
    pub fn validate_for(&self, order: &FundOrder) -> Result<(), FundOrderError> {
        let confirmation_value_valid = self.confirmed_value.as_ref().is_some_and(positive);
        let confirmation_shares_valid = self.confirmed_shares.as_ref().is_some_and(positive);
        let nav_pair_complete = self.confirmed_nav.is_some() == self.nav_date_ms.is_some();
        let requires_shares = !matches!(order.kind, FundOrderKind::CashDividend);
        let opening = order.kind == FundOrderKind::OpeningPosition;
        if !id(&self.id)
            || !id(&self.order_id)
            || self.order_id != order.id
            || !fingerprint(&self.evidence_fingerprint)
            || self.confirmed_value.is_some() && !confirmation_value_valid
            || self.confirmed_shares.is_some() && !confirmation_shares_valid
            || self.confirmed_value.is_none() && self.confirmed_shares.is_none()
            || requires_shares && !confirmation_shares_valid
            || matches!(order.kind, FundOrderKind::CashDividend) && !confirmation_value_valid
            || !nav_pair_complete
            || self
                .confirmed_nav
                .as_ref()
                .is_some_and(|nav| !positive(nav))
            || !valid_time(self.confirmation_date_ms)
            || self.confirmation_date_ms < order.order_date_ms
            || !valid_time(self.disclosure_date_ms)
            || self.disclosure_date_ms < self.confirmation_date_ms
            || self.nav_date_ms.is_some_and(|date| {
                !valid_time(date)
                    || (!opening && date < order.order_date_ms)
                    || date > self.disclosure_date_ms
            })
            || opening
                && (self.confirmed_shares != order.requested_shares
                    || self.confirmed_value != order.requested_amount
                    || self.confirmed_nav.is_none()
                    || self.nav_date_ms.is_none()
                    || self.official)
            || (!self.official && self.reviewer.as_ref().is_none())
            || self.reviewer.as_ref().is_some_and(|reviewer| !id(reviewer))
        {
            return Err(FundOrderError::Invalid);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminationKind {
    LocalWithdrawal,
    SourceCancelled,
    SourceFailed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundOrderTermination {
    pub id: String,
    pub order_id: String,
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub fund: String,
    pub currency: String,
    pub order_source_fingerprint: String,
    pub kind: TerminationKind,
    pub reason: String,
    pub source: String,
    pub source_ref: String,
    pub effective_ms: i64,
    pub recorded_ms: i64,
    pub evidence_fingerprint: String,
    pub reviewer: String,
}
impl FundOrderTermination {
    pub fn validate_for(&self, o: &FundOrder) -> Result<(), FundOrderError> {
        o.validate()?;
        if !id(&self.id)
            || self.order_id != o.id
            || self.owner != o.owner
            || self.account != o.account
            || self.catalog != o.catalog
            || self.fund != o.fund
            || self.currency != o.currency
            || self.order_source_fingerprint != o.source_fingerprint
            || self.reviewer != o.owner
            || !fingerprint(&self.evidence_fingerprint)
            || !valid_time(self.effective_ms)
            || !valid_time(self.recorded_ms)
            || self.effective_ms < o.order_date_ms
            || self.recorded_ms < self.effective_ms
            || [&self.reason, &self.source, &self.source_ref]
                .iter()
                .any(|s| s.trim().is_empty() || s.len() > 512 || s.chars().any(char::is_control))
            || o.reverses.is_some()
        {
            return Err(FundOrderError::Invalid);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "termination", rename_all = "snake_case")]
pub enum OrderLifecycle {
    Pending,
    Confirmed,
    Terminated(FundOrderTermination),
}
/// Shared status only: pending/terminated requests never create holdings or cash.
pub fn lifecycle(
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    terminations: &[FundOrderTermination],
    as_of_ms: i64,
    known_ms: i64,
) -> Result<std::collections::BTreeMap<String, OrderLifecycle>, FundOrderError> {
    lifecycle_with_disclosure(
        orders,
        confirmations,
        terminations,
        as_of_ms,
        known_ms,
        as_of_ms,
    )
}
/// Versioned reporting path: business confirmation and disclosed knowledge have separate cutoffs.
/// Callers also bound canonical publication prefixes and local publication times.
pub fn lifecycle_at_known(
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    terminations: &[FundOrderTermination],
    as_of_ms: i64,
    known_ms: i64,
) -> Result<std::collections::BTreeMap<String, OrderLifecycle>, FundOrderError> {
    lifecycle_with_disclosure(
        orders,
        confirmations,
        terminations,
        as_of_ms,
        known_ms,
        known_ms,
    )
}
fn lifecycle_with_disclosure(
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    terminations: &[FundOrderTermination],
    as_of_ms: i64,
    known_ms: i64,
    disclosure_cutoff: i64,
) -> Result<std::collections::BTreeMap<String, OrderLifecycle>, FundOrderError> {
    use std::collections::{BTreeMap, BTreeSet};
    if !valid_time(as_of_ms) || !valid_time(known_ms) {
        return Err(FundOrderError::Invalid);
    }
    let mut map = BTreeMap::new();
    for o in orders {
        o.validate()?;
        if map.insert(o.id.clone(), o).is_some() {
            return Err(FundOrderError::Invalid);
        }
    }
    let mut confirmed = BTreeMap::new();
    for c in confirmations {
        let o = map.get(&c.order_id).ok_or(FundOrderError::Invalid)?;
        c.validate_for(o)?;
        if confirmed.insert(c.order_id.clone(), c).is_some() {
            return Err(FundOrderError::Invalid);
        }
    }
    let mut terminal = BTreeMap::new();
    let mut sources = BTreeSet::new();
    for t in terminations {
        t.validate_for(map.get(&t.order_id).ok_or(FundOrderError::Invalid)?)?;
        if confirmed.contains_key(&t.order_id)
            || terminal.insert(t.order_id.clone(), t).is_some()
            || !sources.insert((&t.owner, &t.order_id, &t.source, &t.source_ref))
        {
            return Err(FundOrderError::Invalid);
        }
    }
    Ok(orders
        .iter()
        .map(|o| {
            let state = if let Some(t) = terminal
                .get(&o.id)
                .filter(|t| t.effective_ms <= as_of_ms && t.recorded_ms <= known_ms)
            {
                OrderLifecycle::Terminated((*t).clone())
            } else if confirmed.get(&o.id).is_some_and(|c| {
                c.confirmation_date_ms <= as_of_ms && c.disclosure_date_ms <= disclosure_cutoff
            }) {
                OrderLifecycle::Confirmed
            } else {
                OrderLifecycle::Pending
            };
            (o.id.clone(), state)
        })
        .collect())
}
