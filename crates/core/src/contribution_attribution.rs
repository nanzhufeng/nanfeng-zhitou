//! Strict, source-bound money contribution. This is not a return rate,
//! benchmark attribution, or a claim about the cause of an investment result.
use crate::decimal::DecimalValue as D;
use serde::{Deserialize, Serialize};

pub const FROZEN_MONEY_CONTRIBUTION_V2: &str = "frozen-money-contribution-v2-boundaries";
pub const VERSION: &str = FROZEN_MONEY_CONTRIBUTION_V2;
pub const TRANSFER_COST_VERSION: &str = "frozen-confirmed-transfer-fee-tax-v1";
pub const TRADE_COST_VERSION: &str = "frozen-confirmed-trade-fee-tax-v1";
pub const TERM_INTEREST_VERSION: &str = "frozen-settled-term-net-interest-v1";
pub const DECLARED_DIVIDEND_VERSION: &str = "frozen-declared-dividend-cash-v1";
pub const DECLARED_PAID_DIVIDEND_CORRECTION_VERSION: &str = "frozen-declared-paid-dividend-correction-v2";
pub const DECLARED_INTEREST_VERSION: &str = "frozen-declared-interest-cash-v1";
pub const DECLARED_FEE_TAX_VERSION: &str = "frozen-declared-fee-tax-cash-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclaredDividendStatus { ProvenCashDeclarations, Unknown }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredDividendItem {
    pub cash_event_id: String,
    pub account: String,
    pub at_ms: i64,
    pub source_ref: String,
    pub native_currency: String,
    pub native_amount: D,
    pub report_currency: String,
    pub amount: D,
    pub fx_observation_ids: Vec<String>,
    pub fx_context_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredDividendReport {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub status: DeclaredDividendStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<D>,
    pub items: Vec<DeclaredDividendItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paid_dividend_corrections: Vec<FrozenPaidDividendCorrection>,
}

/// Read-only provenance emitted by Storage after replaying the exact frozen
/// source. This DTO is not a cash command or a substitute for receipt validation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenPaidDividendCorrection {
    pub version: String,
    pub frozen_id: String,
    pub owner: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub cash_event_id: String,
    pub cash_at_ms: i64,
    pub account: String,
    pub currency: String,
    pub cash_token: String,
    pub cash_root: String,
    pub source_ref: String,
    pub original_paid_token: String,
    pub original_net: D,
    /// Only the corrections selected by this frozen period, not live history.
    pub negative_total_scope: String,
    pub cumulative_negative_native_amount: D,
    pub paid_receipt: serde_json::Value,
    pub correction_receipt: serde_json::Value,
    pub cash_record: serde_json::Value,
}

/// A cash receipt classified by the owner as dividend. This does not certify
/// the issuer or make it a complete dividend attribution of portfolio return.
pub fn declared_dividend_cash(
    frozen_id: &str, from_ms: i64, to_ms: i64, report_currency: &str,
    items: Vec<DeclaredDividendItem>, source_issue: Option<&str>,
) -> DeclaredDividendReport {
    declared_cash_income(DECLARED_DIVIDEND_VERSION, frozen_id, from_ms, to_ms, report_currency, items, source_issue)
}

/// Supplied only after the storage owner verifies the exact frozen source-bound
/// paid-receipt correction. This grants no ledger writing authority.
#[derive(Clone, Debug)]
pub struct PaidDividendCorrectionProof {
    pub cash_event_id: String,
    pub source_ref: String,
    pub original_paid_receipt: String,
    pub account: String,
    pub currency: String,
    pub original_net: D,
}
pub fn declared_dividend_cash_with_paid_corrections(
    frozen_id:&str,from_ms:i64,to_ms:i64,report_currency:&str,
    items:Vec<DeclaredDividendItem>,source_issue:Option<&str>,proofs:&[PaidDividendCorrectionProof],
) -> DeclaredDividendReport {
    if proofs.is_empty(){return declared_dividend_cash(frozen_id,from_ms,to_ms,report_currency,items,source_issue)}
    declared_cash_income_verified(DECLARED_PAID_DIVIDEND_CORRECTION_VERSION,frozen_id,from_ms,to_ms,report_currency,items,source_issue,proofs)
}

