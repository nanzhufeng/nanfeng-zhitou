//! Independent original statement of ONE audited actual cash movement.
//! A split leg is not a whole order; merged allocations share one cash fact.
use crate::{
    cash_reconciliation::{compare_derived, Reconciliation}, decimal::DecimalValue,
    events::AccountContext, fund_orders::{FundOrder, FundOrderConfirmation, MAX_TIME_MS},
    fund_settlements::{assess, merged_cash_complete, CashAllocation, Assessment, SettlementAmounts, SettlementWire},
    identity::valid_id, research::bytes_hash,
};
use serde::{Deserialize, Serialize};

pub const BASIS: &str = "actual_settled_cash_movement";
pub const ALGORITHM: &str = "fund-actual-settlement-source-v1";

mod optional_time {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(v: &Option<i64>, s: S) -> Result<S::Ok, S::Error> {
        v.map(|v| v.to_string()).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
        Option::<String>::deserialize(d)?.map(|v| v.parse().map_err(serde::de::Error::custom)).transpose()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub owner: String, pub account: String, pub profile_id: String, pub cash_account: String,
    pub currency: String, pub original_id: String, pub original_sha256: String,
    pub locator: String, pub mapping_reason: String, pub cash_event_id: String,
    pub basis: String, pub amount: Option<DecimalValue>,
    #[serde(with = "optional_time")]
    pub cutoff_ms: Option<i64>,
    #[serde(with = "crate::integer_text")]
    pub collected_ms: i64,
}
/// Storage supplies validated receipt/Journal bindings, not frontend-selected amounts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownSettlement {
    pub fact_seq: u64, pub recorded_ms: i64, pub receipt_id: String,
    pub order: FundOrder, pub confirmation: FundOrderConfirmation, pub terminated: bool,
    pub wire: SettlementWire, pub cash: AccountContext, pub cash_event_id: String,
    pub cash_amount: DecimalValue, pub cash_effective_ms: i64,
    /// Audited Journal head at the same business/knowledge/publication prefix.
    pub cash_current: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSet {
    pub complete: bool, pub knowledge_end: u64, pub settlements: Vec<KnownSettlement>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub basis: String, pub algorithm: String, pub currency: String, pub cash_event_id: String,
    #[serde(with = "optional_time")]
    pub cutoff_ms: Option<i64>,
    #[serde(with = "crate::integer_text")]
    pub known_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub knowledge_end: i64,
    pub settlement_ids: Vec<String>, pub amounts: Vec<AmountComparison>,
    pub comparison: Reconciliation, pub input_fingerprint: String,
}
/// New source protocol keeps timestamps as text without rewriting existing settlement receipts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmountComparison {
    pub confirmed_amount: DecimalValue, pub actual_amount: DecimalValue, pub cash_amount: DecimalValue,
    pub fee_amount: Option<DecimalValue>, pub difference_from_confirmation: DecimalValue,
    pub unexplained_difference: Option<DecimalValue>,
    #[serde(with = "crate::integer_text")]
    pub settlement_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub confirmation_ms: i64,
}
impl From<SettlementAmounts> for AmountComparison {
    fn from(v: SettlementAmounts) -> Self {
        Self { confirmed_amount: v.confirmed_amount, actual_amount: v.actual_amount, cash_amount: v.cash_amount,
            fee_amount: v.fee_amount, difference_from_confirmation: v.difference_from_confirmation,
            unexplained_difference: v.unexplained_difference, settlement_ms: v.settlement_ms, confirmation_ms: v.confirmation_ms }
    }
}
fn label(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && s.len() <= 1024 && !s.chars().any(char::is_control)
}
pub fn compare(source: &Source, facts: &EvidenceSet, known_ms: i64) -> Result<Comparison, String> {
    if ![&source.owner, &source.account, &source.profile_id, &source.cash_account,
        &source.original_id, &source.cash_event_id].iter().all(|s| valid_id(s))
        || source.currency.len() != 3 || !source.currency.bytes().all(|b| b.is_ascii_uppercase())
        || source.original_sha256.len() != 64 || !source.original_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || !label(&source.locator) || !label(&source.mapping_reason) || source.basis != BASIS
        || !(0..=MAX_TIME_MS).contains(&known_ms) || !(0..=known_ms).contains(&source.collected_ms)
        || source.cutoff_ms.is_some_and(|t| !(0..=source.collected_ms).contains(&t))
    { return Err("actual_settlement_source_scope_basis_or_time_invalid".into()); }
    let knowledge_end = i64::try_from(facts.knowledge_end).map_err(|_| "actual_settlement_prefix_invalid")?;
    let mut sequences = std::collections::BTreeSet::new();
    let mut receipts = std::collections::BTreeSet::new();
    for row in &facts.settlements {
        if row.fact_seq == 0 || row.fact_seq > i64::MAX as u64 || !sequences.insert(row.fact_seq)
            || !valid_id(&row.receipt_id) || !receipts.insert(&row.receipt_id)
            || !valid_id(&row.cash_event_id) || row.order.validate().is_err()
            || row.confirmation.validate_for(&row.order).is_err() || row.cash.validate().is_err()
            || row.order.owner != source.owner || row.order.account != source.account
            || row.order.profile_id.as_deref() != Some(source.profile_id.as_str())
            || row.order.currency != source.currency || row.cash.owner != source.owner
            || row.cash.currency != source.currency
            || !(row.confirmation.disclosure_date_ms..=MAX_TIME_MS).contains(&row.recorded_ms)
            || !(0..=row.recorded_ms).contains(&row.cash_effective_ms)
        { return Err("actual_settlement_fact_identity_sequence_or_time_invalid".into()); }
    }
    let mut selected: Vec<_> = facts.settlements.iter()
        .filter(|r| r.fact_seq <= facts.knowledge_end && r.recorded_ms <= known_ms).collect();
    selected.sort_by_key(|r| r.fact_seq);
    let mut result = Comparison {
        basis: BASIS.into(), algorithm: ALGORITHM.into(), currency: source.currency.clone(),
        cash_event_id: source.cash_event_id.clone(), cutoff_ms: source.cutoff_ms, known_ms, knowledge_end,
        settlement_ids: vec![], amounts: vec![],
        comparison: Reconciliation::Unknown { reason: "actual_settlement_evidence_incomplete".into() },
        input_fingerprint: bytes_hash(&serde_json::to_vec(&(ALGORITHM, source, known_ms,
            knowledge_end, facts.complete, &selected)).map_err(|e| e.to_string())?),
    };
    if !facts.complete { return Ok(result); }
    let Some(cutoff) = source.cutoff_ms else {
        result.comparison = Reconciliation::Unknown { reason: "actual_settlement_source_cutoff_missing".into() };
        return Ok(result);
    };
    let group: Vec<_> = selected.into_iter().filter(|r| r.cash_event_id == source.cash_event_id).collect();
    let Some(first) = group.first() else {
        result.comparison = Reconciliation::Unknown { reason: "actual_settlement_cash_binding_missing".into() };
        return Ok(result);
    };
    let unknown = |result: &mut Comparison, reason: &str| {
        result.comparison = Reconciliation::Unknown { reason: reason.into() };
    };
    let mut assessed = vec![];
    for row in &group {
        if row.cash.account != source.cash_account { return Err("actual_settlement_cash_account_mismatch".into()); }
        if !row.cash_current {
            unknown(&mut result, "actual_settlement_cash_revised_requires_review"); return Ok(result);
        }
        match assess(&source.owner, &row.order, Some(&row.confirmation), row.terminated, &row.wire, &row.cash, known_ms) {
            Assessment::Blocked { reason } => return Err(reason),
            Assessment::Unknown { reason } => { unknown(&mut result, &reason); return Ok(result); },
            Assessment::Ready { amounts } => {
                if row.cash_amount != amounts.cash_amount || row.cash_effective_ms != amounts.settlement_ms {
                    return Err("actual_settlement_journal_binding_mismatch".into());
                }
                if amounts.settlement_ms > cutoff {
                    unknown(&mut result, "actual_settlement_after_source_cutoff"); return Ok(result);
                }
                assessed.push(amounts);
            },
        }
    }
    if let Some(merge) = &first.wire.merge {
        if group.len() != merge.allocation_count as usize {
            unknown(&mut result, "actual_settlement_merge_allocations_incomplete"); return Ok(result);
        }
        let allocations: Vec<_> = group.iter().zip(&assessed).map(|(row, amounts)| CashAllocation {
            wire: &row.wire, order_id: &row.order.id, context: &row.cash,
            cash_event_id: &row.cash_event_id, amounts,
        }).collect();
        if !merged_cash_complete(&allocations) {
            return Err("actual_settlement_merge_allocations_invalid_or_do_not_sum".into());
        }
    } else if group.len() != 1 {
        return Err("actual_settlement_duplicate_cash_claim".into());
    }
    result.settlement_ids = group.iter().map(|r| r.receipt_id.clone()).collect();
    let actual = assessed[0].cash_amount;
    result.amounts = assessed.into_iter().map(AmountComparison::from).collect();
    result.comparison = match source.amount {
        Some(stated) => compare_derived(actual, stated).map_err(|e| e.to_string())?,
        None => Reconciliation::Unknown { reason: "actual_settlement_source_amount_missing".into() },
    };
    Ok(result)
}
