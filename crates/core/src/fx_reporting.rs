//! Strict direct and caller-declared FX-path conversion from fixed-offset market dates.
//! Never searches paths or infers inverses, host time zones, DST rules or calendars.
use crate::{
    accounts::valid_currency_code,
    decimal::DecimalValue as D,
    fx_rates::{FxRateObservation, FxStatus},
    identity::valid_id,
    market_sessions::{self, MarketSessionStatus},
    trade_executions::MAX_TIME_MS,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const LEGACY_VERSION: &str = "strict-fx-reporting-v1";
pub const VERSION: &str = "strict-fx-reporting-v2-fixed-offset-market-date";
pub const PATH_VERSION: &str = "strict-fx-reporting-v3-explicit-multihop-path";
pub const ACTION_MARKET_VALUE_VERSION: &str = "strict-fx-reporting-v4-action-market-value";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxContext {
    pub id: String,
    pub owner: String,
    pub observation_id: String,
    pub timezone: String,
    pub utc_offset_minutes: i16,
    pub market_date: String,
    pub session: MarketSessionStatus,
    pub source: String,
    pub evidence: String,
    pub confirmed_by: String,
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxInputs {
    pub rates: Vec<FxRateObservation>,
    pub contexts: Vec<FxContext>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversionRequest {
    pub owner: String,
    pub base: String,
    pub quote: String,
    pub amount: D,
    pub at_ms: i64,
    pub known_ms: i64,
    pub max_age_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExplicitFxPath {
    pub currencies: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversionStatus {
    NativeCurrency,
    Direct,
    ExplicitPath,
    NotAvailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversionLeg {
    pub base: String,
    pub quote: String,
    pub rate: D,
    pub observation_ids: Vec<String>,
    pub context_ids: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conversion {
    pub request: ConversionRequest,
    pub native_amount: D,
    pub amount: Option<D>,
    pub rate: Option<D>,
    pub status: ConversionStatus,
    pub observation_ids: Vec<String>,
    pub context_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub currency_path: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub legs: Vec<ConversionLeg>,
    pub issue: Option<String>,
}
impl FxContext {
    pub fn valid_for(&self, r: &FxRateObservation) -> bool {
        valid_id(&self.id)
            && valid_id(&self.owner)
            && self.confirmed_by == self.owner
            && self.observation_id == r.id
            && self.source == r.source
            && self.recorded_ms >= r.recorded_ms
            && self.recorded_ms <= MAX_TIME_MS
            && !self.evidence.trim().is_empty()
            && self.evidence.len() <= 2048
            && !self.timezone.trim().is_empty()
            && self.timezone.len() <= 128
            && !self.market_date.is_empty()
            && self.market_date.len() <= 10
            && (-840..=840).contains(&self.utc_offset_minutes)
    }
}
pub fn convert(i: &FxInputs, q: &ConversionRequest) -> Conversion {
    convert_with_contract(i, q, true)
}
fn convert_with_contract(i: &FxInputs, q: &ConversionRequest, fixed_offsets: bool) -> Conversion {
    let mut c = Conversion {
        request: q.clone(),
        native_amount: q.amount,
        amount: None,
        rate: None,
        status: ConversionStatus::NotAvailable,
        observation_ids: vec![],
        context_ids: vec![],
        currency_path: vec![],
        legs: vec![],
        issue: None,
    };
    let result = (|| -> Result<D, &'static str> {
        if !valid_id(&q.owner)
            || !valid_currency_code(&q.base)
            || !valid_currency_code(&q.quote)
            || !(0..=MAX_TIME_MS).contains(&q.at_ms)
            || !(q.at_ms..=MAX_TIME_MS).contains(&q.known_ms)
            || q.max_age_ms < 0
            || q.max_age_ms > 86_400_000
        {
            return Err("invalid_conversion_scope");
        }
        if q.base == q.quote {
            c.status = ConversionStatus::NativeCurrency;
            return Ok(q.amount);
        }
        if i.rates.len() > 512 || i.contexts.len() > 512 {
            return Err("fx_input_limit");
        }
        let mut ids = BTreeSet::new();
        let mut candidates = vec![];
        for r in i.rates.iter().filter(|r| {
            r.recorded_ms <= q.known_ms
                && r.effective_ms <= q.at_ms
                && ((r.base_currency == q.base && r.quote_currency == q.quote)
                    || (r.base_currency == q.quote && r.quote_currency == q.base))
        }) {
            if !r.validate() || r.effective_ms > MAX_TIME_MS || !ids.insert(&r.id) {
                return Err("invalid_or_duplicate_fx_observation");
            }
            candidates.push(r);
        }
        let latest = candidates
            .iter()
            .map(|r| r.effective_ms)
            .max()
            .ok_or("direct_fx_missing")?;
        candidates.retain(|r| r.effective_ms == latest);
        candidates.sort_by(|a, b| a.id.cmp(&b.id));
        c.observation_ids = candidates.iter().map(|r| r.id.clone()).collect();
        let first = candidates[0];
        if candidates.iter().any(|r| {
            r.base_currency != first.base_currency
                || r.quote_currency != first.quote_currency
                || r.rate != first.rate
                || r.status != first.status
                || fixed_offsets
                    && (r.source != first.source || r.semantic_version != first.semantic_version)
        }) {
            return Err("fx_conflict");
        }
        if first.base_currency != q.base {
            return Err("inverse_fx_not_available");
        }
        if first.status != FxStatus::Official {
            return Err("fx_quality_not_strict");
        }
        if q.at_ms - latest > q.max_age_ms {
            return Err("fx_expired");
        }
        let mut declaration: Option<(String, i16, String)> = None;
        for r in &candidates {
            let mut matching: Vec<_> = i
                .contexts
                .iter()
                .filter(|c| {
                    c.owner == q.owner && c.observation_id == r.id && c.recorded_ms <= q.known_ms
                })
                .collect();
            matching.sort_by(|a, b| a.id.cmp(&b.id));
            if matching.is_empty() {
                return Err("fx_market_context_unknown");
            }
            let mut ids = BTreeSet::new();
            for m in matching {
                if !m.valid_for(r) || !ids.insert(&m.id) {
                    return Err("fx_context_invalid_or_duplicate");
                }
                if c.context_ids.contains(&m.id) {
                    return Err("fx_context_invalid_or_duplicate");
                }
                c.context_ids.push(m.id.clone());
                if m.session != MarketSessionStatus::Trading {
                    return Err("fx_nontrading_or_unknown_day");
                }
                if !fixed_offsets && (m.timezone != "Etc/UTC" || m.utc_offset_minutes != 0) {
                    return Err("fx_timezone_not_supported");
                }
                let offset = if fixed_offsets {
                    let current = (
                        m.timezone.clone(),
                        m.utc_offset_minutes,
                        m.market_date.clone(),
                    );
                    if declaration.as_ref().is_some_and(|v| v != &current) {
                        return Err("fx_context_conflict");
                    }
                    declaration = Some(current);
                    m.utc_offset_minutes
                } else {
                    0
                };
                if market_sessions::market_date_at(q.at_ms, offset)
                    .map_err(|_| "invalid_fx_date")?
                    != m.market_date
                    || market_sessions::market_date_at(r.effective_ms, offset)
                        .map_err(|_| "invalid_fx_date")?
                        != m.market_date
                {
                    return Err("fx_market_date_mismatch");
                }
            }
        }
        let rate = first.rate.ok_or("direct_fx_missing")?;
        let value = q
            .amount
            .checked_mul_lossless(rate)
            .map_err(|_| "fx_decimal_precision_limit")?;
        c.rate = Some(rate);
        c.status = ConversionStatus::Direct;
        Ok(value)
    })();
    match result {
        Ok(v) => c.amount = Some(v),
        Err(e) => {
            c.status = ConversionStatus::NotAvailable;
            c.issue = Some(e.into());
        }
    }
    c
}

pub fn convert_path(i: &FxInputs, q: &ConversionRequest, path: &ExplicitFxPath) -> Conversion {
    let mut conversion = Conversion {
        request: q.clone(),
        native_amount: q.amount,
        amount: None,
        rate: None,
        status: ConversionStatus::NotAvailable,
        observation_ids: vec![],
        context_ids: vec![],
        currency_path: path.currencies.clone(),
        legs: vec![],
        issue: None,
    };
    let result = (|| -> Result<(D, D), &'static str> {
        if path.currencies.len() < 3
            || path.currencies.len() > 4
            || path.currencies.first() != Some(&q.base)
            || path.currencies.last() != Some(&q.quote)
            || path
                .currencies
                .iter()
                .any(|currency| !valid_currency_code(currency))
            || path.currencies.iter().collect::<BTreeSet<_>>().len() != path.currencies.len()
        {
            return Err("invalid_explicit_fx_path");
        }
        let mut amount = q.amount;
        let mut factor: D = "1".parse().unwrap();
        let mut observation_ids = BTreeSet::new();
        let mut context_ids = BTreeSet::new();
        for pair in path.currencies.windows(2) {
            let request = ConversionRequest {
                owner: q.owner.clone(),
                base: pair[0].clone(),
                quote: pair[1].clone(),
                amount,
                at_ms: q.at_ms,
                known_ms: q.known_ms,
                max_age_ms: q.max_age_ms,
            };
            let direct = convert_with_contract(i, &request, true);
            conversion
                .observation_ids
                .extend(direct.observation_ids.iter().cloned());
            conversion
                .context_ids
                .extend(direct.context_ids.iter().cloned());
            if direct.status != ConversionStatus::Direct {
                return Err(match direct.issue.as_deref() {
                    Some("inverse_fx_not_available") => "explicit_fx_path_inverse_not_available",
                    Some("fx_decimal_precision_limit") => "fx_decimal_precision_limit",
                    _ => "explicit_fx_path_leg_unavailable",
                });
            }
            if direct
                .observation_ids
                .iter()
                .any(|id| !observation_ids.insert(id.clone()))
                || direct
                    .context_ids
                    .iter()
                    .any(|id| !context_ids.insert(id.clone()))
            {
                return Err("explicit_fx_path_duplicate_source");
            }
            let rate = direct.rate.ok_or("explicit_fx_path_leg_unavailable")?;
            factor = factor
                .checked_mul_lossless(rate)
                .map_err(|_| "fx_decimal_precision_limit")?;
            amount = direct.amount.ok_or("explicit_fx_path_leg_unavailable")?;
            conversion.legs.push(ConversionLeg {
                base: pair[0].clone(),
                quote: pair[1].clone(),
                rate,
                observation_ids: direct.observation_ids,
                context_ids: direct.context_ids,
            });
        }
        Ok((amount, factor))
    })();
    match result {
        Ok((amount, factor)) => {
            conversion.amount = Some(amount);
            conversion.rate = Some(factor);
            conversion.status = ConversionStatus::ExplicitPath;
        }
        Err(issue) => conversion.issue = Some(issue.into()),
    }
    conversion
}

use crate::{
    action_application::{self, ActionReport, ActionRequest},
    cash_analysis::{FlowKind, ValuationRole},
    cash_projection::{self, CashBalanceSpec},
    events::{Journal, RecordedEvent},
    market_intake::{self, DataKind, MarketSnapshot, Quality, QuoteActionBasis},
    portfolio_projection::{self, CostStatus, ProjectionActor, ProjectionSnapshot},
    research::fingerprint,
    securities::{IdentitySnapshot, LocalCatalog},
    strict_returns::{self, StrictReturnReport, StrictTwrStatus},
    strict_xirr::{self, StrictXirrResult, StrictXirrStatus},
    xirr::DatedCashFlow,
};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnReference {
    pub context: crate::events::AccountContext,
    pub report_id: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxReportRequest {
    pub owner: String,
    pub report_currency: String,
    pub at_ms: i64,
    pub known_ms: i64,
    pub max_fx_age_ms: i64,
    pub holding_snapshots: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_market_value_bindings: Vec<ActionMarketValueBinding>,
    pub cash: Vec<CashBalanceSpec>,
    pub returns: Vec<ReturnReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<ExplicitFxPath>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionMarketValueBinding {
    pub action_snapshot_id: String,
    pub market_snapshot_id: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionSnapshotSource {
    pub id: String,
    pub request: ActionRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
    pub report: ActionReport,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionMarketValueInput {
    pub binding: ActionMarketValueBinding,
    pub action_snapshot: ActionSnapshotSource,
    pub market_snapshot: MarketSnapshot,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashFacts {
    pub spec: CashBalanceSpec,
    pub records: Vec<RecordedEvent>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxReportInputs {
    pub fx: FxInputs,
    pub holdings: Vec<ProjectionSnapshot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_market_values: Vec<ActionMarketValueInput>,
    pub cash: Vec<CashFacts>,
    pub returns: Vec<StrictReturnReport>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConvertedComponent {
    pub source_id: String,
    pub native_currency: String,
    pub native_amount: Option<D>,
    pub conversion: Option<Conversion>,
    pub issue: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConvertedReturn {
    pub source_id: String,
    pub native_currency: String,
    pub native_money_pnl: Option<D>,
    pub report_money_pnl: Option<D>,
    pub twr: StrictTwrStatus,
    pub xirr: StrictXirrResult,
    pub conversions: Vec<(String, Conversion)>,
    pub issue: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxReportStatus {
    Ready,
    Partial,
    NotAvailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxReport {
    pub version: String,
    pub request: FxReportRequest,
    pub inputs: FxReportInputs,
    pub holdings: Vec<ConvertedComponent>,
    pub cash: Vec<ConvertedComponent>,
    pub returns: Vec<ConvertedReturn>,
    pub holding_total: Option<D>,
    pub cash_total: Option<D>,
    pub issues: Vec<String>,
    pub status: FxReportStatus,
    pub combined_return_available: bool,
    pub writes_financial_facts: bool,
    pub input_fingerprint: String,
}
#[derive(Debug, thiserror::Error)]
#[error("invalid FX reporting scope or source references")]
pub struct FxReportError;
fn conversion_request(q: &FxReportRequest, base: &str, amount: D, at_ms: i64) -> ConversionRequest {
    ConversionRequest {
        owner: q.owner.clone(),
        base: base.into(),
        quote: q.report_currency.clone(),
        amount,
        at_ms,
        known_ms: q.known_ms,
        max_age_ms: q.max_fx_age_ms,
    }
}
fn report_conversion(
    q: &FxReportRequest,
    inputs: &FxInputs,
    base: &str,
    amount: D,
    at_ms: i64,
    fixed_offsets: bool,
) -> Conversion {
    let request = conversion_request(q, base, amount, at_ms);
    let paths: Vec<_> = q
        .paths
        .iter()
        .filter(|path| {
            path.currencies
                .first()
                .is_some_and(|currency| currency == base)
                && path
                    .currencies
                    .last()
                    .is_some_and(|currency| currency == &q.report_currency)
        })
        .collect();
    match paths.as_slice() {
        [] => convert_with_contract(inputs, &request, fixed_offsets),
        [path] => convert_path(inputs, &request, path),
        _ => {
            let mut unavailable = convert_with_contract(
                &FxInputs {
                    rates: vec![],
                    contexts: vec![],
                },
                &request,
                fixed_offsets,
            );
            unavailable.issue = Some("explicit_fx_path_ambiguous".into());
            unavailable
        }
    }
}
fn component(
    q: &FxReportRequest,
    i: &FxInputs,
    id: String,
    currency: String,
    native: Result<D, String>,
    fixed_offsets: bool,
) -> ConvertedComponent {
    let mut c = ConvertedComponent {
        source_id: id,
        native_currency: currency.clone(),
        native_amount: None,
        conversion: None,
        issue: None,
    };
    match native {
        Ok(v) => {
            c.native_amount = Some(v);
            let result = report_conversion(q, i, &currency, v, q.at_ms, fixed_offsets);
            c.issue = result.issue.clone();
            c.conversion = Some(result);
        }
        Err(e) => c.issue = Some(e),
    }
    c
}
fn native_holding(q: &FxReportRequest, p: &ProjectionSnapshot) -> Result<D, String> {
    let own = &p.command.request.context.owner;
    if own != &q.owner
        || p.command.confirmed_ms > q.known_ms
        || p.command.request.business_ms != q.at_ms
    {
        return Err("holding_scope_or_cutoff_mismatch".into());
    }
    if portfolio_projection::confirm(
        &p.report.inputs,
        &p.command,
        &ProjectionActor::Human {
            user_id: own.clone(),
        },
    )
    .map_err(|_| "holding_snapshot_invalid")?
        != *p
    {
        return Err("holding_snapshot_invalid".into());
    }
    if p.report.cost_status != CostStatus::Ready {
        return Err("native_position_unavailable".into());
    }
    if p.report.quantity.is_some_and(|v| v.decimal().is_zero()) {
        return Ok("0".parse().unwrap());
    }
    let m = p
        .report
        .inputs
        .market
        .as_ref()
        .ok_or("holding_market_snapshot_missing")?;
    if m.view.quality != crate::market_intake::Quality::DeclaredOfficialRealtime
        || m.view.session_status != Some(MarketSessionStatus::Trading)
        || m.view.session_conflict
        || m.view.query.timezone != "Etc/UTC"
        || m.view.query.utc_offset_minutes != 0
    {
        return Err("holding_market_day_timezone_or_quality_unknown".into());
    }
    p.report
        .market_value
        .ok_or_else(|| "native_market_value_unavailable".into())
}
fn native_action_market_value(
    q: &FxReportRequest,
    value: &ActionMarketValueInput,
) -> Result<D, String> {
    let source = &value.action_snapshot;
    let scope = &source.request.scope;
    if value.binding.action_snapshot_id != source.id
        || value.binding.market_snapshot_id != value.market_snapshot.command.id
        || !valid_id(&source.id)
        || source.expected_fingerprint != source.report.input_fingerprint
        || source.confirmed_ms < source.request.known_ms
        || source.confirmed_ms > q.known_ms
        || source.request.known_ms > q.known_ms
        || source.request.business_ms != q.at_ms
        || scope.context.owner != q.owner
        || source.reason.trim().is_empty()
    {
        return Err("action_market_snapshot_scope_or_cutoff_mismatch".into());
    }
    if action_application::replay(&source.request, &source.report.inputs)
        .map_err(|_| "action_snapshot_invalid")?
        != source.report
    {
        return Err("action_snapshot_invalid".into());
    }
    if source.report.status != CostStatus::Ready {
        return Err("action_position_unavailable".into());
    }
    let position = source
        .report
        .position
        .as_ref()
        .ok_or("action_position_unavailable")?;
    if !position.unsettled_quantity.decimal().is_zero() {
        return Err("action_position_unsettled".into());
    }
    let identity = IdentitySnapshot {
        catalog: LocalCatalog {
            id: scope.catalog.clone(),
            label: "FX action market source".into(),
        },
        evidence: vec![],
        instruments: vec![source.report.inputs.instrument.clone()],
        listing_versions: vec![source.report.inputs.listing.clone()],
        mapping_versions: vec![],
    };
    let market = &value.market_snapshot;
    market_intake::validate_snapshot(&market.view.records, &identity, market)
        .map_err(|_| "action_market_snapshot_invalid")?;
    let query = &market.command.query;
    if query.owner != scope.context.owner
        || query.catalog != scope.catalog
        || query.listing != scope.listing
        || query.listing_revision != scope.listing_revision
        || query.currency != scope.context.currency
        || query.kind != DataKind::Quote
        || query.target_ms != q.at_ms
        || query.known_at_ms > q.known_ms
        || market.command.confirmed_ms > q.known_ms
        || market.view.blocked
        || market.view.coverage != crate::market_intake::Coverage::Complete
        || market.view.financial_write_allowed
        || market.view.network_allowed
    {
        return Err("action_market_snapshot_scope_or_cutoff_mismatch".into());
    }
    if market.command.quote_action_basis != QuoteActionBasis::PostCorporateActions {
        return Err("action_market_snapshot_action_basis_unknown".into());
    }
    if market.view.quality != Quality::DeclaredOfficialRealtime
        || market.view.session_status != Some(MarketSessionStatus::Trading)
        || market.view.session_conflict
        || market.view.query.timezone != "Etc/UTC"
        || market.view.query.utc_offset_minutes != 0
    {
        return Err("action_market_day_timezone_or_quality_unknown".into());
    }
    position
        .settled_quantity
        .checked_mul_lossless(
            market
                .view
                .value
                .ok_or("action_native_market_value_unavailable")?,
        )
        .map_err(|_| "action_native_market_value_decimal_limit".into())
}
fn native_cash(q: &FxReportRequest, c: &CashFacts) -> Result<D, String> {
    if c.spec.context.owner != q.owner
        || c.spec.to.effective_ms != q.at_ms
        || c.records
            .iter()
            .any(|r| r.recorded_ms > q.known_ms || r.seq > c.spec.known_seq)
    {
        return Err("cash_scope_or_cutoff_mismatch".into());
    }
    let j = Journal::from_records(c.spec.context.clone(), c.records.clone())
        .map_err(|_| "cash_source_invalid")?;
    cash_projection::project_cash(&j, &c.spec)
        .map(|p| p.closing)
        .map_err(|_| "cash_opening_or_history_unavailable".into())
}
fn converted_return(
    q: &FxReportRequest,
    fx: &FxInputs,
    origin: &StrictReturnReport,
    fixed_offsets: bool,
) -> ConvertedReturn {
    let s = &origin.spec.analysis;
    let currency = &s.balance.context.currency;
    let mut result = ConvertedReturn {
        source_id: s.id.clone(),
        native_currency: currency.clone(),
        native_money_pnl: origin.money_pnl,
        report_money_pnl: None,
        twr: StrictTwrStatus::NotAvailable {
            reason: "unvalidated".into(),
        },
        xirr: strict_xirr::solve(&[]),
        conversions: vec![],
        issue: None,
    };
    let checked = (|| -> Result<(), String> {
        if s.balance.context.owner != q.owner
            || s.balance.to.effective_ms != q.at_ms
            || s.recorded_ms > q.known_ms
        {
            return Err("return_scope_or_cutoff_mismatch".into());
        }
        let j = Journal::from_records(s.balance.context.clone(), origin.records.clone())
            .map_err(|_| "return_source_invalid")?;
        if strict_returns::analyze(&j, &origin.spec).map_err(|_| "return_source_invalid")?
            != *origin
        {
            return Err("return_source_invalid".into());
        }
        if !matches!(origin.twr, StrictTwrStatus::Certified { .. }) {
            return Err("native_strict_return_history_unavailable".into());
        }
        let cash = origin.cash.as_ref().ok_or("return_cash_history_missing")?;
        let mut valuations = s.valuations.clone();
        for value in &mut valuations {
            let c = report_conversion(
                q,
                fx,
                currency,
                value.value,
                value.at.effective_ms,
                fixed_offsets,
            );
            let amount = c.amount;
            result
                .conversions
                .push((format!("valuation:{}", value.id), c));
            value.value = amount.ok_or("historical_valuation_fx_unavailable")?;
        }
        let external_ids: BTreeSet<_> = s
            .flows
            .iter()
            .filter(|f| f.kind == FlowKind::External)
            .map(|f| &f.event_id)
            .collect();
        let mut external: Vec<_> = cash
            .steps
            .iter()
            .filter(|f| external_ids.contains(&f.event_id))
            .cloned()
            .collect();
        for flow in &mut external {
            let c = report_conversion(
                q,
                fx,
                currency,
                flow.amount,
                flow.at.effective_ms,
                fixed_offsets,
            );
            let amount = c.amount;
            result
                .conversions
                .push((format!("external_flow:{}", flow.event_id), c));
            flow.amount = amount.ok_or("historical_cash_flow_fx_unavailable")?;
        }
        let values: std::collections::BTreeMap<_, _> =
            valuations.iter().map(|v| (v.role.clone(), v)).collect();
        let start = values
            .get(&ValuationRole::Opening)
            .ok_or("opening_value_missing")?;
        let end = values
            .get(&ValuationRole::Closing)
            .ok_or("closing_value_missing")?;
        let zero: D = "0".parse().unwrap();
        let negate = |v: D| {
            zero.checked_sub_exact(v)
                .map_err(|_| "fx_return_decimal_limit".to_string())
        };
        let mut pnl = vec![end.value, negate(start.value)?];
        let mut investor = vec![DatedCashFlow {
            day: start.at.effective_ms / 86_400_000,
            amount: negate(start.value)?,
        }];
        for flow in &external {
            pnl.push(negate(flow.amount)?);
            investor.push(DatedCashFlow {
                day: flow.at.effective_ms / 86_400_000,
                amount: negate(flow.amount)?,
            });
        }
        investor.push(DatedCashFlow {
            day: end.at.effective_ms / 86_400_000,
            amount: end.value,
        });
        result.report_money_pnl =
            Some(D::checked_sum_exact(&pnl).map_err(|_| "fx_return_decimal_limit")?);
        result.twr = strict_returns::exact_twr(
            start.value,
            end,
            &external.iter().collect::<Vec<_>>(),
            &values,
        );
        result.xirr = strict_xirr::solve(&investor);
        if end.value == zero
            && investor
                .iter()
                .all(|f| f.amount.decimal() <= rust_decimal::Decimal::ZERO)
        {
            result.xirr.status = StrictXirrStatus::NotAvailable {
                reason: "complete_loss_rate_minus_one_boundary".into(),
            };
        }
        Ok(())
    })();
    if let Err(e) = checked {
        result.report_money_pnl = None;
        result.twr = StrictTwrStatus::NotAvailable { reason: e.clone() };
        result.xirr.status = StrictXirrStatus::NotAvailable { reason: e.clone() };
        result.issue = Some(e);
    }
    result
}
fn total(rows: &[ConvertedComponent]) -> Option<D> {
    if rows.is_empty() {
        return None;
    }
    let values: Option<Vec<_>> = rows
        .iter()
        .map(|v| v.conversion.as_ref().and_then(|c| c.amount))
        .collect();
    D::checked_sum_exact(&values?).ok()
}
pub fn report(q: &FxReportRequest, inputs: &FxReportInputs) -> Result<FxReport, FxReportError> {
    let version = if !q.action_market_value_bindings.is_empty() {
        ACTION_MARKET_VALUE_VERSION
    } else if !q.paths.is_empty() {
        PATH_VERSION
    } else if inputs
        .fx
        .contexts
        .iter()
        .any(|v| v.timezone != "Etc/UTC" || v.utc_offset_minutes != 0)
    {
        VERSION
    } else {
        LEGACY_VERSION
    };
    replay(version, q, inputs)
}
pub fn replay(
    version: &str,
    q: &FxReportRequest,
    inputs: &FxReportInputs,
) -> Result<FxReport, FxReportError> {
    if version != LEGACY_VERSION
        && version != VERSION
        && version != PATH_VERSION
        && version != ACTION_MARKET_VALUE_VERSION
    {
        return Err(FxReportError);
    }
    let fixed_offsets = version != LEGACY_VERSION;
    let action_market_value_version = version == ACTION_MARKET_VALUE_VERSION;
    let path_version = version == PATH_VERSION;
    if !valid_id(&q.owner)
        || !valid_currency_code(&q.report_currency)
        || !(0..=MAX_TIME_MS).contains(&q.at_ms)
        || !(q.at_ms..=MAX_TIME_MS).contains(&q.known_ms)
        || !(0..=86_400_000).contains(&q.max_fx_age_ms)
        || q.holding_snapshots.len() + q.action_market_value_bindings.len() + q.cash.len() + q.returns.len() > 64
        || q.holding_snapshots.is_empty()
            && q.action_market_value_bindings.is_empty()
            && q.cash.is_empty()
            && q.returns.is_empty()
        || action_market_value_version != !q.action_market_value_bindings.is_empty()
        || !action_market_value_version && path_version != !q.paths.is_empty()
        || q.paths.len() > 64
        || q.paths.iter().any(|path| {
            path.currencies.len() < 3
                || path.currencies.len() > 4
                || path.currencies.first() == Some(&q.report_currency)
                || path.currencies.last() != Some(&q.report_currency)
                || path
                    .currencies
                    .iter()
                    .any(|currency| !valid_currency_code(currency))
        })
    {
        return Err(FxReportError);
    }
    let mut i = inputs.clone();
    i.fx.rates.retain(|r| r.recorded_ms <= q.known_ms);
    i.fx.contexts.retain(|r| r.recorded_ms <= q.known_ms);
    i.fx.rates.sort_by(|a, b| a.id.cmp(&b.id));
    i.fx.contexts.sort_by(|a, b| a.id.cmp(&b.id));
    i.holdings.sort_by(|a, b| a.command.id.cmp(&b.command.id));
    i.action_market_values.sort_by(|a, b| {
        (&a.binding.action_snapshot_id, &a.binding.market_snapshot_id).cmp(&(
            &b.binding.action_snapshot_id,
            &b.binding.market_snapshot_id,
        ))
    });
    i.cash
        .sort_by(|a, b| a.spec.context.account.cmp(&b.spec.context.account));
    i.returns
        .sort_by(|a, b| a.spec.analysis.id.cmp(&b.spec.analysis.id));
    let mut requested = q.holding_snapshots.clone();
    requested.sort();
    if requested.iter().any(|id| !valid_id(id))
        || requested.windows(2).any(|v| v[0] == v[1])
        || requested
            != i.holdings
                .iter()
                .map(|v| v.command.id.clone())
                .collect::<Vec<_>>()
    {
        return Err(FxReportError);
    }
    let mut requested_action_market_values = q.action_market_value_bindings.clone();
    requested_action_market_values.sort_by(|a, b| {
        (&a.action_snapshot_id, &a.market_snapshot_id)
            .cmp(&(&b.action_snapshot_id, &b.market_snapshot_id))
    });
    if requested_action_market_values.iter().any(|value| {
        !valid_id(&value.action_snapshot_id) || !valid_id(&value.market_snapshot_id)
    }) || requested_action_market_values.windows(2).any(|values| values[0] == values[1])
        || requested_action_market_values
            != i
                .action_market_values
                .iter()
                .map(|value| value.binding.clone())
                .collect::<Vec<_>>()
    {
        return Err(FxReportError);
    }
    let mut cash = q.cash.clone();
    cash.sort_by(|a, b| a.context.account.cmp(&b.context.account));
    if cash != i.cash.iter().map(|v| v.spec.clone()).collect::<Vec<_>>()
        || cash
            .windows(2)
            .any(|v| v[0].context.account == v[1].context.account)
    {
        return Err(FxReportError);
    }
    let mut refs = q.returns.clone();
    refs.sort_by(|a, b| a.report_id.cmp(&b.report_id));
    if refs
        != i.returns
            .iter()
            .map(|v| ReturnReference {
                context: v.spec.analysis.balance.context.clone(),
                report_id: v.spec.analysis.id.clone(),
            })
            .collect::<Vec<_>>()
        || refs.windows(2).any(|v| v[0].report_id == v[1].report_id)
    {
        return Err(FxReportError);
    }
    let source_currencies: BTreeSet<_> = i
        .holdings
        .iter()
        .map(|value| value.command.request.context.currency.clone())
        .chain(i.action_market_values.iter().map(|value| {
            value
                .action_snapshot
                .request
                .scope
                .context
                .currency
                .clone()
        }))
        .chain(
            i.cash
                .iter()
                .map(|value| value.spec.context.currency.clone()),
        )
        .chain(
            i.returns
                .iter()
                .map(|value| value.spec.analysis.balance.context.currency.clone()),
        )
        .filter(|currency| currency != &q.report_currency)
        .collect();
    if q.paths.iter().any(|path| {
        path.currencies
            .first()
            .is_none_or(|currency| !source_currencies.contains(currency))
    }) {
        return Err(FxReportError);
    }
    let mut holding_keys = BTreeSet::new();
    if i.holdings.iter().any(|p| {
        !holding_keys.insert((
            p.command.request.context.account.clone(),
            p.command.request.instrument.clone(),
            p.command.request.listing.clone(),
        ))
    }) || i.action_market_values.iter().any(|value| {
        let scope = &value.action_snapshot.request.scope;
        !holding_keys.insert((
            scope.context.account.clone(),
            scope.instrument.clone(),
            scope.listing.clone(),
        ))
    }) {
        return Err(FxReportError);
    }
    let mut holdings: Vec<_> = i
        .holdings
        .iter()
        .map(|p| {
            component(
                q,
                &i.fx,
                p.command.id.clone(),
                p.command.request.context.currency.clone(),
                native_holding(q, p),
                fixed_offsets,
            )
        })
        .collect();
    holdings.extend(i.action_market_values.iter().map(|value| {
        component(
            q,
            &i.fx,
            value.binding.action_snapshot_id.clone(),
            value.action_snapshot.request.scope.context.currency.clone(),
            native_action_market_value(q, value),
            fixed_offsets,
        )
    }));
    let cash: Vec<_> = i
        .cash
        .iter()
        .map(|p| {
            component(
                q,
                &i.fx,
                p.spec.context.account.clone(),
                p.spec.context.currency.clone(),
                native_cash(q, p),
                fixed_offsets,
            )
        })
        .collect();
    let returns: Vec<_> = i
        .returns
        .iter()
        .map(|p| converted_return(q, &i.fx, p, fixed_offsets))
        .collect();
    let count = holdings.len() + cash.len() + returns.len();
    let good = holdings
        .iter()
        .chain(&cash)
        .filter(|v| v.conversion.as_ref().is_some_and(|c| c.amount.is_some()))
        .count()
        + returns
            .iter()
            .filter(|v| v.report_money_pnl.is_some())
            .count();
    let holding_total = total(&holdings);
    let cash_total = total(&cash);
    let mut issues = vec![];
    for (name, rows, value) in [
        ("holding", &holdings, holding_total),
        ("cash", &cash, cash_total),
    ] {
        if !rows.is_empty()
            && value.is_none()
            && rows
                .iter()
                .all(|v| v.conversion.as_ref().is_some_and(|c| c.amount.is_some()))
        {
            issues.push(format!("{name}_total_decimal_limit"));
        }
    }
    let totals_ready = (holdings.is_empty() || holding_total.is_some())
        && (cash.is_empty() || cash_total.is_some());
    let returns_ready = returns.iter().all(|v| {
        matches!(v.twr, StrictTwrStatus::Certified { .. })
            && !matches!(v.xirr.status, StrictXirrStatus::NotAvailable { .. })
    });
    Ok(FxReport {
        version: version.into(),
        request: q.clone(),
        input_fingerprint: fingerprint(&(version, q, &i)),
        holding_total,
        cash_total,
        issues,
        inputs: i,
        holdings,
        cash,
        returns,
        status: if good == count && totals_ready && returns_ready {
            FxReportStatus::Ready
        } else if good == 0 {
            FxReportStatus::NotAvailable
        } else {
            FxReportStatus::Partial
        },
        combined_return_available: false,
        writes_financial_facts: false,
    })
}
