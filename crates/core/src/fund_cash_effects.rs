use crate::{
    decimal::DecimalValue,
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind, MAX_TIME_MS},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const FUND_CASH_EFFECT_VERSION: &str = "fund-cash-effect-v1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundCashEffectKind {
    ExternalOutflow,
    ExternalInflow,
    InternalReinvestment,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundCashEffectReason {
    InvalidInput,
    ConflictingSource,
    ReversalChain,
    MissingConfirmedValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundCashEffect {
    pub order_id: String,
    pub confirmation_id: String,
    pub kind: FundCashEffectKind,
    pub amount: DecimalValue,
    pub currency: String,
    pub confirmation_date_ms: i64,
    pub disclosure_date_ms: i64,
    pub order_source_fingerprint: String,
    pub confirmation_evidence_fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FundCashEffects {
    Ready {
        effects: Vec<FundCashEffect>,
        input_fingerprint: String,
        input_count: u64,
    },
    Unknown {
        reason: FundCashEffectReason,
        input_fingerprint: String,
        input_count: u64,
    },
    Blocked {
        reason: FundCashEffectReason,
        input_fingerprint: String,
        input_count: u64,
    },
}

fn fingerprint(
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    cutoff: i64,
) -> String {
    format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&(FUND_CASH_EFFECT_VERSION, orders, confirmations, cutoff))
                .expect("serializable fund cash input"),
        )
    )
}

pub fn derive(
    orders: &[FundOrder],
    confirmations: &[FundOrderConfirmation],
    cutoff_ms: i64,
) -> FundCashEffects {
    let fingerprint = fingerprint(orders, confirmations, cutoff_ms);
    let input_count = (orders.len() + confirmations.len()) as u64;
    let unknown = |reason| FundCashEffects::Unknown {
        reason,
        input_fingerprint: fingerprint.clone(),
        input_count,
    };
    let blocked = |reason| FundCashEffects::Blocked {
        reason,
        input_fingerprint: fingerprint.clone(),
        input_count,
    };
    if !(0..=MAX_TIME_MS).contains(&cutoff_ms) {
        return blocked(FundCashEffectReason::InvalidInput);
    }
    let mut orders_by_id = BTreeMap::new();
    let mut sources = BTreeSet::new();
    for order in orders {
        if order.validate().is_err() || orders_by_id.insert(order.id.as_str(), order).is_some() {
            return blocked(FundCashEffectReason::InvalidInput);
        }
        if !sources.insert((
            order.owner.as_str(),
            order.account.as_str(),
            order.source.as_str(),
            order.source_dedup.as_str(),
        )) {
            return blocked(FundCashEffectReason::ConflictingSource);
        }
    }
    let mut by_order = BTreeMap::new();
    for confirmation in confirmations {
        let Some(order) = orders_by_id.get(confirmation.order_id.as_str()) else {
            return blocked(FundCashEffectReason::InvalidInput);
        };
        if confirmation.validate_for(order).is_err()
            || by_order
                .insert(confirmation.order_id.as_str(), confirmation)
                .is_some()
        {
            return blocked(FundCashEffectReason::InvalidInput);
        }
    }
    let mut ready = vec![];
    for order in orders {
        let Some(confirmation) = by_order.get(order.id.as_str()) else {
            continue;
        };
        if confirmation.confirmation_date_ms > cutoff_ms {
            continue;
        }
        if order.kind == FundOrderKind::OpeningPosition {
            if let Some(target) = order.reverses.as_deref() {
                let Some(original) = orders_by_id.get(target) else {
                    return blocked(FundCashEffectReason::ReversalChain);
                };
                if !crate::fund_orders::same_opening_correction_target(order, original)
                    || !by_order.contains_key(target)
                {
                    return blocked(FundCashEffectReason::ReversalChain);
                }
            }
            // An existing holding is not an investment cash flow at onboarding.
            continue;
        }
        if order.reverses.is_some() {
            return blocked(FundCashEffectReason::ReversalChain);
        }
        let Some(amount) = confirmation.confirmed_value else {
            return unknown(FundCashEffectReason::MissingConfirmedValue);
        };
        let kind = match order.kind {
            FundOrderKind::OpeningPosition => unreachable!("opening positions have no cash effect"),
            FundOrderKind::Subscribe => FundCashEffectKind::ExternalOutflow,
            FundOrderKind::Redeem | FundOrderKind::CashDividend => {
                FundCashEffectKind::ExternalInflow
            }
            FundOrderKind::ReinvestDividend => FundCashEffectKind::InternalReinvestment,
        };
        ready.push(FundCashEffect {
            order_id: order.id.clone(),
            confirmation_id: confirmation.id.clone(),
            kind,
            amount,
            currency: order.currency.clone(),
            confirmation_date_ms: confirmation.confirmation_date_ms,
            disclosure_date_ms: confirmation.disclosure_date_ms,
            order_source_fingerprint: order.source_fingerprint.clone(),
            confirmation_evidence_fingerprint: confirmation.evidence_fingerprint.clone(),
        });
    }
    ready.sort_by_key(|effect| {
        (
            effect.confirmation_date_ms,
            effect.disclosure_date_ms,
            effect.order_id.clone(),
        )
    });
    FundCashEffects::Ready {
        effects: ready,
        input_fingerprint: fingerprint,
        input_count,
    }
}
