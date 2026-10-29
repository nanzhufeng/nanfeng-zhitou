use crate::{
    decimal::{DecimalOverflow, DecimalValue},
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind, MAX_TIME_MS},
};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const LEGACY_FUND_POSITION_VERSION: &str = "fund-moving-average-v1";
pub const FUND_POSITION_VERSION: &str = "fund-moving-average-v2";
fn legacy_version() -> String {
    LEGACY_FUND_POSITION_VERSION.into()
}
fn is_legacy_version(v: &String) -> bool {
    v == LEGACY_FUND_POSITION_VERSION
}
#[derive(Debug, thiserror::Error)]
#[error("unsupported fund position version: {0}")]
pub struct UnsupportedVersion(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundProjectionUnknown {
    NoConfirmedOrder,
    MissingConfirmedValue,
    MissingConfirmedNav,
    ConflictingConfirmedNav,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundProjectionBlocked {
    InvalidInput,
    ConflictingSource,
    ReversalChain,
    InsufficientShares,
    Numeric,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundPositionProjection {
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub fund: String,
    pub as_of_ms: i64,
    pub confirmed_shares: DecimalValue,
    pub book_cost: DecimalValue,
    pub average_cost: Option<DecimalValue>,
    pub realized_pnl: DecimalValue,
    pub cash_dividend_entitlement: DecimalValue,
    pub confirmed_nav: DecimalValue,
    pub nav_date_ms: i64,
    pub estimated_value: DecimalValue,
    pub input_fingerprint: String,
    pub input_count: u64,
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FundPositionProjectionResult {
    Ready {
        projection: FundPositionProjection,
    },
    Unknown {
        #[serde(default = "legacy_version", skip_serializing_if = "is_legacy_version")]
        version: String,
        owner: String,
        account: String,
        catalog: String,
        fund: String,
        as_of_ms: i64,
        reason: FundProjectionUnknown,
        input_fingerprint: String,
        input_count: u64,
    },
    Blocked {
        #[serde(default = "legacy_version", skip_serializing_if = "is_legacy_version")]
        version: String,
        owner: String,
        account: String,
        catalog: String,
        fund: String,
        as_of_ms: i64,
        reason: FundProjectionBlocked,
        input_fingerprint: String,
        input_count: u64,
    },
}

fn zero() -> DecimalValue {
    DecimalValue::from_decimal(Decimal::ZERO)
}

fn exact_add(
    left: DecimalValue,
    right: DecimalValue,
) -> Result<DecimalValue, FundProjectionBlocked> {
    left.checked_add_exact(right)
        .map_err(|_: DecimalOverflow| FundProjectionBlocked::Numeric)
}

fn exact_sub(
    left: DecimalValue,
    right: DecimalValue,
) -> Result<DecimalValue, FundProjectionBlocked> {
    left.checked_sub_exact(right)
        .map_err(|_: DecimalOverflow| FundProjectionBlocked::Numeric)
}

fn rounded_div(
    left: DecimalValue,
    right: DecimalValue,
) -> Result<DecimalValue, FundProjectionBlocked> {
    left.decimal()
        .checked_div(right.decimal())
        .map(|value| {
            DecimalValue::from_decimal(
                value.round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven),
            )
        })
        .ok_or(FundProjectionBlocked::Numeric)
}

fn fingerprint(
    version: &str,
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
) -> String {
    format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&(
                version,
                orders,
                confirmations,
                owner,
                account,
                catalog,
                fund,
                as_of_ms,
            ))
            .expect("serializable fund projection input"),
        )
    )
}

#[allow(clippy::too_many_arguments)]
fn status_unknown(
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
    reason: FundProjectionUnknown,
    input_fingerprint: String,
    input_count: u64,
) -> FundPositionProjectionResult {
    FundPositionProjectionResult::Unknown {
        version: legacy_version(),
        owner: owner.into(),
        account: account.into(),
        catalog: catalog.into(),
        fund: fund.into(),
        as_of_ms,
        reason,
        input_fingerprint,
        input_count,
    }
}

#[allow(clippy::too_many_arguments)]
fn status_blocked(
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
    reason: FundProjectionBlocked,
    input_fingerprint: String,
    input_count: u64,
) -> FundPositionProjectionResult {
    FundPositionProjectionResult::Blocked {
        version: legacy_version(),
        owner: owner.into(),
        account: account.into(),
        catalog: catalog.into(),
        fund: fund.into(),
        as_of_ms,
        reason,
        input_fingerprint,
        input_count,
    }
}

