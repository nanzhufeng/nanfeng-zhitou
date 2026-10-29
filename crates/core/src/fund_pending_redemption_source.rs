//! Exact-fund pending REDEMPTION REQUEST shares. No cash or holding movement.
//! The caller must audit originals, ownership, completeness and real publication prefixes.
use crate::{
    cash_reconciliation::{compare_derived, Reconciliation},
    decimal::DecimalValue,
    fund_orders::{lifecycle_at_known, FundOrderKind, OrderLifecycle, MAX_TIME_MS},
    fund_pending_source::EvidenceSet,
    identity::valid_id,
    research::bytes_hash,
};
use serde::{Deserialize, Serialize};

pub const BASIS: &str = "pending_redeem_requested_shares";
pub const UNIT: &str = "fund_shares";
pub const ALGORITHM: &str = "fund-pending-redeem-shares-source-v1";

mod optional_time {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(value: &Option<i64>, serializer: S) -> Result<S::Ok, S::Error> {
        value.map(|v| v.to_string()).serialize(serializer)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
        Option::<String>::deserialize(deserializer)?
            .map(|v| v.parse().map_err(serde::de::Error::custom)).transpose()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub owner: String,
    pub account: String,
    pub profile_id: String,
    pub catalog: String,
    pub fund: String,
    pub currency: String,
    pub original_id: String,
    pub original_sha256: String,
    pub locator: String,
    pub mapping_reason: String,
    pub basis: String,
    pub unit: String,
    pub shares: Option<DecimalValue>,
    #[serde(with = "optional_time")]
    pub cutoff_ms: Option<i64>,
    #[serde(with = "crate::integer_text")]
    pub collected_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub catalog: String,
    pub fund: String,
    pub currency: String,
    pub basis: String,
    pub unit: String,
    pub algorithm: String,
    #[serde(with = "optional_time")]
    pub cutoff_ms: Option<i64>,
    #[serde(with = "crate::integer_text")]
    pub known_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub knowledge_end: i64,
    pub pending_order_ids: Vec<String>,
    pub comparison: Reconciliation,
    pub input_fingerprint: String,
}

fn label(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && value.len() <= 1024
        && !value.chars().any(char::is_control)
}

pub fn compare(source: &Source, facts: &EvidenceSet, known_ms: i64) -> Result<Comparison, String> {
    if ![&source.owner, &source.account, &source.profile_id, &source.catalog, &source.fund, &source.original_id]
        .iter().all(|id| valid_id(id))
        || source.currency.len() != 3 || !source.currency.bytes().all(|b| b.is_ascii_uppercase())
        || source.original_sha256.len() != 64 || !source.original_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || !label(&source.locator) || !label(&source.mapping_reason)
        || source.basis != BASIS || source.unit != UNIT
        || !(0..=MAX_TIME_MS).contains(&known_ms)
        || !(0..=known_ms).contains(&source.collected_ms)
        || source.cutoff_ms.is_some_and(|t| !(0..=source.collected_ms).contains(&t))
        || source.shares.is_some_and(|v| v.decimal() < rust_decimal::Decimal::ZERO)
    {
        return Err("pending_redemption_source_scope_unit_or_time_invalid".into());
    }
    let knowledge_end = i64::try_from(facts.knowledge_end)
        .map_err(|_| "pending_redemption_knowledge_prefix_invalid")?;
    let mut sequences = std::collections::BTreeSet::new();
    for seq in facts.orders.iter().map(|x| x.fact_seq)
        .chain(facts.confirmations.iter().map(|x| x.fact_seq))
        .chain(facts.terminations.iter().map(|x| x.fact_seq))
    {
        if seq == 0 || seq > i64::MAX as u64 || !sequences.insert(seq) {
            return Err("pending_redemption_fact_sequence_invalid".into());
        }
    }
    let mut order_ids = std::collections::BTreeSet::new();
    for row in &facts.orders {
        let order = &row.order;
        if order.validate().is_err() || order.owner != source.owner || order.account != source.account
            || order.currency != source.currency || order.profile_id.as_deref() != Some(&source.profile_id)
            || !(order.order_date_ms..=MAX_TIME_MS).contains(&row.recorded_ms)
        {
            return Err("pending_redemption_order_identity_or_recorded_time_mismatch".into());
        }
        if !order_ids.insert(&order.id) {
            return Err("pending_redemption_duplicate_order_identity".into());
        }
    }
    for row in &facts.confirmations {
        if !(row.confirmation.disclosure_date_ms..=MAX_TIME_MS).contains(&row.recorded_ms) {
            return Err("pending_redemption_confirmation_recorded_time_invalid".into());
        }
    }
    let mut orders: Vec<_> = facts.orders.iter()
        .filter(|x| x.fact_seq <= facts.knowledge_end && x.recorded_ms <= known_ms).collect();
    let mut confirmations: Vec<_> = facts.confirmations.iter()
        .filter(|x| x.fact_seq <= facts.knowledge_end && x.recorded_ms <= known_ms).collect();
    let mut terminations: Vec<_> = facts.terminations.iter()
        .filter(|x| x.fact_seq <= facts.knowledge_end && x.termination.recorded_ms <= known_ms).collect();
    orders.sort_by_key(|x| x.fact_seq);
    confirmations.sort_by_key(|x| x.fact_seq);
    terminations.sort_by_key(|x| x.fact_seq);
    let mut result = Comparison {
        catalog: source.catalog.clone(), fund: source.fund.clone(), currency: source.currency.clone(),
        basis: BASIS.into(), unit: UNIT.into(), algorithm: ALGORITHM.into(),
        cutoff_ms: source.cutoff_ms, known_ms, knowledge_end, pending_order_ids: vec![],
        comparison: Reconciliation::Unknown { reason: "pending_redemption_evidence_incomplete".into() },
        input_fingerprint: bytes_hash(&serde_json::to_vec(&(
            ALGORITHM, source, known_ms, knowledge_end, facts.complete, &orders, &confirmations, &terminations,
        )).map_err(|e| e.to_string())?),
    };
    if !facts.complete { return Ok(result); }
    let Some(cutoff) = source.cutoff_ms else {
        result.comparison = Reconciliation::Unknown { reason: "pending_redemption_source_cutoff_missing".into() };
        return Ok(result);
    };
    let lifecycle = lifecycle_at_known(
        &orders.iter().map(|x| x.order.clone()).collect::<Vec<_>>(),
        &confirmations.iter().map(|x| x.confirmation.clone()).collect::<Vec<_>>(),
        &terminations.iter().map(|x| x.termination.clone()).collect::<Vec<_>>(), cutoff, known_ms,
    ).map_err(|e| e.to_string())?;
    let mut shares: DecimalValue = "0".parse().unwrap();
    for row in &orders {
        let order = &row.order;
        if order.catalog != source.catalog || order.fund != source.fund
            || order.order_date_ms > cutoff || order.kind != FundOrderKind::Redeem { continue; }
        if order.reverses.is_some() {
            result.comparison = Reconciliation::Unknown { reason: "pending_redemption_reversal_requires_review".into() };
            return Ok(result);
        }
        if lifecycle.get(&order.id) != Some(&OrderLifecycle::Pending) { continue; }
        result.pending_order_ids.push(order.id.clone());
        let Some(requested) = order.requested_shares else {
            result.comparison = Reconciliation::Unknown { reason: "pending_redemption_requested_shares_missing".into() };
            return Ok(result);
        };
        shares = shares.checked_add_exact(requested)
            .map_err(|_| "pending_redemption_shares_numeric_limit")?;
    }
    result.pending_order_ids.sort();
    result.comparison = match source.shares {
        Some(stated) => compare_derived(shares, stated).map_err(|e| e.to_string())?,
        None => Reconciliation::Unknown { reason: "pending_redemption_source_shares_missing".into() },
    };
    Ok(result)
}
