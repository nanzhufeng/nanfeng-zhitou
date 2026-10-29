//! Human matched internal transfers and strict portfolio returns from a complete valuation grid.
use crate::{
    cash_analysis::{FlowKind, ValuationPoint, ValuationRole},
    cash_projection::{BusinessPoint, CashStep},
    contribution_attribution::{
        self, ContributionComponent, ContributionReport, ContributionRequest, ContributionStatus,
        FrozenExternalFlow, FrozenValue,
    },
    decimal::DecimalValue as D,
    events::{AccountContext, Evidence},
    fx_reporting::{self, Conversion, ConversionRequest},
    identity::valid_id,
    portfolio_aggregation::{
        self, AggregateInputs, AggregateReport, AggregateRequest, TransferBoundary,
    },
    portfolio_projection::ProjectionActor,
    research::fingerprint,
    strict_returns::{self, StrictTwrStatus},
    strict_xirr::{self, StrictXirrResult, StrictXirrStatus},
    trade_executions::MAX_TIME_MS,
    xirr::DatedCashFlow,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub const VERSION: &str = "strict-matched-portfolio-return-v1";
pub const TRANSIT_VERSION: &str = "strict-matched-portfolio-return-v2-transit";
pub const REVISION_VERSION: &str = "strict-matched-portfolio-return-v3-revisions";
pub const FEE_TAX_VERSION: &str = "strict-matched-portfolio-return-v4-fee-tax";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferFeeTaxLegs {
    pub currency: String,
    pub debit_principal: D,
    pub credit_principal: D,
    pub debit_fee: D,
    pub debit_tax: D,
    pub debit_fee_tax: D,
    pub internal_total: D,
    pub account_total: D,
}
/// Exact same-currency transfer accounting seam: principal moves internally once;
/// fee and tax remain a single explicit debit-side account cost.
pub fn transfer_fee_tax_legs(currency: &str, amount: D, fee: D, tax: D) -> Result<TransferFeeTaxLegs> {
    if currency.len()!=3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) || amount.decimal().is_sign_negative() || amount.decimal().is_zero() || fee.decimal().is_sign_negative() || tax.decimal().is_sign_negative() { return Err(err("invalid_same_currency_transfer_fee_tax_legs")); }
    let zero: D = "0".parse().map_err(|_| err("invalid_same_currency_transfer_fee_tax_legs"))?;
    let debit_principal=zero.checked_sub_exact(amount).map_err(|_| err("transfer_decimal_overflow"))?;
    let debit_fee=zero.checked_sub_exact(fee).map_err(|_| err("transfer_decimal_overflow"))?;
    let debit_tax=zero.checked_sub_exact(tax).map_err(|_| err("transfer_decimal_overflow"))?;
    let debit_fee_tax=debit_fee.checked_add_exact(debit_tax).map_err(|_| err("transfer_decimal_overflow"))?;
    let internal_total=debit_principal.checked_add_exact(amount).map_err(|_| err("transfer_decimal_overflow"))?;
    let account_total=internal_total.checked_add_exact(debit_fee_tax).map_err(|_| err("transfer_decimal_overflow"))?;
    Ok(TransferFeeTaxLegs{currency:currency.into(),debit_principal,credit_principal:amount,debit_fee,debit_tax,debit_fee_tax,internal_total,account_total})
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowRef {
    pub owner: String,
    pub account: String,
    pub currency: String,
    pub event_id: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservedFlow {
    pub reference: FlowRef,
    pub snapshot_id: String,
    pub step: CashStep,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitPoint {
    pub id: String,
    pub role: ValuationRole,
    pub at: BusinessPoint,
    pub native_amount: D,
    pub report_amount: D,
    pub confirmed_by: String,
    pub recorded_ms: i64,
    pub evidence: Evidence,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitAsset {
    pub id: String,
    pub currency: String,
    pub zero_taxes_confirmed: bool,
    pub evidence: String,
    pub points: Vec<TransitPoint>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairRequest {
    pub portfolio: AggregateRequest,
    pub debit: FlowRef,
    pub credit: FlowRef,
    pub settled: bool,
    pub zero_fees_confirmed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_tax_legs: Option<TransferFeeTaxLegs>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transit: Option<TransitAsset>,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferMatch {
    pub request: PairRequest,
    pub debit: ObservedFlow,
    pub credit: ObservedFlow,
    pub settlement_fx: Conversion,
    pub debit_reporting_fx: Conversion,
    pub credit_reporting_fx: Conversion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_tax_reporting_fx: Option<Conversion>,
    pub input_fingerprint: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmTransfer {
    pub id: String,
    pub pair: PairRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferApproval {
    pub command: ConfirmTransfer,
    pub confirmed_by: String,
    pub matched: TransferMatch,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferRevisionRequest {
    pub owner: String,
    pub revoke_approval_id: String,
    pub replacement: Option<ConfirmTransfer>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferRevisionPreview {
    pub request: TransferRevisionRequest,
    pub revoked: TransferApproval,
    pub replacement: Option<TransferApproval>,
    pub input_fingerprint: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmTransferRevision {
    pub id: String,
    pub request: TransferRevisionRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferRevision {
    pub command: ConfirmTransferRevision,
    pub confirmed_by: String,
    pub preview: TransferRevisionPreview,
}
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ReturnError(pub String);
type Result<T> = std::result::Result<T, ReturnError>;
fn err(s: &str) -> ReturnError {
    ReturnError(s.into())
}
fn zero() -> D {
    "0".parse().unwrap()
}
fn neg(v: D) -> Result<D> {
    zero()
        .checked_sub_exact(v)
        .map_err(|_| err("decimal_limit"))
}
fn sum(v: &[D]) -> Result<D> {
    D::checked_sum_exact(v).map_err(|_| err("decimal_limit"))
}
fn conversion(
    q: &AggregateRequest,
    i: &AggregateInputs,
    base: &str,
    quote: &str,
    amount: D,
    at: i64,
) -> Result<Conversion> {
    let c = fx_reporting::convert(
        &i.fx,
        &ConversionRequest {
            owner: q.owner.clone(),
            base: base.into(),
            quote: quote.into(),
            amount,
            at_ms: at,
            known_ms: q.known_ms,
            max_age_ms: q.max_fx_age_ms,
        },
    );
    if c.amount.is_none() {
        return Err(err(c.issue.as_deref().unwrap_or("direct_fx_unavailable")));
    }
    Ok(c)
}
fn account_view(
    q: &AggregateRequest,
    i: &AggregateInputs,
    transit_boundary: bool,
) -> Result<AggregateReport> {
    let r = portfolio_aggregation::aggregate(q, i).map_err(|_| err("invalid_account_scope"))?;
    let account_returns_are_usable = transit_boundary
        && r.members.iter().all(|m| {
            m.issues.is_empty()
                || m.issues == ["account_values_or_returns_unavailable"]
                    && m.converted.as_ref().is_some_and(|report| {
                        report.issues.is_empty()
                            && report.returns.iter().all(|v| {
                                v.issue.is_none()
                                    && v.report_money_pnl.is_some()
                                    && matches!(v.twr, StrictTwrStatus::Certified { .. })
                                    && matches!(
                                        v.xirr.status,
                                        StrictXirrStatus::NotAvailable { .. }
                                    )
                            })
                    })
        });
    let allowed_issue = |s: &str| {
        s == "portfolio_transfer_boundary_unknown"
            || account_returns_are_usable && s.ends_with(":account_values_or_returns_unavailable")
    };
    if r.issues.iter().any(|s| !allowed_issue(s)) {
        return Err(err(&format!(
            "account_boundary_unavailable:{}",
            r.issues.join("|")
        )));
    }
    Ok(r)
}
fn observed(r: &AggregateReport) -> Result<Vec<ObservedFlow>> {
    let mut out = vec![];
    for m in &r.members {
        let fx = m
            .converted
            .as_ref()
            .ok_or_else(|| err("account_unavailable"))?;
        let s = fx
            .inputs
            .returns
            .first()
            .ok_or_else(|| err("account_return_missing"))?;
        let cash = s.cash.as_ref().ok_or_else(|| err("cash_history_missing"))?;
        for f in &s.spec.analysis.flows {
            if f.kind == FlowKind::Uncertain {
                return Err(err("account_flow_uncertain"));
            }
            if f.kind == FlowKind::External {
                let step = cash
                    .steps
                    .iter()
                    .find(|v| v.event_id == f.event_id)
                    .ok_or_else(|| err("active_cash_flow_missing"))?;
                out.push(ObservedFlow {
                    reference: FlowRef {
                        owner: m.selection.context.owner.clone(),
                        account: m.selection.context.account.clone(),
                        currency: m.selection.context.currency.clone(),
                        event_id: f.event_id.clone(),
                    },
                    snapshot_id: m.selection.fx_snapshot_id.clone(),
                    step: step.clone(),
                });
            }
        }
    }
    if out.len() > 64 {
        return Err(err("portfolio_flow_limit"));
    }
    Ok(out)
}
pub fn preview_transfer(i: &AggregateInputs, q: &PairRequest) -> Result<TransferMatch> {
    if !q.settled
        || q.evidence.trim().is_empty()
        || q.evidence.len() > 2048
    {
        return Err(err("transfer_status_or_fee_basis_unknown"));
    }
    if q.debit.owner != q.portfolio.owner
        || q.credit.owner != q.portfolio.owner
        || q.debit.account == q.credit.account
        || q.debit == q.credit
    {
        return Err(err("transfer_owner_or_account_mismatch"));
    }
    let r = account_view(&q.portfolio, i, q.transit.is_some())?;
    let flows = observed(&r)?;
    let debit = flows
        .iter()
        .find(|v| v.reference == q.debit)
        .cloned()
        .ok_or_else(|| err("transfer_debit_missing"))?;
    let credit = flows
        .iter()
        .find(|v| v.reference == q.credit)
        .cloned()
        .ok_or_else(|| err("transfer_credit_missing"))?;
    validate_leg_order(&debit,&credit)?;
    let cross_day = debit.step.at.effective_ms < credit.step.at.effective_ms;
    match (&q.transit, cross_day) {
        (None, true) => return Err(err("transfer_transit_required")),
        (Some(_), false) => return Err(err("transfer_transit_not_applicable")),
        (Some(t), true)
            if !valid_id(&t.id)
                || t.currency != q.debit.currency
                || !t.zero_taxes_confirmed
                || t.evidence.trim().is_empty()
                || t.evidence.len() > 2048
                || t.points.is_empty()
                || t.points.len() > 130 =>
        {
            return Err(err("transfer_transit_invalid"));
        }
        _ => {}
    }
    let amount = match &q.fee_tax_legs {
        None if q.zero_fees_confirmed => neg(debit.step.amount)?,
        None => return Err(err("transfer_status_or_fee_basis_unknown")),
        Some(legs) => {
            if legs.currency != q.debit.currency {
                return Err(err("transfer_fee_tax_currency_mismatch"));
            }
            let fee = neg(legs.debit_fee)?;
            let tax = neg(legs.debit_tax)?;
            let expected = transfer_fee_tax_legs(
                &q.debit.currency,
                legs.credit_principal,
                fee,
                tax,
            )?;
            if (expected.debit_fee_tax == zero()) != q.zero_fees_confirmed {
                return Err(err("transfer_status_or_fee_basis_unknown"));
            }
            if &expected != legs
                || debit.step.amount
                    != expected
                        .debit_principal
                        .checked_add_exact(expected.debit_fee_tax)
                        .map_err(|_| err("transfer_decimal_overflow"))?
            {
                return Err(err("transfer_fee_tax_legs_invalid"));
            }
            if expected.debit_fee_tax != zero() && q.transit.is_some() {
                return Err(err("transfer_transit_fee_tax_unsupported"));
            }
            expected.credit_principal
        }
    };
    let debit_at = debit.step.at.effective_ms;
    let credit_at = credit.step.at.effective_ms;
    let settlement_fx = conversion(
        &q.portfolio,
        i,
        &q.debit.currency,
        &q.credit.currency,
        amount,
        credit_at,
    )?;
    if settlement_fx.amount != Some(credit.step.amount) {
        return Err(err("transfer_amount_currency_or_fx_mismatch"));
    }
    let debit_reporting_fx = conversion(
        &q.portfolio,
        i,
        &q.debit.currency,
        &q.portfolio.report_currency,
        amount,
        debit_at,
    )?;
    let credit_reporting_fx = conversion(
        &q.portfolio,
        i,
        &q.credit.currency,
        &q.portfolio.report_currency,
        credit.step.amount,
        credit_at,
    )?;
    if !cross_day && debit_reporting_fx.amount != credit_reporting_fx.amount {
        return Err(err("transfer_reporting_fx_not_conservative"));
    }
    let fee_tax_reporting_fx = q.fee_tax_legs.as_ref().and_then(|legs| {
        (legs.debit_fee_tax != zero()).then(|| {
            conversion(
                &q.portfolio,
                i,
                &legs.currency,
                &q.portfolio.report_currency,
                legs.debit_fee_tax,
                debit_at,
            )
        })
    }).transpose()?;
    let version = if fee_tax_reporting_fx.is_some() {
        FEE_TAX_VERSION
    } else if cross_day {
        TRANSIT_VERSION
    } else {
        VERSION
    };
    let input_fingerprint = if let Some(fee_tax_reporting_fx) = &fee_tax_reporting_fx {
        fingerprint(&(
            version,
            q,
            &debit,
            &credit,
            &settlement_fx,
            &debit_reporting_fx,
            &credit_reporting_fx,
            fee_tax_reporting_fx,
        ))
    } else {
        fingerprint(&(
            version,
            q,
            &debit,
            &credit,
            &settlement_fx,
            &debit_reporting_fx,
            &credit_reporting_fx,
        ))
    };
    Ok(TransferMatch {
        request: q.clone(),
        debit,
        credit,
        settlement_fx,
        debit_reporting_fx,
        credit_reporting_fx,
        fee_tax_reporting_fx,
        input_fingerprint,
    })
}
fn confirm_transfer_with_fee_tax_policy(
    i: &AggregateInputs,
    c: &ConfirmTransfer,
    actor: &ProjectionActor,
    allow_legacy_implicit_zero_fee_tax: bool,
) -> Result<TransferApproval> {
    if !matches!(actor,ProjectionActor::Human{user_id} if user_id==&c.pair.portfolio.owner) {
        return Err(err("human_required"));
    }
    if !valid_id(&c.id)
        || c.reason.trim().is_empty()
        || c.reason.len() > 2048
        || !(c.pair.portfolio.known_ms..=MAX_TIME_MS).contains(&c.confirmed_ms)
        || i.members.iter().any(|m| {
            m.snapshot
                .as_ref()
                .is_some_and(|s| s.confirmed_ms > c.confirmed_ms)
        })
    {
        return Err(err("invalid_transfer_confirmation"));
    }
    if !allow_legacy_implicit_zero_fee_tax && c.pair.fee_tax_legs.is_none() {
        return Err(err("transfer_fee_tax_legs_required"));
    }
    let matched = preview_transfer(i, &c.pair)?;
    if matched.input_fingerprint != c.expected_fingerprint {
        return Err(err("stale_transfer_confirmation"));
    }
    Ok(TransferApproval {
        command: c.clone(),
        confirmed_by: c.pair.portfolio.owner.clone(),
        matched,
    })
}
pub fn confirm_transfer(
    i: &AggregateInputs,
    c: &ConfirmTransfer,
    actor: &ProjectionActor,
) -> Result<TransferApproval> {
    confirm_transfer_with_fee_tax_policy(i, c, actor, false)
}
/// Replays a persisted confirmation from before `fee_tax_legs` was added.
/// Missing legs are only accepted here as the legacy zero-fee/zero-tax form.
pub fn validate_existing_transfer(
    i: &AggregateInputs,
    c: &ConfirmTransfer,
    actor: &ProjectionActor,
) -> Result<TransferApproval> {
    confirm_transfer_with_fee_tax_policy(i, c, actor, true)
}
fn pair_conflicts(a: &PairRequest, b: &PairRequest) -> bool {
    [&a.debit, &a.credit]
        .into_iter()
        .any(|x| [&b.debit, &b.credit].contains(&x))
}
fn preview_revision_from_active(
    i: &AggregateInputs,
    active: &[TransferApproval],
    used_ids: &BTreeSet<String>,
    q: &TransferRevisionRequest,
    allow_legacy_implicit_zero_fee_tax: bool,
) -> Result<TransferRevisionPreview> {
    if !valid_id(&q.owner) || !valid_id(&q.revoke_approval_id) {
        return Err(err("invalid_transfer_revision_request"));
    }
    let revoked = active
        .iter()
        .find(|a| a.command.id == q.revoke_approval_id && a.confirmed_by == q.owner)
        .cloned()
        .ok_or_else(|| err("transfer_revision_target_not_active"))?;
    let replacement = if let Some(command) = &q.replacement {
        if used_ids.contains(&command.id)
            || command.pair.portfolio.owner != q.owner
            || command.pair.portfolio != revoked.command.pair.portfolio
            || command.confirmed_ms <= revoked.command.confirmed_ms
        {
            return Err(err("invalid_transfer_replacement"));
        }
        let approval = confirm_transfer_with_fee_tax_policy(
            i,
            command,
            &ProjectionActor::Human {
                user_id: q.owner.clone(),
            },
            allow_legacy_implicit_zero_fee_tax,
        )?;
        if active
            .iter()
            .filter(|a| a.command.id != revoked.command.id)
            .any(|a| pair_conflicts(&a.command.pair, &approval.command.pair))
        {
            return Err(err("active_transfer_leg_conflict"));
        }
        Some(approval)
    } else {
        None
    };
    let input_fingerprint = fingerprint(&(
        REVISION_VERSION,
        q,
        &revoked,
        &replacement,
        active.iter().map(|a| &a.command.id).collect::<Vec<_>>(),
    ));
    Ok(TransferRevisionPreview {
        request: q.clone(),
        revoked,
        replacement,
        input_fingerprint,
    })
}
fn resolve_active(
    i: &AggregateInputs,
    approvals: &[TransferApproval],
    revisions: &[TransferRevision],
) -> Result<(Vec<TransferApproval>, BTreeSet<String>)> {
    let mut active = vec![];
    let mut used_ids = BTreeSet::new();
    for approval in approvals {
        if !used_ids.insert(approval.command.id.clone())
            || validate_existing_transfer(
                i,
                &approval.command,
                &ProjectionActor::Human {
                    user_id: approval.confirmed_by.clone(),
                },
            )? != *approval
            || active
                .iter()
                .any(|a: &TransferApproval| pair_conflicts(&a.command.pair, &approval.command.pair))
        {
            return Err(err("invalid_or_conflicting_transfer_history"));
        }
        active.push(approval.clone());
    }
    for revision in revisions {
        let command = &revision.command;
        if !used_ids.insert(command.id.clone())
            || revision.confirmed_by != command.request.owner
            || !valid_id(&command.id)
            || command.reason.trim().is_empty()
            || command.reason.len() > 2048
        {
            return Err(err("invalid_transfer_revision"));
        }
        let preview = preview_revision_from_active(i, &active, &used_ids, &command.request, true)?;
        if preview != revision.preview
            || preview.input_fingerprint != command.expected_fingerprint
            || command.confirmed_ms < preview.revoked.command.pair.portfolio.known_ms
            || command.confirmed_ms <= preview.revoked.command.confirmed_ms
            || command.confirmed_ms > MAX_TIME_MS
            || command
                .request
                .replacement
                .as_ref()
                .is_some_and(|c| c.confirmed_ms != command.confirmed_ms)
        {
            return Err(err("invalid_or_stale_transfer_revision"));
        }
        active.retain(|a| a.command.id != command.request.revoke_approval_id);
        if let Some(replacement) = &preview.replacement {
            if !used_ids.insert(replacement.command.id.clone()) {
                return Err(err("duplicate_transfer_history_id"));
            }
            active.push(replacement.clone());
        }
    }
    Ok((active, used_ids))
}
pub fn active_transfer_approvals(
    i: &AggregateInputs,
    approvals: &[TransferApproval],
    revisions: &[TransferRevision],
) -> Result<Vec<TransferApproval>> {
    resolve_active(i, approvals, revisions).map(|v| v.0)
}
pub fn preview_transfer_revision(
    i: &AggregateInputs,
    approvals: &[TransferApproval],
    revisions: &[TransferRevision],
    q: &TransferRevisionRequest,
) -> Result<TransferRevisionPreview> {
    let (active, used_ids) = resolve_active(i, approvals, revisions)?;
    preview_revision_from_active(i, &active, &used_ids, q, false)
}
pub fn confirm_transfer_revision(
    i: &AggregateInputs,
    approvals: &[TransferApproval],
    revisions: &[TransferRevision],
    c: &ConfirmTransferRevision,
    actor: &ProjectionActor,
) -> Result<TransferRevision> {
    if !matches!(actor,ProjectionActor::Human{user_id} if user_id==&c.request.owner) {
        return Err(err("human_required"));
    }
    let (active, used_ids) = resolve_active(i, approvals, revisions)?;
    let preview = preview_revision_from_active(i, &active, &used_ids, &c.request, false)?;
    if !valid_id(&c.id)
        || used_ids.contains(&c.id)
        || c.reason.trim().is_empty()
        || c.reason.len() > 2048
        || c.confirmed_ms <= preview.revoked.command.confirmed_ms
        || c.confirmed_ms < preview.revoked.command.pair.portfolio.known_ms
        || c.confirmed_ms > MAX_TIME_MS
        || c.request
            .replacement
            .as_ref()
            .is_some_and(|r| r.id == c.id || r.confirmed_ms != c.confirmed_ms)
        || c.expected_fingerprint != preview.input_fingerprint
    {
        return Err(err("invalid_or_stale_transfer_revision"));
    }
    Ok(TransferRevision {
        command: c.clone(),
        confirmed_by: c.request.owner.clone(),
        preview,
    })
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BoundaryKind {
    External,
    Internal { approval_id: String },
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowDisposition {
    pub reference: FlowRef,
    pub kind: BoundaryKind,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountValue {
    pub context: AccountContext,
    pub value: D,
    pub recorded_ms: i64,
    pub confirmed_by: String,
    pub evidence: Evidence,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridPoint {
    pub id: String,
    pub role: ValuationRole,
    pub at: BusinessPoint,
    pub values: Vec<AccountValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioReturnRequest {
    pub portfolio: AggregateRequest,
    pub flows: Vec<FlowDisposition>,
    pub approval_ids: Vec<String>,
    pub grid: Vec<GridPoint>,
    pub boundary_evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioReturnInputs {
    pub accounts: AggregateInputs,
    pub approvals: Vec<TransferApproval>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revisions: Vec<TransferRevision>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortfolioReturnStatus {
    Certified,
    NotAvailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConvertedGrid {
    pub source: GridPoint,
    pub conversions: Vec<Conversion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transit: Vec<ConvertedTransit>,
    pub total: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConvertedTransit {
    pub approval_id: String,
    pub source: TransitPoint,
    pub conversion: Conversion,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioReturnReport {
    pub version: String,
    pub request: PortfolioReturnRequest,
    pub inputs: PortfolioReturnInputs,
    pub portfolio: Option<AggregateReport>,
    pub converted_grid: Vec<ConvertedGrid>,
    pub money_pnl: Option<D>,
    pub twr: StrictTwrStatus,
    pub xirr: StrictXirrResult,
    pub solver_diagnostic: Option<StrictXirrStatus>,
    pub status: PortfolioReturnStatus,
    pub issues: Vec<String>,
    pub writes_financial_facts: bool,
    pub input_fingerprint: String,
}

fn contribution_grid<'a>(
    report: &'a PortfolioReturnReport,
    role: &ValuationRole,
) -> Result<&'a ConvertedGrid> {
    report
        .converted_grid
        .iter()
        .find(|grid| &grid.source.role == role)
        .ok_or_else(|| err("contribution_grid_point_missing"))
}

fn contribution_amount(grid: &ConvertedGrid, context: &AccountContext) -> Result<D> {
    let index = grid
        .source
        .values
        .iter()
        .position(|value| &value.context == context)
        .ok_or_else(|| err("contribution_grid_account_missing"))?;
    grid.conversions
        .get(index)
        .and_then(|conversion| conversion.amount)
        .ok_or_else(|| err("contribution_fx_unavailable"))
}

/// Adapts a certified, frozen portfolio grid into account-level money contributions.
/// It deliberately does not claim security, sector, factor, or decision attribution.
pub fn account_money_contribution(report: &PortfolioReturnReport) -> Result<ContributionReport> {
    if report.status != PortfolioReturnStatus::Certified {
        return Err(err("contribution_portfolio_return_not_certified"));
    }
    let portfolio = report
        .portfolio
        .as_ref()
        .ok_or_else(|| err("contribution_portfolio_missing"))?;
    let opening = contribution_grid(report, &ValuationRole::Opening)?;
    let closing = contribution_grid(report, &ValuationRole::Closing)?;
    if opening.source.at.effective_ms >= closing.source.at.effective_ms {
        return Err(err("contribution_interval_invalid"));
    }
    let mut components = Vec::with_capacity(portfolio.members.len());
    for member in &portfolio.members {
        let context = &member.selection.context;
        let mut external_flows = vec![];
        for flow in &report.request.flows {
            let BoundaryKind::External = flow.kind else { continue };
            if flow.reference.owner != context.owner
                || flow.reference.account != context.account
                || flow.reference.currency != context.currency
            {
                continue;
            }
            let before = contribution_grid(
                report,
                &ValuationRole::BeforeFlow {
                    event_id: flow.reference.event_id.clone(),
                },
            )?;
            let after = contribution_grid(
                report,
                &ValuationRole::AfterFlow {
                    event_id: flow.reference.event_id.clone(),
                },
            )?;
            if before.source.at != after.source.at {
                return Err(err("contribution_flow_grid_time_mismatch"));
            }
            let amount = contribution_amount(after, context)?
                .checked_sub_exact(contribution_amount(before, context)?)
                .map_err(|_| err("contribution_decimal_limit"))?;
            external_flows.push(FrozenExternalFlow {
                flow_id: flow.reference.event_id.clone(),
                at_ms: before.source.at.effective_ms,
                report_currency: report.request.portfolio.report_currency.clone(),
                amount,
            });
        }
        components.push(ContributionComponent {
            component_id: context.account.clone(),
            opening: Some(FrozenValue {
                snapshot_id: opening.source.id.clone(),
                at_ms: opening.source.at.effective_ms,
                report_currency: report.request.portfolio.report_currency.clone(),
                amount: contribution_amount(opening, context)?,
            }),
            closing: Some(FrozenValue {
                snapshot_id: closing.source.id.clone(),
                at_ms: closing.source.at.effective_ms,
                report_currency: report.request.portfolio.report_currency.clone(),
                amount: contribution_amount(closing, context)?,
            }),
            external_flows,
        });
    }
    let output = contribution_attribution::calculate(&ContributionRequest {
        owner: report.request.portfolio.owner.clone(),
        report_currency: report.request.portfolio.report_currency.clone(),
        from_ms: opening.source.at.effective_ms,
        to_ms: closing.source.at.effective_ms,
        components,
    });
    if output.status != ContributionStatus::Certified
        || output.total_money_contribution != report.money_pnl
    {
        return Err(err("contribution_total_mismatch"));
    }
    Ok(output)
}
pub(crate) struct BoundaryProof(String);
impl BoundaryProof {
    pub(crate) fn matches(&self, q: &AggregateRequest, i: &AggregateInputs) -> bool {
        self.0 == fingerprint(&(q, i))
    }
}
struct Cluster {
    id: String,
    at: BusinessPoint,
    legs: Vec<ObservedFlow>,
    external: bool,
    internal_cost: D,
}
fn boundary(
    q: &PortfolioReturnRequest,
    i: &PortfolioReturnInputs,
    flows: &[ObservedFlow],
) -> Result<(BoundaryProof, Vec<Cluster>, Vec<TransferApproval>)> {
    if q.boundary_evidence.trim().is_empty()
        || q.boundary_evidence.len() > 2048
        || q.flows.len() != flows.len()
        || q.approval_ids.len() > 32
    {
        return Err(err("portfolio_flow_boundary_incomplete"));
    }
    let mut classified = BTreeMap::new();
    for f in &q.flows {
        if !flows.iter().any(|v| v.reference == f.reference)
            || classified.insert(f.reference.clone(), &f.kind).is_some()
        {
            return Err(err("portfolio_flow_duplicate_or_unknown"));
        }
    }
    let ids: BTreeSet<_> = q.approval_ids.iter().collect();
    let active =
        active_transfer_approvals(&i.accounts, &i.approvals, &i.revisions).map_err(|_| {
            if i.revisions.is_empty() {
                err("transfer_approval_invalid_or_stale")
            } else {
                err("transfer_revision_invalid_or_stale")
            }
        })?;
    if ids.len() != q.approval_ids.len() || active.len() != ids.len() {
        return Err(err("transfer_approval_missing_or_duplicate"));
    }
    let mut approvals = BTreeMap::new();
    for a in &active {
        if !ids.contains(&a.command.id)
            || a.command.pair.portfolio != q.portfolio
            || approvals.insert(&a.command.id, a).is_some()
            || validate_existing_transfer(
                &i.accounts,
                &a.command,
                &ProjectionActor::Human {
                    user_id: q.portfolio.owner.clone(),
                },
            )? != *a
        {
            return Err(err("transfer_approval_invalid_or_stale"));
        }
    }
    if !approvals.is_empty()
        && matches!(
            q.portfolio.boundary,
            TransferBoundary::NoInternalTransfers { .. }
        )
    {
        return Err(err("contradictory_transfer_boundary"));
    }
    let mut used = BTreeSet::new();
    let mut clusters = vec![];
    for f in flows {
        match classified
            .get(&f.reference)
            .ok_or_else(|| err("unclassified_portfolio_flow"))?
        {
            BoundaryKind::External => clusters.push(Cluster {
                id: f.reference.event_id.clone(),
                at: f.step.at.clone(),
                legs: vec![f.clone()],
                external: true,
                internal_cost: zero(),
            }),
            BoundaryKind::Unknown => return Err(err("portfolio_flow_boundary_unknown")),
            BoundaryKind::Internal { approval_id } => {
                let a = approvals
                    .get(approval_id)
                    .ok_or_else(|| err("transfer_approval_missing"))?;
                let m = &a.matched;
                if f.reference != m.debit.reference && f.reference != m.credit.reference {
                    return Err(err("transfer_leg_not_in_approval"));
                }
                for leg in [&m.debit.reference, &m.credit.reference] {
                    if !matches!(classified.get(leg),Some(BoundaryKind::Internal{approval_id:id}) if id==approval_id)
                    {
                        return Err(err("partial_transfer_matching"));
                    }
                }
                if f.reference == m.debit.reference {
                    if !used.insert(approval_id) {
                        return Err(err("duplicate_transfer_match"));
                    }
                    if m.debit.step.at == m.credit.step.at {
                        clusters.push(Cluster {
                            id: m.debit.reference.event_id.clone(),
                            at: m.debit.step.at.clone(),
                            legs: vec![m.debit.clone(), m.credit.clone()],
                            external: false,
                            internal_cost: m
                                .fee_tax_reporting_fx
                                .as_ref()
                                .and_then(|v| v.amount)
                                .unwrap_or(zero()),
                        });
                    } else {
                        clusters.push(Cluster {
                            id: m.debit.reference.event_id.clone(),
                            at: m.debit.step.at.clone(),
                            legs: vec![m.debit.clone()],
                            external: false,
                            internal_cost: zero(),
                        });
                        clusters.push(Cluster {
                            id: m.credit.reference.event_id.clone(),
                            at: m.credit.step.at.clone(),
                            legs: vec![m.credit.clone()],
                            external: false,
                            internal_cost: zero(),
                        });
                    }
                }
            }
        }
    }
    if used.len() != approvals.len() {
        return Err(err("unused_transfer_approval"));
    }
    clusters.sort_by_key(|v| (v.at.effective_ms, v.at.order));
    if clusters.windows(2).any(|v| v[0].at == v[1].at) {
        return Err(err("portfolio_same_point_flow_order_unknown"));
    }
    Ok((
        BoundaryProof(fingerprint(&(&q.portfolio, &i.accounts))),
        clusters,
        active,
    ))
}
fn point_key(p: &BusinessPoint) -> (i64, u32) {
    (p.effective_ms, p.order)
}
fn transit_grid(
    q: &PortfolioReturnRequest,
    i: &PortfolioReturnInputs,
    approvals: &[TransferApproval],
) -> Result<BTreeMap<ValuationRole, Vec<ConvertedTransit>>> {
    let mut out: BTreeMap<ValuationRole, Vec<ConvertedTransit>> = BTreeMap::new();
    for approval in approvals {
        let matched = &approval.matched;
        let Some(asset) = &matched.request.transit else {
            continue;
        };
        let start = point_key(&matched.debit.step.at);
        let end = point_key(&matched.credit.step.at);
        let expected: Vec<_> = q
            .grid
            .iter()
            .filter(|g| {
                g.at.order_domain == matched.debit.step.at.order_domain
                    && point_key(&g.at) >= start
                    && point_key(&g.at) <= end
            })
            .collect();
        if expected.len() != asset.points.len() {
            return Err(err("transit_grid_incomplete"));
        }
        let mut ids = BTreeSet::new();
        let mut roles = BTreeSet::new();
        let amount = neg(matched.debit.step.amount)?;
        for g in expected {
            let p = asset
                .points
                .iter()
                .find(|p| p.role == g.role)
                .ok_or_else(|| err("transit_grid_incomplete"))?;
            if p.at != g.at
                || !valid_id(&p.id)
                || !ids.insert(&p.id)
                || !roles.insert(&p.role)
                || p.confirmed_by != q.portfolio.owner
                || p.recorded_ms < p.at.effective_ms
                || p.recorded_ms > q.portfolio.known_ms
                || p.native_amount.decimal() < rust_decimal::Decimal::ZERO
                || p.report_amount.decimal() < rust_decimal::Decimal::ZERO
                || p.evidence.validate().is_err()
            {
                return Err(err("transit_value_unconfirmed_or_invalid"));
            }
            let before_debit = p.role
                == (ValuationRole::BeforeFlow {
                    event_id: matched.debit.reference.event_id.clone(),
                });
            let after_credit = p.role
                == (ValuationRole::AfterFlow {
                    event_id: matched.credit.reference.event_id.clone(),
                });
            let expected_native = if before_debit || after_credit {
                zero()
            } else {
                amount
            };
            if p.native_amount != expected_native {
                return Err(err("transit_native_value_mismatch"));
            }
            let converted = conversion(
                &q.portfolio,
                &i.accounts,
                &asset.currency,
                &q.portfolio.report_currency,
                p.native_amount,
                p.at.effective_ms,
            )?;
            if converted.amount != Some(p.report_amount) {
                return Err(err("transit_report_value_mismatch"));
            }
            out.entry(p.role.clone())
                .or_default()
                .push(ConvertedTransit {
                    approval_id: approval.command.id.clone(),
                    source: p.clone(),
                    conversion: converted,
                });
        }
    }
    Ok(out)
}
fn grid(
    q: &PortfolioReturnRequest,
    i: &PortfolioReturnInputs,
    r: &AggregateReport,
    clusters: &[Cluster],
    approvals: &[TransferApproval],
) -> Result<Vec<ConvertedGrid>> {
    if q.grid.len() != 2 + 2 * clusters.len() || q.grid.len() > 130 {
        return Err(err("portfolio_grid_incomplete"));
    }
    let expected: BTreeSet<_> = std::iter::once(ValuationRole::Opening)
        .chain(std::iter::once(ValuationRole::Closing))
        .chain(clusters.iter().flat_map(|c| {
            [
                ValuationRole::BeforeFlow {
                    event_id: c.id.clone(),
                },
                ValuationRole::AfterFlow {
                    event_id: c.id.clone(),
                },
            ]
        }))
        .collect();
    let mut roles = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut out = vec![];
    let transit = transit_grid(q, i, approvals)?;
    let domain = &r.inputs.members[0]
        .snapshot
        .as_ref()
        .ok_or_else(|| err("account_missing"))?
        .report
        .inputs
        .returns[0]
        .spec
        .analysis
        .balance
        .from
        .order_domain;
    for g in &q.grid {
        if !valid_id(&g.id)
            || !ids.insert(&g.id)
            || !expected.contains(&g.role)
            || !roles.insert(g.role.clone())
            || g.values.len() != r.members.len()
            || g.at.order_domain != *domain
        {
            return Err(err("portfolio_grid_scope_or_duplicate"));
        }
        let cluster = match &g.role {
            ValuationRole::BeforeFlow { event_id } | ValuationRole::AfterFlow { event_id } => Some(
                clusters
                    .iter()
                    .find(|c| &c.id == event_id)
                    .ok_or_else(|| err("grid_flow_missing"))?,
            ),
            _ => None,
        };
        if let Some(c) = cluster
            && g.at != c.at
        {
            return Err(err("grid_flow_date_mismatch"));
        }
        let mut accounts = BTreeSet::new();
        let mut conversions = vec![];
        for v in &g.values {
            if v.context.owner != q.portfolio.owner
                || v.confirmed_by != q.portfolio.owner
                || v.recorded_ms < g.at.effective_ms
                || v.recorded_ms > q.portfolio.known_ms
                || v.value.decimal() < rust_decimal::Decimal::ZERO
                || v.evidence.validate().is_err()
                || !accounts.insert(&v.context.account)
            {
                return Err(err("grid_value_unconfirmed_or_invalid"));
            }
            let m = r
                .members
                .iter()
                .find(|m| m.selection.context == v.context)
                .ok_or_else(|| err("grid_account_missing_or_foreign"))?;
            let source = &m.converted.as_ref().unwrap().inputs.returns[0]
                .spec
                .analysis;
            let own_role = match &g.role {
                ValuationRole::Opening => Some(ValuationRole::Opening),
                ValuationRole::Closing => Some(ValuationRole::Closing),
                ValuationRole::BeforeFlow { .. } | ValuationRole::AfterFlow { .. } => cluster
                    .and_then(|c| {
                        c.legs
                            .iter()
                            .find(|l| l.reference.account == v.context.account)
                    })
                    .map(|l| {
                        if matches!(g.role, ValuationRole::BeforeFlow { .. }) {
                            ValuationRole::BeforeFlow {
                                event_id: l.reference.event_id.clone(),
                            }
                        } else {
                            ValuationRole::AfterFlow {
                                event_id: l.reference.event_id.clone(),
                            }
                        }
                    }),
            };
            if let Some(role) = own_role {
                let value = source
                    .valuations
                    .iter()
                    .find(|v| v.role == role)
                    .ok_or_else(|| err("account_flow_valuation_missing"))?;
                if value.value != v.value || value.at != g.at {
                    return Err(err("grid_native_source_mismatch"));
                }
            }
            conversions.push(conversion(
                &q.portfolio,
                &i.accounts,
                &v.context.currency,
                &q.portfolio.report_currency,
                v.value,
                g.at.effective_ms,
            )?);
        }
        let transit = transit.get(&g.role).cloned().unwrap_or_default();
        let total = sum(&conversions
            .iter()
            .map(|c| c.amount.unwrap())
            .chain(transit.iter().map(|v| v.source.report_amount))
            .collect::<Vec<_>>())?;
        out.push(ConvertedGrid {
            source: g.clone(),
            conversions,
            transit,
            total,
        });
    }
    for c in clusters {
        let before = out
            .iter()
            .find(|g| {
                g.source.role
                    == (ValuationRole::BeforeFlow {
                        event_id: c.id.clone(),
                    })
            })
            .unwrap();
        let after = out
            .iter()
            .find(|g| {
                g.source.role
                    == (ValuationRole::AfterFlow {
                        event_id: c.id.clone(),
                    })
            })
            .unwrap();
        for a in &before.source.values {
            let b = after
                .source
                .values
                .iter()
                .find(|b| b.context == a.context)
                .ok_or_else(|| err("grid_account_set_mismatch"))?;
            let delta = c
                .legs
                .iter()
                .find(|l| l.reference.account == a.context.account)
                .map_or(zero(), |l| l.step.amount);
            if sum(&[a.value, delta])? != b.value {
                return Err(err("grid_cash_flow_conservation_mismatch"));
            }
        }
        if !c.external && sum(&[before.total, c.internal_cost])? != after.total {
            return Err(err(if c.internal_cost == zero() {
                "internal_transfer_portfolio_value_mismatch"
            } else {
                "internal_transfer_portfolio_cost_mismatch"
            }));
        }
    }
    out.sort_by(|a, b| a.source.role.cmp(&b.source.role));
    Ok(out)
}
pub fn calculate(q: &PortfolioReturnRequest, i: &PortfolioReturnInputs) -> PortfolioReturnReport {
    let fee_tax_active = active_transfer_approvals(&i.accounts, &i.approvals, &i.revisions)
        .ok()
        .is_some_and(|active| active.iter().any(|a| a.matched.fee_tax_reporting_fx.is_some()));
    let version = if fee_tax_active {
        FEE_TAX_VERSION
    } else if !i.revisions.is_empty() {
        REVISION_VERSION
    } else if i.approvals.iter().any(|a| a.command.pair.transit.is_some()) {
        TRANSIT_VERSION
    } else {
        VERSION
    };
    let mut out = PortfolioReturnReport {
        version: version.into(),
        request: q.clone(),
        inputs: i.clone(),
        portfolio: None,
        converted_grid: vec![],
        money_pnl: None,
        twr: StrictTwrStatus::NotAvailable {
            reason: "unvalidated".into(),
        },
        xirr: strict_xirr::solve(&[]),
        solver_diagnostic: None,
        status: PortfolioReturnStatus::NotAvailable,
        issues: vec![],
        writes_financial_facts: false,
        input_fingerprint: fingerprint(&(version, q, i)),
    };
    let computed = (|| -> Result<()> {
        let base = account_view(
            &q.portfolio,
            &i.accounts,
            i.approvals.iter().any(|a| a.command.pair.transit.is_some()),
        )?;
        let flows = observed(&base)?;
        let (proof, clusters, approvals) = boundary(q, i, &flows)?;
        let base = portfolio_aggregation::aggregate_proven(&q.portfolio, &i.accounts, &proof)
            .map_err(|_| err("portfolio_boundary_invalid"))?;
        let converted = grid(q, i, &base, &clusters, &approvals)?;
        let mut values = BTreeMap::new();
        for g in &converted {
            values.insert(
                g.source.role.clone(),
                ValuationPoint {
                    id: g.source.id.clone(),
                    role: g.source.role.clone(),
                    at: g.source.at.clone(),
                    value: g.total,
                    confirmed: true,
                    recorded_ms: g.source.values.iter().map(|v| v.recorded_ms).max().unwrap(),
                    evidence: Evidence {
                        source: "derived:confirmed-portfolio-grid".into(),
                        natural_key: g.source.id.clone(),
                        version: version.into(),
                        raw: serde_json::to_vec(&g.source).unwrap(),
                    },
                },
            );
        }
        let start = values
            .get(&ValuationRole::Opening)
            .ok_or_else(|| err("portfolio_opening_missing"))?;
        let end = values
            .get(&ValuationRole::Closing)
            .ok_or_else(|| err("portfolio_closing_missing"))?;
        let mut external = vec![];
        for c in &clusters {
            if c.external {
                let mut f = c.legs[0].step.clone();
                f.amount = conversion(
                    &q.portfolio,
                    &i.accounts,
                    &c.legs[0].reference.currency,
                    &q.portfolio.report_currency,
                    f.amount,
                    f.at.effective_ms,
                )?
                .amount
                .unwrap();
                external.push(f);
            }
        }
        let mut investor = vec![DatedCashFlow {
            day: start.at.effective_ms / 86_400_000,
            amount: neg(start.value)?,
        }];
        let mut pnl = vec![end.value, neg(start.value)?];
        for f in &external {
            investor.push(DatedCashFlow {
                day: f.at.effective_ms / 86_400_000,
                amount: neg(f.amount)?,
            });
            pnl.push(neg(f.amount)?);
        }
        investor.push(DatedCashFlow {
            day: end.at.effective_ms / 86_400_000,
            amount: end.value,
        });
        let refs = values.iter().map(|(k, v)| (k.clone(), v)).collect();
        let twr = strict_returns::exact_twr(
            start.value,
            end,
            &external.iter().collect::<Vec<_>>(),
            &refs,
        );
        let xirr = strict_xirr::solve(&investor);
        out.solver_diagnostic = Some(xirr.status.clone());
        out.portfolio = Some(base);
        out.converted_grid = converted;
        if !matches!(twr, StrictTwrStatus::Certified { .. }) {
            return Err(err("portfolio_twr_not_certified"));
        }
        if !matches!(xirr.status, StrictXirrStatus::Unique { .. }) {
            return Err(err("portfolio_xirr_not_unique_or_not_available"));
        }
        out.money_pnl = Some(sum(&pnl)?);
        out.twr = twr;
        out.xirr = xirr;
        out.status = PortfolioReturnStatus::Certified;
        Ok(())
    })();
    if let Err(e) = computed {
        out.money_pnl = None;
        out.twr = StrictTwrStatus::NotAvailable {
            reason: e.0.clone(),
        };
        out.xirr.status = StrictXirrStatus::NotAvailable {
            reason: e.0.clone(),
        };
        out.issues.push(e.0);
    }
    out
}

pub mod scoped;

fn validate_leg_order(debit:&ObservedFlow,credit:&ObservedFlow)->Result<()> {
    if debit.step.amount.decimal() >= rust_decimal::Decimal::ZERO
        || credit.step.amount.decimal() <= rust_decimal::Decimal::ZERO
        || debit.step.at.order_domain != credit.step.at.order_domain
        || debit.step.at.effective_ms > credit.step.at.effective_ms
        || debit.step.at.effective_ms == credit.step.at.effective_ms
            && debit.step.at.order != credit.step.at.order
    {
        return Err(err("transfer_sign_date_or_order_mismatch"));
    }
    Ok(())
}
/// Validates the existing two cash facts against an explicit nonzero or zero fee/tax decomposition.
/// Identity adapters use this narrow seam rather than duplicating transfer arithmetic.
pub fn validate_fee_tax_pair(
    debit: &ObservedFlow,
    credit: &ObservedFlow,
    legs: &TransferFeeTaxLegs,
) -> Result<TransferFeeTaxLegs> {
    validate_leg_order(debit, credit)?;
    if legs.currency != debit.reference.currency || debit.step.at != credit.step.at {
        return Err(err("transfer_fee_tax_currency_mismatch"));
    }
    let fee = neg(legs.debit_fee)?;
    let tax = neg(legs.debit_tax)?;
    let expected = transfer_fee_tax_legs(
        &debit.reference.currency,
        legs.credit_principal,
        fee,
        tax,
    )?;
    if &expected != legs
        || debit.step.amount
            != expected
                .debit_principal
                .checked_add_exact(expected.debit_fee_tax)
                .map_err(|_| err("transfer_decimal_overflow"))?
        || (debit.reference.currency == credit.reference.currency
            && credit.step.amount != expected.credit_principal)
    {
        return Err(err("transfer_fee_tax_legs_invalid"));
    }
    Ok(expected)
}
/// Identity adapter narrow same-currency settled pair, using the existing transfer ordering owner.
pub fn validate_same_currency_pair(a:&ObservedFlow,b:&ObservedFlow,ac:Option<D>,bc:Option<D>)->Result<()> {
    let (debit,credit)=if a.step.amount.decimal()<rust_decimal::Decimal::ZERO{(a,b)}else{(b,a)};
    validate_leg_order(debit,credit)?;
    if a.reference.owner!=b.reference.owner||a.reference.account==b.reference.account||a.reference.currency!=b.reference.currency||a.step.at!=b.step.at||sum(&[a.step.amount,b.step.amount])?!=zero()||ac.zip(bc).is_none_or(|(a,b)|sum(&[a,b]).ok()!=Some(zero())){return Err(err("same_currency_transfer_not_conservative"))}
    Ok(())
}
