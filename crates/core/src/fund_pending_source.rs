//! Source comparison for pending subscription REQUESTS, never actual cash or receivables.
//! Storage must supply an audited complete identity-fact prefix; current all-known UI views
//! are not historical evidence. Publication sequence and knowledge time are separate.
use crate::{
    cash_reconciliation::{compare_derived, Reconciliation},
    decimal::DecimalValue,
    fund_orders::{lifecycle_at_known, FundOrder, FundOrderConfirmation, FundOrderTermination, FundOrderKind, OrderLifecycle, MAX_TIME_MS},
    identity::valid_id,
    research::bytes_hash,
};
use serde::{Deserialize, Serialize};
pub const BASIS: &str = "pending_subscribe_requested_amount";
pub const ALGORITHM: &str = "fund-pending-subscribe-source-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub owner: String, pub account: String, pub profile_id: String, pub currency: String,
    pub original_id: String, pub original_sha256: String, pub locator: String, pub mapping_reason: String,
    pub basis: String, pub amount: Option<DecimalValue>, pub cutoff_ms: Option<i64>, pub collected_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownOrder { pub fact_seq: u64, pub recorded_ms: i64, pub order: FundOrder }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownConfirmation { pub fact_seq: u64, pub recorded_ms: i64, pub confirmation: FundOrderConfirmation }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownTermination { pub fact_seq: u64, pub termination: FundOrderTermination }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSet {
    pub complete: bool, pub knowledge_end: u64,
    pub orders: Vec<KnownOrder>, pub confirmations: Vec<KnownConfirmation>, pub terminations: Vec<KnownTermination>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub basis: String, pub algorithm: String, pub cutoff_ms: Option<i64>, pub known_ms: i64, pub knowledge_end: u64,
    pub pending_order_ids: Vec<String>, pub comparison: Reconciliation, pub input_fingerprint: String,
}
fn label(s: &str) -> bool { !s.is_empty() && s.trim()==s && s.len()<=1024 && !s.chars().any(char::is_control) }
pub fn compare(source: &Source, facts: &EvidenceSet, known_ms: i64) -> Result<Comparison, String> {
    if ![&source.owner, &source.account, &source.profile_id, &source.original_id].iter().all(|s|valid_id(s))
        || source.currency.len()!=3 || !source.currency.bytes().all(|b|b.is_ascii_uppercase())
        || source.original_sha256.len()!=64 || !source.original_sha256.bytes().all(|b|b.is_ascii_hexdigit())
        || !label(&source.locator) || !label(&source.mapping_reason) || source.basis!=BASIS
        || !(0..=MAX_TIME_MS).contains(&known_ms) || !(0..=known_ms).contains(&source.collected_ms)
        || source.cutoff_ms.is_some_and(|t| !(0..=source.collected_ms).contains(&t))
        || source.amount.is_some_and(|a|a.decimal()<rust_decimal::Decimal::ZERO) {
        return Err("pending_source_scope_basis_or_time_invalid".into());
    }
    let mut ids=std::collections::BTreeSet::new();
    for seq in facts.orders.iter().map(|x|x.fact_seq).chain(facts.confirmations.iter().map(|x|x.fact_seq)).chain(facts.terminations.iter().map(|x|x.fact_seq)) {
        if seq==0 || !ids.insert(seq) { return Err("pending_fact_sequence_invalid".into()); }
    }
    for row in &facts.orders {
        let o=&row.order;
        if o.validate().is_err() || o.owner!=source.owner || o.account!=source.account || o.currency!=source.currency
            || o.profile_id.as_deref()!=Some(source.profile_id.as_str())
            || !(o.order_date_ms..=MAX_TIME_MS).contains(&row.recorded_ms) {
            return Err("pending_order_identity_currency_or_recorded_time_mismatch".into());
        }
    }
    for row in &facts.confirmations {
        if !(row.confirmation.disclosure_date_ms..=MAX_TIME_MS).contains(&row.recorded_ms) {
            return Err("pending_confirmation_recorded_time_invalid".into());
        }
    }
    let selected_orders:Vec<_>=facts.orders.iter().filter(|x|x.fact_seq<=facts.knowledge_end && x.recorded_ms<=known_ms).map(|x|x.order.clone()).collect();
    let selected_confirmations:Vec<_>=facts.confirmations.iter().filter(|x|x.fact_seq<=facts.knowledge_end && x.recorded_ms<=known_ms).map(|x|x.confirmation.clone()).collect();
    let selected_terminations:Vec<_>=facts.terminations.iter().filter(|x|x.fact_seq<=facts.knowledge_end && x.termination.recorded_ms<=known_ms).map(|x|x.termination.clone()).collect();
    let mut fingerprint_orders:Vec<_>=facts.orders.iter().filter(|x|x.fact_seq<=facts.knowledge_end && x.recorded_ms<=known_ms).collect(); fingerprint_orders.sort_by_key(|x|x.fact_seq);
    let mut fingerprint_confirmations:Vec<_>=facts.confirmations.iter().filter(|x|x.fact_seq<=facts.knowledge_end && x.recorded_ms<=known_ms).collect(); fingerprint_confirmations.sort_by_key(|x|x.fact_seq);
    let mut fingerprint_terminations:Vec<_>=facts.terminations.iter().filter(|x|x.fact_seq<=facts.knowledge_end && x.termination.recorded_ms<=known_ms).collect(); fingerprint_terminations.sort_by_key(|x|x.fact_seq);
    let mut result=Comparison {
        basis:BASIS.into(),algorithm:ALGORITHM.into(),cutoff_ms:source.cutoff_ms,known_ms,knowledge_end:facts.knowledge_end,
        pending_order_ids:vec![], comparison:Reconciliation::Unknown{reason:"pending_evidence_incomplete".into()},
        input_fingerprint:bytes_hash(&serde_json::to_vec(&(ALGORITHM,source,known_ms,facts.knowledge_end,facts.complete,fingerprint_orders,fingerprint_confirmations,fingerprint_terminations)).map_err(|e|e.to_string())?),
    };
    if !facts.complete { return Ok(result); }
    let Some(cutoff)=source.cutoff_ms else { result.comparison=Reconciliation::Unknown{reason:"pending_source_cutoff_missing".into()};return Ok(result); };
    let lifecycle=lifecycle_at_known(&selected_orders,&selected_confirmations,&selected_terminations,cutoff,known_ms).map_err(|e|e.to_string())?;
    let mut amount:DecimalValue="0".parse().unwrap();
    for order in &selected_orders {
        if order.order_date_ms>cutoff || order.kind!=FundOrderKind::Subscribe { continue; }
        if order.reverses.is_some() { result.comparison=Reconciliation::Unknown{reason:"pending_reversal_requires_review".into()};return Ok(result); }
        if lifecycle.get(&order.id)!=Some(&OrderLifecycle::Pending) { continue; }
        result.pending_order_ids.push(order.id.clone());
        let Some(requested)=order.requested_amount else { result.comparison=Reconciliation::Unknown{reason:"pending_requested_amount_missing".into()};return Ok(result); };
        amount=amount.checked_add_exact(requested).map_err(|_|"pending_request_numeric_limit".to_string())?;
    }
    result.pending_order_ids.sort();
    result.comparison=match source.amount {
        Some(stated)=>compare_derived(amount,stated).map_err(|e|e.to_string())?,
        None=>Reconciliation::Unknown{reason:"pending_source_amount_missing".into()},
    };
    Ok(result)
}
