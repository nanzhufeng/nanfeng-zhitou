//! Endpoint-rate accounting split; not security-price or causal attribution.
use crate::decimal::DecimalValue as D;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Value { pub native: D, pub converted: D, pub rate: D }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow { pub id: String, pub native: D, pub converted: D }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub account: String, pub native_currency: String, pub report_currency: String,
    pub opening: Value, pub closing: Value, pub external_flows: Vec<Flow>,
    pub fx_observation_ids: Vec<String>, pub fx_context_ids: Vec<String>,
    pub expected_contribution: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item { pub source: Input, pub native_change_at_closing_rate: D, pub fx_change: D }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_ms: Option<i64>,
    pub version: String, pub frozen_id: String, pub items: Vec<Item>,
    pub native_change_at_closing_rate: Option<D>, pub fx_change: Option<D>, pub issue: Option<String>,
}
pub fn calculate(frozen_id: &str, inputs: Vec<Input>, expected: D) -> Report {
    let mut report = Report { from_ms: None, to_ms: None, version: "frozen-account-endpoint-fx-split-v1".into(), frozen_id: frozen_id.into(),
        items: vec![], native_change_at_closing_rate: None, fx_change: None, issue: None };
    let compute = || -> Result<Vec<Item>, &'static str> {
        let one: D = "1".parse().unwrap();
        let mut accounts = BTreeSet::new(); let mut flows = BTreeSet::new();
        if frozen_id.trim().is_empty() || inputs.is_empty() { return Err("fx_split_source_missing"); }
        let mut items = vec![];
        for input in &inputs {
            if input.account.trim().is_empty() || !accounts.insert(&input.account) { return Err("fx_split_duplicate_account"); }
            if ![&input.native_currency, &input.report_currency].iter().all(|c| c.len()==3 && c.bytes().all(|b| b.is_ascii_uppercase()))
                || !input.opening.rate.is_positive() || !input.closing.rate.is_positive() { return Err("fx_split_source_invalid"); }
            if input.native_currency == input.report_currency {
                if input.opening.rate != one || input.closing.rate != one { return Err("fx_split_native_rate_invalid"); }
            } else if input.fx_observation_ids.is_empty() || input.fx_context_ids.is_empty()
                || input.fx_observation_ids.iter().chain(&input.fx_context_ids).any(|id|id.trim().is_empty()) { return Err("fx_split_proof_missing"); }
            let math = || -> Result<Item, crate::decimal::DecimalOverflow> {
                if input.opening.native.checked_mul_lossless(input.opening.rate)? != input.opening.converted
                    || input.closing.native.checked_mul_lossless(input.closing.rate)? != input.closing.converted {
                    return Err(crate::decimal::DecimalOverflow);
                }
                let native_flows = D::checked_sum_exact(&input.external_flows.iter().map(|f|f.native).collect::<Vec<_>>())?;
                let converted_flows = D::checked_sum_exact(&input.external_flows.iter().map(|f|f.converted).collect::<Vec<_>>())?;
                let native_change = input.closing.native.checked_sub_exact(input.opening.native)?.checked_sub_exact(native_flows)?.checked_mul_lossless(input.closing.rate)?;
                let fx_change = input.opening.native.checked_mul_lossless(input.closing.rate.checked_sub_exact(input.opening.rate)?)?
                    .checked_add_exact(native_flows.checked_mul_lossless(input.closing.rate)?.checked_sub_exact(converted_flows)?)?;
                if native_change.checked_add_exact(fx_change)? != input.expected_contribution { return Err(crate::decimal::DecimalOverflow); }
                Ok(Item { source: input.clone(), native_change_at_closing_rate: native_change, fx_change })
            };
            for flow in &input.external_flows {
                if flow.id.trim().is_empty() || !flows.insert(&flow.id) { return Err("fx_split_duplicate_flow"); }
            }
            items.push(math().map_err(|_| "fx_split_arithmetic_or_reconciliation_failed")?);
        }
        let total = D::checked_sum_exact(&items.iter().map(|i| i.source.expected_contribution).collect::<Vec<_>>()).map_err(|_|"fx_split_decimal_limit")?;
        if total != expected { return Err("fx_split_total_mismatch"); }
        Ok(items)
    };
    match compute() {
        Ok(items) => {
            let totals = D::checked_sum_exact(&items.iter().map(|i|i.native_change_at_closing_rate).collect::<Vec<_>>())
                .and_then(|native| D::checked_sum_exact(&items.iter().map(|i|i.fx_change).collect::<Vec<_>>()).map(|fx|(native,fx)));
            match totals { Ok((native,fx)) => { report.items=items; report.native_change_at_closing_rate=Some(native); report.fx_change=Some(fx); },
                Err(_) => report.issue=Some("fx_split_decimal_limit".into()) }
        },
        Err(issue) => report.issue=Some(issue.into()),
    }
    report
}
