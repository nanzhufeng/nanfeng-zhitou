//! Explicit account boundary aggregation. Native snapshots remain the source; no financial writes.
use crate::{
    accounts::{Account, AccountState, Currency, valid_currency_code},
    cash_analysis::ValuationRole,
    decimal::DecimalValue as D,
    events::AccountContext,
    fx_reporting::{self, FxInputs, FxReport, FxReportStatus},
    identity::valid_id,
    research::fingerprint,
    trade_executions::MAX_TIME_MS,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const VERSION: &str = "explicit-account-portfolio-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberSelection {
    pub context: AccountContext,
    pub fx_snapshot_id: String,
    pub holdings_complete: bool,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransferBoundary {
    Unknown,
    NoInternalTransfers { evidence: String },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateRequest {
    pub owner: String,
    pub report_currency: String,
    pub from_ms: i64,
    pub at_ms: i64,
    pub known_ms: i64,
    pub max_fx_age_ms: i64,
    pub members: Vec<MemberSelection>,
    pub boundary: TransferBoundary,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountSnapshot {
    pub id: String,
    pub confirmed_ms: i64,
    pub report: FxReport,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountInput {
    pub selection: MemberSelection,
    pub account: Option<Account>,
    pub currency: Option<Currency>,
    pub snapshot: Option<AccountSnapshot>,
    pub source_issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateInputs {
    pub members: Vec<AccountInput>,
    pub fx: FxInputs,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AggregateStatus {
    Ready,
    Blocked,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberReport {
    pub selection: MemberSelection,
    pub account_revision: Option<u32>,
    pub converted: Option<FxReport>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateReport {
    pub version: String,
    pub request: AggregateRequest,
    pub inputs: AggregateInputs,
    pub members: Vec<MemberReport>,
    pub holding_total: Option<D>,
    pub cash_total: Option<D>,
    pub money_pnl: Option<D>,
    pub status: AggregateStatus,
    pub issues: Vec<String>,
    pub combined_rate_available: bool,
    pub combined_rate_reason: String,
    pub writes_financial_facts: bool,
    pub input_fingerprint: String,
}
#[derive(Debug, thiserror::Error)]
#[error("invalid explicit account portfolio scope or input membership")]
pub struct AggregateError;
fn member(q: &AggregateRequest, i: &AccountInput) -> MemberReport {
    let s = &i.selection;
    let mut r = MemberReport {
        selection: s.clone(),
        account_revision: i.account.as_ref().map(|v| v.revision),
        converted: None,
        issues: i.source_issues.clone(),
    };
    if s.context.owner != q.owner {
        r.issues.push("owner_mismatch".into());
        return r;
    }
    if !s.holdings_complete || s.evidence.trim().is_empty() {
        r.issues.push("holding_coverage_unknown".into());
    }
    match &i.account {
        None => r.issues.push("account_missing".into()),
        Some(a) => {
            if a.validate().is_err()
                || a.owner != q.owner
                || a.id != s.context.account
                || a.currency != s.context.currency
                || a.changed_ms > q.known_ms
            {
                r.issues.push("account_scope_or_knowledge_mismatch".into());
            }
            if a.state == AccountState::Draft {
                r.issues.push("account_not_established".into());
            }
        }
    }
    match &i.currency {
        None => r.issues.push("currency_definition_missing".into()),
        Some(c) => {
            if c.validate().is_err()
                || c.owner != q.owner
                || c.code != s.context.currency
                || c.changed_ms > q.known_ms
            {
                r.issues.push("currency_scope_or_knowledge_mismatch".into());
            }
        }
    }
    let Some(snapshot) = &i.snapshot else {
        r.issues.push("account_snapshot_missing".into());
        return r;
    };
    let origin = &snapshot.report;
    let req = &origin.request;
    if snapshot.id != s.fx_snapshot_id
        || req.owner != q.owner
        || !(req.known_ms..=MAX_TIME_MS).contains(&snapshot.confirmed_ms)
    {
        r.issues.push("snapshot_owner_or_reference_mismatch".into());
        return r;
    }
    if req.at_ms != q.at_ms
        || req.known_ms != q.known_ms
        || req.report_currency != q.report_currency
        || req.max_fx_age_ms != q.max_fx_age_ms
    {
        r.issues
            .push("account_report_cutoff_or_currency_mismatch".into());
    }
    if origin.inputs.holdings.is_empty() {
        r.issues.push("holding_snapshot_missing".into());
    }
    if origin.inputs.cash.len() != 1 {
        r.issues.push("cash_snapshot_missing_or_ambiguous".into());
    }
    if origin.inputs.returns.len() != 1 {
        r.issues.push("return_snapshot_missing_or_ambiguous".into());
    }
    if origin
        .inputs
        .holdings
        .iter()
        .any(|h| h.command.request.context != s.context)
        || origin
            .inputs
            .cash
            .iter()
            .any(|c| c.spec.context != s.context)
        || origin
            .inputs
            .returns
            .iter()
            .any(|v| v.spec.analysis.balance.context != s.context)
    {
        r.issues.push("snapshot_contains_other_accounts".into());
    }
    if origin
        .inputs
        .cash
        .iter()
        .any(|v| v.spec.from.effective_ms != q.from_ms || v.spec.to.effective_ms != q.at_ms)
        || origin.inputs.returns.iter().any(|v| {
            v.spec.analysis.balance.from.effective_ms != q.from_ms
                || v.spec.analysis.balance.to.effective_ms != q.at_ms
        })
    {
        r.issues.push("account_period_mismatch".into());
    }
    if fx_reporting::replay(&origin.version, req, &origin.inputs)
        .ok()
        .as_ref()
        != Some(origin)
    {
        r.issues.push("account_snapshot_invalid".into());
    }
    r
}
// Each member is recalculated by the existing strict FX owner, never by a second converter.
fn translated(q: &AggregateRequest, i: &AccountInput, fx: &FxInputs) -> MemberReport {
    let mut r = member(q, i);
    if !r.issues.is_empty() {
        return r;
    }
    let origin = &i.snapshot.as_ref().unwrap().report;
    let mut input = origin.inputs.clone();
    input.fx = fx.clone();
    let Ok(v) = fx_reporting::replay(&origin.version, &origin.request, &input) else {
        r.issues.push("account_conversion_invalid".into());
        return r;
    };
    if v.status != FxReportStatus::Ready {
        r.issues
            .push("account_values_or_returns_unavailable".into());
    }
    for c in v.holdings.iter().chain(&v.cash) {
        if let Some(e) = &c.issue {
            r.issues.push(format!("{}:{e}", c.source_id));
        }
    }
    for c in &v.returns {
        if let Some(e) = &c.issue {
            r.issues.push(format!("{}:{e}", c.source_id));
        }
    }
    r.issues.extend(v.issues.clone());
    let native: Option<Vec<D>> = v
        .holdings
        .iter()
        .chain(&v.cash)
        .map(|c| c.native_amount)
        .collect();
    let native_total = native.and_then(|v| D::checked_sum_exact(&v).ok());
    let closing = origin.inputs.returns[0]
        .spec
        .analysis
        .valuations
        .iter()
        .find(|v| v.role == ValuationRole::Closing)
        .map(|v| v.value);
    if native_total.is_none() || native_total != closing {
        r.issues
            .push("closing_valuation_does_not_match_account_assets".into());
    }
    r.converted = Some(v);
    r
}
pub fn aggregate(
    q: &AggregateRequest,
    input: &AggregateInputs,
) -> Result<AggregateReport, AggregateError> {
    aggregate_inner(q, input, false)
}
pub(crate) fn aggregate_proven(
    q: &AggregateRequest,
    input: &AggregateInputs,
    proof: &crate::portfolio_returns::BoundaryProof,
) -> Result<AggregateReport, AggregateError> {
    if !proof.matches(q, input) {
        return Err(AggregateError);
    }
    aggregate_inner(q, input, true)
}
fn aggregate_inner(
    q: &AggregateRequest,
    input: &AggregateInputs,
    validated_boundary: bool,
) -> Result<AggregateReport, AggregateError> {
    if !valid_id(&q.owner)
        || !valid_currency_code(&q.report_currency)
        || !(0..=q.at_ms).contains(&q.from_ms)
        || !(q.from_ms..=MAX_TIME_MS).contains(&q.at_ms)
        || !(q.at_ms..=MAX_TIME_MS).contains(&q.known_ms)
        || !(0..=86_400_000).contains(&q.max_fx_age_ms)
        || q.members.is_empty()
        || q.members.len() > 32
    {
        return Err(AggregateError);
    }
    let mut ids = BTreeSet::new();
    if q.members.iter().any(|m| {
        !valid_id(&m.context.owner)
            || !valid_id(&m.context.account)
            || !valid_id(&m.fx_snapshot_id)
            || !valid_currency_code(&m.context.currency)
            || m.evidence.len() > 2048
            || !ids.insert(&m.context.account)
    }) {
        return Err(AggregateError);
    }
    let mut seen = BTreeSet::new();
    if input
        .members
        .iter()
        .any(|m| !q.members.contains(&m.selection) || !seen.insert(&m.selection.context.account))
    {
        return Err(AggregateError);
    }
    let mut i = AggregateInputs {
        members: vec![],
        fx: input.fx.clone(),
    };
    i.fx.rates.retain(|v| v.recorded_ms <= q.known_ms);
    i.fx.contexts
        .retain(|v| v.owner == q.owner && v.recorded_ms <= q.known_ms);
    i.fx.rates.sort_by(|a, b| a.id.cmp(&b.id));
    i.fx.contexts.sort_by(|a, b| a.id.cmp(&b.id));
    for s in &q.members {
        let mut m = input
            .members
            .iter()
            .find(|v| v.selection == *s)
            .cloned()
            .unwrap_or(AccountInput {
                selection: s.clone(),
                account: None,
                currency: None,
                snapshot: None,
                source_issues: vec![],
            });
        if s.context.owner != q.owner {
            m.account = None;
            m.currency = None;
            m.snapshot = None;
            m.source_issues.clear();
        }
        i.members.push(m);
    }
    i.members.sort_by(|a, b| {
        a.selection
            .context
            .account
            .cmp(&b.selection.context.account)
    });
    let members: Vec<_> = i.members.iter().map(|m| translated(q, m, &i.fx)).collect();
    let mut issues = vec![];
    if !validated_boundary
        && !matches!(&q.boundary,TransferBoundary::NoInternalTransfers{evidence} if !evidence.trim().is_empty()&&evidence.len()<=2048)
    {
        issues.push("portfolio_transfer_boundary_unknown".into());
    }
    for m in &members {
        for e in &m.issues {
            issues.push(format!("{}:{e}", m.selection.context.account));
        }
    }
    let mut totals = [None, None, None];
    if issues.is_empty() {
        for (index, total) in totals.iter_mut().enumerate() {
            let values: Option<Vec<D>> = members
                .iter()
                .map(|m| {
                    let r = m.converted.as_ref()?;
                    match index {
                        0 => r.holding_total,
                        1 => r.cash_total,
                        _ => r.returns.first()?.report_money_pnl,
                    }
                })
                .collect();
            *total = values.and_then(|v| D::checked_sum_exact(&v).ok());
            if total.is_none() {
                issues.push("portfolio_decimal_limit_or_missing_total".into());
            }
        }
    }
    if !issues.is_empty() {
        totals = [None, None, None];
    }
    let version = if validated_boundary {
        "explicit-account-portfolio-v2-matched-boundary"
    } else {
        VERSION
    };
    Ok(AggregateReport {
        version: version.into(),
        request: q.clone(),
        input_fingerprint: fingerprint(&(version, q, &i)),
        inputs: i,
        members,
        holding_total: totals[0],
        cash_total: totals[1],
        money_pnl: totals[2],
        status: if issues.is_empty() {
            AggregateStatus::Ready
        } else {
            AggregateStatus::Blocked
        },
        issues,
        combined_rate_available: false,
        combined_rate_reason: "joint_cash_flow_valuations_and_transfer_matching_not_implemented"
            .into(),
        writes_financial_facts: false,
    })
}
