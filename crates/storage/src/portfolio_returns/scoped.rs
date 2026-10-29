//! Identity workflow adapter for the existing portfolio_returns owner.
use crate::{
    credentials::{KeyId, KeyRepository},
    events, financial_summary as summary,
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    decimal::DecimalValue as D,
    events::{AccountContext, Journal},
    portfolio_returns::scoped as core,
    research::bytes_hash,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(err)
}
fn hash<T: Serialize>(v: &T) -> Result<String, String> {
    Ok(bytes_hash(&bytes(v)?))
}
pub const SCHEMA: &str = include_str!("scoped.sql");
#[cfg(test)]
#[path = "scoped_legacy_contract.rs"]
mod legacy_contract;
mod additive;
mod mixed_factors;
mod general_factors;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub summary: summary::Query,
    pub from_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Kind {
    External,
    Within {
        category: IncomeExpense,
        source_ref: String,
        not_transfer_confirmed: bool,
    },
    Settlement,
    Pair {
        other: String,
        zero_fees_confirmed: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fee_tax: Option<FeeTaxInput>,
    },
    Unknown,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncomeExpense {
    Interest,
    Dividend,
    PaymentInLieu,
    Fee,
    Tax,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeeTaxInput {
    pub currency: String,
    pub principal: D,
    pub fee: D,
    pub tax: D,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeeTaxProof {
    pub debit_id: String,
    pub credit_id: String,
    pub fee_tax_legs: nanfeng_core::portfolio_returns::TransferFeeTaxLegs,
    pub fee_tax_reporting_fx: nanfeng_core::fx_reporting::Conversion,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub kind: Kind,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub query: Query,
    pub choices: Vec<Choice>,
    pub points: Vec<core::Point>,
    pub reviewed: bool,
    pub approximate_requested: bool,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flow {
    pub id: String,
    pub owner: String,
    pub account: String,
    pub currency: String,
    pub amount: D,
    pub converted: Option<D>,
    pub at_ms: i64,
    pub order: u32,
    pub order_domain: String,
    pub source: String,
    pub fixed_external: Option<bool>,
    pub proof: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sources {
    pub opening: summary::Report,
    pub closing: summary::Report,
    pub flows: Vec<Flow>,
    pub issues: Vec<String>,
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub income_classifications: BTreeMap<String, IncomeExpense>,
}
fn source_bound_dividend(flow:&Flow,proof:&str)->bool{
 flow.fixed_external==Some(false)&&flow.proof.as_deref()==Some(proof)&&serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&flow.source).ok().is_some_and(|r|r.event.id==flow.id&&crate::broker_dividend_receipts::matches_cash_record(&r,&flow.owner,&flow.account,&flow.currency,flow.amount,flow.at_ms,proof))
}
fn source_bound_paid_dividend_correction(flow:&Flow,proof:&str)->Option<nanfeng_core::contribution_attribution::PaidDividendCorrectionProof>{
 if !source_bound_dividend(flow,proof){return None}
 let record=serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&flow.source).ok()?;
 if record.event.evidence.version!=crate::broker_dividend_corrections::VERSION{return None}
 let receipt=serde_json::from_slice::<crate::broker_dividend_receipts::Receipt>(&record.event.evidence.raw).ok()?;
 let Some(crate::broker_dividend_receipts::CashMode::CorrectionOfPaidReceipt{receipt_token})=receipt.draft.cash_mode else{return None};
 Some(nanfeng_core::contribution_attribution::PaidDividendCorrectionProof{cash_event_id:flow.id.clone(),source_ref:proof.into(),original_paid_receipt:receipt_token,account:flow.account.clone(),currency:flow.currency.clone(),original_net:receipt.draft.gross.checked_sub_exact(receipt.draft.tax).ok()?})
}
fn frozen_paid_dividend_corrections(frozen:&Frozen)->Result<Vec<nanfeng_core::contribution_attribution::FrozenPaidDividendCorrection>,String>{
 use nanfeng_core::contribution_attribution::{self as c,FrozenPaidDividendCorrection};
 let q=&frozen.report.draft.query;let mut selected=Vec::new();
 for choice in &frozen.report.draft.choices {
  let Kind::Within{category:IncomeExpense::Dividend,source_ref,not_transfer_confirmed:true}=&choice.kind else{continue};
  let flow=frozen.report.sources.flows.iter().find(|f|f.id==choice.id).ok_or("frozen_dividend_source_missing")?;
  let Some(verified)=source_bound_paid_dividend_correction(flow,source_ref) else{continue};
  if flow.owner!=frozen.owner||flow.at_ms<=q.from_ms||flow.at_ms>q.summary.at_ms{return Err("frozen_dividend_source_scope_invalid".into())}
  let record: nanfeng_core::events::RecordedEvent=serde_json::from_str(&flow.source).map_err(err)?;
  let receipt:crate::broker_dividend_receipts::Receipt=serde_json::from_slice(&record.event.evidence.raw).map_err(err)?;
  selected.push((flow,verified,record,receipt));
 }
 let mut result=Vec::new();
 for (flow,verified,record,receipt) in &selected {
  let group=selected.iter().filter(|(_,p,_,_)|p.original_paid_receipt==verified.original_paid_receipt).collect::<Vec<_>>();
  let proofs=group.iter().map(|(_,p,_,_)|p.clone()).collect::<Vec<_>>();
  let items=group.iter().map(|(f,p,_,_)|c::DeclaredDividendItem{cash_event_id:f.id.clone(),account:f.account.clone(),at_ms:f.at_ms,source_ref:p.source_ref.clone(),native_currency:f.currency.clone(),native_amount:f.amount,report_currency:verified.currency.clone(),amount:f.amount,fx_observation_ids:vec![],fx_context_ids:vec![]}).collect();
  let validation=c::declared_dividend_cash_with_paid_corrections(&frozen.id,q.from_ms,q.summary.at_ms,&verified.currency,items,None,&proofs);
  let cumulative=validation.total.ok_or("frozen_dividend_correction_proof_invalid")?;
  if validation.issue.is_some(){return Err("frozen_dividend_correction_proof_invalid".into())}
  result.push(FrozenPaidDividendCorrection{version:"frozen-source-bound-paid-dividend-correction-v1".into(),frozen_id:frozen.id.clone(),owner:frozen.owner.clone(),from_ms:q.from_ms,to_ms:q.summary.at_ms,report_currency:q.summary.currency.clone(),cash_event_id:flow.id.clone(),cash_at_ms:flow.at_ms,account:flow.account.clone(),currency:flow.currency.clone(),cash_token:receipt.token.clone(),cash_root:record.root.clone(),source_ref:verified.source_ref.clone(),original_paid_token:verified.original_paid_receipt.clone(),original_net:verified.original_net,negative_total_scope:"selected_frozen_period".into(),cumulative_negative_native_amount:cumulative,paid_receipt:serde_json::to_value(&receipt.association).map_err(err)?,correction_receipt:serde_json::to_value(receipt).map_err(err)?,cash_record:serde_json::to_value(record).map_err(err)?});
 }
 Ok(result)
}
fn source_bound_dividend_leg(flow:&Flow,proof:&str,category:&IncomeExpense)->bool{
 if !source_bound_dividend(flow,proof){return false}
 let Ok(record)=serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&flow.source) else{return false};
 matches!((category,crate::broker_dividend_receipts::income_kind(&record.event.evidence)),
  (IncomeExpense::Dividend,Ok(Some(crate::broker_economic_events::Kind::Dividend)))|
  (IncomeExpense::Tax,Ok(Some(crate::broker_economic_events::Kind::Tax))))
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub draft: Draft,
    pub sources: Sources,
    pub result: core::Result,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fee_tax_proofs: Vec<FeeTaxProof>,
    pub fingerprint: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub id: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub report: Report,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_source_refs: Option<Vec<String>>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frozen {
    pub id: String,
    pub owner: String,
    pub created_ms: i64,
    pub report: Report,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_coverage: Option<nanfeng_core::mixed_fund_factors::Coverage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribution_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_factor_version: Option<String>,
}
const PAIRED_CONTRIBUTION_VERSION: &str = "frozen-money-contribution-v3-paired-boundaries";

// A paired principal is internal at portfolio scope, but crosses each account
// component's boundary. The explicit freeze version preserves legacy reads.
fn component_flow(frozen: &Frozen, flow: &Flow) -> Result<Option<(D, D)>, String> {
    if frozen.contribution_version.as_deref().is_some_and(|v| v != PAIRED_CONTRIBUTION_VERSION) {
        return Err("component_boundary_version_unknown".into());
    }
    let choice = frozen.report.draft.choices.iter().find(|c| c.id == flow.id).ok_or("component_flow_choice_missing")?;
    match &choice.kind {
        Kind::External => Ok(Some((flow.amount, flow.converted.ok_or("component_flow_fx_missing")?))),
        Kind::Settlement if flow.fixed_external == Some(true) => Ok(Some((flow.amount, flow.converted.ok_or("component_flow_fx_missing")?))),
        Kind::Pair { other, fee_tax, .. } if frozen.contribution_version.as_deref() == Some(PAIRED_CONTRIBUTION_VERSION) => {
            let converted = flow.converted.ok_or("component_flow_fx_missing")?;
            if fee_tax.is_none() { return Ok(Some((flow.amount, converted))); }
            let proof = frozen.report.fee_tax_proofs.iter().find(|p|
                (p.debit_id == flow.id && &p.credit_id == other) || (p.credit_id == flow.id && &p.debit_id == other))
                .ok_or("component_transfer_cost_proof_missing")?;
            if proof.debit_id == flow.id {
                let cost = proof.fee_tax_reporting_fx.amount.ok_or("component_flow_fx_missing")?;
                Ok(Some((proof.fee_tax_legs.debit_principal, converted.checked_sub_exact(cost).map_err(err)?)))
            } else { Ok(Some((proof.fee_tax_legs.credit_principal, converted))) }
        }
        _ => Ok(None),
    }
}
fn source(
    db: &EncryptedDatabase,
    owner: &str,
    q: &Query,
    c: &summary::Cursor,
) -> Result<Sources, String> {
    if q.from_ms < 0
        || q.from_ms >= q.summary.at_ms
        || !matches!(q.summary.valuation_policy,summary::ValuationPolicy::FundAssetsV3|summary::ValuationPolicy::FundEntitlementsV4)
        || q.summary.fund_scope.is_none()
    {
        return Err("请选择明确组合范围及有效起止区间".into());
    }
    let mut start = q.summary.clone();
    start.at_ms = q.from_ms;
    let opening = summary::compute(db, owner, &start, c)?;
    let closing = summary::compute(db, owner, &q.summary, c)?;
    let scope = &closing.fund_portfolio.as_ref().ok_or("缺少范围")?.scope;
    let fx = summary::fx_inputs(db, owner, c)?;
    let mut flows = vec![];
    let mut income_classifications = BTreeMap::new();
    let mut issues = vec![];
    let receipts = db
        .read(|cn| {
            Ok(crate::fund_settlements::receipts_prefix(
                cn,
                owner,
                c.funds
                    .as_ref()
                    .ok_or("缺基金前缀")
                    .map_err(|_| rusqlite::Error::InvalidQuery)?
                    .settlements,
            ))
        })
        .map_err(err)??;
    let known_receipts = receipts.iter().filter(|r| r.recorded_ms <= q.summary.known_ms).cloned().collect::<Vec<_>>();
    for row in &closing.rows {
        let ctx = AccountContext {
            owner: owner.into(),
            account: row.account.clone(),
            currency: row.currency.clone(),
        };
        let j = events::read_journal(db, &ctx).map_err(err)?;
        db.read_domain(|cn|crate::broker_economic_events::validate_reviewed_journal(cn,&ctx,&j)).map_err(err)?;
        let seq = *c.cash.get(&row.account).ok_or("缺现金前缀")?;
        let deposits = match crate::term_deposits::view_at(
            db,
            &ctx,
            q.summary.at_ms,
            q.summary.known_ms,
            c.term_deposits,
            c.term_settlements,
            c.term_maturity_revisions,
            c.term_settlement_revisions,
            c.term_funding_revisions,
            c.term_settled_cash_corrections,
            seq,
        ) {
            Ok(deposits) => deposits,
            Err(crate::term_deposits::StoreError::Invalid | crate::term_deposits::StoreError::Domain(_)) => {
                issues.push("term_deposit_cash_or_history_invalid".into());
                vec![]
            }
            Err(error) => return Err(err(error)),
        };
        let records: Vec<_> = j
            .records()
            .iter()
            .filter(|r| r.seq <= seq)
            .cloned()
            .collect();
        let visible = records
            .iter()
            .take_while(|r| r.recorded_ms <= q.summary.known_ms)
            .count();
        if records[visible..]
            .iter()
            .any(|r| r.recorded_ms <= q.summary.known_ms)
        {
            return Err("现金知识时间不是连续前缀".into());
        }
        let known = records[..visible].last().map_or(0, |r| r.seq);
        let j = Journal::from_records(ctx, records).map_err(err)?;
        for r in j.active_at(known).map_err(err)? {
            let fact = r.event.action.fact().ok_or("缺生效现金事实")?;
            if fact.effective_ms <= q.from_ms || fact.effective_ms > q.summary.at_ms {
                continue;
            }
            let mut query = q.summary.clone();
            query.at_ms = fact.effective_ms;
            let conversion = summary::conversion(&fx, owner, &row.currency, fact.amount, &query);
            let matching = known_receipts.iter().filter(|s| s.cash_record.event.id == r.event.id).collect::<Vec<_>>();
            let receipt = matching.first().copied();
            let fixed = receipt.and_then(|s| {
                if s.preview.file.wire.as_ref().is_some_and(|w| w.merge.is_some()) {
                    if !crate::fund_settlements::merged_complete(&known_receipts, s) {
                        issues.push(format!("fund_merged_allocation_incomplete:{}", r.event.id));
                        return None;
                    }
                    let inside = matching.iter().filter(|receipt| scope.groups.iter().any(|g| {
                        g.account == receipt.preview.order.account
                            && g.catalog == receipt.preview.order.catalog
                            && g.fund == receipt.preview.order.fund
                    })).count();
                    if inside > 0 && inside < matching.len() {
                        issues.push(format!("fund_merged_scope_partial:{}", r.event.id));
                        None
                    } else { Some(inside == 0) }
                } else {
                    Some(!scope.groups.iter().any(|g| {
                        g.account == s.preview.order.account
                            && g.catalog == s.preview.order.catalog
                            && g.fund == s.preview.order.fund
                    }))
                }
            });
            let deposit_proof = deposits.iter().find_map(|deposit| {
                if r.root == deposit.terms.funding_cash_root {
                    Some(format!("term-deposit:{}:funding", deposit.terms.id))
                } else if deposit
                    .settlement
                    .as_ref()
                    .is_some_and(|settlement| r.root == settlement.receipt_cash_root)
                {
                    Some(format!("term-deposit:{}:settlement", deposit.terms.id))
                } else {
                    None
                }
            });
            let broker_economic=crate::broker_economic_events::return_interpretation(&r.event.evidence)?;
            if crate::broker_economic_events::payment_in_lieu_income(db,owner,&row.account,&r)?{
                income_classifications.insert(r.event.id.clone(),IncomeExpense::PaymentInLieu);
            }
            flows.push(Flow {
                owner: owner.into(),
                id: r.event.id.clone(),
                account: row.account.clone(),
                currency: row.currency.clone(),
                amount: fact.amount,
                converted: conversion.amount,
                at_ms: fact.effective_ms,
                order: fact.order,
                order_domain: fact.order_domain.clone(),
                source: serde_json::to_string(&r).map_err(err)?,
                fixed_external: fixed.or_else(|| deposit_proof.as_ref().map(|_| false)).or_else(||broker_economic.as_ref().and_then(|(boundary,_)|*boundary)),
                proof: receipt
                    .map(|s| format!("fund-settlement:{}", s.preview.id))
                    .or(deposit_proof)
                    .or(crate::financial_files::activity_cash_return_proof(&r.event.evidence)?)
                    .or(broker_economic.map(|(_,proof)|proof)),
            });
        }
    }
    let mut seen_merged_cash = BTreeSet::new();
    for receipt in &known_receipts {
        let p = &receipt.preview;
        let o = &p.order;
        if receipt.recorded_ms > q.summary.known_ms
            || scope.cash_accounts.contains(&p.context.account)
            || !scope
                .groups
                .iter()
                .any(|g| g.account == o.account && g.catalog == o.catalog && g.fund == o.fund)
        {
            continue;
        }
        let fact = receipt
            .cash_record
            .event
            .action
            .fact()
            .ok_or("结算事实缺失")?;
        if fact.effective_ms <= q.from_ms || fact.effective_ms > q.summary.at_ms {
            continue;
        }
        if p.file.wire.as_ref().is_some_and(|w| w.merge.is_some()) {
            let cash_id = &receipt.cash_record.event.id;
            if !crate::fund_settlements::merged_complete(&known_receipts, receipt) {
                let issue = format!("fund_merged_allocation_incomplete:{cash_id}");
                if !issues.contains(&issue) { issues.push(issue) }
                continue;
            }
            if known_receipts.iter().filter(|r| r.cash_record.event.id == *cash_id).any(|r|
                !scope.groups.iter().any(|g| g.account == r.preview.order.account
                    && g.catalog == r.preview.order.catalog && g.fund == r.preview.order.fund))
            {
                let issue = format!("fund_merged_scope_partial:{cash_id}");
                if !issues.contains(&issue) { issues.push(issue) }
                continue;
            }
            if !seen_merged_cash.insert(cash_id.clone()) { continue }
        }
        let journal = events::read_journal(db, &p.context).map_err(err)?;
        db.read_domain(|cn|crate::broker_economic_events::validate_reviewed_journal(cn,&p.context,&journal)).map_err(err)?;
        let cap = *c.cash.get(&p.context.account).ok_or("缺基金结算现金前缀")?;
        let records: Vec<_> = journal
            .records()
            .iter()
            .filter(|r| r.seq <= cap)
            .cloned()
            .collect();
        let visible = records
            .iter()
            .take_while(|r| r.recorded_ms <= q.summary.known_ms)
            .count();
        if records[visible..]
            .iter()
            .any(|r| r.recorded_ms <= q.summary.known_ms)
        {
            return Err("结算现金知识前缀不连续".into());
        }
        let seq = records[..visible].last().map_or(0, |r| r.seq);
        let journal = Journal::from_records(p.context.clone(), records).map_err(err)?;
        if !journal
            .active_at(seq)
            .map_err(err)?
            .iter()
            .any(|r| r.event.id == receipt.cash_record.event.id)
        {
            issues.push(format!("fund_only_settlement_cash_link_disputed:{}", p.id));
            continue;
        }
        let amount = "0"
            .parse::<D>()
            .unwrap()
            .checked_sub_exact(fact.amount)
            .map_err(err)?;
        let mut query = q.summary.clone();
        query.at_ms = fact.effective_ms;
        let conversion = summary::conversion(&fx, owner, &fact.currency, amount, &query);
        flows.push(Flow {
            owner: owner.into(),
            id: format!("fund-{}", p.id),
            account: o.account.clone(),
            currency: fact.currency.clone(),
            amount,
            converted: conversion.amount,
            at_ms: fact.effective_ms,
            order: fact.order,
            order_domain: fact.order_domain.clone(),
            source: serde_json::to_string(receipt).map_err(err)?,
            fixed_external: Some(true),
            proof: Some(format!("fund-only-settlement:{}", p.id)),
        });
    }
    if opening.total.is_none() {
        issues.push("opening_scope_value_incomplete".into())
    }
    if closing.total.is_none() {
        issues.push("closing_scope_value_incomplete".into())
    }
    flows.sort_by(|a, b| (a.at_ms, a.order, &a.id).cmp(&(b.at_ms, b.order, &b.id)));
    let fingerprint = if income_classifications.is_empty(){hash(&(&opening, &closing, &flows, &issues))?}else{hash(&(&opening, &closing, &flows, &issues,&income_classifications))?};
    Ok(Sources {
        opening,
        closing,
        flows,
        issues,
        fingerprint,
        income_classifications,
    })
}
fn observed(f: &Flow) -> nanfeng_core::portfolio_returns::ObservedFlow {
    use nanfeng_core::{
        cash_projection::{BusinessPoint, CashStep},
        portfolio_returns::{FlowRef, ObservedFlow},
    };
    ObservedFlow {
        reference: FlowRef {
            owner: f.owner.clone(),
            account: f.account.clone(),
            currency: f.currency.clone(),
            event_id: f.id.clone(),
        },
        snapshot_id: "identity-scope".into(),
        step: CashStep {
            event_id: f.id.clone(),
            event_seq: 0,
            at: BusinessPoint {
                effective_ms: f.at_ms,
                order: f.order,
                order_domain: f.order_domain.clone(),
            },
            amount: f.amount,
            balance: "0".parse().unwrap(),
        },
    }
}
fn pair_valid(a: &Flow, b: &Flow) -> bool {
    nanfeng_core::portfolio_returns::validate_same_currency_pair(
        &observed(a),
        &observed(b),
        a.converted,
        b.converted,
    )
    .is_ok()
}
fn fee_tax_proofs(
    db: &EncryptedDatabase,
    owner: &str,
    draft: &Draft,
    sources: &Sources,
) -> (Vec<FeeTaxProof>, Vec<String>) {
    let fx = match summary::fx_inputs(db, owner, &sources.closing.cursor) {
        Ok(value) => value,
        Err(_) => return (vec![], vec!["fee_tax_fx_inputs_unavailable".into()]),
    };
    let mut proofs = vec![];
    let mut issues = vec![];
    let mut used = BTreeSet::new();
    for choice in &draft.choices {
        let Kind::Pair {
            other,
            fee_tax: Some(input),
            ..
        } = &choice.kind
        else {
            continue;
        };
        if !used.insert(choice.id.clone()) {
            continue;
        }
        let Some(declared) = sources.flows.iter().find(|f| f.id == choice.id) else {
            issues.push(format!("fee_tax_pair_unknown:{}", choice.id));
            continue;
        };
        let Some(partner) = sources.flows.iter().find(|f| f.id == *other) else {
            issues.push(format!("fee_tax_pair_unknown:{}", choice.id));
            continue;
        };
        let reverse = draft.choices.iter().find(|c| c.id == partner.id);
        let reciprocal = matches!(reverse.map(|c| &c.kind), Some(Kind::Pair { other: back, fee_tax: Some(other_input), .. }) if back == &declared.id && other_input == input);
        if !reciprocal {
            issues.push(format!("fee_tax_pair_incomplete:{}", choice.id));
            continue;
        }
        used.insert(partner.id.clone());
        let (debit, credit) = if declared.amount.to_string().starts_with('-') {
            (declared, partner)
        } else {
            (partner, declared)
        };
        let legs = match nanfeng_core::portfolio_returns::transfer_fee_tax_legs(
            &input.currency,
            input.principal,
            input.fee,
            input.tax,
        ) {
            Ok(value)
                if value.debit_fee_tax.to_string().starts_with('-')
                    && !input.evidence.trim().is_empty()
                    && input.evidence.len() <= 2048 =>
            {
                value
            }
            _ => {
                issues.push(format!("fee_tax_legs_invalid:{}", debit.id));
                continue;
            }
        };
        if nanfeng_core::portfolio_returns::validate_fee_tax_pair(
            &observed(debit),
            &observed(credit),
            &legs,
        )
        .is_err()
        {
            issues.push(format!("fee_tax_pair_invalid:{}", debit.id));
            continue;
        }
        let mut query = draft.query.summary.clone();
        query.at_ms = debit.at_ms;
        let principal_conversion =
            summary::conversion(&fx, owner, &legs.currency, legs.credit_principal, &query);
        if principal_conversion.amount != credit.converted {
            issues.push(format!("fee_tax_pair_invalid:{}", debit.id));
            continue;
        }
        let conversion =
            summary::conversion(&fx, owner, &legs.currency, legs.debit_fee_tax, &query);
        if conversion.amount.is_none() {
            issues.push(format!("fee_tax_reporting_fx_unavailable:{}", debit.id));
            continue;
        }
        proofs.push(FeeTaxProof {
            debit_id: debit.id.clone(),
            credit_id: credit.id.clone(),
            fee_tax_legs: legs,
            fee_tax_reporting_fx: conversion,
        });
    }
    (proofs, issues)
}
fn calculate(
    draft: &Draft,
    sources: Sources,
    proofs: Vec<FeeTaxProof>,
    fee_tax_issues: Vec<String>,
    xirr_algorithm: Option<&str>,
) -> Result<Report, String> {
    let solver: fn(&core::Input) -> core::Result = match xirr_algorithm {
        None | Some(nanfeng_core::strict_xirr::SINGLE_SIGN_VERSION) => core::calculate,
        Some(nanfeng_core::strict_xirr::ENDPOINT_VERSION) => core::calculate_endpoints_v2,
        Some(nanfeng_core::strict_xirr::VERSION) => core::calculate_legacy_xirr,
        Some(_) => return Err("未知收益冻结XIRR算法".into()),
    };
    if draft.choices.len() > 512 || draft.points.len() > 64 || draft.reason.len() > 2048 {
        return Err("收益审阅输入超限".into());
    }
    let mut issues = sources.issues.clone();
    issues.extend(fee_tax_issues);
    let mut seen = BTreeSet::new();
    for choice in &draft.choices {
        if !seen.insert(&choice.id)
            || !sources.flows.iter().any(|f| f.id == choice.id)
            || choice.reason.trim().is_empty()
            || choice.reason.len() > 2048
        {
            issues.push("flow_choice_invalid_or_duplicate".into())
        }
    }
    let flows=sources.flows.iter().map(|f|{
        let choice=draft.choices.iter().find(|c|c.id==f.id);let mut external=None;
        if let Some(choice)=choice {external=match &choice.kind{Kind::External=>Some(true),Kind::Within{category,source_ref,not_transfer_confirmed}=>{
            let positive=!f.amount.to_string().starts_with('-')&&f.amount!="0".parse::<D>().unwrap();let legacy_allowed=match category{IncomeExpense::Interest|IncomeExpense::Dividend=>positive,IncomeExpense::PaymentInLieu=>false,IncomeExpense::Fee|IncomeExpense::Tax=>f.amount.to_string().starts_with('-')};
            let broker_kind=serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&f.source).ok().and_then(|r|crate::broker_economic_events::income_kind(&r.event.evidence).ok().flatten());
            let receipt_source=serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&f.source).ok().is_some_and(|r|r.event.evidence.source==crate::broker_dividend_receipts::SOURCE);
            let broker_matches=matches!((category,broker_kind),(IncomeExpense::Fee,Some(crate::broker_economic_events::Kind::Fee))|(IncomeExpense::Tax,Some(crate::broker_economic_events::Kind::Tax))|(IncomeExpense::Interest,Some(crate::broker_economic_events::Kind::Interest))|(IncomeExpense::Dividend,Some(crate::broker_economic_events::Kind::Dividend))|(IncomeExpense::PaymentInLieu,Some(crate::broker_economic_events::Kind::PaymentInLieu)))&&f.fixed_external==Some(false)&&f.proof.as_deref()==Some(source_ref.as_str())&&(!receipt_source||source_bound_dividend(f,source_ref));
            if (f.fixed_external.is_none()&&legacy_allowed||broker_matches)&&*not_transfer_confirmed&&!source_ref.trim().is_empty()&&source_ref.len()<=2048{Some(false)}else{issues.push(format!("income_expense_source_unconfirmed:{}",f.id));None}
        },Kind::Settlement=>f.fixed_external,Kind::Unknown=>None,Kind::Pair{other,zero_fees_confirmed,fee_tax}=>{
            let partner=sources.flows.iter().find(|p|&p.id==other);
            let reverse=draft.choices.iter().find(|c|&c.id==other);
            let valid=if fee_tax.is_some(){proofs.iter().any(|p| (p.debit_id==f.id&&p.credit_id==*other)||(p.credit_id==f.id&&p.debit_id==*other))}else{partner.is_some_and(|p|p.fixed_external.is_none()&&f.fixed_external.is_none()&&pair_valid(f,p))&&*zero_fees_confirmed&&matches!(reverse.map(|c|&c.kind),Some(Kind::Pair{other,zero_fees_confirmed:true,fee_tax:None}) if other==&f.id)};
            if valid{Some(false)}else{issues.push(format!("transfer_pair_incomplete:{}",f.id));None}
        }};}
        if f.fixed_external.is_some()&&external!=f.fixed_external{issues.push(format!("settlement_scope_boundary_mismatch:{}",f.id));external=None}
        core::Flow{id:f.id.clone(),at_ms:f.at_ms,amount:f.converted,external}
    }).collect();
    let input = core::Input {
        from_ms: draft.query.from_ms,
        to_ms: draft.query.summary.at_ms,
        opening: sources.opening.total,
        closing: sources.closing.total,
        flows,
        points: draft.points.clone(),
        reviewed: draft.reviewed && !draft.reason.trim().is_empty(),
        approximate_requested: draft.approximate_requested,
        issues,
        fee_tax_proofs: proofs
            .iter()
            .map(|p| core::FeeTaxProof {
                debit_id: p.debit_id.clone(),
                credit_id: p.credit_id.clone(),
                fee_tax_legs: p.fee_tax_legs.clone(),
                fee_tax_reporting_fx: p.fee_tax_reporting_fx.clone(),
            })
            .collect(),
    };
    let result = solver(&input);
    let fingerprint = hash(&(draft, &sources, &result))?;
    Ok(Report {
        draft: draft.clone(),
        sources,
        result,
        fee_tax_proofs: proofs,
        fingerprint,
    })
}
fn account_value(row: &summary::Row) -> Option<D> {
    let mut values = [
        row.converted_cash.as_ref().and_then(|value| value.amount),
        row.converted_holdings
            .as_ref()
            .and_then(|value| value.amount),
    ]
    .into_iter()
    .collect::<Option<Vec<_>>>()?;
    if let Some(deposit) = &row.converted_term_deposit_principal {
        values.push(deposit.amount?);
    }
    D::checked_sum_exact(&values).ok()
}
#[cfg(test)]
fn contribution(frozen: &Frozen) -> nanfeng_core::contribution_attribution::ContributionReport {
    contribution_with_fund_legs(frozen, Err("fund_contribution_flow_allocation_unproven".into()))
}

struct FundContributionLeg {
    flow_id: String,
    component_id: String,
    at_ms: i64,
    amount: D,
}

// Read only the receipt/FX prefixes captured by the immutable freeze. The
// settlement owner validates archived sources; the contribution adapter owns
// only the allocation across the explicitly frozen component boundaries.
fn fund_contribution_legs(db: &EncryptedDatabase, frozen: &Frozen) -> Result<Vec<FundContributionLeg>, String> {
    let report = &frozen.report;
    let query = &report.draft.query;
    let cursor = &report.sources.closing.cursor;
    let scope = &report.sources.closing.fund_portfolio.as_ref().ok_or("missing scope")?.scope;
    let cap = cursor.funds.as_ref().ok_or("missing fund prefix")?.settlements;
    let receipts = db.read(|cn| Ok(crate::fund_settlements::receipts_prefix(cn, &frozen.owner, cap)))
        .map_err(err)??.into_iter().filter(|r| r.recorded_ms <= query.summary.known_ms).collect::<Vec<_>>();
    let fx = summary::fx_inputs(db, &frozen.owner, cursor)?;
    allocate_fund_contribution_legs(frozen, &receipts, |currency, amount, at_ms| {
        let mut at = query.summary.clone(); at.at_ms = at_ms;
        summary::conversion(&fx, &frozen.owner, currency, amount, &at).amount
    }, scope)
}

fn allocate_fund_contribution_legs(
    frozen: &Frozen, receipts: &[crate::fund_settlements::Receipt],
    convert: impl Fn(&str, D, i64) -> Option<D>, scope: &crate::fund_portfolio::Scope,
) -> Result<Vec<FundContributionLeg>, String> {
    let invalid = || "fund_contribution_flow_allocation_unproven".to_owned();
    let mut legs = Vec::new();
    let zero = "0".parse::<D>().unwrap();
    for flow in &frozen.report.sources.flows {
        let Some(proof) = flow.proof.as_deref().filter(|p| p.starts_with("fund-settlement:") || p.starts_with("fund-only-settlement:")) else {
            if flow.id.starts_with("fund-") { return Err(invalid()); }
            continue;
        };
        let fund_only = proof.starts_with("fund-only-settlement:");
        let receipt_id = proof.split_once(':').ok_or_else(invalid)?.1;
        let receipt = receipts.iter().find(|r| r.preview.id == receipt_id).ok_or_else(invalid)?;
        let matching = receipts.iter().filter(|r| r.cash_record.event.id == receipt.cash_record.event.id).collect::<Vec<_>>();
        if receipt.preview.file.wire.as_ref().is_some_and(|w| w.merge.is_some()) {
            if !crate::fund_settlements::merged_complete(receipts, receipt) { return Err(invalid()); }
        } else if matching.len() != 1 { return Err(invalid()); }
        let fact = receipt.cash_record.event.action.fact().ok_or_else(invalid)?;
        let expected_native = if fund_only { zero.checked_sub_exact(fact.amount).map_err(err)? } else { fact.amount };
        let expected_source = if fund_only { serde_json::to_string(receipt) } else { serde_json::to_string(&receipt.cash_record) }.map_err(err)?;
        if flow.owner != frozen.owner || flow.source != expected_source || flow.currency != fact.currency
            || flow.at_ms != fact.effective_ms || flow.order != fact.order || flow.order_domain != fact.order_domain
            || flow.amount != expected_native || flow.converted != convert(&flow.currency, flow.amount, flow.at_ms)
            || flow.converted.is_none() { return Err(invalid()); }
        let mut inside = 0;
        let mut allocated = Vec::new();
        for r in matching {
            let p = &r.preview;
            let o = &p.order;
            if p.owner != frozen.owner || o.owner != frozen.owner || p.context.owner != frozen.owner
                || p.context != receipt.preview.context || p.amounts.settlement_ms != flow.at_ms { return Err(invalid()); }
            let groups = scope.groups.iter().filter(|g| g.account == o.account && g.catalog == o.catalog && g.fund == o.fund).collect::<Vec<_>>();
            if groups.len() > 1 { return Err(invalid()); }
            let native = if fact.amount.to_string().starts_with('-') {
                zero.checked_sub_exact(p.amounts.actual_amount).map_err(err)?
            } else { p.amounts.actual_amount };
            let cash_amount = convert(&flow.currency, native, flow.at_ms).ok_or_else(invalid)?;
            allocated.push(cash_amount);
            if let Some(group) = groups.first() {
                inside += 1;
                legs.push(FundContributionLeg { flow_id: format!("{}:receipt:{}:fund:{}", flow.id, p.id, group.id),
                    component_id: format!("fund:{}", group.id), at_ms: flow.at_ms,
                    amount: zero.checked_sub_exact(cash_amount).map_err(err)? });
            }
        }
        let sum = D::checked_sum_exact(&allocated).map_err(err)?;
        let cash_total = if fund_only { zero.checked_sub_exact(flow.converted.unwrap()).map_err(err)? } else { flow.converted.unwrap() };
        if sum != cash_total || (inside > 0 && inside != allocated.len()) { return Err(invalid()); }
        let cash_selected = scope.cash_accounts.contains(&receipt.preview.context.account);
        if fund_only {
            if cash_selected || inside != allocated.len() || flow.fixed_external != Some(true)
                || flow.account != receipt.preview.order.account { return Err(invalid()); }
        } else {
            if !cash_selected || flow.account != receipt.preview.context.account
                || flow.fixed_external != Some(inside == 0) { return Err(invalid()); }
            legs.push(FundContributionLeg { flow_id: format!("{}:cash:{}", flow.id, flow.account),
                component_id: format!("account:{}", flow.account), at_ms: flow.at_ms, amount: cash_total });
        }
    }
    Ok(legs)
}

fn contribution_with_fund_legs(frozen: &Frozen, fund_legs: Result<Vec<FundContributionLeg>, String>) -> nanfeng_core::contribution_attribution::ContributionReport {
    use nanfeng_core::contribution_attribution::{
        self, ContributionComponent, ContributionRequest, FrozenExternalFlow, FrozenValue,
    };
    let report = &frozen.report;
    let currency = report.draft.query.summary.currency.clone();
    let from_ms = report.draft.query.from_ms;
    let to_ms = report.draft.query.summary.at_ms;
    let mut accounts = BTreeSet::new();
    let opening = report
        .sources
        .opening
        .rows
        .iter()
        .map(|row| (row.account.as_str(), row))
        .collect::<BTreeMap<_, _>>();
    let closing = report
        .sources
        .closing
        .rows
        .iter()
        .map(|row| (row.account.as_str(), row))
        .collect::<BTreeMap<_, _>>();
    accounts.extend(opening.keys().copied());
    accounts.extend(closing.keys().copied());
    let mut boundary_issue = frozen.contribution_version.as_deref().is_some_and(|v| v != PAIRED_CONTRIBUTION_VERSION);
    let mut flows = BTreeMap::<&str, Vec<FrozenExternalFlow>>::new();
    for flow in &report.sources.flows {
        if flow.proof.as_deref().is_some_and(|p| p.starts_with("fund-settlement:") || p.starts_with("fund-only-settlement:")) || flow.id.starts_with("fund-") { continue; }
        let amount = match component_flow(frozen, flow) {
            Ok(Some((_, amount))) => amount,
            Ok(None) => continue,
            Err(_) => { boundary_issue = true; continue; }
        };
                flows
                    .entry(flow.account.as_str())
                    .or_default()
                    .push(FrozenExternalFlow {
                        flow_id: flow.id.clone(),
                        at_ms: flow.at_ms,
                        report_currency: currency.clone(),
                        amount,
                    });
    }
    let mut components: Vec<ContributionComponent> = accounts
        .into_iter()
        .map(|account| ContributionComponent {
            component_id: format!("account:{account}"),
            opening: opening
                .get(account)
                .and_then(|row| account_value(row))
                .map(|amount| FrozenValue {
                    snapshot_id: format!("{}:opening:{account}", frozen.id),
                    at_ms: from_ms,
                    report_currency: currency.clone(),
                    amount,
                }),
            closing: closing
                .get(account)
                .and_then(|row| account_value(row))
                .map(|amount| FrozenValue {
                    snapshot_id: format!("{}:closing:{account}", frozen.id),
                    at_ms: to_ms,
                    report_currency: currency.clone(),
                    amount,
                }),
            external_flows: flows.remove(account).unwrap_or_default(),
        })
        .collect();
    // Fund groups are independent assets, not ledger accounts. Use only the
    // exact endpoint rows already preserved in this freeze, never today's NAV.
    fn fund_rows(source: &summary::Report) -> BTreeMap<&str, &crate::fund_portfolio::Row> {
        source.fund_portfolio.as_ref().map(|funds| funds.rows.iter()
            .map(|row| (row.group.id.as_str(), row)).collect::<BTreeMap<_, _>>())
            .unwrap_or_default()
    }
    let opening_funds = fund_rows(&report.sources.opening);
    let closing_funds = fund_rows(&report.sources.closing);
    let mut groups: BTreeSet<_> = opening_funds.keys().chain(closing_funds.keys()).copied().collect();
    for source in [&report.sources.opening, &report.sources.closing] {
        if let Some(funds) = &source.fund_portfolio {
            groups.extend(funds.scope.groups.iter().map(|g| g.id.as_str()));
        }
    }
    for group in groups {
        let endpoint = |rows: &BTreeMap<&str, &crate::fund_portfolio::Row>, side: &str, at_ms| {
            rows.get(group).and_then(|row| {
                if !row.issues.is_empty() { return None; }
                row.converted.as_ref()?.amount.map(|amount| FrozenValue {
                    snapshot_id: format!("{}:{side}:fund:{group}", frozen.id),
                    at_ms, report_currency: currency.clone(), amount,
                })
            })
        };
        components.push(ContributionComponent {
            component_id: format!("fund:{group}"),
            opening: endpoint(&opening_funds, "opening", from_ms),
            closing: endpoint(&closing_funds, "closing", to_ms),
            external_flows: vec![],
        });
    }
    let has_fund_settlement = report.sources.flows.iter().any(|f| f.id.starts_with("fund-")
        || f.proof.as_deref().is_some_and(|p| p.starts_with("fund-settlement:") || p.starts_with("fund-only-settlement:")));
    let mut allocation_issue = false;
    if has_fund_settlement {
        match fund_legs {
            Ok(legs) => for leg in legs {
                if let Some(component) = components.iter_mut().find(|c| c.component_id == leg.component_id) {
                    component.external_flows.push(FrozenExternalFlow { flow_id: leg.flow_id, at_ms: leg.at_ms,
                        report_currency: currency.clone(), amount: leg.amount });
                } else { allocation_issue = true; }
            },
            Err(_) => allocation_issue = true,
        }
    }
    let request = ContributionRequest {
        owner: frozen.owner.clone(),
        report_currency: currency,
        from_ms,
        to_ms,
        components,
    };
    if report.result.money_pnl.is_none() {
        return contribution_attribution::unavailable(&request, "frozen_return_not_certified");
    }
    if allocation_issue {
        return contribution_attribution::unavailable(&request, "fund_contribution_flow_allocation_unproven");
    }
    if boundary_issue {
        return contribution_attribution::unavailable(&request, "component_boundary_source_invalid");
    }
    let mut result = contribution_attribution::calculate(&request);
    if frozen.contribution_version.as_deref() == Some(PAIRED_CONTRIBUTION_VERSION) {
        result.version = PAIRED_CONTRIBUTION_VERSION.into();
    }
    if result.total_money_contribution.is_some()
        && result.total_money_contribution != report.result.money_pnl {
        return contribution_attribution::unavailable(&request, "frozen_contribution_total_mismatch");
    }
    result.account_fx_split = Some(account_fx_split(frozen, &result));
    result.security_pnl = Some(security_pnl(frozen));
    result.security_reporting = Some(nanfeng_core::security_pnl::reporting(
        result.security_pnl.as_ref().expect("native report just computed"),
        &request.report_currency,
        result.account_fx_split.as_ref().expect("frozen FX report just computed"),
    ));
    result
}
fn security_pnl(frozen: &Frozen) -> nanfeng_core::security_pnl::Report {
    use nanfeng_core::security_pnl::{self as pnl, Endpoint, Item};
    let report = &frozen.report;
    let from_ms = report.draft.query.from_ms;
    let to_ms = report.draft.query.summary.at_ms;
    fn collect(source: &summary::Report) -> BTreeMap<(String,String,String), (&summary::Row,&crate::action_application::FinancialPosition)> {
        let mut result = BTreeMap::new();
        for row in &source.rows {
            for position in row.security_positions.iter().flatten() {
                result.insert((row.account.clone(), position.request.scope.catalog.clone(), position.request.scope.instrument.clone()), (row, position));
            }
        }
        result
    }
    let opening = collect(&report.sources.opening);
    let closing = collect(&report.sources.closing);
    let endpoint = |row: &summary::Row, source: &crate::action_application::FinancialPosition| {
        source.position.as_ref().map(|p| {
            let market = row.markets.iter().find(|m| m.query.catalog == p.catalog && m.instrument.id == p.instrument && m.query.currency == p.currency);
            Endpoint { position: p.clone(), price: market.and_then(|m| m.value),
                market_ids: market.map(|m| m.selected_ids.clone()).unwrap_or_default(),
                market_fingerprint: market.map(|m| m.input_fingerprint.clone()),
                post_action_quote_id: row.security_quote_proofs.as_ref().and_then(|proofs| proofs.get(&format!("{}:{}",p.catalog,p.instrument))).cloned() }
        })
    };
    let keys = opening.keys().chain(closing.keys()).cloned().collect::<BTreeSet<_>>();
    let mut items = Vec::new();
    for (account,catalog,instrument) in keys {
        let key = (account.clone(),catalog.clone(),instrument.clone());
        let o = opening.get(&key); let c = closing.get(&key);
        let currency = c.or(o).map(|(_,p)| p.request.scope.context.currency.clone()).unwrap_or_default();
        let issue = o.and_then(|(_,p)| p.issue.clone()).or_else(|| c.and_then(|(_,p)| p.issue.clone()));
        items.push(pnl::calculate(&frozen.owner, from_ms, to_ms, Item {
            account,catalog,instrument,currency, opening: o.and_then(|(r,p)| endpoint(r,p)), closing:c.and_then(|(r,p)| endpoint(r,p)),
            realized_change:None,unrealized_change:None,security_pnl:None,issue,
        }));
    }
    let legacy = report.sources.opening.cursor.corporate_actions.is_none() || report.sources.closing.cursor.corporate_actions.is_none();
    pnl::Report { version:"frozen-native-security-pnl-v1".into(),frozen_id:frozen.id.clone(),from_ms,to_ms,items,
        issue:legacy.then(|| "security_frozen_prefix_missing".into()) }
}
fn account_fx_split(frozen: &Frozen, contribution: &nanfeng_core::contribution_attribution::ContributionReport) -> nanfeng_core::account_fx_split::Report {
    account_fx_split_components(frozen, contribution, false)
}
fn account_fx_split_components(frozen: &Frozen, contribution: &nanfeng_core::contribution_attribution::ContributionReport, accounts_only: bool) -> nanfeng_core::account_fx_split::Report {
    use nanfeng_core::{account_fx_split::{self as split, Flow as SplitFlow, Input, Value}, fx_reporting::ConversionStatus};
    let sources = &frozen.report.sources;
    let query = &frozen.report.draft.query;
    let read = || -> Result<Vec<Input>, &'static str> {
        let total = contribution.total_money_contribution.ok_or("fx_split_return_unavailable")?;
        if Some(total) != frozen.report.result.money_pnl { return Err("fx_split_return_mismatch"); }
        let mut inputs = vec![];
        for component in &contribution.components {
            if accounts_only && component.component_id.starts_with("fund:") { continue; }
            let account = component.component_id.strip_prefix("account:").ok_or("fx_split_account_missing")?;
            let mut observations = BTreeSet::new(); let mut contexts = BTreeSet::new();
            let mut native_currency = None;
            let mut value = |rows: &[summary::Row], at_ms: i64| -> Result<Value, &'static str> {
                let matching = rows.iter().filter(|r|r.account==account).collect::<Vec<_>>();
                if matching.len()!=1 { return Err("fx_split_account_missing"); }
                let row=matching[0];
                if native_currency.as_ref().is_some_and(|c|c!=&row.currency) { return Err("fx_split_currency_mismatch"); }
                native_currency=Some(row.currency.clone());
                let mut values=vec![(row.cash,row.converted_cash.as_ref()),(row.holdings,row.converted_holdings.as_ref())];
                if row.term_deposit_principal.is_some() || row.converted_term_deposit_principal.is_some() {
                    values.push((row.term_deposit_principal,row.converted_term_deposit_principal.as_ref()));
                }
                let mut natives=vec![];let mut converted=vec![];let mut rate=None;
                for (amount,c) in values {
                    let c=c.ok_or("fx_split_conversion_missing")?;
                    if amount!=Some(c.native_amount) || c.request.amount!=c.native_amount || c.request.owner!=frozen.owner
                        || c.request.base!=row.currency || c.request.quote!=query.summary.currency || c.request.at_ms!=at_ms
                        || c.issue.is_some() || matches!(c.status,ConversionStatus::NotAvailable) {
                        return Err("fx_split_conversion_invalid");
                    }
                    if row.currency!=query.summary.currency && (c.observation_ids.is_empty() || c.context_ids.is_empty()) { return Err("fx_split_proof_missing"); }
                    let r=if row.currency==query.summary.currency && matches!(c.status,ConversionStatus::NativeCurrency) {
                        "1".parse().unwrap()
                    } else {c.rate.ok_or("fx_split_rate_missing")?};
                    if rate.is_some_and(|old|old!=r) { return Err("fx_split_rate_mismatch"); }
                    rate=Some(r);natives.push(c.native_amount);converted.push(c.amount.ok_or("fx_split_conversion_missing")?);
                    observations.extend(c.observation_ids.iter().cloned());contexts.extend(c.context_ids.iter().cloned());
                }
                Ok(Value{native:D::checked_sum_exact(&natives).map_err(|_|"fx_split_decimal_limit")?,
                    converted:D::checked_sum_exact(&converted).map_err(|_|"fx_split_decimal_limit")?,rate:rate.ok_or("fx_split_rate_missing")?})
            };
            let opening=value(&sources.opening.rows,query.from_ms)?;
            let closing=value(&sources.closing.rows,query.summary.at_ms)?;
            let currency=native_currency.ok_or("fx_split_currency_missing")?;
            let expected=component.money_contribution.ok_or("fx_split_return_unavailable")?;
            let mut flows=vec![];
            for flow in sources.flows.iter().filter(|f|f.account==account) {
                let allocated=accounts_only && general_factors::capital_version(frozen.general_factor_version.as_deref())
                    && flow.proof.as_ref().is_some_and(|p|p.starts_with("fund-settlement:"));
                let boundary=if allocated{Some((flow.amount,flow.converted.ok_or("fx_split_component_flow_invalid")?))}
                    else{component_flow(frozen, flow).map_err(|_|"fx_split_component_flow_invalid")?};
                let Some((native, converted)) = boundary else {continue;};
                if flow.owner!=frozen.owner || flow.currency!=currency || flow.at_ms<=query.from_ms || flow.at_ms>query.summary.at_ms { return Err("fx_split_flow_invalid"); }
                flows.push(SplitFlow{id:flow.id.clone(),native,converted});
            }
            inputs.push(Input{account:account.into(),native_currency:currency,report_currency:query.summary.currency.clone(),opening,closing,
                external_flows:flows,fx_observation_ids:observations.into_iter().collect(),fx_context_ids:contexts.into_iter().collect(),expected_contribution:expected});
        }
        Ok(inputs)
    };
    let expected=if accounts_only {
        D::checked_sum_exact(&contribution.components.iter().filter(|c|c.component_id.starts_with("account:"))
            .map(|c|c.money_contribution).collect::<Option<Vec<_>>>().unwrap_or_default()).unwrap_or_else(|_|"0".parse().unwrap())
    } else { contribution.total_money_contribution.unwrap_or_else(||"0".parse().unwrap()) };
    let mut result = match read() {
        Ok(inputs)=>split::calculate(&frozen.id,inputs,expected),
        Err(issue)=>{let mut r=split::calculate(&frozen.id,vec![],expected);r.issue=Some(issue.into());r}
    };
    result.from_ms=Some(frozen.report.draft.query.from_ms);
    result.to_ms=Some(frozen.report.draft.query.summary.at_ms);
    result
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let exists:bool=db.read(|cn|cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_portfolio_return_reports')",[],|r|r.get(0))).map_err(err)?;
    if !exists {
        return Ok(vec![]);
    }
    let rows: Vec<(String, String, Vec<u8>, String)> = db
        .read(|cn| {
            cn.prepare(
                "SELECT id,owner,body,sha256 FROM identity_portfolio_return_reports ORDER BY rowid",
            )?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect()
        })
        .map_err(err)?;
    for (id, binding, b, h) in &rows {
        let f: Frozen = serde_json::from_slice(b).map_err(err)?;
        if let Some(c)=&f.period_coverage { mixed_factors::validate_coverage(db,&f.owner, &f.report, c, f.created_ms)?; }
        if &f.id != id
            || binding != owner
            || f.owner != owner
            || bytes_hash(b) != *h
            || bytes(&f)? != *b
            || f.created_ms < f.report.draft.query.summary.known_ms
        {
            return Err("收益冻结绑定损坏".into());
        }
        let s = source(
            db,
            owner,
            &f.report.draft.query,
            &f.report.sources.closing.cursor,
        )?;
        let (proofs, issues) = fee_tax_proofs(db, owner, &f.report.draft, &s);
        if bytes(&calculate(&f.report.draft, s, proofs, issues, Some(&f.report.result.xirr.algorithm))?)? != bytes(&f.report)? {
            return Err("收益冻结来源重放不一致".into());
        }
    }
    if rows.is_empty() {
        Ok(vec![])
    } else {
        bytes(&rows)
    }
}
impl<K: KeyRepository> Ledger<K> {
    pub fn portfolio_return_sources(&mut self, q: &Query) -> Result<Sources, String> {
        let c = summary::capture_query(self.vault.database(), &self.owner, &q.summary)?;
        source(self.vault.database(), &self.owner, q, &c)
    }
    pub fn prepare_portfolio_return(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        if now < draft.query.summary.known_ms || now < 1 {
            return Err("收益预览时间无效".into());
        }
        let sources = self.portfolio_return_sources(&draft.query)?;
        let (proofs, issues) = fee_tax_proofs(self.vault.database(), &self.owner, &draft, &sources);
        let report = calculate(&draft, sources, proofs, issues, None)?;
        let period_source_refs=if draft.query.summary.valuation_policy==summary::ValuationPolicy::FundEntitlementsV4 {
            Some(mixed_factors::independent_refs(self.vault.database(),&self.owner,&report)?)
        }else{None};
        Ok(Preview {
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            report,
            period_source_refs,
        })
    }
    pub fn finish_portfolio_return(
        &mut self,
        p: &Preview,
        confirmed: bool,
        now: i64,
    ) -> Result<Option<Frozen>, String> {
        self.finish_portfolio_return_with_period_coverage(p, confirmed, None, now)
    }
    pub fn finish_portfolio_return_with_period_coverage(
        &mut self, p: &Preview, confirmed: bool,
        coverage: Option<nanfeng_core::mixed_fund_factors::Coverage>, now: i64,
    ) -> Result<Option<Frozen>, String> {
        self.financial_writable()?;
        if p.owner != self.owner || now < p.prepared_ms || now - p.prepared_ms > 300000 {
            return Err("收益预览已失效".into());
        }
        if !confirmed {
            return Ok(None);
        }
        let sources = self.portfolio_return_sources(&p.report.draft.query)?;
        let (proofs, issues) = fee_tax_proofs(
            self.vault.database(),
            &self.owner,
            &p.report.draft,
            &sources,
        );
        let report = calculate(&p.report.draft, sources, proofs, issues, Some(&p.report.result.xirr.algorithm))?;
        if report.fingerprint != p.report.fingerprint
            || !report.draft.reviewed
            || report.draft.reason.trim().is_empty()
        {
            return Err("收益输入变化或尚未审阅".into());
        }
        let general_factor_version = if coverage.is_some() && general_factors::has_account_assets(&report) {
            Some(general_factors::version_for(self.vault.database(),&self.owner,&report)?.into())
        } else { None };
        let saved = Frozen {
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            created_ms: now,
            report,
            period_coverage: coverage,
            contribution_version: if p.report.draft.choices.iter().any(|c| matches!(c.kind, Kind::Pair { .. })) {
                Some(PAIRED_CONTRIBUTION_VERSION.into())
            } else { None },
            general_factor_version,
        };
        if let Some(c)=&saved.period_coverage { mixed_factors::validate_coverage(self.vault.database(),&saved.owner, &saved.report, c, now)?; }
        let b = bytes(&saved)?;
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO identity_portfolio_return_reports VALUES(?1,?2,?3,?4)",
                    params![saved.id, saved.owner, b, bytes_hash(&b)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(Some(saved))
    }
    pub fn portfolio_return_by_id(&mut self, id: &str) -> Result<Frozen, String> {
        load_frozen(self.vault.database(), &self.owner, id)
    }
    pub fn portfolio_return_contribution(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::ContributionReport, String> {
        let frozen=load_frozen(self.vault.database(), &self.owner, id)?;
        let legs = fund_contribution_legs(self.vault.database(), &frozen);
        let mut result=contribution_with_fund_legs(&frozen, legs);
        result.security_attribution=additive::calculate(self.vault.database(), &frozen, &result);
        result.mixed_fund_factors=Some(mixed_factors::calculate(self.vault.database(), &frozen));
        result.general_mixed_factors=general_factors::calculate(self.vault.database(), &frozen, &result);
        Ok(result)
    }
    pub fn portfolio_return_declared_dividend_cash(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::DeclaredDividendReport, String> {
        self.portfolio_return_declared_cash_income(id, true)
    }
    pub fn portfolio_return_declared_interest_cash(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::DeclaredDividendReport, String> {
        self.portfolio_return_declared_cash_income(id, false)
    }
    fn portfolio_return_declared_cash_income(
        &mut self,
        id: &str,
        dividend: bool,
    ) -> Result<nanfeng_core::contribution_attribution::DeclaredDividendReport, String> {
        use nanfeng_core::contribution_attribution::{self, DeclaredDividendItem};
        let calculate = if dividend { contribution_attribution::declared_dividend_cash }
            else { contribution_attribution::declared_interest_cash };
        let issue_name = |dividend_issue, interest_issue| if dividend { dividend_issue } else { interest_issue };
        // load_frozen replays the exact cash and FX prefixes and every saved
        // choice. Later edits to the live ledger cannot rewrite this report.
        let frozen = load_frozen(self.vault.database(), &self.owner, id)?;
        let report = &frozen.report;
        let query = &report.draft.query;
        let fx = match summary::fx_inputs(self.vault.database(), &self.owner, &report.sources.closing.cursor) {
            Ok(value) => value,
            Err(_) => return Ok(calculate(
                &frozen.id, query.from_ms, query.summary.at_ms, &query.summary.currency,
                Vec::new(), Some(issue_name("declared_dividend_fx_inputs_unavailable", "declared_interest_fx_inputs_unavailable")),
            )),
        };
        let mut items = Vec::new();
        let mut paid_corrections=Vec::new();
        let mut issue = None;
        for choice in &report.draft.choices {
            let Kind::Within { category, source_ref, not_transfer_confirmed } = &choice.kind else { continue; };
            if !matches!((dividend, category), (true, IncomeExpense::Dividend) | (false, IncomeExpense::Interest)) { continue; }
            let Some(flow) = report.sources.flows.iter().find(|flow| flow.id == choice.id) else {
                issue = Some(issue_name("declared_dividend_proof_invalid", "declared_interest_proof_invalid")); break;
            };
            let exact_broker_dividend=dividend&&source_bound_dividend(flow,source_ref);
            let paid_correction=if dividend{source_bound_paid_dividend_correction(flow,source_ref)}else{None};
            let exact_paid_correction=paid_correction.is_some();
            if !not_transfer_confirmed || source_ref.trim().is_empty() || flow.fixed_external.is_some()&&!exact_broker_dividend
                || flow.owner != self.owner || !flow.amount.is_positive()&&!exact_paid_correction {
                issue = Some(issue_name("declared_dividend_proof_invalid", "declared_interest_proof_invalid")); break;
            }
            let mut at_query = query.summary.clone();
            at_query.at_ms = flow.at_ms;
            let conversion = summary::conversion(&fx, &self.owner, &flow.currency, flow.amount, &at_query);
            let Some(amount) = conversion.amount else {
                issue = Some(issue_name("declared_dividend_fx_missing", "declared_interest_fx_missing")); break;
            };
            if flow.converted != Some(amount) {
                issue = Some(issue_name("declared_dividend_fx_mismatch", "declared_interest_fx_mismatch")); break;
            }
            if let Some(proof)=paid_correction{paid_corrections.push(proof)}
            items.push(DeclaredDividendItem {
                cash_event_id: flow.id.clone(), account: flow.account.clone(), at_ms: flow.at_ms,
                source_ref: source_ref.clone(), native_currency: flow.currency.clone(),
                native_amount: flow.amount, report_currency: query.summary.currency.clone(), amount,
                fx_observation_ids: conversion.observation_ids,
                fx_context_ids: conversion.context_ids,
            });
        }
        if dividend&&!paid_corrections.is_empty(){
            let mut result=contribution_attribution::declared_dividend_cash_with_paid_corrections(&frozen.id,query.from_ms,query.summary.at_ms,&query.summary.currency,items,issue,&paid_corrections);
            if result.issue.is_none(){result.paid_dividend_corrections=frozen_paid_dividend_corrections(&frozen)?;}
            return Ok(result)
        }
        Ok(calculate(
            &frozen.id, query.from_ms, query.summary.at_ms, &query.summary.currency, items, issue,
        ))
    }
    pub fn portfolio_return_declared_fee_tax_cash(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::DeclaredExpenseReport, String> {
        use nanfeng_core::contribution_attribution::{
            self, DeclaredExpenseItem, DeclaredExpenseKind,
        };
        // Only the exact owner-bound frozen cash/FX cursor is replayed. No
        // later ledger edit can change this read model or the saved return.
        let frozen = load_frozen(self.vault.database(), &self.owner, id)?;
        let report = &frozen.report;
        let query = &report.draft.query;
        let calculate = contribution_attribution::declared_fee_tax_cash;
        let fx = match summary::fx_inputs(self.vault.database(), &self.owner, &report.sources.closing.cursor) {
            Ok(value) => value,
            Err(_) => return Ok(calculate(
                &frozen.id, query.from_ms, query.summary.at_ms, &query.summary.currency,
                Vec::new(), Some("declared_fee_tax_fx_inputs_unavailable"),
            )),
        };
        let mut items = Vec::new();
        let mut issue = None;
        for choice in &report.draft.choices {
            let Kind::Within { category, source_ref, not_transfer_confirmed } = &choice.kind else { continue; };
            let category = match category {
                IncomeExpense::Fee => DeclaredExpenseKind::Fee,
                IncomeExpense::Tax => DeclaredExpenseKind::Tax,
                _ => continue,
            };
            let Some(flow) = report.sources.flows.iter().find(|flow| flow.id == choice.id) else {
                issue = Some("declared_fee_tax_proof_invalid"); break;
            };
            if !not_transfer_confirmed || source_ref.trim().is_empty() || flow.fixed_external.is_some()
                || flow.owner != self.owner || !flow.amount.to_string().starts_with('-') {
                issue = Some("declared_fee_tax_proof_invalid"); break;
            }
            let mut at_query = query.summary.clone();
            at_query.at_ms = flow.at_ms;
            let conversion = summary::conversion(&fx, &self.owner, &flow.currency, flow.amount, &at_query);
            let Some(amount) = conversion.amount else {
                issue = Some("declared_fee_tax_fx_missing"); break;
            };
            if flow.converted != Some(amount) {
                issue = Some("declared_fee_tax_fx_mismatch"); break;
            }
            items.push(DeclaredExpenseItem {
                cash_event_id: flow.id.clone(), account: flow.account.clone(), at_ms: flow.at_ms,
                category, source_ref: source_ref.clone(), native_currency: flow.currency.clone(),
                native_amount: flow.amount, report_currency: query.summary.currency.clone(), amount,
                fx_observation_ids: conversion.observation_ids,
                fx_context_ids: conversion.context_ids,
            });
        }
        Ok(calculate(
            &frozen.id, query.from_ms, query.summary.at_ms, &query.summary.currency, items, issue,
        ))
    }
    pub fn portfolio_return_transfer_fee_tax_cost(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::TransferCostReport, String> {
        use nanfeng_core::contribution_attribution::{self, TransferCostItem};
        // load_frozen audits the owner binding, canonical bytes and original
        // report calculation before this read-only projection is formed.
        let frozen = load_frozen(self.vault.database(), &self.owner, id)?;
        let report = &frozen.report;
        let currency = &report.draft.query.summary.currency;
        let mut items = Vec::with_capacity(report.fee_tax_proofs.len());
        for proof in &report.fee_tax_proofs {
            let amount = proof.fee_tax_reporting_fx.amount
                .ok_or("冻结转账费税缺报告币 FX 金额")?;
            items.push(TransferCostItem {
                debit_id: proof.debit_id.clone(),
                credit_id: proof.credit_id.clone(),
                at_ms: proof.fee_tax_reporting_fx.request.at_ms,
                native_currency: proof.fee_tax_legs.currency.clone(),
                native_fee: proof.fee_tax_legs.debit_fee,
                native_tax: proof.fee_tax_legs.debit_tax,
                report_currency: currency.clone(),
                amount,
                fx_observation_ids: proof.fee_tax_reporting_fx.observation_ids.clone(),
                fx_context_ids: proof.fee_tax_reporting_fx.context_ids.clone(),
            });
        }
        Ok(contribution_attribution::confirmed_transfer_cost(
            &frozen.id,
            report.draft.query.from_ms,
            report.draft.query.summary.at_ms,
            currency,
            items,
        ))
    }
    pub fn portfolio_return_trade_fee_tax_cost(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::TradeCostReport, String> {
        use nanfeng_core::contribution_attribution::{self, TradeCostItem};
        let frozen = load_frozen(self.vault.database(), &self.owner, id)?;
        let report = &frozen.report;
        let query = &report.draft.query;
        let scope = &report.sources.closing.fund_portfolio.as_ref()
            .ok_or("冻结组合范围缺失")?.scope;
        let accounts = &scope.cash_accounts;
        let cursor = &report.sources.closing.cursor;
        let fx = summary::fx_inputs(self.vault.database(), &self.owner, cursor)?;
        let prefix_ids: BTreeSet<String> = self.vault.database().read(|cn| {
            cn.prepare("SELECT id FROM trade_executions WHERE rowid<=?1 AND owner=?2")?
                .query_map(params![cursor.trades, &self.owner], |row| row.get(0))?
                .collect()
        }).map_err(err)?;
        let mut trades = Vec::new();
        for account in accounts {
            trades.extend(crate::trade_executions::list(self.vault.database(), &self.owner, account)
                .map_err(err)?.into_iter().filter(|t| prefix_ids.contains(&t.id)));
        }
        let active = nanfeng_core::trade_executions::active_at(
            &trades, query.summary.at_ms, query.summary.known_ms,
        );
        let mut items = Vec::new();
        if let Ok(active) = active {
            for trade in active.into_iter().filter(|t| {
                t.trade_ms > query.from_ms && t.trade_ms <= query.summary.at_ms
                    && (t.fee.to_string() != "0" || t.tax.to_string() != "0")
            }) {
                let source_ok = if crate::financial_files::is_file_trade_source(&trade.source) {
                    crate::financial_files::FileReader { db: self.vault.database(), owner: &self.owner }
                        .import_source(trade).is_ok()
                } else {
                    self.vault.database().read(|cn| {
                        cn.query_row("SELECT evidence FROM engineering_trade_sources WHERE token=?1",
                            [&trade.id], |row| row.get::<_, String>(0))
                    }).is_ok()
                };
                if !source_ok { continue; }
                let Ok(native) = trade.fee.checked_add_exact(trade.tax) else { continue; };
                let Ok(negative) = "0".parse::<D>().unwrap().checked_sub_exact(native) else { continue; };
                let mut at_query = query.summary.clone();
                at_query.at_ms = trade.trade_ms;
                let conversion = summary::conversion(&fx, &self.owner, &trade.currency, negative, &at_query);
                let Some(amount) = conversion.amount else { continue; };
                items.push(TradeCostItem {
                    trade_id: trade.id.clone(), account: trade.account.clone(),
                    at_ms: trade.trade_ms, native_currency: trade.currency.clone(),
                    native_fee: trade.fee, native_tax: trade.tax,
                    report_currency: query.summary.currency.clone(), amount,
                    fx_observation_ids: conversion.observation_ids,
                    fx_context_ids: conversion.context_ids,
                });
            }
        }
        Ok(contribution_attribution::confirmed_trade_cost(
            &frozen.id, &self.owner, query.from_ms, query.summary.at_ms,
            query.summary.known_ms, &query.summary.currency, accounts, &trades, items,
        ))
    }
    pub fn portfolio_return_settled_term_interest(
        &mut self, id: &str,
    ) -> Result<nanfeng_core::contribution_attribution::TermInterestReport, String> {
        use nanfeng_core::contribution_attribution::{self, TermInterestItem};
        let frozen = load_frozen(self.vault.database(), &self.owner, id)?;
        let report = &frozen.report;
        let query = &report.draft.query;
        let cursor = &report.sources.closing.cursor;
        let scope = &report.sources.closing.fund_portfolio.as_ref()
            .ok_or("冻结组合范围缺失")?.scope;
        let fx = summary::fx_inputs(self.vault.database(), &self.owner, cursor)?;
        let mut items = Vec::new();
        let mut issue = None;
        for row in &report.sources.closing.rows {
            if !scope.cash_accounts.contains(&row.account) { continue; }
            let ctx = AccountContext {
                owner: self.owner.clone(), account: row.account.clone(), currency: row.currency.clone(),
            };
            let Some(&cash_seq) = cursor.cash.get(&row.account) else {
                issue = Some("term_interest_cash_prefix_missing"); break;
            };
            let views = crate::term_deposits::view_at(
                self.vault.database(), &ctx, query.summary.at_ms, query.summary.known_ms,
                cursor.term_deposits, cursor.term_settlements, cursor.term_maturity_revisions,
                cursor.term_settlement_revisions, cursor.term_funding_revisions,
                cursor.term_settled_cash_corrections, cash_seq,
            );
            let Ok(views) = views else { issue = Some("term_interest_source_invalid"); break; };
            for view in views {
                let Some(settlement) = view.settlement else { continue; };
                if settlement.settled_ms <= query.from_ms { continue; }
                let Some(net) = view.projection.net_interest else {
                    issue = Some("term_interest_source_invalid"); break;
                };
                let mut at_query = query.summary.clone();
                at_query.at_ms = settlement.settled_ms;
                let converted = summary::conversion(&fx, &self.owner, &row.currency, net, &at_query);
                let Some(amount) = converted.amount else {
                    issue = Some("term_interest_fx_missing"); break;
                };
                items.push(TermInterestItem {
                    deposit_id: view.terms.id, settlement_id: settlement.id,
                    account: row.account.clone(), settled_ms: settlement.settled_ms,
                    native_currency: row.currency.clone(), native_interest: settlement.interest,
                    native_tax: settlement.tax, native_penalty: settlement.penalty,
                    native_net_interest: net, report_currency: query.summary.currency.clone(), amount,
                    fx_observation_ids: converted.observation_ids,
                    fx_context_ids: converted.context_ids,
                });
            }
            if issue.is_some() { break; }
        }
        Ok(contribution_attribution::settled_term_interest(
            &frozen.id, query.from_ms, query.summary.at_ms, &query.summary.currency, items, issue,
        ))
    }
    pub fn portfolio_return_history(&mut self) -> Result<Vec<Frozen>, String> {
        self.portfolio_return_history_page(0)
    }
    pub fn portfolio_return_history_page(&mut self, offset: u32) -> Result<Vec<Frozen>, String> {
        audit(self.vault.database(), &self.owner)?;
        let rows:Vec<Vec<u8>>=self.vault.database().read(|cn|cn.prepare("SELECT body FROM identity_portfolio_return_reports WHERE owner=?1 ORDER BY rowid DESC LIMIT 20 OFFSET ?2")?.query_map(params![&self.owner, i64::from(offset)],|r|r.get(0))?.collect()).map_err(err)?;
        rows.into_iter()
            .map(|b| serde_json::from_slice(&b).map_err(err))
            .collect()
    }
}
pub(crate) fn load_frozen(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<Frozen, String> {
    audit(db, owner)?;
    let body: Vec<u8> = db
        .read(|cn| {
            cn.query_row(
                "SELECT body FROM identity_portfolio_return_reports WHERE owner=?1 AND id=?2",
                params![owner, id],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    serde_json::from_slice(&body).map_err(err)
}

// Request-local reuse only: audit every report, including unselected sources,
// before loading the exact IDs needed by one immutable review-history read.
pub(crate) fn load_frozen_batch(
    db: &EncryptedDatabase,
    owner: &str,
    ids: &BTreeSet<String>,
) -> Result<BTreeMap<String, Frozen>, String> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    audit(db, owner)?;
    ids.iter()
        .map(|id| {
            let body: Vec<u8> = db
                .read(|cn| {
                    cn.query_row(
            "SELECT body FROM identity_portfolio_return_reports WHERE owner=?1 AND id=?2",
            params![owner, id], |r| r.get(0),
        )
                })
                .map_err(err)?;
            Ok((id.clone(), serde_json::from_slice(&body).map_err(err)?))
        })
        .collect()
}