/// Owner-classified interest cash receipts. This is separate from a term
/// deposit settlement and must never be added to its net-interest subtotal.
pub fn declared_interest_cash(
    frozen_id: &str, from_ms: i64, to_ms: i64, report_currency: &str,
    items: Vec<DeclaredDividendItem>, source_issue: Option<&str>,
) -> DeclaredDividendReport {
    declared_cash_income(DECLARED_INTEREST_VERSION, frozen_id, from_ms, to_ms, report_currency, items, source_issue)
}

fn declared_cash_income(
    version: &str, frozen_id: &str, from_ms: i64, to_ms: i64, report_currency: &str,
    items: Vec<DeclaredDividendItem>, source_issue: Option<&str>,
) -> DeclaredDividendReport {
    declared_cash_income_verified(version,frozen_id,from_ms,to_ms,report_currency,items,source_issue,&[])
}
fn declared_cash_income_verified(
    version:&str,frozen_id:&str,from_ms:i64,to_ms:i64,report_currency:&str,
    items:Vec<DeclaredDividendItem>,source_issue:Option<&str>,proofs:&[PaidDividendCorrectionProof],
) -> DeclaredDividendReport {
    use std::collections::{BTreeSet,BTreeMap};
    let mut issue = source_issue;
    let interest = version == DECLARED_INTEREST_VERSION;
    let zero=rust_decimal::Decimal::ZERO;
    let hex=|s:&str|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit());
    let mut authorized=BTreeMap::new();let mut used=BTreeSet::new();
    let mut totals:BTreeMap<&str,(&str,&str,D,D)>=BTreeMap::new();
    for proof in proofs {
        if !hex(&proof.source_ref)||!hex(&proof.original_paid_receipt)||proof.source_ref==proof.original_paid_receipt
            || proof.cash_event_id!=proof.source_ref[..32]||!proof.original_net.is_positive()
            || authorized.insert(proof.cash_event_id.as_str(),proof).is_some(){issue=Some("declared_dividend_correction_proof_invalid");break}
    }
    if issue.is_none() && (frozen_id.trim().is_empty() || from_ms < 0 || from_ms >= to_ms
        || !valid_currency(report_currency) || items.len() > 512) {
        issue = Some(if interest { "declared_interest_request_invalid" } else { "declared_dividend_request_invalid" });
    }
    if issue.is_none() && items.is_empty() { issue = Some(if interest { "declared_interest_proof_missing" } else { "declared_dividend_proof_missing" }); }
    let mut ids = BTreeSet::new();
    if issue.is_none() {
        for item in &items {
            let correction=authorized.get(item.cash_event_id.as_str()).copied();
            let signed=correction.is_some_and(|p|!interest&&item.native_amount.decimal()<zero&&item.amount.decimal()<zero
                &&p.source_ref==item.source_ref&&p.account==item.account&&p.currency==item.native_currency);
            if item.cash_event_id.trim().is_empty() || !ids.insert(&item.cash_event_id)
                || item.account.trim().is_empty() || item.source_ref.trim().is_empty()
                || item.at_ms <= from_ms || item.at_ms > to_ms
                || !valid_currency(&item.native_currency)
                || item.native_amount.decimal() <= zero&&!signed
                || item.report_currency != report_currency
                || item.amount.decimal() <= zero&&!signed
                || correction.is_some()&&!signed
                || (item.native_currency == report_currency && item.amount != item.native_amount)
                || (item.native_currency != report_currency
                    && item.fx_observation_ids.is_empty() && item.fx_context_ids.is_empty()) {
                issue = Some(if interest { "declared_interest_proof_invalid" } else { "declared_dividend_proof_invalid" }); break;
            }
            if let Some(p)=correction {
                used.insert(item.cash_event_id.as_str());
                let previous=totals.get(p.original_paid_receipt.as_str()).copied();
                if previous.is_some_and(|(account,currency,net,_)|account!=p.account||currency!=p.currency||net!=p.original_net){issue=Some("declared_dividend_correction_proof_invalid");break}
                let sum=if let Some((_,_,_,sum))=previous{match sum.checked_add_exact(item.native_amount){Ok(value)=>value,Err(_)=>{issue=Some("declared_dividend_decimal_limit");break}}}else{item.native_amount};
                if sum.decimal()>=zero||p.original_net.checked_add_exact(sum).map_or(true,|remaining|remaining.decimal()<zero){issue=Some("declared_dividend_correction_exceeds_paid_net");break}
                totals.insert(p.original_paid_receipt.as_str(),(p.account.as_str(),p.currency.as_str(),p.original_net,sum));
            }
        }
    }
    if issue.is_none()&&used.len()!=authorized.len(){issue=Some("declared_dividend_correction_proof_invalid")}
    let total = if issue.is_none() {
        D::checked_sum_exact(&items.iter().map(|i| i.amount).collect::<Vec<_>>()).ok()
    } else { None };
    if issue.is_none() && total.is_none() { issue = Some(if interest { "declared_interest_decimal_limit" } else { "declared_dividend_decimal_limit" }); }
    DeclaredDividendReport {
        version: version.into(), frozen_id: frozen_id.into(), from_ms, to_ms,
        report_currency: report_currency.into(),
        status: if issue.is_none() { DeclaredDividendStatus::ProvenCashDeclarations } else { DeclaredDividendStatus::Unknown },
        total, items: if issue.is_none() { items } else { Vec::new() },
        issue: issue.map(str::to_owned),
        paid_dividend_corrections: Vec::new(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclaredExpenseKind { Fee, Tax }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclaredExpenseStatus { ProvenCashDeclarations, Unknown }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredExpenseItem {
    pub cash_event_id: String,
    pub account: String,
    pub at_ms: i64,
    pub category: DeclaredExpenseKind,
    pub source_ref: String,
    pub native_currency: String,
    pub native_amount: D,
    pub report_currency: String,
    pub amount: D,
    pub fx_observation_ids: Vec<String>,
    pub fx_context_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredExpenseReport {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub status: DeclaredExpenseStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<D>,
    pub items: Vec<DeclaredExpenseItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

/// Only owner-classified negative cash events with their frozen original and
/// reporting conversion. This is not complete fee/tax attribution and may
/// overlap another source-specific cost view.
pub fn declared_fee_tax_cash(
    frozen_id: &str, from_ms: i64, to_ms: i64, report_currency: &str,
    items: Vec<DeclaredExpenseItem>, source_issue: Option<&str>,
) -> DeclaredExpenseReport {
    use std::collections::BTreeSet;
    let mut issue = source_issue;
    if issue.is_none() && (frozen_id.trim().is_empty() || from_ms < 0 || from_ms >= to_ms
        || !valid_currency(report_currency) || items.len() > 512) {
        issue = Some("declared_fee_tax_request_invalid");
    }
    if issue.is_none() && items.is_empty() { issue = Some("declared_fee_tax_proof_missing"); }
    let mut ids = BTreeSet::new();
    if issue.is_none() {
        for item in &items {
            if item.cash_event_id.trim().is_empty() || !ids.insert(&item.cash_event_id)
                || item.account.trim().is_empty() || item.source_ref.trim().is_empty()
                || item.at_ms <= from_ms || item.at_ms > to_ms
                || !valid_currency(&item.native_currency)
                || item.native_amount.decimal() >= rust_decimal::Decimal::ZERO
                || item.report_currency != report_currency
                || item.amount.decimal() >= rust_decimal::Decimal::ZERO
                || (item.native_currency == report_currency && item.amount != item.native_amount)
                || (item.native_currency != report_currency
                    && (item.fx_observation_ids.is_empty() || item.fx_context_ids.is_empty())) {
                issue = Some("declared_fee_tax_proof_invalid"); break;
            }
        }
    }
    let total = if issue.is_none() {
        D::checked_sum_exact(&items.iter().map(|item| item.amount).collect::<Vec<_>>()).ok()
    } else { None };
    if issue.is_none() && total.is_none() { issue = Some("declared_fee_tax_decimal_limit"); }
    DeclaredExpenseReport {
        version: DECLARED_FEE_TAX_VERSION.into(), frozen_id: frozen_id.into(),
        from_ms, to_ms, report_currency: report_currency.into(),
        status: if issue.is_none() { DeclaredExpenseStatus::ProvenCashDeclarations } else { DeclaredExpenseStatus::Unknown },
        total, items: if issue.is_none() { items } else { Vec::new() },
        issue: issue.map(str::to_owned),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TermInterestStatus { ProvenSettlements, Unknown }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermInterestItem {
    pub deposit_id: String,
    pub settlement_id: String,
    pub account: String,
    pub settled_ms: i64,
    pub native_currency: String,
    pub native_interest: D,
    pub native_tax: D,
    pub native_penalty: D,
    pub native_net_interest: D,
    pub report_currency: String,
    pub amount: D,
    pub fx_observation_ids: Vec<String>,
    pub fx_context_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermInterestReport {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub status: TermInterestStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<D>,
    pub items: Vec<TermInterestItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

/// A proven subset of settled deposit interest, never an adjustment to money P&L.
pub fn settled_term_interest(
    frozen_id: &str, from_ms: i64, to_ms: i64, report_currency: &str,
    items: Vec<TermInterestItem>, source_issue: Option<&str>,
) -> TermInterestReport {
    use std::collections::BTreeSet;
    let mut issue = source_issue;
    if issue.is_none() && (frozen_id.is_empty() || from_ms < 0 || from_ms >= to_ms
        || !valid_currency(report_currency) || items.len() > 512) {
        issue = Some("term_interest_request_invalid");
    }
    if issue.is_none() && items.is_empty() { issue = Some("term_interest_proof_missing"); }
    let mut ids = BTreeSet::new();
    if issue.is_none() {
        for item in &items {
            let net = item.native_interest.checked_sub_exact(item.native_tax)
                .and_then(|v| v.checked_sub_exact(item.native_penalty));
            if !ids.insert(item.deposit_id.as_str()) || item.deposit_id.is_empty()
                || item.settlement_id.is_empty() || item.account.is_empty()
                || item.settled_ms <= from_ms || item.settled_ms > to_ms
                || !valid_currency(&item.native_currency)
                || item.report_currency != report_currency
                || net.ok() != Some(item.native_net_interest)
                || (item.native_currency == report_currency && item.amount != item.native_net_interest)
                || (item.native_currency != report_currency
                    && (item.fx_observation_ids.is_empty() || item.fx_context_ids.is_empty())) {
                issue = Some("term_interest_proof_invalid"); break;
            }
        }
    }
    let total = if issue.is_none() {
        D::checked_sum_exact(&items.iter().map(|i| i.amount).collect::<Vec<_>>()).ok()
    } else { None };
    if issue.is_none() && total.is_none() { issue = Some("term_interest_decimal_limit"); }
    TermInterestReport {
        version: TERM_INTEREST_VERSION.into(), frozen_id: frozen_id.into(), from_ms, to_ms,
        report_currency: report_currency.into(),
        status: if issue.is_none() { TermInterestStatus::ProvenSettlements } else { TermInterestStatus::Unknown },
        total, items: if issue.is_none() { items } else { Vec::new() },
        issue: issue.map(str::to_owned),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeCostStatus { ProvenTrades, Unknown }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCostItem {
    pub trade_id: String,
    pub account: String,
    pub at_ms: i64,
    pub native_currency: String,
    pub native_fee: D,
    pub native_tax: D,
    pub report_currency: String,
    pub amount: D,
    pub fx_observation_ids: Vec<String>,
    pub fx_context_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCostReport {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub status: TradeCostStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<D>,
    pub items: Vec<TradeCostItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

/// Only original active trades inside the captured scope may contribute. The
/// caller supplies one independently checked source/FX conversion per trade.
pub fn confirmed_trade_cost(
    frozen_id: &str, owner: &str, from_ms: i64, to_ms: i64, known_ms: i64,
    report_currency: &str, accounts: &[String],
    trades: &[crate::trade_executions::TradeExecution], items: Vec<TradeCostItem>,
) -> TradeCostReport {
    use std::collections::{BTreeMap, BTreeSet};
    let mut issue = None;
    if frozen_id.trim().is_empty() || owner.trim().is_empty() || from_ms < 0
        || from_ms >= to_ms || to_ms > known_ms || !valid_currency(report_currency)
        || accounts.len() > 512 || accounts.is_empty() || trades.len() > 4096 || items.len() > 512
        || accounts.iter().any(|a| a.trim().is_empty())
        || accounts.iter().collect::<BTreeSet<_>>().len() != accounts.len()
    { issue = Some("trade_cost_request_invalid"); }
    let active = if issue.is_none() {
        match crate::trade_executions::active_at(trades, to_ms, known_ms) {
            Ok(value) => value,
            Err(_) => { issue = Some("trade_cost_history_invalid"); Vec::new() }
        }
    } else { Vec::new() };
    let eligible: Vec<_> = active.into_iter().filter(|t| {
        t.owner == owner && accounts.contains(&t.account)
            && t.trade_ms > from_ms && t.trade_ms <= to_ms
            && (t.fee.decimal() > rust_decimal::Decimal::ZERO
                || t.tax.decimal() > rust_decimal::Decimal::ZERO)
    }).collect();
    if issue.is_none() && eligible.is_empty() { issue = Some("trade_cost_proof_missing"); }
    let by_id: BTreeMap<_, _> = items.iter().map(|i| (i.trade_id.as_str(), i)).collect();
    if issue.is_none() && (by_id.len() != items.len() || by_id.len() != eligible.len()) {
        issue = Some("trade_cost_proof_incomplete");
    }
    if issue.is_none() {
        for trade in &eligible {
            let Some(item) = by_id.get(trade.id.as_str()) else {
                issue = Some("trade_cost_proof_incomplete"); break;
            };
            let Ok(native) = trade.fee.checked_add_exact(trade.tax) else {
                issue = Some("trade_cost_decimal_limit"); break;
            };
            if item.account != trade.account || item.at_ms != trade.trade_ms
                || item.native_currency != trade.currency || item.native_fee != trade.fee
                || item.native_tax != trade.tax || item.report_currency != report_currency
                || !item.amount.decimal().is_sign_negative()
                || (trade.currency == report_currency && item.amount != D::from_decimal(-native.decimal()))
                || (trade.currency != report_currency
                    && (item.fx_observation_ids.is_empty() || item.fx_context_ids.is_empty()))
            { issue = Some("trade_cost_proof_invalid"); break; }
        }
    }
    let total = if issue.is_none() {
        D::checked_sum_exact(&items.iter().map(|i| i.amount).collect::<Vec<_>>()).ok()
    } else { None };
    if issue.is_none() && total.is_none() { issue = Some("trade_cost_decimal_limit"); }
    TradeCostReport {
        version: TRADE_COST_VERSION.into(), frozen_id: frozen_id.into(), from_ms, to_ms,
        report_currency: report_currency.into(),
        status: if issue.is_none() { TradeCostStatus::ProvenTrades } else { TradeCostStatus::Unknown },
        total, items: if issue.is_none() { items } else { Vec::new() },
        issue: issue.map(str::to_owned),
    }
}

/// A known subset of costs, not the complete fee/tax dimension of portfolio return.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferCostStatus {
    ProvenPairs,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferCostItem {
    pub debit_id: String,
    pub credit_id: String,
    pub at_ms: i64,
    pub native_currency: String,
    pub native_fee: D,
    pub native_tax: D,
    pub report_currency: String,
    pub amount: D,
    pub fx_observation_ids: Vec<String>,
    pub fx_context_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferCostReport {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub status: TransferCostStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<D>,
    pub items: Vec<TransferCostItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

/// Sums only original, confirmed transfer pairs with frozen FX evidence.
/// An empty or malformed source is Unknown, never a zero cost.
pub fn confirmed_transfer_cost(
    frozen_id: &str,
    from_ms: i64,
    to_ms: i64,
    report_currency: &str,
    items: Vec<TransferCostItem>,
) -> TransferCostReport {
    let issue = if frozen_id.trim().is_empty()
        || from_ms >= to_ms
        || !valid_currency(report_currency)
        || items.len() > 512
    {
        Some("transfer_cost_request_invalid")
    } else if items.is_empty() {
        Some("transfer_cost_proof_missing")
    } else {
        let mut ids = std::collections::BTreeSet::new();
        items.iter().find_map(|item| {
            let native = item.native_fee.checked_add_exact(item.native_tax).ok();
            (item.debit_id.trim().is_empty()
                || item.credit_id.trim().is_empty()
                || item.debit_id == item.credit_id
                || !ids.insert(item.debit_id.clone())
                || !ids.insert(item.credit_id.clone())
                || item.at_ms <= from_ms
                || item.at_ms > to_ms
                || !valid_currency(&item.native_currency)
                || item.report_currency != report_currency
                || item.native_fee.decimal() > rust_decimal::Decimal::ZERO
                || item.native_tax.decimal() > rust_decimal::Decimal::ZERO
                || !native.is_some_and(|value| value.decimal().is_sign_negative())
                || !item.amount.decimal().is_sign_negative()
                || (item.native_currency != report_currency
                    && item.fx_observation_ids.is_empty()
                    && item.fx_context_ids.is_empty()))
            .then_some("transfer_cost_proof_invalid")
        })
    };
    let total = if issue.is_none() {
        D::checked_sum_exact(&items.iter().map(|item| item.amount).collect::<Vec<_>>()).ok()
    } else {
        None
    };
    let issue = issue.or_else(|| total.is_none().then_some("transfer_cost_decimal_limit"));
    TransferCostReport {
        version: TRANSFER_COST_VERSION.into(),
        frozen_id: frozen_id.into(),
        from_ms,
        to_ms,
        report_currency: report_currency.into(),
        status: if issue.is_none() { TransferCostStatus::ProvenPairs } else { TransferCostStatus::Unknown },
        total,
        items: if issue.is_none() { items } else { Vec::new() },
        issue: issue.map(str::to_owned),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenValue {
    pub snapshot_id: String,
    pub at_ms: i64,
    pub report_currency: String,
    pub amount: D,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenExternalFlow {
    pub flow_id: String,
    pub at_ms: i64,
    pub report_currency: String,
    /// Signed external cash flow in the report currency: deposits are positive.
    pub amount: D,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContributionComponent {
    pub component_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening: Option<FrozenValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closing: Option<FrozenValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_flows: Vec<FrozenExternalFlow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContributionRequest {
    pub owner: String,
    pub report_currency: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub components: Vec<ContributionComponent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContributionStatus {
    Certified,
    NotAvailable,
}

/// These labels make the limits of an account-level money contribution explicit.
/// They are not a causal performance-attribution model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContributionDetailKind {
    ExternalCashFlow,
    Realized,
    Unrealized,
    Price,
    Dividend,
    Fee,
    Tax,
    Fx,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContributionDetail {
    pub kind: ContributionDetailKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentContribution {
    pub component_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub money_contribution: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContributionReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_mixed_factors: Option<GeneralMixedFactors>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mixed_fund_factors: Option<crate::mixed_fund_factors::Report>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_attribution: Option<crate::security_attribution::Report>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_reporting: Option<crate::security_pnl::ReportingReport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_pnl: Option<crate::security_pnl::Report>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_fx_split: Option<crate::account_fx_split::Report>,
    pub version: String,
    pub request: ContributionRequest,
    pub status: ContributionStatus,
    pub components: Vec<ComponentContribution>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_money_contribution: Option<D>,
    pub details: Vec<ContributionDetail>,
}

/// Disjoint account and fund factors; every subtotal retains its source-owning report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneralMixedFactors {
    pub version: String, pub frozen_id: String, pub source_fingerprint: String,
    pub opening_prefix: String, pub closing_prefix: String,
    pub accounts: Option<crate::security_attribution::Report>,
    pub funds: Option<crate::mixed_fund_factors::Report>,
    pub term_sources: Vec<String>,
    pub price: Option<D>, pub nav: Option<D>, pub dividend: Option<D>,
    pub interest: Option<D>, pub fee: Option<D>, pub tax: Option<D>,
    pub fx: Option<D>, pub total: Option<D>, pub issue: Option<String>,
}

fn valid_currency(value: &str) -> bool {
    value.len() == 3 && value.bytes().all(|byte| byte.is_ascii_uppercase())
}

fn source_issue(value: &FrozenValue, at_ms: i64, currency: &str, side: &str) -> Option<String> {
    if value.snapshot_id.trim().is_empty() {
        Some(format!("{side}_snapshot_missing"))
    } else if value.at_ms != at_ms {
        Some(format!("{side}_snapshot_time_mismatch"))
    } else if value.report_currency != currency {
        Some(format!("{side}_snapshot_currency_mismatch"))
    } else {
        None
    }
}

fn details(request: &ContributionRequest, certified: bool) -> Vec<ContributionDetail> {
    let external_amount = certified.then(|| {
        D::checked_sum_exact(
            &request
                .components
                .iter()
                .flat_map(|component| component.external_flows.iter().map(|flow| flow.amount))
                .collect::<Vec<_>>(),
        )
        .expect("a certified contribution has an exact external-flow total")
    });
    let external_issue = (!certified).then(|| "contribution_report_not_available".into());
    let unavailable = || ContributionDetail {
        kind: ContributionDetailKind::Realized,
        amount: None,
        issue: Some("frozen_return_dimension_not_preserved".into()),
    };
    let mut result = vec![ContributionDetail {
        kind: ContributionDetailKind::ExternalCashFlow,
        amount: external_amount,
        issue: external_issue,
    }];
    for kind in [
        ContributionDetailKind::Realized,
        ContributionDetailKind::Unrealized,
        ContributionDetailKind::Price,
        ContributionDetailKind::Dividend,
        ContributionDetailKind::Fee,
        ContributionDetailKind::Tax,
        ContributionDetailKind::Fx,
    ] {
        result.push(ContributionDetail { kind, ..unavailable() });
    }
    result
}

/// Calculates a source-bound money contribution: closing - opening - external flows.
/// All values must already be frozen in the requested report currency.
pub fn calculate(request: &ContributionRequest) -> ContributionReport {
    let request_is_valid = !request.owner.trim().is_empty()
        && valid_currency(&request.report_currency)
        && request.from_ms < request.to_ms
        && !request.components.is_empty()
        && request.components.len() <= 64;
    let mut component_ids = std::collections::BTreeSet::new();
    let mut flow_ids = std::collections::BTreeSet::new();
    let mut components = Vec::with_capacity(request.components.len());
    let mut values = Vec::with_capacity(request.components.len());

    for component in &request.components {
        let mut issues = Vec::new();
        if !request_is_valid {
            issues.push("contribution_request_invalid".into());
        }
        if component.component_id.trim().is_empty() {
            issues.push("component_id_missing".into());
        } else if !component_ids.insert(component.component_id.clone()) {
            issues.push("component_id_duplicate".into());
        }
        match &component.opening {
            Some(value) => {
                if let Some(issue) =
                    source_issue(value, request.from_ms, &request.report_currency, "opening")
                {
                    issues.push(issue);
                }
            }
            None => issues.push("opening_snapshot_missing".into()),
        }
        match &component.closing {
            Some(value) => {
                if let Some(issue) =
                    source_issue(value, request.to_ms, &request.report_currency, "closing")
                {
                    issues.push(issue);
                }
            }
            None => issues.push("closing_snapshot_missing".into()),
        }
        for flow in &component.external_flows {
            if flow.flow_id.trim().is_empty() {
                issues.push("external_flow_id_missing".into());
            } else if !flow_ids.insert(flow.flow_id.clone()) {
                issues.push("external_flow_id_duplicate".into());
            }
            if flow.at_ms <= request.from_ms || flow.at_ms > request.to_ms {
                issues.push("external_flow_outside_interval".into());
            }
            if flow.report_currency != request.report_currency {
                issues.push("external_flow_currency_mismatch".into());
            }
        }
        let money_contribution = if issues.is_empty() {
            let opening = component.opening.as_ref().expect("validated opening");
            let closing = component.closing.as_ref().expect("validated closing");
            let flows = D::checked_sum_exact(
                &component
                    .external_flows
                    .iter()
                    .map(|flow| flow.amount)
                    .collect::<Vec<_>>(),
            )
            .ok();
            flows.and_then(|flows| {
                closing
                    .amount
                    .checked_sub_exact(opening.amount)
                    .ok()?
                    .checked_sub_exact(flows)
                    .ok()
            })
        } else {
            None
        };
        if issues.is_empty() && money_contribution.is_none() {
            issues.push("contribution_decimal_limit".into());
        }
        if let Some(value) = money_contribution {
            values.push(value);
        }
        components.push(ComponentContribution {
            component_id: component.component_id.clone(),
            money_contribution,
            issue: (!issues.is_empty()).then(|| issues.join("|")),
        });
    }
    let total_money_contribution = if components.iter().all(|component| component.issue.is_none()) {
        D::checked_sum_exact(&values).ok()
    } else {
        None
    };
    let certified = total_money_contribution.is_some();
    ContributionReport {
        general_mixed_factors: None,
        mixed_fund_factors: None,
        security_attribution: None,
        security_reporting: None,
        security_pnl: None,
        account_fx_split: None,
        version: VERSION.into(),
        request: request.clone(),
        status: if certified {
            ContributionStatus::Certified
        } else {
            ContributionStatus::NotAvailable
        },
        components,
        total_money_contribution,
        details: details(request, certified),
    }
}

/// Preserves the frozen request while making every contribution amount unknown.
/// Callers use this when the owning frozen return has no certified money result.
pub fn unavailable(request: &ContributionRequest, reason: &str) -> ContributionReport {
    let mut report = calculate(request);
    report.status = ContributionStatus::NotAvailable;
    report.total_money_contribution = None;
    for component in &mut report.components {
        component.money_contribution = None;
        component.issue = Some(match component.issue.take() {
            Some(existing) => format!("{existing}|{reason}"),
            None => reason.into(),
        });
    }
    for detail in &mut report.details {
        detail.amount = None;
        detail.issue = Some(reason.into());
    }
    report
}
