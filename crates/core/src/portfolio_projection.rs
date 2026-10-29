//! Versioned single-listing cost view, with explicitly limited market valuation.
use crate::{
    accounts::valid_currency_code,
    corporate_actions::CorporateActionObservation,
    decimal::DecimalValue as D,
    events::AccountContext,
    fx_rates::{self, FxRateObservation, FxResolution, FxStatus},
    identity::valid_id,
    market_intake::{Coverage, DataKind, MarketSnapshot, Quality},
    position_projection::{self, PositionProjection},
    research::fingerprint,
    securities::{Instrument, InstrumentKind, ListingVersion},
    trade_cash_effects::{self, TradeCashAmount},
    trade_executions::{self, MAX_TIME_MS, TradeExecution},
};
use serde::{Deserialize, Serialize};
pub const VERSION: &str = "portfolio-projection-v1-cost-v2";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryDeclaration {
    pub flat_at_ms: i64,
    pub no_actions_through_ms: i64,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionRequest {
    pub context: AccountContext,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub business_ms: i64,
    pub known_ms: i64,
    pub unit: String,
    pub history: Option<HistoryDeclaration>,
    pub market_snapshot_id: Option<String>,
    pub report_currency: String,
    pub max_fx_age_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionInputs {
    pub trades: Vec<TradeExecution>,
    pub instrument: Instrument,
    pub listing: ListingVersion,
    pub actions: Vec<CorporateActionObservation>,
    pub market: Option<MarketSnapshot>,
    pub fx: Vec<FxRateObservation>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CostStatus {
    Ready,
    Unknown,
    Blocked,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValuationStatus {
    Unknown,
    DeclaredObservation,
    Estimate,
    Flat,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionReport {
    pub version: String,
    pub request: ProjectionRequest,
    pub inputs: ProjectionInputs,
    pub cost_status: CostStatus,
    pub position: Option<PositionProjection>,
    pub quantity: Option<D>,
    pub cash_effects: Vec<TradeCashAmount>,
    pub net_trade_cash: Option<D>,
    pub valuation_status: ValuationStatus,
    pub market_value: Option<D>,
    pub unrealized_pnl: Option<D>,
    pub translated_market_value: Option<D>,
    pub fx_observation_id: Option<String>,
    pub issues: Vec<String>,
    pub input_fingerprint: String,
    pub financial_write_allowed: bool,
    pub total_return_available: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveProjection {
    pub id: String,
    pub request: ProjectionRequest,
    pub expected_fingerprint: String,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionSnapshot {
    pub command: SaveProjection,
    pub report: ProjectionReport,
}
pub enum ProjectionActor {
    Human { user_id: String },
    Automated,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProjectionError {
    #[error("invalid projection scope or source")]
    Invalid,
    #[error("human acknowledgement required")]
    HumanRequired,
    #[error("projection preview changed")]
    Stale,
}
type Result<T> = std::result::Result<T, ProjectionError>;
fn zero() -> D {
    "0".parse().expect("zero")
}
fn text(s: &str) -> bool {
    !s.is_empty() && s.len() <= 256 && s.trim() == s && !s.chars().any(char::is_control)
}
pub fn replay(req: &ProjectionRequest, inputs: &ProjectionInputs) -> Result<ProjectionReport> {
    req.context
        .validate()
        .map_err(|_| ProjectionError::Invalid)?;
    if [&req.catalog, &req.instrument, &req.listing]
        .iter()
        .any(|v| !valid_id(v))
        || req.listing_revision == 0
        || !(0..=MAX_TIME_MS).contains(&req.business_ms)
        || !(req.business_ms..=MAX_TIME_MS).contains(&req.known_ms)
        || !valid_currency_code(&req.report_currency)
        || req.max_fx_age_ms < 0
        || req
            .market_snapshot_id
            .as_ref()
            .is_some_and(|v| !valid_id(v))
    {
        return Err(ProjectionError::Invalid);
    }
    let mut input = inputs.clone();
    input.trades.retain(|t| t.recorded_ms <= req.known_ms);
    input.trades.sort_by(|a, b| a.id.cmp(&b.id));
    input.actions.retain(|a| a.recorded_ms <= req.known_ms);
    input.actions.sort_by(|a, b| a.id.cmp(&b.id));
    input.fx.retain(|f| f.recorded_ms <= req.known_ms);
    input.fx.sort_by(|a, b| a.id.cmp(&b.id));
    if input.trades.len() > 4096 || input.actions.len() > 256 || input.fx.len() > 256 {
        return Err(ProjectionError::Invalid);
    }
    let fp = fingerprint(&(VERSION, req, &input));
    let mut r = ProjectionReport {
        version: VERSION.into(),
        request: req.clone(),
        inputs: input.clone(),
        cost_status: CostStatus::Unknown,
        position: None,
        quantity: None,
        cash_effects: vec![],
        net_trade_cash: None,
        valuation_status: ValuationStatus::Unknown,
        market_value: None,
        unrealized_pnl: None,
        translated_market_value: None,
        fx_observation_id: None,
        issues: vec![],
        input_fingerprint: fp,
        financial_write_allowed: false,
        total_return_available: false,
    };
    let l = &input.listing;
    let i = &input.instrument;
    if l.catalog != req.catalog
        || l.id != req.listing
        || l.revision != req.listing_revision
        || l.instrument != req.instrument
        || l.currency != req.context.currency
        || i.catalog != req.catalog
        || i.id != req.instrument
        || l.recorded_ms > req.known_ms
        || i.recorded_ms > req.known_ms
        || req.unit != "listing_unit"
        || !matches!(i.kind, InstrumentKind::Stock | InstrumentKind::Etf)
    {
        r.cost_status = CostStatus::Blocked;
        r.issues
            .push("identity_currency_unit_or_asset_unsupported".into());
        return Ok(r);
    }
    if input.trades.iter().any(|t| {
        t.owner != req.context.owner
            || t.account != req.context.account
            || t.catalog != req.catalog
            || t.instrument != req.instrument
            || t.listing != req.listing
            || t.listing_revision != req.listing_revision
            || t.currency != req.context.currency
            || t.validate().is_err()
            || !l
                .periods
                .iter()
                .any(|p| p.from_ms <= t.trade_ms && p.to_ms.is_none_or(|v| t.trade_ms < v))
    }) {
        r.cost_status = CostStatus::Blocked;
        r.issues
            .push("trade_scope_unit_currency_or_date_mismatch".into());
        return Ok(r);
    }
    let Some(h) = &req.history else {
        r.issues
            .push("history_or_corporate_action_coverage_unknown".into());
        return Ok(r);
    };
    if !text(&h.evidence)
        || h.flat_at_ms < 0
        || h.flat_at_ms >= req.business_ms
        || h.no_actions_through_ms < req.business_ms
        || h.no_actions_through_ms > MAX_TIME_MS
        || h.recorded_ms < 0
        || h.recorded_ms > req.known_ms
    {
        r.issues
            .push("history_or_corporate_action_coverage_unknown".into());
        return Ok(r);
    }
    if input.trades.iter().any(|t| t.trade_ms <= h.flat_at_ms) {
        r.cost_status = CostStatus::Blocked;
        r.issues.push("trades_precede_declared_flat_start".into());
        return Ok(r);
    }
    if input.actions.iter().any(|a| {
        a.validate().is_err() || a.catalog != req.catalog || a.instrument != req.instrument
    }) {
        return Err(ProjectionError::Invalid);
    }
    if input
        .actions
        .iter()
        .any(|a| a.effective_ms > h.flat_at_ms && a.effective_ms <= req.business_ms)
    {
        r.cost_status = CostStatus::Blocked;
        r.issues
            .push("corporate_action_requires_separate_application".into());
        return Ok(r);
    }
    if trade_executions::active_at(&input.trades, req.business_ms, req.known_ms).is_err() {
        r.cost_status = CostStatus::Blocked;
        r.issues
            .push("reversal_duplicate_or_business_order_invalid".into());
        return Ok(r);
    }
    let p = if input.trades.is_empty() {
        None
    } else {
        match position_projection::project_at(&input.trades, req.business_ms, req.known_ms) {
            Ok(v) => Some(v),
            Err(e) => {
                r.cost_status = CostStatus::Blocked;
                r.issues.push(format!("position_replay_failed:{e}"));
                return Ok(r);
            }
        }
    };
    let quantity = if let Some(p) = &p {
        p.settled_quantity
            .checked_add_exact(p.unsettled_quantity)
            .map_err(|_| ProjectionError::Invalid)?
    } else {
        zero()
    };
    let cash = trade_cash_effects::amounts_at(&input.trades, req.business_ms, req.known_ms)
        .map_err(|_| ProjectionError::Invalid)?;
    r.net_trade_cash = Some(
        D::checked_sum_exact(&cash.iter().map(|v| v.amount).collect::<Vec<_>>())
            .map_err(|_| ProjectionError::Invalid)?,
    );
    r.cash_effects = cash;
    r.position = p;
    r.quantity = Some(quantity);
    r.cost_status = CostStatus::Ready;
    if quantity == zero() {
        r.valuation_status = ValuationStatus::Flat;
        r.market_value = Some(zero());
        r.unrealized_pnl = Some(zero());
        r.translated_market_value = Some(zero());
        return Ok(r);
    }
    let Some(m) = &input.market else {
        r.issues.push("market_price_unknown".into());
        return Ok(r);
    };
    let pinned = crate::securities::IdentitySnapshot {
        catalog: crate::securities::LocalCatalog {
            id: req.catalog.clone(),
            label: "projection pinned identity".into(),
        },
        evidence: vec![],
        instruments: vec![i.clone()],
        listing_versions: vec![l.clone()],
        mapping_versions: vec![],
    };
    crate::market_intake::validate_snapshot(&m.view.records, &pinned, m)
        .map_err(|_| ProjectionError::Invalid)?;
    let v = &m.view;
    let q = &v.query;
    if req.market_snapshot_id.as_deref() != Some(&m.command.id)
        || q.owner != req.context.owner
        || q.catalog != req.catalog
        || q.listing != req.listing
        || q.listing_revision != req.listing_revision
        || q.currency != req.context.currency
        || q.kind != DataKind::Quote
        || q.target_ms != req.business_ms
        || q.known_at_ms > req.known_ms
        || m.command.confirmed_ms > req.known_ms
        || v.blocked
        || v.coverage != Coverage::Complete
        || v.financial_write_allowed
        || v.network_allowed
    {
        r.issues
            .push("market_snapshot_scope_date_or_quality_unavailable".into());
        return Ok(r);
    }
    r.valuation_status = match v.quality {
        Quality::DeclaredOfficialRealtime | Quality::DeclaredOfficialDelayed => {
            ValuationStatus::DeclaredObservation
        }
        Quality::Estimate => ValuationStatus::Estimate,
        _ => {
            r.issues
                .push("market_price_unknown_stale_or_conflicting".into());
            return Ok(r);
        }
    };
    let Some(price) = v.value else {
        r.valuation_status = ValuationStatus::Unknown;
        return Ok(r);
    };
    let value = quantity
        .checked_mul_lossless(price)
        .map_err(|_| ProjectionError::Invalid)?;
    r.market_value = Some(value);
    r.unrealized_pnl = Some(
        value
            .checked_sub_exact(r.position.as_ref().map_or(zero(), |p| p.book_cost))
            .map_err(|_| ProjectionError::Invalid)?,
    );
    if req.report_currency == req.context.currency {
        r.translated_market_value = Some(value);
        return Ok(r);
    }
    if input.fx.iter().any(|f| !f.validate())
        || input
            .fx
            .iter()
            .map(|f| &f.id)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != input.fx.len()
    {
        return Err(ProjectionError::Invalid);
    }
    let latest = input
        .fx
        .iter()
        .filter(|f| f.effective_ms <= req.business_ms)
        .map(|f| f.effective_ms)
        .max();
    if input
        .fx
        .iter()
        .any(|f| Some(f.effective_ms) == latest && f.status == FxStatus::Missing)
    {
        r.issues.push("reporting_fx_explicitly_missing".into());
        return Ok(r);
    }
    let rate = fx_rates::resolve(
        &input.fx,
        &req.context.currency,
        &req.report_currency,
        req.business_ms,
    );
    let (id, inverse, rate, status) = match rate {
        FxResolution::Direct {
            observation_id,
            factor,
            status,
        } => (observation_id, false, factor, status),
        FxResolution::Inverse {
            observation_id,
            source_rate,
            status,
        } => (observation_id, true, source_rate, status),
        _ => {
            r.issues.push("reporting_fx_unknown_or_conflicting".into());
            return Ok(r);
        }
    };
    let f = input
        .fx
        .iter()
        .find(|f| f.id == id)
        .ok_or(ProjectionError::Invalid)?;
    if req.business_ms - f.effective_ms > req.max_fx_age_ms
        || !matches!(status, FxStatus::Official | FxStatus::Delayed)
    {
        r.issues.push("reporting_fx_quality_unavailable".into());
        return Ok(r);
    }
    r.fx_observation_id = Some(id);
    r.translated_market_value = Some(if inverse {
        D::from_decimal(
            value
                .decimal()
                .checked_div(rate.decimal())
                .ok_or(ProjectionError::Invalid)?
                .round_dp_with_strategy(16, rust_decimal::RoundingStrategy::MidpointNearestEven),
        )
    } else {
        value
            .checked_mul_lossless(rate)
            .map_err(|_| ProjectionError::Invalid)?
    });
    Ok(r)
}
pub fn require_human(actor: &ProjectionActor, owner: &str) -> Result<()> {
    if matches!(actor,ProjectionActor::Human{user_id}if user_id==owner) {
        Ok(())
    } else {
        Err(ProjectionError::HumanRequired)
    }
}
pub fn confirm(
    inputs: &ProjectionInputs,
    cmd: &SaveProjection,
    actor: &ProjectionActor,
) -> Result<ProjectionSnapshot> {
    require_human(actor, &cmd.request.context.owner)?;
    if !valid_id(&cmd.id)
        || cmd.confirmed_by != cmd.request.context.owner
        || cmd.confirmed_ms < cmd.request.known_ms
        || cmd.confirmed_ms > MAX_TIME_MS
        || !text(&cmd.reason)
    {
        return Err(ProjectionError::Invalid);
    }
    let report = replay(&cmd.request, inputs)?;
    if report.input_fingerprint != cmd.expected_fingerprint {
        return Err(ProjectionError::Stale);
    }
    Ok(ProjectionSnapshot {
        command: cmd.clone(),
        report,
    })
}