impl FundPositionProjectionResult {
    pub fn version(&self) -> &str {
        match self {
            Self::Ready { projection } => &projection.version,
            Self::Unknown { version, .. } | Self::Blocked { version, .. } => version,
        }
    }
}
pub fn project(
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
) -> FundPositionProjectionResult {
    project_version(
        FUND_POSITION_VERSION,
        orders,
        confirmations,
        owner,
        account,
        catalog,
        fund,
        as_of_ms,
    )
    .expect("current version is supported")
}
pub fn project_version(
    version: &str,
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
) -> Result<FundPositionProjectionResult, UnsupportedVersion> {
    if !matches!(
        version,
        LEGACY_FUND_POSITION_VERSION | FUND_POSITION_VERSION
    ) {
        return Err(UnsupportedVersion(version.into()));
    }
    let mut result = project_impl(
        version,
        orders,
        confirmations,
        owner,
        account,
        catalog,
        fund,
        as_of_ms,
    );
    match &mut result {
        FundPositionProjectionResult::Ready { projection } => projection.version = version.into(),
        FundPositionProjectionResult::Unknown { version: v, .. }
        | FundPositionProjectionResult::Blocked { version: v, .. } => *v = version.into(),
    }
    Ok(result)
}
fn project_impl(
    version: &str,
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    owner: &str,
    account: &str,
    catalog: &str,
    fund: &str,
    as_of_ms: i64,
) -> FundPositionProjectionResult {
    let input_fingerprint = fingerprint(
        version,
        orders,
        confirmations,
        owner,
        account,
        catalog,
        fund,
        as_of_ms,
    );
    let input_count = (orders.len() + confirmations.len()) as u64;
    let blocked = |reason| {
        status_blocked(
            owner,
            account,
            catalog,
            fund,
            as_of_ms,
            reason,
            input_fingerprint.clone(),
            input_count,
        )
    };
    if !(0..=MAX_TIME_MS).contains(&as_of_ms) {
        return blocked(FundProjectionBlocked::InvalidInput);
    }
    let mut by_id = BTreeMap::new();
    let mut source_keys = BTreeSet::new();
    for order in orders {
        if order.validate().is_err() || by_id.insert(order.id.as_str(), order).is_some() {
            return blocked(FundProjectionBlocked::InvalidInput);
        }
        if order.owner == owner
            && order.account == account
            && order.catalog == catalog
            && order.fund == fund
            && !source_keys.insert((
                order.owner.as_str(),
                order.account.as_str(),
                order.source.as_str(),
                order.source_dedup.as_str(),
            ))
        {
            return blocked(FundProjectionBlocked::ConflictingSource);
        }
    }
    let mut confirmed_by_order = BTreeMap::new();
    for confirmation in confirmations {
        let Some(order) = by_id.get(confirmation.order_id.as_str()) else {
            return blocked(FundProjectionBlocked::InvalidInput);
        };
        if confirmation.validate_for(order).is_err()
            || confirmed_by_order
                .insert(confirmation.order_id.as_str(), confirmation)
                .is_some()
        {
            return blocked(FundProjectionBlocked::InvalidInput);
        }
    }
    let relevant: Vec<_> = orders
        .iter()
        .filter(|order| {
            order.owner == owner
                && order.account == account
                && order.catalog == catalog
                && order.fund == fund
                && order.order_date_ms <= as_of_ms
        })
        .collect();
    let mut superseded = BTreeSet::new();
    for order in &relevant {
        let Some(target_id) = order.reverses.as_deref() else { continue };
        if !confirmed_by_order
            .get(order.id.as_str())
            .is_some_and(|confirmation| confirmation.confirmation_date_ms <= as_of_ms)
        {
            continue;
        }
        let Some(target) = by_id.get(target_id) else {
            return blocked(FundProjectionBlocked::ReversalChain);
        };
        if version == LEGACY_FUND_POSITION_VERSION
            || !crate::fund_orders::same_opening_correction_target(order, target)
            || !confirmed_by_order
                .get(target_id)
                .is_some_and(|confirmation| confirmation.confirmation_date_ms <= as_of_ms)
            || !superseded.insert(target_id)
        {
            return blocked(FundProjectionBlocked::ReversalChain);
        }
    }
    let mut rows: Vec<_> = relevant
        .iter()
        .filter(|order| !superseded.contains(order.id.as_str()))
        .filter_map(|order| {
            confirmed_by_order
                .get(order.id.as_str())
                .filter(|confirmation| confirmation.confirmation_date_ms <= as_of_ms)
                .map(|confirmation| (*order, *confirmation))
        })
        .collect();
    if rows.is_empty() {
        return status_unknown(
            owner,
            account,
            catalog,
            fund,
            as_of_ms,
            FundProjectionUnknown::NoConfirmedOrder,
            input_fingerprint,
            input_count,
        );
    }
    rows.sort_by_key(|(order, confirmation)| {
        (
            confirmation.confirmation_date_ms,
            confirmation.disclosure_date_ms,
            order.order_date_ms,
            order.id.as_str(),
        )
    });
    let mut shares = zero();
    let mut cost = zero();
    let mut realized = zero();
    let mut dividends = zero();
    for (order, confirmation) in &rows {
        match order.kind {
            FundOrderKind::OpeningPosition => {
                let (Some(opening_shares), Some(opening_cost)) =
                    (confirmation.confirmed_shares, confirmation.confirmed_value)
                else {
                    return status_unknown(
                        owner, account, catalog, fund, as_of_ms,
                        FundProjectionUnknown::MissingConfirmedValue,
                        input_fingerprint, input_count,
                    );
                };
                if shares != zero() {
                    return blocked(FundProjectionBlocked::ConflictingSource);
                }
                shares = opening_shares;
                cost = opening_cost;
            }
            FundOrderKind::Subscribe | FundOrderKind::ReinvestDividend => {
                let (Some(confirmed_shares), Some(confirmed_value)) =
                    (confirmation.confirmed_shares, confirmation.confirmed_value)
                else {
                    return status_unknown(
                        owner,
                        account,
                        catalog,
                        fund,
                        as_of_ms,
                        FundProjectionUnknown::MissingConfirmedValue,
                        input_fingerprint,
                        input_count,
                    );
                };
                shares = match exact_add(shares, confirmed_shares) {
                    Ok(value) => value,
                    Err(reason) => return blocked(reason),
                };
                cost = match exact_add(cost, confirmed_value) {
                    Ok(value) => value,
                    Err(reason) => return blocked(reason),
                };
            }
            FundOrderKind::Redeem => {
                let (Some(redeemed_shares), Some(proceeds)) =
                    (confirmation.confirmed_shares, confirmation.confirmed_value)
                else {
                    return status_unknown(
                        owner,
                        account,
                        catalog,
                        fund,
                        as_of_ms,
                        FundProjectionUnknown::MissingConfirmedValue,
                        input_fingerprint,
                        input_count,
                    );
                };
                if redeemed_shares.decimal() > shares.decimal() {
                    return blocked(FundProjectionBlocked::InsufficientShares);
                }
                let allocated = if version == FUND_POSITION_VERSION && redeemed_shares == shares {
                    cost
                } else {
                    let average = match rounded_div(cost, shares) {
                        Ok(value) => value,
                        Err(reason) => return blocked(reason),
                    };
                    match average.checked_mul_exact(redeemed_shares) {
                        Ok(value) => value,
                        Err(_) => return blocked(FundProjectionBlocked::Numeric),
                    }
                };
                shares = match exact_sub(shares, redeemed_shares) {
                    Ok(value) => value,
                    Err(reason) => return blocked(reason),
                };
                cost = match exact_sub(cost, allocated) {
                    Ok(value) => value,
                    Err(reason) => return blocked(reason),
                };
                realized = match exact_add(
                    realized,
                    match exact_sub(proceeds, allocated) {
                        Ok(value) => value,
                        Err(reason) => return blocked(reason),
                    },
                ) {
                    Ok(value) => value,
                    Err(reason) => return blocked(reason),
                };
            }
            FundOrderKind::CashDividend => {
                let Some(value) = confirmation.confirmed_value else {
                    return status_unknown(
                        owner,
                        account,
                        catalog,
                        fund,
                        as_of_ms,
                        FundProjectionUnknown::MissingConfirmedValue,
                        input_fingerprint,
                        input_count,
                    );
                };
                dividends = match exact_add(dividends, value) {
                    Ok(value) => value,
                    Err(reason) => return blocked(reason),
                };
            }
        }
    }
    let mut latest_nav: Option<(&FundOrderConfirmation, DecimalValue, i64)> = None;
    for (_, confirmation) in &rows {
        let (Some(nav), Some(nav_date)) = (confirmation.confirmed_nav, confirmation.nav_date_ms)
        else {
            continue;
        };
        if nav_date > as_of_ms {
            continue;
        }
        match latest_nav {
            Some((_, prior_nav, prior_date)) if prior_date == nav_date && prior_nav != nav => {
                return status_unknown(
                    owner,
                    account,
                    catalog,
                    fund,
                    as_of_ms,
                    FundProjectionUnknown::ConflictingConfirmedNav,
                    input_fingerprint,
                    input_count,
                );
            }
            Some((prior, _, prior_date))
                if (
                    nav_date,
                    confirmation.disclosure_date_ms,
                    confirmation.id.as_str(),
                ) <= (prior_date, prior.disclosure_date_ms, prior.id.as_str()) => {}
            _ => latest_nav = Some((confirmation, nav, nav_date)),
        }
    }
    let Some((_, nav, nav_date_ms)) = latest_nav else {
        return status_unknown(
            owner,
            account,
            catalog,
            fund,
            as_of_ms,
            FundProjectionUnknown::MissingConfirmedNav,
            input_fingerprint,
            input_count,
        );
    };
    let estimated_value = match shares.checked_mul_exact(nav) {
        Ok(value) => value,
        Err(_) => return blocked(FundProjectionBlocked::Numeric),
    };
    let average_cost = if shares.decimal().is_zero() {
        None
    } else {
        match rounded_div(cost, shares) {
            Ok(value) => Some(value),
            Err(reason) => return blocked(reason),
        }
    };
    FundPositionProjectionResult::Ready {
        projection: FundPositionProjection {
            owner: owner.into(),
            account: account.into(),
            catalog: catalog.into(),
            fund: fund.into(),
            as_of_ms,
            confirmed_shares: shares,
            book_cost: cost,
            average_cost,
            realized_pnl: realized,
            cash_dividend_entitlement: dividends,
            confirmed_nav: nav,
            nav_date_ms,
            estimated_value,
            input_fingerprint,
            input_count,
            version: FUND_POSITION_VERSION.into(),
        },
    }
}
