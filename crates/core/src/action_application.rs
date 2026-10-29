//! Human-authorized action facts interpreted by the existing moving-average owner.
use crate::{
    corporate_action_apply_authorizations::CorporateActionApplyAuthorization,
    corporate_action_proposals::{
        CorporateActionProposal, FrozenPositionSnapshot, RightsEntitlementPlan,
        SuccessorPositionPlan,
    },
    corporate_action_reviews::{CorporateActionReview, ReviewDecision},
    corporate_actions::{
        self, CorporateActionKind as Kind, CorporateActionObservation, CorporateActionResolution,
    },
    decimal::DecimalValue as D,
    accounts::valid_currency_code,
    events::AccountContext,
    identity::valid_id,
    portfolio_projection::{CostStatus, ProjectionActor},
    position_projection::{self, PositionProjection, SplitEffect},
    research::fingerprint,
    securities::{Instrument, InstrumentKind, ListingVersion},
    trade_executions::{self, MAX_TIME_MS, TradeExecution},
};
use serde::{Deserialize, Serialize};
use rust_decimal::{Decimal, RoundingStrategy};
use std::collections::{BTreeMap, BTreeSet};
pub const VERSION: &str = "corporate-action-application-v1";
pub const RIGHTS_VERSION: &str = "corporate-action-application-v2-rights-entitlement";
pub const SPIN_OFF_VERSION: &str = "corporate-action-application-v3-spin-off-allocation";
pub const MERGER_VERSION: &str = "corporate-action-application-v4-stock-merger-conversion";
pub const SUCCESSOR_IDENTITY_VERSION: &str =
    "corporate-action-application-v5-successor-listing-identity";
pub const MERGER_CASH_VERSION: &str =
    "corporate-action-application-v6-cash-stock-merger-receivable";
pub const MERGER_FRACTIONAL_CASH_VERSION: &str =
    "corporate-action-application-v7-fractional-cash-in-lieu";
pub const MULTI_SUCCESSOR_VERSION: &str =
    "corporate-action-application-v8-multi-successor-spin-off";
pub const MULTI_SUCCESSOR_MERGER_VERSION: &str =
    "corporate-action-application-v9-multi-successor-merger";
pub const CROSS_CURRENCY_SUCCESSOR_VERSION: &str =
    "corporate-action-application-v10-cross-currency-successor-fx-proof";
pub const MERGER_CASH_TAX_JURISDICTION_VERSION: &str =
    "corporate-action-application-v11-merger-cash-tax-jurisdiction";
pub const MULTI_SUCCESSOR_MERGER_CASH_VERSION: &str =
    "corporate-action-application-v12-multi-successor-cash-merger";
pub const MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION: &str =
    "corporate-action-application-v13-multi-successor-fractional-cash-in-lieu";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION: &str =
    "corporate-action-application-v14-multi-successor-cross-currency-fx-proof";
pub const CROSS_CURRENCY_SUCCESSOR_CASH_VERSION: &str =
    "corporate-action-application-v15-cross-currency-successor-cash-merger";
pub const CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION: &str =
    "corporate-action-application-v17-cross-currency-successor-cash-tax-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION: &str =
    "corporate-action-application-v16-multi-successor-cross-currency-cash-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION: &str =
    "corporate-action-application-v18-multi-successor-cross-currency-cash-tax-merger";
pub const CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION: &str =
    "corporate-action-application-v19-cross-currency-successor-fractional-cash-merger";
pub const CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION: &str =
    "corporate-action-application-v20-cross-currency-successor-fractional-cash-tax-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION: &str =
    "corporate-action-application-v21-multi-successor-cross-currency-fractional-cash-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION: &str =
    "corporate-action-application-v22-multi-successor-cross-currency-fractional-cash-tax-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION: &str =
    "corporate-action-application-v23-multi-successor-cross-currency-multi-quote-fractional-cash-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION: &str =
    "corporate-action-application-v24-multi-successor-cross-currency-multi-quote-fractional-cash-tax-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION: &str =
    "corporate-action-application-v25-multi-successor-cross-currency-multi-quote-fx-proof";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION: &str =
    "corporate-action-application-v26-multi-successor-cross-currency-multi-quote-cash-merger";
pub const MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION: &str =
    "corporate-action-application-v27-multi-successor-cross-currency-multi-quote-cash-tax-merger";
pub const MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION: &str =
    "corporate-action-application-v28-multi-successor-multi-fractional-cash-in-lieu";
pub const MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION: &str =
    "corporate-action-application-v29-multi-successor-multi-fractional-cash-tax";
pub const SUCCESSOR_POSITION_VERSION: &str = "successor-delivery-position-v1";
pub const SUCCESSOR_POSITION_TRADES_VERSION: &str = "successor-delivery-position-v2-target-trades";
pub const CROSS_CURRENCY_SUCCESSOR_POSITION_TRADES_VERSION: &str =
    "successor-delivery-position-v5-cross-currency-target-trades";
pub const CROSS_CURRENCY_SUCCESSOR_POSITION_TRADE_EFFECTS_VERSION: &str =
    "successor-delivery-position-v6-cross-currency-target-trades-effects";
fn is_false(value: &bool) -> bool { !*value }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionHistory {
    pub flat_at_ms: i64,
    pub actions_through_ms: i64,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionScope {
    pub context: AccountContext,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub unit: String,
    pub history: Option<ActionHistory>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionRequest {
    pub scope: ActionScope,
    pub business_ms: i64,
    pub known_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionDetails {
    pub confirmed: bool,
    pub currency: String,
    pub unit: String,
    pub entitlement_ms: i64,
    pub payable_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercise_deadline_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successor_cost_numerator: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successor_cost_denominator: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successor_listing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successor_listing_revision: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successor_allocations: Vec<SuccessorAllocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successor_fx: Option<SuccessorFxProof>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successor_allocation_fx: Vec<SuccessorAllocationFxProof>,
    pub withholding_tax: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withholding_tax_jurisdiction: Option<String>,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorFxProof {
    pub base_currency: String, pub quote_currency: String, pub rate: D,
    pub observation_id: String, pub context_id: String,
    #[serde(with = "crate::integer_text")] pub effective_ms: i64,
    #[serde(with = "crate::integer_text")] pub known_ms: i64,
    #[serde(with = "crate::integer_text")] pub max_age_ms: i64,
}
impl SuccessorFxProof {
    fn valid_for(&self, source: &str, at: i64, known: i64) -> bool {
        self.base_currency == source && self.quote_currency != source
            && valid_currency_code(source) && valid_currency_code(&self.quote_currency)
            && self.rate.decimal() > Decimal::ZERO && valid_id(&self.observation_id) && valid_id(&self.context_id)
            && self.effective_ms <= at && self.known_ms <= known && self.known_ms >= self.effective_ms
            && (0..=86_400_000).contains(&self.max_age_ms) && at.saturating_sub(self.effective_ms) <= self.max_age_ms
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorAllocationFxProof {
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub proof: SuccessorFxProof,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorAllocation {
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub cost_numerator: D,
    pub cost_denominator: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionCandidate {
    pub version: String,
    pub request: ActionRequest,
    pub key: String,
    pub observations: Vec<CorporateActionObservation>,
    pub details: ActionDetails,
    pub before: FrozenPositionSnapshot,
    pub proposal: CorporateActionProposal,
    pub cash_gross: Option<D>,
    pub cash_tax: Option<D>,
    pub cash_net: Option<D>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyAction {
    pub id: String,
    pub request: ActionRequest,
    pub action_id: String,
    pub details: ActionDetails,
    pub expected_fingerprint: String,
    pub review: CorporateActionReview,
    pub authorization: CorporateActionApplyAuthorization,
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliverSuccessorPosition {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeSuccessorPositionDelivery {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmMergerCashReceivable {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeMergerCashReceivable {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindMergerCashReceivableCash {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    pub cash_root: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeMergerCashReceivableCashBinding {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbandonRightsEntitlement {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeRightsEntitlementAbandonment {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExerciseRightsEntitlement {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeRightsEntitlementExercise {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindRightsExerciseCash {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    pub cash_root: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeRightsExerciseCashBinding {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SellRightsEntitlement {
    pub id: String,
    pub request: ActionRequest,
    pub application_id: String,
    pub expected_entitlement_fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<D>,
    pub cash_root: String,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeRightsEntitlementSale {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ActionRecordBody {
    Apply {
        candidate: Box<ActionCandidate>,
        review: Box<CorporateActionReview>,
        authorization: Box<CorporateActionApplyAuthorization>,
    },
    Revoke {
        target: String,
        reason: String,
    },
    DeliverSuccessorPosition {
        application_id: String,
        expected_entitlement_fingerprint: String,
        evidence: String,
    },
    RevokeSuccessorPositionDelivery {
        target: String,
        reason: String,
    },
    ConfirmMergerCashReceivable {
        application_id: String,
        expected_entitlement_fingerprint: String,
        evidence: String,
    },
    RevokeMergerCashReceivable {
        target: String,
        reason: String,
    },
    BindMergerCashReceivableCash {
        application_id: String,
        expected_entitlement_fingerprint: String,
        cash_root: String,
        evidence: String,
    },
    RevokeMergerCashReceivableCashBinding { target: String, reason: String },
    AbandonRightsEntitlement {
        application_id: String,
        expected_entitlement_fingerprint: String,
        evidence: String,
    },
    RevokeRightsEntitlementAbandonment { target: String, reason: String },
    ExerciseRightsEntitlement {
        application_id: String,
        expected_entitlement_fingerprint: String,
        evidence: String,
    },
    RevokeRightsEntitlementExercise { target: String, reason: String },
    BindRightsExerciseCash {
        application_id: String,
        expected_entitlement_fingerprint: String,
        cash_root: String,
        evidence: String,
    },
    RevokeRightsExerciseCashBinding { target: String, reason: String },
    SellRightsEntitlement {
        application_id: String,
        expected_entitlement_fingerprint: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<D>,
        cash_root: String,
        evidence: String,
    },
    RevokeRightsEntitlementSale { target: String, reason: String },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionRecord {
    pub id: String,
    pub scope: ActionScope,
    pub operator: String,
    pub recorded_ms: i64,
    pub body: ActionRecordBody,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionInputs {
    pub instrument: Instrument,
    pub listing: ListingVersion,
    pub trades: Vec<TradeExecution>,
    pub observations: Vec<CorporateActionObservation>,
    pub records: Vec<ActionRecord>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DividendEntitlement {
    pub application_id: String,
    pub currency: String,
    pub payable_ms: i64,
    pub gross: D,
    pub tax: D,
    pub net: D,
    pub due: bool,
    pub cash_booked: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RightsEntitlement {
    pub application_id: String,
    pub deliverable_instrument: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deliverable_listing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deliverable_listing_revision: Option<u32>,
    pub quantity: D,
    pub subscription_price_per_unit: D,
    pub maximum_subscription_cash: D,
    #[serde(with = "crate::integer_text")]
    pub exercise_deadline_ms: i64,
    pub exercise_booked: bool,
    pub cash_booked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sold_quantity: Option<D>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub abandoned: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub expired: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorPositionEntitlement {
    pub application_id: String,
    pub instrument: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing_revision: Option<u32>,
    pub quantity: D,
    pub book_cost: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_book_cost: Option<D>,
    pub cost_currency: String,
    pub position_booked: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MergerCashReceivable {
    pub application_id: String,
    pub currency: String,
    #[serde(with = "crate::integer_text")]
    pub payable_ms: i64,
    pub amount: D,
    pub book_cost: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withholding_tax_jurisdiction: Option<String>,
    pub receivable_confirmed: bool,
    pub cash_booked: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionReport {
    pub version: String,
    pub request: ActionRequest,
    pub inputs: ActionInputs,
    pub status: CostStatus,
    pub issue: Option<String>,
    pub position: Option<PositionProjection>,
    pub dividends: Vec<DividendEntitlement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rights_entitlements: Vec<RightsEntitlement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successor_positions: Vec<SuccessorPositionEntitlement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merger_cash_receivables: Vec<MergerCashReceivable>,
    pub applied: Vec<String>,
    pub input_fingerprint: String,
    pub writes_trades_or_cash: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorPositionRequest {
    pub context: AccountContext,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    #[serde(with = "crate::integer_text")]
    pub business_ms: i64,
    #[serde(with = "crate::integer_text")]
    pub known_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorPositionEffect {
    pub id: String,
    #[serde(with = "crate::integer_text")]
    pub effective_ms: i64,
    pub numerator: D,
    pub denominator: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplySuccessorPositionEffect {
    pub id: String,
    pub request: SuccessorPositionRequest,
    pub action_observation_id: String,
    pub effect: SuccessorPositionEffect,
    pub expected_delivery_fingerprint: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorPositionView {
    pub version: String,
    pub request: SuccessorPositionRequest,
    pub status: CostStatus,
    pub issue: Option<String>,
    pub delivered: Vec<SuccessorPositionEntitlement>,
    pub position: Option<PositionProjection>,
    pub input_fingerprint: String,
    pub writes_trades_or_cash: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
    #[error("invalid action request")]
    Invalid,
    #[error("human permission required")]
    HumanRequired,
    #[error("action preview changed or is not applicable")]
    Stale,
}
type Result<T> = std::result::Result<T, ActionError>;
fn zero() -> D {
    "0".parse().unwrap()
}
fn text(s: &str) -> bool {
    !s.is_empty() && s.len() <= 1024 && s.trim() == s && !s.chars().any(char::is_control)
}
fn hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
fn valid_withholding_tax_jurisdiction(value: &str) -> bool {
    value.len() == 2 && value.bytes().all(|byte| byte.is_ascii_uppercase())
}
fn valid_successor_position_request(q: &SuccessorPositionRequest) -> bool {
    q.context.validate().is_ok()
        && [&q.catalog, &q.instrument, &q.listing]
            .iter()
            .all(|value| valid_id(value))
        && q.listing_revision > 0
        && (0..=MAX_TIME_MS).contains(&q.business_ms)
        && (q.business_ms..=MAX_TIME_MS).contains(&q.known_ms)
}
fn key(a: &CorporateActionObservation) -> String {
    fingerprint(&(
        &a.catalog,
        &a.instrument,
        &a.listing,
        a.listing_revision,
        a.kind,
        a.effective_ms,
    ))
}
fn human(s: &ActionScope, actor: &ProjectionActor) -> Result<()> {
    if matches!(actor, ProjectionActor::Human{user_id} if user_id==&s.context.owner) {
        Ok(())
    } else {
        Err(ActionError::HumanRequired)
    }
}
pub fn record_valid(r: &ActionRecord) -> bool {
    if !valid_id(&r.id)
        || r.scope.context.validate().is_err()
        || r.operator != r.scope.context.owner
        || !(0..=MAX_TIME_MS).contains(&r.recorded_ms)
    {
        return false;
    }
    match &r.body {
        ActionRecordBody::Revoke { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::DeliverSuccessorPosition {
            application_id,
            expected_entitlement_fingerprint,
            evidence,
        } => {
            valid_id(application_id)
                && hash(expected_entitlement_fingerprint)
                && text(evidence)
        }
        ActionRecordBody::RevokeSuccessorPositionDelivery { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::ConfirmMergerCashReceivable {
            application_id,
            expected_entitlement_fingerprint,
            evidence,
        } => {
            valid_id(application_id)
                && hash(expected_entitlement_fingerprint)
                && text(evidence)
        }
        ActionRecordBody::RevokeMergerCashReceivable { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::BindMergerCashReceivableCash { application_id, expected_entitlement_fingerprint, cash_root, evidence } => {
            valid_id(application_id) && hash(expected_entitlement_fingerprint) && valid_id(cash_root) && text(evidence)
        }
        ActionRecordBody::RevokeMergerCashReceivableCashBinding { target, reason } => valid_id(target) && target != &r.id && text(reason),
        ActionRecordBody::AbandonRightsEntitlement { application_id, expected_entitlement_fingerprint, evidence } => {
            valid_id(application_id) && hash(expected_entitlement_fingerprint) && text(evidence)
        }
        ActionRecordBody::RevokeRightsEntitlementAbandonment { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::ExerciseRightsEntitlement { application_id, expected_entitlement_fingerprint, evidence } => {
            valid_id(application_id) && hash(expected_entitlement_fingerprint)
                && text(evidence)
        }
        ActionRecordBody::RevokeRightsEntitlementExercise { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::BindRightsExerciseCash { application_id, expected_entitlement_fingerprint, cash_root, evidence } => {
            valid_id(application_id) && hash(expected_entitlement_fingerprint) && valid_id(cash_root) && text(evidence)
        }
        ActionRecordBody::RevokeRightsExerciseCashBinding { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::SellRightsEntitlement { application_id, expected_entitlement_fingerprint, quantity, cash_root, evidence } => {
            valid_id(application_id) && hash(expected_entitlement_fingerprint)
                && quantity.as_ref().is_none_or(|value| value.decimal() > Decimal::ZERO && value.decimal().fract() == Decimal::ZERO)
                && valid_id(cash_root) && text(evidence)
        }
        ActionRecordBody::RevokeRightsEntitlementSale { target, reason } => {
            valid_id(target) && target != &r.id && text(reason)
        }
        ActionRecordBody::Apply {
            candidate: c,
            review,
            authorization: a,
        } => {
            matches!(
                c.version.as_str(),
                VERSION
                    | RIGHTS_VERSION
                    | SPIN_OFF_VERSION
                    | MERGER_VERSION
                    | SUCCESSOR_IDENTITY_VERSION
                    | MERGER_CASH_VERSION
                    | MERGER_FRACTIONAL_CASH_VERSION
                    | MULTI_SUCCESSOR_VERSION
                    | MULTI_SUCCESSOR_MERGER_VERSION
                    | CROSS_CURRENCY_SUCCESSOR_VERSION
                    | MERGER_CASH_TAX_JURISDICTION_VERSION
                    | MULTI_SUCCESSOR_MERGER_CASH_VERSION
                    | MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION
                    | CROSS_CURRENCY_SUCCESSOR_CASH_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION
                    | CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION
                    | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION
                    | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION
                    | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION
                    | MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION
                    | MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION
            ) && c.request.scope == r.scope
                && review.validate_for(&c.proposal).is_ok()
                && a.validate_for(review).is_ok()
                && review.decision == ReviewDecision::Approve
                && review.supersedes.is_none()
                && review.reviewer == r.operator
                && a.operator == r.operator
                && text(&review.reason)
                && text(&a.reason)
                && review.recorded_ms >= c.request.known_ms
                && a.recorded_ms >= review.recorded_ms
                && r.recorded_ms >= a.recorded_ms
        }
    }
}
fn active<'a>(
    records: &'a [ActionRecord],
    scope: &ActionScope,
) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|r| (r.recorded_ms, &r.id));
    let mut seen = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    let mut permissions = BTreeSet::new();
    for r in sorted {
        if &r.scope != scope || !record_valid(r) || seen.contains_key(&r.id) {
            return Err("application_identity_or_scope_invalid");
        }
        match &r.body {
            ActionRecordBody::Apply { authorization, .. } => {
                if !permissions.insert(&authorization.id) {
                    return Err("permission_already_consumed");
                }
            }
            ActionRecordBody::Revoke { target, .. } => {
                if !seen.get(target).is_some_and(|v: &&ActionRecord| {
                    matches!(v.body, ActionRecordBody::Apply { .. })
                        && v.recorded_ms < r.recorded_ms
                }) || !revoked.insert(target)
                {
                    return Err("revocation_chain_invalid");
                }
            }
            ActionRecordBody::DeliverSuccessorPosition { .. }
            | ActionRecordBody::RevokeSuccessorPositionDelivery { .. }
            | ActionRecordBody::ConfirmMergerCashReceivable { .. }
            | ActionRecordBody::RevokeMergerCashReceivable { .. }
            | ActionRecordBody::BindMergerCashReceivableCash { .. }
            | ActionRecordBody::RevokeMergerCashReceivableCashBinding { .. }
            | ActionRecordBody::AbandonRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementAbandonment { .. }
            | ActionRecordBody::ExerciseRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementExercise { .. }
            | ActionRecordBody::BindRightsExerciseCash { .. }
            | ActionRecordBody::RevokeRightsExerciseCashBinding { .. }
            | ActionRecordBody::SellRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementSale { .. } => {}
        }
        seen.insert(&r.id, r);
    }
    let out: Vec<_> = seen
        .into_values()
        .filter(|r| matches!(r.body, ActionRecordBody::Apply { .. }) && !revoked.contains(&r.id))
        .collect();
    let mut keys = BTreeSet::new();
    for r in &out {
        if let ActionRecordBody::Apply { candidate, .. } = &r.body
            && !keys.insert(&candidate.key)
        {
            return Err("duplicate_action_application");
        }
    }
    Ok(out)
}
fn active_successor_deliveries<'a>(
    records: &'a [ActionRecord],
    scope: &ActionScope,
) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut deliveries = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) {
            return Err("successor_delivery_identity_or_scope_invalid");
        }
        match &record.body {
            ActionRecordBody::DeliverSuccessorPosition { .. } => {
                if deliveries.insert(record.id.as_str(), record).is_some() {
                    return Err("successor_delivery_duplicate_id");
                }
            }
            ActionRecordBody::RevokeSuccessorPositionDelivery { target, .. } => {
                let Some(original) = deliveries.get(target.as_str()) else {
                    return Err("successor_delivery_revocation_invalid");
                };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) {
                    return Err("successor_delivery_revocation_invalid");
                }
            }
            ActionRecordBody::Apply { .. }
            | ActionRecordBody::Revoke { .. }
            | ActionRecordBody::ConfirmMergerCashReceivable { .. }
            | ActionRecordBody::RevokeMergerCashReceivable { .. }
            | ActionRecordBody::BindMergerCashReceivableCash { .. }
            | ActionRecordBody::RevokeMergerCashReceivableCashBinding { .. }
            | ActionRecordBody::AbandonRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementAbandonment { .. }
            | ActionRecordBody::ExerciseRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementExercise { .. }
            | ActionRecordBody::BindRightsExerciseCash { .. }
            | ActionRecordBody::RevokeRightsExerciseCashBinding { .. }
            | ActionRecordBody::SellRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementSale { .. } => {}
        }
    }
    let mut entitlements = BTreeSet::new();
    let mut out = Vec::new();
    for (id, record) in deliveries {
        if revoked.contains(id) {
            continue;
        }
        let ActionRecordBody::DeliverSuccessorPosition { application_id, expected_entitlement_fingerprint, .. } = &record.body else {
            unreachable!()
        };
        if !entitlements.insert((application_id.as_str(), expected_entitlement_fingerprint.as_str())) {
            return Err("successor_delivery_already_active");
        }
        out.push(record);
    }
    Ok(out)
}
fn active_merger_cash_receivables<'a>(
    records: &'a [ActionRecord],
    scope: &ActionScope,
) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut confirmations = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) {
            return Err("merger_cash_receivable_identity_or_scope_invalid");
        }
        match &record.body {
            ActionRecordBody::ConfirmMergerCashReceivable { .. } => {
                if confirmations.insert(record.id.as_str(), record).is_some() {
                    return Err("merger_cash_receivable_duplicate_id");
                }
            }
            ActionRecordBody::RevokeMergerCashReceivable { target, .. } => {
                let Some(original) = confirmations.get(target.as_str()) else {
                    return Err("merger_cash_receivable_revocation_invalid");
                };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) {
                    return Err("merger_cash_receivable_revocation_invalid");
                }
            }
            ActionRecordBody::Apply { .. }
            | ActionRecordBody::Revoke { .. }
            | ActionRecordBody::DeliverSuccessorPosition { .. }
            | ActionRecordBody::RevokeSuccessorPositionDelivery { .. }
            | ActionRecordBody::BindMergerCashReceivableCash { .. }
            | ActionRecordBody::RevokeMergerCashReceivableCashBinding { .. }
            | ActionRecordBody::AbandonRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementAbandonment { .. }
            | ActionRecordBody::ExerciseRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementExercise { .. }
            | ActionRecordBody::BindRightsExerciseCash { .. }
            | ActionRecordBody::RevokeRightsExerciseCashBinding { .. }
            | ActionRecordBody::SellRightsEntitlement { .. }
            | ActionRecordBody::RevokeRightsEntitlementSale { .. } => {}
        }
    }
    let mut applications = BTreeSet::new();
    let mut out = Vec::new();
    for (id, record) in confirmations {
        if revoked.contains(id) {
            continue;
        }
        let ActionRecordBody::ConfirmMergerCashReceivable { application_id, .. } = &record.body else {
            unreachable!()
        };
        if !applications.insert(application_id.as_str()) {
            return Err("merger_cash_receivable_already_active");
        }
        out.push(record);
    }
    Ok(out)
}
fn active_merger_cash_bindings<'a>(records: &'a [ActionRecord], scope: &ActionScope) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut bindings = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) { return Err("merger_cash_binding_identity_or_scope_invalid"); }
        match &record.body {
            ActionRecordBody::BindMergerCashReceivableCash { .. } => { if bindings.insert(record.id.as_str(), record).is_some() { return Err("merger_cash_binding_duplicate_id"); } }
            ActionRecordBody::RevokeMergerCashReceivableCashBinding { target, .. } => {
                let Some(original) = bindings.get(target.as_str()) else { return Err("merger_cash_binding_revocation_invalid"); };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) { return Err("merger_cash_binding_revocation_invalid"); }
            }
            _ => {}
        }
    }
    let mut applications = BTreeSet::new(); let mut cash_roots = BTreeSet::new(); let mut out = Vec::new();
    for (id, record) in bindings { if revoked.contains(id) { continue; }
        let ActionRecordBody::BindMergerCashReceivableCash { application_id, cash_root, .. } = &record.body else { unreachable!() };
        if !applications.insert(application_id.as_str()) || !cash_roots.insert(cash_root.as_str()) { return Err("merger_cash_binding_already_active"); }
        out.push(record);
    }
    Ok(out)
}
fn active_rights_abandonments<'a>(records: &'a [ActionRecord], scope: &ActionScope) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut abandonments = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) { return Err("rights_abandonment_identity_or_scope_invalid"); }
        match &record.body {
            ActionRecordBody::AbandonRightsEntitlement { .. } => {
                if abandonments.insert(record.id.as_str(), record).is_some() { return Err("rights_abandonment_duplicate_id"); }
            }
            ActionRecordBody::RevokeRightsEntitlementAbandonment { target, .. } => {
                let Some(original) = abandonments.get(target.as_str()) else { return Err("rights_abandonment_revocation_invalid"); };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) { return Err("rights_abandonment_revocation_invalid"); }
            }
            _ => {}
        }
    }
    let mut applications = BTreeSet::new();
    let mut out = Vec::new();
    for (id, record) in abandonments {
        if revoked.contains(id) { continue; }
        let ActionRecordBody::AbandonRightsEntitlement { application_id, .. } = &record.body else { unreachable!() };
        if !applications.insert(application_id.as_str()) { return Err("rights_abandonment_already_active"); }
        out.push(record);
    }
    Ok(out)
}
fn active_rights_exercises<'a>(records: &'a [ActionRecord], scope: &ActionScope) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut exercises = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) { return Err("rights_exercise_identity_or_scope_invalid"); }
        match &record.body {
            ActionRecordBody::ExerciseRightsEntitlement { .. } => {
                if exercises.insert(record.id.as_str(), record).is_some() { return Err("rights_exercise_duplicate_id"); }
            }
            ActionRecordBody::RevokeRightsEntitlementExercise { target, .. } => {
                let Some(original) = exercises.get(target.as_str()) else { return Err("rights_exercise_revocation_invalid"); };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) { return Err("rights_exercise_revocation_invalid"); }
            }
            _ => {}
        }
    }
    let mut applications = BTreeSet::new();
    let mut out = Vec::new();
    for (id, record) in exercises {
        if revoked.contains(id) { continue; }
        let ActionRecordBody::ExerciseRightsEntitlement { application_id, .. } = &record.body else { unreachable!() };
        if !applications.insert(application_id.as_str()) { return Err("rights_exercise_already_active"); }
        out.push(record);
    }
    Ok(out)
}
pub fn active_rights_exercise_cash_bindings<'a>(records: &'a [ActionRecord], scope: &ActionScope) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut bindings = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) { return Err("rights_exercise_cash_binding_identity_or_scope_invalid"); }
        match &record.body {
            ActionRecordBody::BindRightsExerciseCash { .. } => {
                if bindings.insert(record.id.as_str(), record).is_some() { return Err("rights_exercise_cash_binding_duplicate_id"); }
            }
            ActionRecordBody::RevokeRightsExerciseCashBinding { target, .. } => {
                let Some(original) = bindings.get(target.as_str()) else { return Err("rights_exercise_cash_binding_revocation_invalid"); };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) { return Err("rights_exercise_cash_binding_revocation_invalid"); }
            }
            _ => {}
        }
    }
    let mut applications = BTreeSet::new(); let mut cash_roots = BTreeSet::new(); let mut out = Vec::new();
    for (id, record) in bindings {
        if revoked.contains(id) { continue; }
        let ActionRecordBody::BindRightsExerciseCash { application_id, cash_root, .. } = &record.body else { unreachable!() };
        if !applications.insert(application_id.as_str()) || !cash_roots.insert(cash_root.as_str()) { return Err("rights_exercise_cash_binding_already_active"); }
        out.push(record);
    }
    Ok(out)
}
pub fn active_rights_sales<'a>(records: &'a [ActionRecord], scope: &ActionScope) -> std::result::Result<Vec<&'a ActionRecord>, &'static str> {
    let mut sorted: Vec<_> = records.iter().collect();
    sorted.sort_by_key(|record| (record.recorded_ms, &record.id));
    let mut sales = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    for record in sorted {
        if &record.scope != scope || !record_valid(record) { return Err("rights_sale_identity_or_scope_invalid"); }
        match &record.body {
            ActionRecordBody::SellRightsEntitlement { .. } => {
                if sales.insert(record.id.as_str(), record).is_some() { return Err("rights_sale_duplicate_id"); }
            }
            ActionRecordBody::RevokeRightsEntitlementSale { target, .. } => {
                let Some(original) = sales.get(target.as_str()) else { return Err("rights_sale_revocation_invalid"); };
                if original.recorded_ms >= record.recorded_ms || !revoked.insert(target.as_str()) { return Err("rights_sale_revocation_invalid"); }
            }
            _ => {}
        }
    }
    let mut applications = BTreeSet::new(); let mut cash_roots = BTreeSet::new(); let mut out = Vec::new();
    for (id, record) in sales {
        if revoked.contains(id) { continue; }
        let ActionRecordBody::SellRightsEntitlement { application_id, cash_root, .. } = &record.body else { unreachable!() };
        if !applications.insert(application_id.as_str()) || !cash_roots.insert(cash_root.as_str()) { return Err("rights_sale_already_active"); }
        out.push(record);
    }
    Ok(out)
}
fn build_candidate(
    q: &ActionRequest,
    input: &ActionInputs,
    group: &[CorporateActionObservation],
    details: &ActionDetails,
    effects: &[SplitEffect],
    frozen_version: Option<&str>,
) -> std::result::Result<ActionCandidate, &'static str> {
    let a = match corporate_actions::resolve(group).map_err(|_| "action_scope_invalid")? {
        CorporateActionResolution::Pending(a) => *a,
        CorporateActionResolution::Conflict => return Err("action_conflict"),
        CorporateActionResolution::Unknown => return Err("action_unknown"),
    };
    if !matches!(
        a.kind,
        Kind::StockDividend
            | Kind::Split
            | Kind::ReverseSplit
            | Kind::AdrRatio
            | Kind::FundSplit
            | Kind::CashDividend
            | Kind::FundDistribution
            | Kind::Rights
            | Kind::SpinOff
            | Kind::MergerAcquisition
    ) {
        return Err("unsupported_action_kind");
    }
    if matches!(a.kind, Kind::FundSplit | Kind::FundDistribution)
        && input.instrument.kind != InstrumentKind::Etf
    {
        return Err("fund_action_requires_etf");
    }
    if !details.confirmed
        || !text(&details.evidence)
        || details.unit != q.scope.unit
        || details.currency != q.scope.context.currency
        || details.entitlement_ms != a.effective_ms
    {
        return Err("action_unit_currency_date_or_confirmation_unknown");
    }
    if let Some(proof) = &details.successor_fx
        && !proof.valid_for(&q.scope.context.currency, details.entitlement_ms, q.known_ms)
    { return Err("cross_currency_successor_fx_invalid"); }
    let multi_quote_successor_fx = !details.successor_allocation_fx.is_empty();
    let multi_quote_cross_currency = multi_quote_successor_fx
        && details.successor_fx.is_none()
        && a.kind == Kind::MergerAcquisition
        && !a.terms.successors.is_empty()
        && details.successor_allocations.len() == a.terms.successors.len()
        && details.successor_allocation_fx.len() == details.successor_allocations.len();
    if multi_quote_successor_fx && !multi_quote_cross_currency {
        return Err("multi_successor_multi_quote_fx_terms_invalid");
    }
    if multi_quote_successor_fx {
        let mut identities = BTreeSet::new();
        let mut quotes = BTreeSet::new();
        for proof in &details.successor_allocation_fx {
            if !identities.insert((&proof.instrument, &proof.listing, proof.listing_revision))
                || !details.successor_allocations.iter().any(|allocation|
                    allocation.instrument == proof.instrument
                        && allocation.listing == proof.listing
                        && allocation.listing_revision == proof.listing_revision)
                || !proof.proof.valid_for(&q.scope.context.currency, details.entitlement_ms, q.known_ms)
            {
                return Err("multi_successor_multi_quote_fx_invalid");
            }
            quotes.insert(&proof.proof.quote_currency);
        }
        if quotes.len() < 2 {
            return Err("multi_successor_multi_quote_fx_not_distinct");
        }
    }
    let cross_currency_stock_cash = (details.successor_fx.is_some() || multi_quote_successor_fx)
        && a.kind == Kind::MergerAcquisition
        && a.terms.cash_per_unit.is_some()
        && (a.terms.cash_in_lieu_per_fractional_successor_unit.is_none()
            || (a.terms.successors.is_empty()
                && details.successor_allocations.is_empty())
            || (!a.terms.successors.is_empty()
                && details.successor_allocations.len() == a.terms.successors.len()))
        && ((a.terms.successors.is_empty() && details.successor_allocations.is_empty())
            || (!a.terms.successors.is_empty()
                && details.successor_allocations.len() == a.terms.successors.len()));
    let cross_currency_pure_exchange = a.kind == Kind::MergerAcquisition
        && a.terms.cash_per_unit.is_none()
        && a.terms.cash_in_lieu_per_fractional_successor_unit.is_none()
        && details.payable_ms.is_none()
        && details.withholding_tax.is_none()
        && details.successor_cost_numerator.is_none()
        && details.successor_cost_denominator.is_none();
    if (details.successor_fx.is_some() || multi_quote_successor_fx)
        && !cross_currency_pure_exchange
        && !cross_currency_stock_cash
    {
        return Err("cross_currency_successor_must_be_pure_exchange");
    }
    let withholding_tax_positive = details
        .withholding_tax
        .as_ref()
        .is_some_and(|value| value.decimal() > Decimal::ZERO);
    if details.withholding_tax_jurisdiction.is_some() && !withholding_tax_positive {
        return Err("merger_cash_withholding_tax_jurisdiction_unexpected");
    }
    if a.kind == Kind::MergerAcquisition
        && withholding_tax_positive
        && (frozen_version.is_none()
            || matches!(
                frozen_version,
                Some(
                    MERGER_CASH_TAX_JURISDICTION_VERSION
                        | MULTI_SUCCESSOR_MERGER_CASH_VERSION
                        | MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION
                        | MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION
                        | CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION
                        | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION
                        | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION
                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION
                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION,
                )
            ))
    {
        match details.withholding_tax_jurisdiction.as_deref() {
            None => return Err("merger_cash_withholding_tax_jurisdiction_missing"),
            Some(value) if !valid_withholding_tax_jurisdiction(value) => {
                return Err("merger_cash_withholding_tax_jurisdiction_invalid");
            }
            Some(_) => {}
        }
    }
    let trades = trade_executions::active_at(&input.trades, a.effective_ms, q.known_ms)
        .map_err(|_| "trade_history_invalid")?;
    if trades
        .iter()
        .any(|t| t.trade_ms == a.effective_ms || t.settlement_ms >= a.effective_ms)
    {
        return Err("same_time_order_or_unsettled_entitlement_unknown");
    }
    let mut before = position_projection::project_actions_at(
        &input.trades,
        a.effective_ms - 1,
        q.known_ms,
        effects,
    )
    .map_err(|_| "position_before_unavailable")?;
    before.input_fingerprint = fingerprint(&(VERSION, &trades, effects));
    let qty = before.settled_quantity;
    if before.unsettled_quantity != zero()
        || qty.decimal() <= rust_decimal::Decimal::ZERO
        || qty.decimal().fract() != rust_decimal::Decimal::ZERO
    {
        return Err("whole_positive_settled_quantity_required");
    }
    let mut after = qty;
    let mut book_cost_after = before.book_cost;
    let (mut gross, mut tax, mut net) = (None, None, None);
    let mut rights_entitlement = None;
    let mut successor_position = None;
    let mut successor_positions = vec![];
    let mut successor_identity_frozen = false;
    let mut multi_fractional_successor_count = 0usize;
    if matches!(
        a.kind,
        Kind::StockDividend
            | Kind::Split
            | Kind::ReverseSplit
            | Kind::AdrRatio
            | Kind::FundSplit
    ) {
        if details.payable_ms.is_some()
            || details.exercise_deadline_ms.is_some()
            || details.successor_cost_numerator.is_some()
            || details.successor_cost_denominator.is_some()
            || details.withholding_tax.is_some()
        {
            return Err("split_cash_terms_unsupported");
        }
        let n = a.terms.ratio_numerator.ok_or("ratio_missing")?;
        let d = a.terms.ratio_denominator.ok_or("ratio_missing")?;
        if (matches!(
            a.kind,
            Kind::StockDividend | Kind::Split | Kind::FundSplit
        ) && n.decimal() <= d.decimal())
            || (a.kind == Kind::ReverseSplit && n.decimal() >= d.decimal())
        {
            return Err("ratio_direction_invalid");
        }
        if a.kind == Kind::AdrRatio && n == d {
            return Err("ratio_no_change");
        }
        after = position_projection::exact_ratio(qty, n, d).map_err(|_| "ratio_not_exact")?;
        if after.decimal().fract() != rust_decimal::Decimal::ZERO {
            return Err("fractional_share_policy_unsupported");
        }
    } else if a.kind == Kind::Rights {
        if details.payable_ms.is_some()
            || details.successor_cost_numerator.is_some()
            || details.successor_cost_denominator.is_some()
            || details.withholding_tax.is_some()
        {
            return Err("rights_dividend_terms_unsupported");
        }
        let deadline = details
            .exercise_deadline_ms
            .ok_or("rights_exercise_deadline_missing")?;
        if !(a.effective_ms + 1..=MAX_TIME_MS).contains(&deadline) {
            return Err("rights_exercise_deadline_invalid");
        }
        let n = a.terms.ratio_numerator.ok_or("ratio_missing")?;
        let d = a.terms.ratio_denominator.ok_or("ratio_missing")?;
        let quantity =
            position_projection::exact_ratio(qty, n, d).map_err(|_| "rights_ratio_not_exact")?;
        if quantity.decimal() <= rust_decimal::Decimal::ZERO
            || quantity.decimal().fract() != rust_decimal::Decimal::ZERO
        {
            return Err("fractional_rights_policy_unsupported");
        }
        let price = a
            .terms
            .cash_per_unit
            .ok_or("rights_subscription_price_missing")?;
        let listing = details.successor_listing.clone().ok_or("rights_deliverable_listing_missing")?;
        let listing_revision = details.successor_listing_revision.ok_or("rights_deliverable_listing_missing")?;
        if !valid_id(&listing) || listing_revision == 0 {
            return Err("rights_deliverable_listing_invalid");
        }
        let maximum_cash = quantity
            .checked_mul_lossless(price)
            .map_err(|_| "rights_precision_limit")?;
        rights_entitlement = Some(Box::new(RightsEntitlementPlan {
            deliverable_instrument: a
                .terms
                .successor_instrument
                .clone()
                .ok_or("rights_deliverable_instrument_missing")?,
            deliverable_listing: Some(listing),
            deliverable_listing_revision: Some(listing_revision),
            quantity,
            subscription_price_per_unit: price,
            maximum_subscription_cash: maximum_cash,
            exercise_deadline_ms: deadline,
        }));
    } else if a.kind == Kind::SpinOff {
        if details.payable_ms.is_some()
            || details.exercise_deadline_ms.is_some()
            || details.withholding_tax.is_some()
            || a.terms.cash_per_unit.is_some()
        {
            return Err("spin_off_cash_or_date_terms_unsupported");
        }
        if !a.terms.successors.is_empty() {
            if details.successor_cost_numerator.is_some()
                || details.successor_cost_denominator.is_some()
                || details.successor_listing.is_some()
                || details.successor_listing_revision.is_some()
                || details.successor_allocations.len() != a.terms.successors.len()
            {
                return Err("multi_successor_spin_off_terms_invalid");
            }
            let mut instruments = BTreeSet::new();
            let mut listings = BTreeSet::new();
            let mut total_cost = zero();
            for (successor, allocation) in a.terms.successors.iter().zip(&details.successor_allocations) {
                if successor.instrument != allocation.instrument
                    || !valid_id(&allocation.instrument)
                    || !valid_id(&allocation.listing)
                    || allocation.listing_revision == 0
                    || allocation.cost_numerator.decimal() <= Decimal::ZERO
                    || allocation.cost_denominator.decimal() <= Decimal::ZERO
                    || allocation.cost_numerator.decimal() >= allocation.cost_denominator.decimal()
                    || !instruments.insert(&allocation.instrument)
                    || !listings.insert((&allocation.listing, allocation.listing_revision))
                {
                    return Err("multi_successor_spin_off_terms_invalid");
                }
                let quantity = position_projection::exact_ratio(
                    qty,
                    successor.ratio_numerator,
                    successor.ratio_denominator,
                )
                .map_err(|_| "multi_successor_spin_off_ratio_not_exact")?;
                if quantity.decimal() <= Decimal::ZERO || quantity.decimal().fract() != Decimal::ZERO {
                    return Err("multi_successor_spin_off_quantity_invalid");
                }
                let cost = position_projection::exact_ratio(
                    before.book_cost,
                    allocation.cost_numerator,
                    allocation.cost_denominator,
                )
                .map_err(|_| "multi_successor_spin_off_cost_not_exact")?;
                total_cost = total_cost
                    .checked_add_exact(cost)
                    .map_err(|_| "multi_successor_spin_off_cost_not_exact")?;
                successor_positions.push(SuccessorPositionPlan {
                    instrument: allocation.instrument.clone(),
                    listing: Some(allocation.listing.clone()),
                    listing_revision: Some(allocation.listing_revision),
                    quantity,
                    book_cost: cost,
                    source_book_cost: None,
                    cost_currency: None,
                });
            }
            if total_cost.decimal() <= Decimal::ZERO || total_cost.decimal() >= before.book_cost.decimal() {
                return Err("multi_successor_spin_off_cost_allocation_invalid");
            }
            book_cost_after = before
                .book_cost
                .checked_sub_exact(total_cost)
                .map_err(|_| "multi_successor_spin_off_cost_not_exact")?;
            successor_identity_frozen = true;
        } else {
        let allocation_n = details
            .successor_cost_numerator
            .ok_or("spin_off_cost_allocation_missing")?;
        let allocation_d = details
            .successor_cost_denominator
            .ok_or("spin_off_cost_allocation_missing")?;
        if allocation_n.decimal() <= rust_decimal::Decimal::ZERO
            || allocation_d.decimal() <= rust_decimal::Decimal::ZERO
            || allocation_n.decimal() >= allocation_d.decimal()
        {
            return Err("spin_off_cost_allocation_invalid");
        }
        let child_quantity = position_projection::exact_ratio(
            qty,
            a.terms.ratio_numerator.ok_or("ratio_missing")?,
            a.terms.ratio_denominator.ok_or("ratio_missing")?,
        )
        .map_err(|_| "spin_off_ratio_not_exact")?;
        if child_quantity.decimal() <= rust_decimal::Decimal::ZERO
            || child_quantity.decimal().fract() != rust_decimal::Decimal::ZERO
        {
            return Err("fractional_successor_policy_unsupported");
        }
        let child_cost =
            position_projection::exact_ratio(before.book_cost, allocation_n, allocation_d)
                .map_err(|_| "spin_off_cost_allocation_not_exact")?;
        book_cost_after = before
            .book_cost
            .checked_sub_exact(child_cost)
            .map_err(|_| "spin_off_cost_allocation_not_exact")?;
        let (listing, listing_revision) = successor_listing_identity(details, frozen_version)?;
        successor_identity_frozen = listing.is_some();
        successor_position = Some(Box::new(SuccessorPositionPlan {
            instrument: a
                .terms
                .successor_instrument
                .clone()
                .ok_or("spin_off_successor_instrument_missing")?,
            listing,
            listing_revision,
            quantity: child_quantity,
            book_cost: child_cost,
            source_book_cost: None,
            cost_currency: None,
        }));
        }
    } else if a.kind == Kind::MergerAcquisition {
        if !a.terms.successors.is_empty() {
            let multi_successor_cash = a.terms.cash_per_unit;
            let multi_successor_cash_in_lieu = a.terms.cash_in_lieu_per_fractional_successor_unit;
            let multi_successor_cash_receivable =
                multi_successor_cash.is_some() || multi_successor_cash_in_lieu.is_some();
            if details.exercise_deadline_ms.is_some()
                || (!multi_successor_cash_receivable
                    && (details.payable_ms.is_some() || details.withholding_tax.is_some()))
                || details.successor_cost_numerator.is_some()
                || details.successor_cost_denominator.is_some()
                || details.successor_listing.is_some()
                || details.successor_listing_revision.is_some()
                || details.successor_allocations.len() != a.terms.successors.len()
            {
                return Err("multi_successor_merger_terms_invalid");
            }
            if multi_successor_cash_receivable {
                let payable = details
                    .payable_ms
                    .ok_or("merger_cash_payment_date_missing")?;
                if !(a.effective_ms..=MAX_TIME_MS).contains(&payable)
                    || multi_successor_cash.is_some_and(|cash_per_unit| cash_per_unit.decimal() <= Decimal::ZERO)
                    || multi_successor_cash_in_lieu
                        .is_some_and(|cash_in_lieu| cash_in_lieu.decimal() <= Decimal::ZERO)
                {
                    return Err("multi_successor_merger_cash_terms_invalid");
                }
            }
            let mut instruments = BTreeSet::new();
            let mut listings = BTreeSet::new();
            let mut total_cost = zero();
            let mut fractional_successor_units = vec![];
            for (successor, allocation) in a.terms.successors.iter().zip(&details.successor_allocations) {
                if successor.instrument != allocation.instrument
                    || !valid_id(&allocation.instrument)
                    || !valid_id(&allocation.listing)
                    || allocation.listing_revision == 0
                    || allocation.cost_numerator.decimal() <= Decimal::ZERO
                    || allocation.cost_denominator.decimal() <= Decimal::ZERO
                    || allocation.cost_numerator.decimal() >= allocation.cost_denominator.decimal()
                    || !instruments.insert(&allocation.instrument)
                    || !listings.insert((&allocation.listing, allocation.listing_revision))
                {
                    return Err("multi_successor_merger_terms_invalid");
                }
                let exact_quantity = position_projection::exact_ratio(
                    qty,
                    successor.ratio_numerator,
                    successor.ratio_denominator,
                )
                .map_err(|_| "multi_successor_merger_ratio_not_exact")?;
                let quantity = if exact_quantity.decimal().fract() == Decimal::ZERO {
                    exact_quantity
                } else {
                    let Some(_) = multi_successor_cash_in_lieu else {
                        return Err("multi_successor_merger_quantity_invalid");
                    };
                    let child_quantity = D::from_decimal(exact_quantity.decimal().trunc());
                    let fractional_quantity = exact_quantity
                        .checked_sub_exact(child_quantity)
                        .map_err(|_| "multi_successor_merger_cash_precision_limit")?;
                    if child_quantity.decimal() <= Decimal::ZERO
                        || fractional_quantity.decimal() <= Decimal::ZERO
                    {
                        return Err("multi_successor_merger_fractional_successor_invalid");
                    }
                    fractional_successor_units.push(fractional_quantity);
                    child_quantity
                };
                if quantity.decimal() <= Decimal::ZERO || quantity.decimal().fract() != Decimal::ZERO {
                    return Err("multi_successor_merger_quantity_invalid");
                }
                let cost = position_projection::exact_ratio(
                    before.book_cost,
                    allocation.cost_numerator,
                    allocation.cost_denominator,
                )
                .map_err(|_| "multi_successor_merger_cost_not_exact")?;
                total_cost = total_cost
                    .checked_add_exact(cost)
                    .map_err(|_| "multi_successor_merger_cost_not_exact")?;
                let allocation_fx = details.successor_allocation_fx.iter().find(|proof|
                    proof.instrument == allocation.instrument
                        && proof.listing == allocation.listing
                        && proof.listing_revision == allocation.listing_revision);
                let (book_cost, source_book_cost, cost_currency) = match allocation_fx
                    .map(|proof| &proof.proof)
                    .or(details.successor_fx.as_ref())
                {
                    Some(proof) => {
                        let converted = cost
                            .checked_mul_lossless(proof.rate)
                            .map_err(|_| "cross_currency_successor_cost_precision_limit")?;
                        if converted.decimal() <= Decimal::ZERO {
                            return Err("cross_currency_successor_cost_invalid");
                        }
                        (converted, Some(cost), Some(proof.quote_currency.clone()))
                    }
                    None => (cost, None, None),
                };
                successor_positions.push(SuccessorPositionPlan {
                    instrument: allocation.instrument.clone(),
                    listing: Some(allocation.listing.clone()),
                    listing_revision: Some(allocation.listing_revision),
                    quantity,
                    book_cost,
                    source_book_cost,
                    cost_currency,
                });
            }
            if multi_successor_cash_in_lieu.is_some() && fractional_successor_units.is_empty() {
                return Err("multi_successor_merger_fractional_successor_invalid");
            }
            multi_fractional_successor_count = fractional_successor_units.len();
            if multi_fractional_successor_count > 1
                && (details.successor_fx.is_some() || multi_quote_successor_fx)
            {
                // v28/v29 deliberately cover only a source-declared common CIL
                // price in the account currency. Cross-currency target variants
                // require per-successor CIL source prices and remain fail-closed.
                return Err("multi_successor_merger_multi_fractional_cross_currency_unsupported");
            }
            if multi_successor_cash_receivable {
                let parent_cash = match multi_successor_cash {
                    Some(cash_per_unit) => qty
                        .checked_mul_lossless(cash_per_unit)
                        .map_err(|_| "multi_successor_merger_cash_precision_limit")?,
                    None => zero(),
                };
                let fractional_cash = match multi_successor_cash_in_lieu {
                    Some(cash_in_lieu) => fractional_successor_units
                        .into_iter()
                        .map(|units| units.checked_mul_lossless(cash_in_lieu))
                        .collect::<std::result::Result<Vec<_>, _>>()
                        .map_err(|_| "multi_successor_merger_cash_precision_limit")?
                        .into_iter()
                        .try_fold(zero(), |total, value| total.checked_add_exact(value))
                        .map_err(|_| "multi_successor_merger_cash_precision_limit")?,
                    None if fractional_successor_units.is_empty() => zero(),
                    None => return Err("multi_successor_merger_fractional_successor_invalid"),
                };
                let cash = parent_cash
                    .checked_add_exact(fractional_cash)
                    .map_err(|_| "multi_successor_merger_cash_precision_limit")?;
                let withheld = details.withholding_tax.unwrap_or_else(zero);
                if cash.decimal() <= Decimal::ZERO
                    || withheld.decimal() < Decimal::ZERO
                    || withheld.decimal() >= cash.decimal()
                {
                    return Err("merger_cash_withholding_tax_invalid");
                }
                gross = Some(cash);
                tax = Some(withheld);
                net = Some(
                    cash.checked_sub_exact(withheld)
                        .map_err(|_| "multi_successor_merger_cash_precision_limit")?,
                );
            }
            if multi_successor_cash_receivable
                && (total_cost.decimal() <= Decimal::ZERO
                    || total_cost.decimal() >= before.book_cost.decimal())
            {
                return Err("multi_successor_merger_cash_cost_allocation_invalid");
            }
            if multi_successor_cash.is_none() && total_cost != before.book_cost {
                return Err("multi_successor_merger_cost_allocation_invalid");
            }
            after = zero();
            book_cost_after = zero();
            successor_identity_frozen = true;
        } else {
        if details.exercise_deadline_ms.is_some() {
            return Err("merger_cash_or_mixed_consideration_unsupported");
        }
        if let Some(cash_per_unit) = a.terms.cash_per_unit
            && a.terms.ratio_numerator.is_none()
            && a.terms.ratio_denominator.is_none()
            && a.terms.successor_instrument.is_none()
        {
            let payable = details
                .payable_ms
                .ok_or("merger_cash_payment_date_missing")?;
            if details.successor_cost_numerator.is_some()
                || details.successor_cost_denominator.is_some()
                || details.successor_listing.is_some()
                || details.successor_listing_revision.is_some()
            {
                return Err("pure_cash_merger_successor_terms_unsupported");
            }
            if !(a.effective_ms..=MAX_TIME_MS).contains(&payable)
                || cash_per_unit.decimal() <= rust_decimal::Decimal::ZERO
            {
                return Err("pure_cash_merger_terms_invalid");
            }
            let cash = qty
                .checked_mul_lossless(cash_per_unit)
                .map_err(|_| "pure_cash_merger_precision_limit")?;
            if cash.decimal() <= rust_decimal::Decimal::ZERO {
                return Err("pure_cash_merger_terms_invalid");
            }
            let withheld = details.withholding_tax.unwrap_or_else(zero);
            if withheld.decimal() < Decimal::ZERO || withheld.decimal() >= cash.decimal() {
                return Err("merger_cash_withholding_tax_invalid");
            }
            gross = Some(cash);
            tax = Some(withheld);
            net = Some(
                cash.checked_sub_exact(withheld)
                    .map_err(|_| "merger_cash_precision_limit")?,
            );
            after = zero();
            book_cost_after = zero();
        } else {
            let exact_successor_quantity = position_projection::exact_ratio(
                qty,
                a.terms.ratio_numerator.ok_or("ratio_missing")?,
                a.terms.ratio_denominator.ok_or("ratio_missing")?,
            )
            .map_err(|_| "merger_ratio_not_exact")?;
            let (child_quantity, child_cost) = if let Some(cash_in_lieu_per_fractional_successor_unit) =
                a.terms.cash_in_lieu_per_fractional_successor_unit
            {
                let child_quantity = D::from_decimal(exact_successor_quantity.decimal().trunc());
                let fractional_quantity = exact_successor_quantity
                    .checked_sub_exact(child_quantity)
                    .map_err(|_| "merger_fractional_successor_precision_limit")?;
                if child_quantity.decimal() <= Decimal::ZERO
                    || fractional_quantity.decimal() <= Decimal::ZERO
                {
                    return Err("merger_fractional_successor_terms_invalid");
                }
                let payable = details
                    .payable_ms
                    .ok_or("merger_cash_payment_date_missing")?;
                let allocation_n = details
                    .successor_cost_numerator
                    .ok_or("merger_cash_cost_allocation_missing")?;
                let allocation_d = details
                    .successor_cost_denominator
                    .ok_or("merger_cash_cost_allocation_missing")?;
                if !(a.effective_ms..=MAX_TIME_MS).contains(&payable)
                    || allocation_n.decimal() <= Decimal::ZERO
                    || allocation_n.decimal() >= allocation_d.decimal()
                {
                    return Err("merger_fractional_successor_terms_invalid");
                }
                let child_cost = position_projection::exact_ratio(
                    before.book_cost,
                    allocation_n,
                    allocation_d,
                )
                .map_err(|_| "merger_cash_cost_allocation_not_exact")?;
                let fractional_cash = fractional_quantity
                    .checked_mul_lossless(cash_in_lieu_per_fractional_successor_unit)
                    .map_err(|_| "merger_fractional_successor_precision_limit")?;
                let parent_cash = match a.terms.cash_per_unit {
                    Some(cash_per_unit) => qty
                        .checked_mul_lossless(cash_per_unit)
                        .map_err(|_| "merger_cash_precision_limit")?,
                    None => zero(),
                };
                let cash = parent_cash
                    .checked_add_exact(fractional_cash)
                    .map_err(|_| "merger_fractional_successor_precision_limit")?;
                if cash.decimal() <= Decimal::ZERO {
                    return Err("merger_fractional_successor_terms_invalid");
                }
                let withheld = details.withholding_tax.unwrap_or_else(zero);
                if withheld.decimal() < Decimal::ZERO || withheld.decimal() >= cash.decimal() {
                    return Err("merger_cash_withholding_tax_invalid");
                }
                gross = Some(cash);
                tax = Some(withheld);
                net = Some(
                    cash.checked_sub_exact(withheld)
                        .map_err(|_| "merger_fractional_successor_precision_limit")?,
                );
                (child_quantity, child_cost)
            } else {
                if exact_successor_quantity.decimal() <= Decimal::ZERO
                    || exact_successor_quantity.decimal().fract() != Decimal::ZERO
                {
                    return Err("fractional_successor_policy_unsupported");
                }
                let child_cost = if let Some(cash_per_unit) = a.terms.cash_per_unit {
                let payable = details.payable_ms.ok_or("merger_cash_payment_date_missing")?;
                let allocation_n = details.successor_cost_numerator.ok_or("merger_cash_cost_allocation_missing")?;
                let allocation_d = details.successor_cost_denominator.ok_or("merger_cash_cost_allocation_missing")?;
                if !(a.effective_ms..=MAX_TIME_MS).contains(&payable) || cash_per_unit.decimal() <= rust_decimal::Decimal::ZERO || allocation_n.decimal() <= rust_decimal::Decimal::ZERO || allocation_n.decimal() >= allocation_d.decimal() { return Err("merger_cash_terms_or_allocation_invalid"); }
                let child_cost = position_projection::exact_ratio(before.book_cost, allocation_n, allocation_d).map_err(|_| "merger_cash_cost_allocation_not_exact")?;
                let cash = qty.checked_mul_lossless(cash_per_unit).map_err(|_| "merger_cash_precision_limit")?;
                if cash.decimal() <= rust_decimal::Decimal::ZERO { return Err("merger_cash_terms_or_allocation_invalid"); }
                let withheld = details.withholding_tax.unwrap_or_else(zero);
                if withheld.decimal() < Decimal::ZERO || withheld.decimal() >= cash.decimal() {
                    return Err("merger_cash_withholding_tax_invalid");
                }
                gross = Some(cash);
                tax = Some(withheld);
                net = Some(
                    cash.checked_sub_exact(withheld)
                        .map_err(|_| "merger_cash_precision_limit")?,
                );
                    child_cost
                } else {
                if details.payable_ms.is_some() || details.successor_cost_numerator.is_some() || details.successor_cost_denominator.is_some() { return Err("merger_cash_or_mixed_consideration_unsupported"); }
                before.book_cost
                };
                (exact_successor_quantity, child_cost)
            };
            let (successor_book_cost, source_book_cost, cost_currency) = match &details.successor_fx {
                Some(proof) => {
                    if !cross_currency_pure_exchange && !cross_currency_stock_cash {
                        return Err("cross_currency_successor_must_be_pure_exchange");
                    }
                    let converted = child_cost
                        .checked_mul_lossless(proof.rate)
                        .map_err(|_| "cross_currency_successor_cost_precision_limit")?;
                    if converted.decimal() <= Decimal::ZERO {
                        return Err("cross_currency_successor_cost_invalid");
                    }
                    (converted, Some(child_cost), Some(proof.quote_currency.clone()))
                }
                None => (child_cost, None, None),
            };
            after = zero();
            book_cost_after = zero();
            let (listing, listing_revision) = successor_listing_identity(details, frozen_version)?;
            successor_identity_frozen = listing.is_some();
            successor_position = Some(Box::new(SuccessorPositionPlan { instrument: a.terms.successor_instrument.clone().ok_or("merger_successor_instrument_missing")?, listing, listing_revision, quantity: child_quantity, book_cost: successor_book_cost, source_book_cost, cost_currency }));
        }
        }
    } else {
        if details.exercise_deadline_ms.is_some()
            || details.successor_cost_numerator.is_some()
            || details.successor_cost_denominator.is_some()
            || details.successor_listing.is_some()
            || details.successor_listing_revision.is_some()
        {
            return Err("dividend_exercise_terms_unsupported");
        }
        let pay = details.payable_ms.ok_or("payment_date_missing")?;
        let t = details.withholding_tax.ok_or("withholding_tax_unknown")?;
        if !(a.effective_ms..=MAX_TIME_MS).contains(&pay)
            || t.decimal() < rust_decimal::Decimal::ZERO
        {
            return Err("dividend_dates_or_tax_invalid");
        }
        let g = qty
            .checked_mul_lossless(a.terms.cash_per_unit.ok_or("cash_per_unit_missing")?)
            .map_err(|_| "dividend_precision_limit")?;
        let n = g
            .checked_sub_exact(t)
            .map_err(|_| "dividend_precision_limit")?;
        if n.decimal() < rust_decimal::Decimal::ZERO {
            return Err("tax_exceeds_entitlement");
        }
        gross = Some(g);
        tax = Some(t);
        net = Some(n);
    }
    let p = FrozenPositionSnapshot {
        id: fingerprint(&(VERSION, &q.scope, &before))[..32].into(),
        projection: before,
    };
    let candidate_version = match a.kind {
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_fractional_successor_count > 1 && details.withholding_tax_jurisdiction.is_some() => MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_fractional_successor_count > 1 => MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_quote_successor_fx && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() && details.withholding_tax_jurisdiction.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_quote_successor_fx && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_quote_successor_fx && a.terms.cash_per_unit.is_some() && details.withholding_tax_jurisdiction.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_quote_successor_fx && a.terms.cash_per_unit.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && multi_quote_successor_fx => MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && details.successor_fx.is_some() && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() && details.withholding_tax_jurisdiction.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && details.successor_fx.is_some() && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && details.successor_fx.is_some() && a.terms.cash_per_unit.is_some() && details.withholding_tax_jurisdiction.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && details.successor_fx.is_some() && a.terms.cash_per_unit.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && details.successor_fx.is_some() => MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() => MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() && a.terms.cash_per_unit.is_some() => MULTI_SUCCESSOR_MERGER_CASH_VERSION,
        Kind::MergerAcquisition if details.successor_fx.is_some() && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() && successor_position.is_some() && details.withholding_tax_jurisdiction.is_some() => CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION,
        Kind::MergerAcquisition if details.successor_fx.is_some() && a.terms.cash_per_unit.is_some() && successor_position.is_some() && details.withholding_tax_jurisdiction.is_some() => CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION,
        Kind::MergerAcquisition if details.successor_fx.is_some() && a.terms.cash_in_lieu_per_fractional_successor_unit.is_some() && successor_position.is_some() => CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION,
        Kind::MergerAcquisition if details.withholding_tax_jurisdiction.is_some() => MERGER_CASH_TAX_JURISDICTION_VERSION,
        Kind::MergerAcquisition if details.successor_fx.is_some() && a.terms.cash_per_unit.is_some() && successor_position.is_some() => CROSS_CURRENCY_SUCCESSOR_CASH_VERSION,
        Kind::MergerAcquisition if details.successor_fx.is_some() && successor_position.is_some() => CROSS_CURRENCY_SUCCESSOR_VERSION,
        Kind::MergerAcquisition if !successor_positions.is_empty() => MULTI_SUCCESSOR_MERGER_VERSION,
        Kind::SpinOff if !successor_positions.is_empty() => MULTI_SUCCESSOR_VERSION,
        Kind::Rights => RIGHTS_VERSION,
        Kind::SpinOff if successor_identity_frozen => SUCCESSOR_IDENTITY_VERSION,
        Kind::MergerAcquisition
            if a.terms.cash_in_lieu_per_fractional_successor_unit.is_some()
                && successor_identity_frozen =>
        {
            MERGER_FRACTIONAL_CASH_VERSION
        }
        Kind::MergerAcquisition if a.terms.cash_per_unit.is_some() && successor_identity_frozen => MERGER_CASH_VERSION,
        Kind::MergerAcquisition if successor_identity_frozen => SUCCESSOR_IDENTITY_VERSION,
        Kind::SpinOff => SPIN_OFF_VERSION,
        Kind::MergerAcquisition => MERGER_VERSION,
        _ => VERSION,
    };
    let source_fingerprint = fingerprint(&(candidate_version, &q.scope, group, details, &p));
    let proposal = CorporateActionProposal::Proposal {
        action_id: a.id.clone(),
        position_id: p.id.clone(),
        kind: a.kind,
        settled_quantity_after: after,
        unsettled_quantity_after: zero(),
        book_cost_after,
        cash_entitlement: net,
        rights_entitlement,
        successor_position,
        successor_positions,
        source_fingerprint,
    };
    Ok(ActionCandidate {
        version: candidate_version.into(),
        request: q.clone(),
        key: key(&a),
        observations: group.to_vec(),
        details: details.clone(),
        before: p,
        proposal,
        cash_gross: gross,
        cash_tax: tax,
        cash_net: net,
    })
}
fn successor_listing_identity(
    details: &ActionDetails,
    frozen_version: Option<&str>,
) -> std::result::Result<(Option<String>, Option<u32>), &'static str> {
    match (
        details.successor_listing.as_ref(),
        details.successor_listing_revision,
    ) {
        (Some(listing), Some(revision)) if valid_id(listing) && revision > 0 => {
            Ok((Some(listing.clone()), Some(revision)))
        }
        (None, None)
            if matches!(frozen_version, Some(SPIN_OFF_VERSION | MERGER_VERSION)) =>
        {
            Ok((None, None))
        }
        (None, None) | (Some(_), None) | (None, Some(_)) => {
            Err("successor_listing_identity_missing")
        }
        _ => Err("successor_listing_identity_invalid"),
    }
}
fn normalized(q: &ActionRequest, input: &ActionInputs) -> Result<ActionInputs> {
    q.scope
        .context
        .validate()
        .map_err(|_| ActionError::Invalid)?;
    if [&q.scope.catalog, &q.scope.instrument, &q.scope.listing]
        .iter()
        .any(|s| !valid_id(s))
        || q.scope.listing_revision == 0
        || !(0..=MAX_TIME_MS).contains(&q.business_ms)
        || !(q.business_ms..=MAX_TIME_MS).contains(&q.known_ms)
    {
        return Err(ActionError::Invalid);
    }
    let mut i = input.clone();
    i.trades.retain(|v| v.recorded_ms <= q.known_ms);
    i.observations.retain(|v| v.recorded_ms <= q.known_ms);
    i.records.retain(|v| v.recorded_ms <= q.known_ms);
    i.trades.sort_by(|a, b| a.id.cmp(&b.id));
    i.observations.sort_by(|a, b| a.id.cmp(&b.id));
    i.records.sort_by(|a, b| a.id.cmp(&b.id));
    if i.trades.len() > 4096 || i.observations.len() > 256 || i.records.len() > 256 {
        return Err(ActionError::Invalid);
    }
    Ok(i)
}
fn evaluate(
    q: &ActionRequest,
    input: &ActionInputs,
    target: Option<(&str, &ActionDetails, Option<&str>)>,
) -> Result<(ActionReport, Option<ActionCandidate>)> {
    let i = normalized(q, input)?;
    let mut r = ActionReport {
        version: VERSION.into(),
        request: q.clone(),
        input_fingerprint: fingerprint(&(VERSION, q, &i)),
        inputs: i.clone(),
        status: CostStatus::Ready,
        issue: None,
        position: None,
        dividends: vec![],
        rights_entitlements: vec![],
        successor_positions: vec![],
        merger_cash_receivables: vec![],
        applied: vec![],
        writes_trades_or_cash: false,
    };
    let result = (|| -> std::result::Result<Option<ActionCandidate>, &'static str> {
        let s = &q.scope;
        let l = &i.listing;
        let a = &i.instrument;
        if l.catalog != s.catalog
            || l.instrument != s.instrument
            || l.id != s.listing
            || l.revision != s.listing_revision
            || l.currency != s.context.currency
            || l.recorded_ms > q.known_ms
            || a.catalog != s.catalog
            || a.id != s.instrument
            || a.recorded_ms > q.known_ms
            || !matches!(
                a.kind,
                InstrumentKind::Stock | InstrumentKind::Etf | InstrumentKind::DepositaryReceipt
            )
            || s.unit != "listing_unit"
        {
            return Err("identity_unit_currency_or_asset_unsupported");
        }
        let h = s.history.as_ref().ok_or("history_coverage_unknown")?;
        if h.flat_at_ms < 0
            || h.flat_at_ms >= q.business_ms
            || h.actions_through_ms < q.business_ms
            || h.actions_through_ms > MAX_TIME_MS
            || h.recorded_ms > q.known_ms
            || h.recorded_ms < 0
            || !text(&h.evidence)
        {
            return Err("history_coverage_unknown");
        }
        let in_period = |t| {
            l.periods
                .iter()
                .any(|p| p.from_ms <= t && p.to_ms.is_none_or(|end| t < end))
        };
        if i.trades.iter().any(|t| {
            t.owner != s.context.owner
                || t.account != s.context.account
                || t.catalog != s.catalog
                || t.instrument != s.instrument
                || t.listing != s.listing
                || t.listing_revision != s.listing_revision
                || t.currency != s.context.currency
                || t.trade_ms <= h.flat_at_ms
                || !in_period(t.trade_ms)
        }) {
            return Err("trade_scope_unit_or_date_invalid");
        }
        trade_executions::active_at(&i.trades, q.business_ms, q.known_ms)
            .map_err(|_| "trade_reversal_or_order_invalid")?;
        let mut ids = BTreeSet::new();
        let mut groups = BTreeMap::<String, Vec<CorporateActionObservation>>::new();
        for o in &i.observations {
            if !ids.insert(&o.id)
                || o.validate().is_err()
                || o.catalog != s.catalog
                || o.instrument != s.instrument
                || o.listing != s.listing
                || o.listing_revision != s.listing_revision
                || !in_period(o.effective_ms)
            {
                return Err("action_identity_date_or_duplicate_invalid");
            }
            if o.effective_ms > h.flat_at_ms && o.effective_ms <= q.business_ms {
                groups.entry(key(o)).or_default().push(o.clone());
            }
        }
        let mut groups: Vec<_> = groups.into_values().collect();
        groups.sort_by_key(|g| g[0].effective_ms);
        if groups.len() > 32
            || groups
                .windows(2)
                .any(|g| g[0][0].effective_ms == g[1][0].effective_ms)
        {
            return Err("action_order_or_count_unsupported");
        }
        let active = active(&i.records, s)?;
        let deliveries = active_successor_deliveries(&i.records, s)?;
        let cash_confirmations = active_merger_cash_receivables(&i.records, s)?;
        let cash_bindings = active_merger_cash_bindings(&i.records, s)?;
        let rights_abandonments = active_rights_abandonments(&i.records, s)?;
        let rights_exercises = active_rights_exercises(&i.records, s)?;
        let rights_cash_bindings = active_rights_exercise_cash_bindings(&i.records, s)?;
        let rights_sales = active_rights_sales(&i.records, s)?;
        let mut effects = vec![];
        for group in groups {
            let k = key(&group[0]);
            let record = active.iter().find(
                |r| matches!(&r.body,ActionRecordBody::Apply{candidate,..} if candidate.key==k),
            );
            if let Some((id, details, frozen_version)) = target
                && group.iter().any(|a| a.id == id)
            {
                if record.is_some() {
                    return Err("action_already_applied");
                }
                return build_candidate(q, &i, &group, details, &effects, frozen_version).map(Some);
            }
            let record = record.ok_or("action_requires_human_permission")?;
            let ActionRecordBody::Apply {
                candidate: frozen, ..
            } = &record.body
            else {
                unreachable!()
            };
            let c = build_candidate(
                q,
                &i,
                &group,
                &frozen.details,
                &effects,
                Some(&frozen.version),
            )?;
            if c.proposal != frozen.proposal
                || c.before != frozen.before
                || c.observations != frozen.observations
                || c.cash_net != frozen.cash_net
            {
                return Err("application_requires_review_after_source_change");
            }
            let action = &group[0];
            if matches!(
                action.kind,
                Kind::StockDividend
                    | Kind::Split
                    | Kind::ReverseSplit
                    | Kind::AdrRatio
                    | Kind::FundSplit
            ) {
                effects.push(SplitEffect {
                    id: record.id.clone(),
                    effective_ms: action.effective_ms,
                    numerator: action.terms.ratio_numerator.unwrap(),
                    denominator: action.terms.ratio_denominator.unwrap(),
                    retained_cost_numerator: None,
                    retained_cost_denominator: None,
                });
            }
            if action.kind == Kind::SpinOff {
                let CorporateActionProposal::Proposal {
                    successor_position,
                    successor_positions,
                    book_cost_after,
                    ..
                } = &c.proposal else { unreachable!() };
                if successor_position.is_none() && successor_positions.is_empty() {
                    return Err("spin_off_successor_position_missing");
                }
                effects.push(SplitEffect {
                    id: record.id.clone(),
                    effective_ms: action.effective_ms,
                    numerator: "1".parse().expect("one is a decimal"),
                    denominator: "1".parse().expect("one is a decimal"),
                    retained_cost_numerator: if successor_positions.is_empty() {
                        c.details.successor_cost_denominator.and_then(|d| {
                            d.checked_sub_exact(c.details.successor_cost_numerator?)
                                .ok()
                        })
                    } else { Some(*book_cost_after) },
                    retained_cost_denominator: if successor_positions.is_empty() {
                        c.details.successor_cost_denominator
                    } else { Some(c.before.projection.book_cost) },
                });
            }
            if action.kind == Kind::MergerAcquisition {
                effects.push(SplitEffect {
                    id: record.id.clone(),
                    effective_ms: action.effective_ms,
                    numerator: zero(),
                    denominator: "1".parse().expect("one is a decimal"),
                    retained_cost_numerator: Some(zero()),
                    retained_cost_denominator: Some("1".parse().expect("one is a decimal")),
                });
            }
            if action.kind != Kind::MergerAcquisition
                && let (Some(gross), Some(tax), Some(net), Some(pay)) =
                (c.cash_gross, c.cash_tax, c.cash_net, c.details.payable_ms)
            {
                r.dividends.push(DividendEntitlement {
                    application_id: record.id.clone(),
                    currency: s.context.currency.clone(),
                    payable_ms: pay,
                    gross,
                    tax,
                    net,
                    due: pay <= q.business_ms,
                    cash_booked: false,
                });
            }
            if action.kind == Kind::MergerAcquisition
                && let (Some(amount), Some(pay)) = (c.cash_net, c.details.payable_ms)
            {
                let child_cost = match &c.proposal {
                    CorporateActionProposal::Proposal { successor_position: Some(child), .. } => child.source_book_cost.unwrap_or(child.book_cost),
                    CorporateActionProposal::Proposal { successor_position: None, successor_positions, .. } => successor_positions.iter().try_fold(zero(), |sum, child| {
                        sum.checked_add_exact(child.source_book_cost.unwrap_or(child.book_cost))
                    }).map_err(|_| "merger_cash_cost_allocation_not_exact")?,
                    CorporateActionProposal::NoProposal { .. } => return Err("merger_proposal_missing"),
                };
                r.merger_cash_receivables.push(MergerCashReceivable {
                    application_id: record.id.clone(),
                    currency: s.context.currency.clone(),
                    payable_ms: pay,
                    amount,
                    book_cost: c
                        .before
                        .projection
                        .book_cost
                        .checked_sub_exact(child_cost)
                        .map_err(|_| "merger_cash_cost_allocation_not_exact")?,
                    withholding_tax_jurisdiction: c.details.withholding_tax_jurisdiction.clone(),
                    receivable_confirmed: false,
                    cash_booked: false,
                });
            }
            if let CorporateActionProposal::Proposal {
                rights_entitlement: Some(rights),
                ..
            } = &c.proposal
            {
                r.rights_entitlements.push(RightsEntitlement {
                    application_id: record.id.clone(),
                    deliverable_instrument: rights.deliverable_instrument.clone(),
                    deliverable_listing: rights.deliverable_listing.clone(),
                    deliverable_listing_revision: rights.deliverable_listing_revision,
                    quantity: rights.quantity,
                    subscription_price_per_unit: rights.subscription_price_per_unit,
                    maximum_subscription_cash: rights.maximum_subscription_cash,
                    exercise_deadline_ms: rights.exercise_deadline_ms,
                    exercise_booked: false,
                    cash_booked: false,
                    sold_quantity: None,
                    sold: false,
                    abandoned: false,
                    expired: false,
                });
                if let (Some(listing), Some(listing_revision)) = (&rights.deliverable_listing, rights.deliverable_listing_revision) {
                    r.successor_positions.push(SuccessorPositionEntitlement {
                        application_id: record.id.clone(), instrument: rights.deliverable_instrument.clone(),
                        listing: Some(listing.clone()), listing_revision: Some(listing_revision), quantity: rights.quantity,
                        book_cost: rights.maximum_subscription_cash, source_book_cost: None, cost_currency: s.context.currency.clone(), position_booked: false,
                    });
                }
            }
            if let CorporateActionProposal::Proposal {
                successor_position: Some(child),
                ..
            } = &c.proposal
            {
                r.successor_positions.push(SuccessorPositionEntitlement {
                    application_id: record.id.clone(),
                    instrument: child.instrument.clone(),
                    listing: child.listing.clone(),
                    listing_revision: child.listing_revision,
                    quantity: child.quantity,
                    book_cost: child.book_cost,
                    source_book_cost: child.source_book_cost,
                    cost_currency: child.cost_currency.clone().unwrap_or_else(|| s.context.currency.clone()),
                    position_booked: false,
                });
            }
            if let CorporateActionProposal::Proposal { successor_positions, .. } = &c.proposal {
                for child in successor_positions {
                    r.successor_positions.push(SuccessorPositionEntitlement {
                        application_id: record.id.clone(),
                        instrument: child.instrument.clone(),
                        listing: child.listing.clone(),
                        listing_revision: child.listing_revision,
                        quantity: child.quantity,
                        book_cost: child.book_cost,
                        source_book_cost: child.source_book_cost,
                        cost_currency: child.cost_currency.clone().unwrap_or_else(|| s.context.currency.clone()),
                        position_booked: false,
                    });
                }
            }
            r.applied.push(record.id.clone());
        }
        if target.is_some() {
            return Err("action_not_known_in_interval");
        }
        // Extra active records must still bind a known action, even if not yet effective.
        if active.iter().any(|r|matches!(&r.body,ActionRecordBody::Apply{candidate,..} if !i.observations.iter().any(|o|key(o)==candidate.key))) { return Err("application_source_missing"); }
        for confirmation in cash_confirmations {
            let ActionRecordBody::ConfirmMergerCashReceivable {
                application_id,
                expected_entitlement_fingerprint,
                ..
            } = &confirmation.body else {
                unreachable!()
            };
            let entitlement = r
                .merger_cash_receivables
                .iter_mut()
                .find(|value| value.application_id == *application_id)
                .ok_or("merger_cash_receivable_application_not_active")?;
            if entitlement.receivable_confirmed
                || fingerprint(&*entitlement) != *expected_entitlement_fingerprint
            {
                return Err("merger_cash_receivable_entitlement_changed");
            }
            entitlement.receivable_confirmed = true;
        }
        for binding in cash_bindings {
            let ActionRecordBody::BindMergerCashReceivableCash { application_id, expected_entitlement_fingerprint, .. } = &binding.body else { unreachable!() };
            let entitlement = r.merger_cash_receivables.iter_mut().find(|value| value.application_id == *application_id).ok_or("merger_cash_binding_application_not_active")?;
            if !entitlement.receivable_confirmed || entitlement.cash_booked || fingerprint(&*entitlement) != *expected_entitlement_fingerprint { return Err("merger_cash_binding_entitlement_changed"); }
            entitlement.cash_booked = true;
        }
        for sale in rights_sales {
            let ActionRecordBody::SellRightsEntitlement { application_id, expected_entitlement_fingerprint, quantity, .. } = &sale.body else { unreachable!() };
            let entitlement = r.rights_entitlements.iter_mut().find(|value| value.application_id == *application_id).ok_or("rights_sale_application_not_active")?;
            if entitlement.abandoned || entitlement.expired || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold
                || entitlement.sold_quantity.is_some() || fingerprint(&*entitlement) != *expected_entitlement_fingerprint {
                return Err("rights_sale_entitlement_changed");
            }
            let sold_quantity = quantity.unwrap_or(entitlement.quantity);
            if sold_quantity.decimal() <= Decimal::ZERO || sold_quantity.decimal().fract() != Decimal::ZERO
                || sold_quantity.decimal() > entitlement.quantity.decimal() {
                return Err("rights_sale_quantity_invalid");
            }
            let remaining = entitlement.quantity.checked_sub_exact(sold_quantity).map_err(|_| "rights_sale_quantity_invalid")?;
            entitlement.maximum_subscription_cash = remaining.checked_mul_lossless(entitlement.subscription_price_per_unit).map_err(|_| "rights_sale_precision_limit")?;
            entitlement.quantity = remaining;
            entitlement.sold_quantity = Some(sold_quantity);
            entitlement.sold = entitlement.quantity == zero();
            let successor = r.successor_positions.iter_mut().find(|value| value.application_id == *application_id).ok_or("rights_sale_delivery_entitlement_missing")?;
            successor.quantity = entitlement.quantity;
            successor.book_cost = entitlement.maximum_subscription_cash;
        }
        for abandonment in rights_abandonments {
            let ActionRecordBody::AbandonRightsEntitlement { application_id, expected_entitlement_fingerprint, .. } = &abandonment.body else { unreachable!() };
            let entitlement = r.rights_entitlements.iter_mut().find(|value| value.application_id == *application_id).ok_or("rights_abandonment_application_not_active")?;
            if entitlement.abandoned || entitlement.expired || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold || fingerprint(&*entitlement) != *expected_entitlement_fingerprint {
                return Err("rights_abandonment_entitlement_changed");
            }
            entitlement.abandoned = true;
        }
        for exercise in rights_exercises {
            let ActionRecordBody::ExerciseRightsEntitlement { application_id, expected_entitlement_fingerprint, .. } = &exercise.body else { unreachable!() };
            let entitlement = r.rights_entitlements.iter_mut().find(|value| value.application_id == *application_id).ok_or("rights_exercise_application_not_active")?;
            if entitlement.abandoned || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold
                || fingerprint(&*entitlement) != *expected_entitlement_fingerprint {
                return Err("rights_exercise_entitlement_changed");
            }
            entitlement.exercise_booked = true;
        }
        for binding in rights_cash_bindings {
            let ActionRecordBody::BindRightsExerciseCash { application_id, expected_entitlement_fingerprint, .. } = &binding.body else { unreachable!() };
            let entitlement = r.rights_entitlements.iter_mut().find(|value| value.application_id == *application_id).ok_or("rights_exercise_cash_binding_application_not_active")?;
            if entitlement.abandoned || entitlement.sold || !entitlement.exercise_booked || entitlement.cash_booked
                || fingerprint(&*entitlement) != *expected_entitlement_fingerprint {
                return Err("rights_exercise_cash_binding_entitlement_changed");
            }
            entitlement.cash_booked = true;
        }
        for delivery in deliveries {
            let ActionRecordBody::DeliverSuccessorPosition { application_id, expected_entitlement_fingerprint, .. } = &delivery.body else { unreachable!() };
            if let Some(rights) = r.rights_entitlements.iter().find(|value| value.application_id == *application_id)
                && (rights.abandoned || rights.sold || !rights.exercise_booked || !rights.cash_booked) {
                return Err("rights_delivery_prerequisite_changed");
            }
            let entitlement = r.successor_positions.iter_mut().find(|value| {
                value.application_id == *application_id
                    && fingerprint(value) == *expected_entitlement_fingerprint
            }).ok_or("successor_delivery_application_not_active")?;
            entitlement.position_booked = true;
        }
        for entitlement in &mut r.rights_entitlements {
            entitlement.expired = q.business_ms > entitlement.exercise_deadline_ms
                && !entitlement.exercise_booked && !entitlement.sold;
        }
        r.position = Some(
            position_projection::project_actions_at(&i.trades, q.business_ms, q.known_ms, &effects)
                .map_err(|_| "position_replay_failed")?,
        );
        Ok(None)
    })();
    match result {
        Ok(c) => Ok((r, c)),
        Err(why) => {
            r.status = if why.ends_with("unknown") {
                CostStatus::Unknown
            } else {
                CostStatus::Blocked
            };
            r.issue = Some(why.into());
            r.position = None;
            r.dividends.clear();
            r.rights_entitlements.clear();
            r.successor_positions.clear();
            r.merger_cash_receivables.clear();
            r.applied.clear();
            Ok((r, None))
        }
    }
}
pub fn replay(q: &ActionRequest, i: &ActionInputs) -> Result<ActionReport> {
    Ok(evaluate(q, i, None)?.0)
}
pub fn replay_successor_position(
    q: &SuccessorPositionRequest,
    reports: &[ActionReport],
) -> Result<SuccessorPositionView> {
    if !valid_successor_position_request(q) || reports.len() > 256 {
        return Err(ActionError::Invalid);
    }
    let mut delivered = Vec::new();
    let mut entitlement_fingerprints = BTreeSet::new();
    for report in reports {
        if report.request.scope.context != q.context
            || report.request.scope.catalog != q.catalog
            || report.request.business_ms > q.business_ms
            || report.request.known_ms > q.known_ms
            || replay(&report.request, &report.inputs)? != *report
            || report.status != CostStatus::Ready
        {
            return Err(ActionError::Invalid);
        }
        for entitlement in &report.successor_positions {
            if entitlement.instrument != q.instrument
                || entitlement.listing.as_deref() != Some(q.listing.as_str())
                || entitlement.listing_revision != Some(q.listing_revision)
                || !entitlement.position_booked
            {
                continue;
            }
            if entitlement.quantity.decimal() <= Decimal::ZERO
                || entitlement.quantity.decimal().fract() != Decimal::ZERO
                || entitlement.book_cost.decimal() < Decimal::ZERO
                || !entitlement_fingerprints.insert(fingerprint(entitlement))
            {
                return Err(ActionError::Invalid);
            }
            delivered.push(entitlement.clone());
        }
    }
    let fingerprint = fingerprint(&(SUCCESSOR_POSITION_VERSION, q, &delivered));
    if delivered.is_empty() {
        return Ok(SuccessorPositionView {
            version: SUCCESSOR_POSITION_VERSION.into(),
            request: q.clone(),
            status: CostStatus::Unknown,
            issue: Some("successor_delivery_missing".into()),
            delivered,
            position: None,
            input_fingerprint: fingerprint,
            writes_trades_or_cash: false,
        });
    }
    let quantity = delivered.iter().try_fold(zero(), |total, value| {
        total
            .checked_add_exact(value.quantity)
            .map_err(|_| ActionError::Invalid)
    })?;
    let book_cost = delivered.iter().try_fold(zero(), |total, value| {
        total
            .checked_add_exact(value.book_cost)
            .map_err(|_| ActionError::Invalid)
    })?;
    let average = book_cost
        .decimal()
        .checked_div(quantity.decimal())
        .map(|value| value.round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven))
        .ok_or(ActionError::Invalid)?;
    let cost_currency = delivered
        .first()
        .map(|value| value.cost_currency.clone())
        .ok_or(ActionError::Invalid)?;
    if delivered.iter().any(|value| value.cost_currency != cost_currency) {
        return Err(ActionError::Invalid);
    }
    let position = PositionProjection {
        owner: q.context.owner.clone(),
        account: q.context.account.clone(),
        catalog: q.catalog.clone(),
        instrument: q.instrument.clone(),
        currency: cost_currency,
        as_of_ms: q.business_ms,
        settled_quantity: quantity,
        unsettled_quantity: zero(),
        book_cost,
        average_cost: Some(D::from_decimal(average)),
        realized_pnl: zero(),
        input_fingerprint: fingerprint.clone(),
        input_count: delivered.len() as u64,
        cost_basis_version: SUCCESSOR_POSITION_VERSION.into(),
    };
    Ok(SuccessorPositionView {
        version: SUCCESSOR_POSITION_VERSION.into(),
        request: q.clone(),
        status: CostStatus::Ready,
        issue: None,
        delivered,
        position: Some(position),
        input_fingerprint: fingerprint,
        writes_trades_or_cash: false,
    })
}
pub fn replay_successor_position_with_trades(
    q: &SuccessorPositionRequest,
    reports: &[ActionReport],
    trades: &[TradeExecution],
) -> Result<SuccessorPositionView> {
    replay_successor_position_with_trades_and_effects(q, reports, trades, &[])
}
pub fn replay_successor_position_with_trades_and_effects(
    q: &SuccessorPositionRequest,
    reports: &[ActionReport],
    trades: &[TradeExecution],
    effects: &[SuccessorPositionEffect],
) -> Result<SuccessorPositionView> {
    let base = replay_successor_position(q, reports)?;
    let Some(position) = base.position.as_ref() else {
        return Ok(base);
    };
    let target_currency = position.currency.clone();
    let foreign_target = target_currency != q.context.currency;
    if foreign_target {
        let supported = base.delivered.iter().all(|entitlement| {
            reports.iter().any(|report| {
                report.inputs.records.iter().any(|record| {
                    record.id == entitlement.application_id
                        && matches!(
                            &record.body,
                            ActionRecordBody::Apply { candidate, .. }
                                if matches!(
                                    candidate.version.as_str(),
                                    CROSS_CURRENCY_SUCCESSOR_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION
                                        | CROSS_CURRENCY_SUCCESSOR_CASH_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION
                                        | CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION
                                        | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION
                                        | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION
                                        | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION
                                )
                        )
                })
            })
        });
        if !supported {
            return Err(ActionError::Invalid);
        }
    }
    if !effects.is_empty() && !trades.is_empty() {
        return replay_successor_position_with_trade_effect_timeline(q, reports, trades, effects);
    }
    if !effects.is_empty() {
        let base = replay_successor_position(q, reports)?;
        if base.status != CostStatus::Ready || effects.len() > 32 {
            return Ok(base);
        }
        let mut action_times = BTreeMap::new();
        for report in reports {
            for entitlement in &report.successor_positions {
                if !base.delivered.iter().any(|value| value.application_id == entitlement.application_id) {
                    continue;
                }
                let record = report.inputs.records.iter().find(|record| record.id == entitlement.application_id).ok_or(ActionError::Invalid)?;
                let ActionRecordBody::Apply { candidate, .. } = &record.body else { return Err(ActionError::Invalid); };
                action_times.insert(entitlement.application_id.as_str(), candidate.observations.first().ok_or(ActionError::Invalid)?.effective_ms);
            }
        }
        let first = action_times.values().min().copied().ok_or(ActionError::Invalid)?;
        let mut seen = BTreeSet::new();
        let mut ordered = effects.to_vec();
        for effect in &ordered {
            if !valid_id(&effect.id)
                || effect.effective_ms <= first
                || effect.effective_ms > q.business_ms
                || effect.numerator.decimal() <= Decimal::ZERO
                || effect.denominator.decimal() <= Decimal::ZERO
                || effect.numerator.decimal().fract() != Decimal::ZERO
                || effect.denominator.decimal().fract() != Decimal::ZERO
                || effect.numerator == effect.denominator
                || !seen.insert((&effect.id, effect.effective_ms))
            { return Err(ActionError::Invalid); }
        }
        ordered.sort_by_key(|effect| effect.effective_ms);
        if ordered.windows(2).any(|pair| pair[0].effective_ms == pair[1].effective_ms) { return Err(ActionError::Invalid); }
        let mut position = base.position.ok_or(ActionError::Invalid)?;
        for effect in &ordered {
            position.settled_quantity = position.settled_quantity.checked_mul_lossless(effect.numerator).map_err(|_| ActionError::Invalid)?.decimal().checked_div(effect.denominator.decimal()).map(D::from_decimal).ok_or(ActionError::Invalid)?;
            if position.settled_quantity.decimal().fract() != Decimal::ZERO { return Err(ActionError::Invalid); }
        }
        position.average_cost = if position.settled_quantity.decimal().is_zero() { None } else { Some(D::from_decimal(position.book_cost.decimal().checked_div(position.settled_quantity.decimal()).map(|value| value.round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven)).ok_or(ActionError::Invalid)?)) };
        position.cost_basis_version = "successor-delivery-position-v3-target-effects".into();
        let fingerprint = fingerprint(&(position.cost_basis_version.as_str(), q, &base.delivered, &ordered));
        position.input_fingerprint = fingerprint.clone();
        position.input_count = (base.delivered.len() + ordered.len()) as u64;
        return Ok(SuccessorPositionView { version: position.cost_basis_version.clone(), request: q.clone(), status: CostStatus::Ready, issue: None, delivered: base.delivered, position: Some(position), input_fingerprint: fingerprint, writes_trades_or_cash: false });
    }
    if trades.is_empty() {
        return replay_successor_position(q, reports);
    }
    let base = replay_successor_position(q, reports)?;
    if base.status != CostStatus::Ready {
        return Ok(base);
    }
    let mut effective = BTreeMap::new();
    for report in reports {
        for entitlement in &report.successor_positions {
            if !base
                .delivered
                .iter()
                .any(|value| value.application_id == entitlement.application_id)
            {
                continue;
            }
            let record = report
                .inputs
                .records
                .iter()
                .find(|record| record.id == entitlement.application_id)
                .ok_or(ActionError::Invalid)?;
            let ActionRecordBody::Apply { candidate, .. } = &record.body else {
                return Err(ActionError::Invalid);
            };
            let action_time = candidate
                .observations
                .first()
                .map(|observation| observation.effective_ms)
                .ok_or(ActionError::Invalid)?;
            effective.insert(entitlement.application_id.as_str(), action_time);
        }
    }
    if effective.len() != base.delivered.len() {
        return Err(ActionError::Invalid);
    }
    let active = trade_executions::active_at(trades, q.business_ms, q.known_ms)
        .map_err(|_| ActionError::Invalid)?;
    if trades.iter().any(|trade| {
        trade.validate().is_err()
            || trade.owner != q.context.owner
            || trade.account != q.context.account
            || trade.catalog != q.catalog
            || trade.instrument != q.instrument
            || trade.listing != q.listing
            || trade.listing_revision != q.listing_revision
            || trade.currency != target_currency
    }) {
        return Err(ActionError::Invalid);
    }
    let earliest = effective.values().min().copied().ok_or(ActionError::Invalid)?;
    if active.iter().any(|trade| {
        trade.trade_ms <= earliest
            || effective.values().any(|time| {
                trade.trade_ms == *time
                    || (trade.trade_ms < *time && trade.settlement_ms >= *time)
            })
    }) {
        return Err(ActionError::Invalid);
    }
    enum Step<'a> {
        Delivery(&'a SuccessorPositionEntitlement),
        Trade(&'a TradeExecution),
    }
    let mut steps: Vec<_> = base
        .delivered
        .iter()
        .map(|value| {
            (
                *effective
                    .get(value.application_id.as_str())
                    .expect("checked entitlement effective time"),
                Step::Delivery(value),
            )
        })
        .collect();
    steps.extend(active.iter().map(|value| (value.trade_ms, Step::Trade(value))));
    steps.sort_by_key(|(time, _)| *time);
    let mut quantity = zero();
    let mut book_cost = zero();
    let mut realized = zero();
    for (_, step) in steps {
        match step {
            Step::Delivery(value) => {
                quantity = quantity
                    .checked_add_exact(value.quantity)
                    .map_err(|_| ActionError::Invalid)?;
                book_cost = book_cost
                    .checked_add_exact(value.book_cost)
                    .map_err(|_| ActionError::Invalid)?;
            }
            Step::Trade(value) => {
                let gross = value
                    .quantity
                    .checked_mul_lossless(value.execution_price)
                    .map_err(|_| ActionError::Invalid)?;
                let charges = value
                    .fee
                    .checked_add_exact(value.tax)
                    .map_err(|_| ActionError::Invalid)?;
                match value.side {
                    crate::trade_executions::TradeSide::Buy => {
                        quantity = quantity
                            .checked_add_exact(value.quantity)
                            .map_err(|_| ActionError::Invalid)?;
                        book_cost = book_cost
                            .checked_add_exact(
                                gross
                                    .checked_add_exact(charges)
                                    .map_err(|_| ActionError::Invalid)?,
                            )
                            .map_err(|_| ActionError::Invalid)?;
                    }
                    crate::trade_executions::TradeSide::Sell => {
                        if value.quantity.decimal() > quantity.decimal()
                            || quantity.decimal() <= Decimal::ZERO
                        {
                            return Err(ActionError::Invalid);
                        }
                        let allocated = if value.quantity == quantity {
                            book_cost
                        } else {
                            let average = book_cost
                                .decimal()
                                .checked_div(quantity.decimal())
                                .map(|amount| {
                                    amount.round_dp_with_strategy(
                                        16,
                                        RoundingStrategy::MidpointNearestEven,
                                    )
                                })
                                .ok_or(ActionError::Invalid)?;
                            D::from_decimal(average)
                                .checked_mul_lossless(value.quantity)
                                .map_err(|_| ActionError::Invalid)?
                        };
                        let proceeds = gross
                            .checked_sub_exact(charges)
                            .map_err(|_| ActionError::Invalid)?;
                        if proceeds.decimal() < Decimal::ZERO {
                            return Err(ActionError::Invalid);
                        }
                        quantity = quantity
                            .checked_sub_exact(value.quantity)
                            .map_err(|_| ActionError::Invalid)?;
                        book_cost = book_cost
                            .checked_sub_exact(allocated)
                            .map_err(|_| ActionError::Invalid)?;
                        realized = realized
                            .checked_add_exact(
                                proceeds
                                    .checked_sub_exact(allocated)
                                    .map_err(|_| ActionError::Invalid)?,
                            )
                            .map_err(|_| ActionError::Invalid)?;
                    }
                }
            }
        }
    }
    let mut settled = base.delivered.iter().try_fold(zero(), |total, value| {
        total
            .checked_add_exact(value.quantity)
            .map_err(|_| ActionError::Invalid)
    })?;
    let mut unsettled = zero();
    for trade in &active {
        let target = if trade.settlement_ms <= q.business_ms {
            &mut settled
        } else {
            &mut unsettled
        };
        *target = match trade.side {
            crate::trade_executions::TradeSide::Buy => target
                .checked_add_exact(trade.quantity)
                .map_err(|_| ActionError::Invalid)?,
            crate::trade_executions::TradeSide::Sell => target
                .checked_sub_exact(trade.quantity)
                .map_err(|_| ActionError::Invalid)?,
        };
    }
    let version = if foreign_target {
        CROSS_CURRENCY_SUCCESSOR_POSITION_TRADES_VERSION
    } else {
        SUCCESSOR_POSITION_TRADES_VERSION
    };
    let fingerprint = fingerprint(&(version, q, &base.delivered, &active));
    let input_count = (base.delivered.len() + active.len()) as u64;
    let average_cost = if quantity.decimal().is_zero() {
        None
    } else {
        Some(D::from_decimal(
            book_cost
                .decimal()
                .checked_div(quantity.decimal())
                .map(|value| value.round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven))
                .ok_or(ActionError::Invalid)?,
        ))
    };
    Ok(SuccessorPositionView {
        version: version.into(),
        request: q.clone(),
        status: CostStatus::Ready,
        issue: None,
        delivered: base.delivered,
        position: Some(PositionProjection {
            owner: q.context.owner.clone(),
            account: q.context.account.clone(),
            catalog: q.catalog.clone(),
            instrument: q.instrument.clone(),
            currency: target_currency,
            as_of_ms: q.business_ms,
            settled_quantity: settled,
            unsettled_quantity: unsettled,
            book_cost,
            average_cost,
            realized_pnl: realized,
            input_fingerprint: fingerprint.clone(),
            input_count,
            cost_basis_version: version.into(),
        }),
        input_fingerprint: fingerprint,
        writes_trades_or_cash: false,
    })
}
fn scale_successor_position_quantity(
    value: D,
    effect: &SuccessorPositionEffect,
) -> Result<D> {
    let scaled = value
        .checked_mul_lossless(effect.numerator)
        .map_err(|_| ActionError::Invalid)?
        .decimal()
        .checked_div(effect.denominator.decimal())
        .map(D::from_decimal)
        .ok_or(ActionError::Invalid)?;
    if scaled.decimal().fract() != Decimal::ZERO {
        return Err(ActionError::Invalid);
    }
    Ok(scaled)
}
fn replay_successor_position_with_trade_effect_timeline(
    q: &SuccessorPositionRequest,
    reports: &[ActionReport],
    trades: &[TradeExecution],
    effects: &[SuccessorPositionEffect],
) -> Result<SuccessorPositionView> {
    let base = replay_successor_position(q, reports)?;
    if base.status != CostStatus::Ready || effects.len() > 32 {
        return Ok(base);
    }
    let target_currency = base
        .position
        .as_ref()
        .map(|position| position.currency.clone())
        .ok_or(ActionError::Invalid)?;
    let foreign_target = target_currency != q.context.currency;
    let mut delivery_times = BTreeMap::new();
    for report in reports {
        for entitlement in &report.successor_positions {
            if !base
                .delivered
                .iter()
                .any(|value| value.application_id == entitlement.application_id)
            {
                continue;
            }
            let record = report
                .inputs
                .records
                .iter()
                .find(|record| record.id == entitlement.application_id)
                .ok_or(ActionError::Invalid)?;
            let ActionRecordBody::Apply { candidate, .. } = &record.body else {
                return Err(ActionError::Invalid);
            };
            delivery_times.insert(
                entitlement.application_id.clone(),
                candidate
                    .observations
                    .first()
                    .map(|observation| observation.effective_ms)
                    .ok_or(ActionError::Invalid)?,
            );
        }
    }
    if delivery_times.len() != base.delivered.len() {
        return Err(ActionError::Invalid);
    }
    let earliest_delivery = delivery_times
        .values()
        .min()
        .copied()
        .ok_or(ActionError::Invalid)?;
    let latest_delivery = delivery_times
        .values()
        .max()
        .copied()
        .ok_or(ActionError::Invalid)?;
    let mut ordered_effects = effects.to_vec();
    let mut effect_ids = BTreeSet::new();
    let mut effect_times = BTreeSet::new();
    for effect in &ordered_effects {
        if !valid_id(&effect.id)
            || effect.effective_ms <= latest_delivery
            || effect.effective_ms > q.business_ms
            || effect.numerator.decimal() <= Decimal::ZERO
            || effect.denominator.decimal() <= Decimal::ZERO
            || effect.numerator.decimal().fract() != Decimal::ZERO
            || effect.denominator.decimal().fract() != Decimal::ZERO
            || effect.numerator == effect.denominator
            || !effect_ids.insert(effect.id.as_str())
            || !effect_times.insert(effect.effective_ms)
        {
            return Err(ActionError::Invalid);
        }
    }
    ordered_effects.sort_by_key(|effect| effect.effective_ms);
    let active = trade_executions::active_at(trades, q.business_ms, q.known_ms)
        .map_err(|_| ActionError::Invalid)?;
    if trades.iter().any(|trade| {
        trade.validate().is_err()
            || trade.owner != q.context.owner
            || trade.account != q.context.account
            || trade.catalog != q.catalog
            || trade.instrument != q.instrument
            || trade.listing != q.listing
            || trade.listing_revision != q.listing_revision
            || trade.currency != target_currency
    }) {
        return Err(ActionError::Invalid);
    }
    let mut trade_times = BTreeSet::new();
    if active.iter().any(|trade| {
        trade.trade_ms <= earliest_delivery
            || !trade_times.insert(trade.trade_ms)
            || delivery_times.values().any(|time| {
                trade.trade_ms == *time
                    || (trade.trade_ms < *time && trade.settlement_ms >= *time)
            })
            || ordered_effects.iter().any(|effect| {
                trade.trade_ms == effect.effective_ms
                    || (trade.trade_ms < effect.effective_ms
                        && trade.settlement_ms >= effect.effective_ms)
            })
    }) {
        return Err(ActionError::Invalid);
    }
    enum Step<'a> {
        Delivery(&'a SuccessorPositionEntitlement),
        Effect(&'a SuccessorPositionEffect),
        Trade(&'a TradeExecution),
    }
    let mut steps: Vec<_> = base
        .delivered
        .iter()
        .map(|value| {
            (
                *delivery_times
                    .get(&value.application_id)
                    .expect("checked successor delivery time"),
                Step::Delivery(value),
            )
        })
        .collect();
    steps.extend(
        ordered_effects
            .iter()
            .map(|value| (value.effective_ms, Step::Effect(value))),
    );
    steps.extend(active.iter().map(|value| (value.trade_ms, Step::Trade(value))));
    steps.sort_by_key(|(time, _)| *time);
    let mut quantity = zero();
    let mut settled = zero();
    let mut unsettled = zero();
    let mut book_cost = zero();
    let mut realized = zero();
    for (_, step) in steps {
        match step {
            Step::Delivery(value) => {
                quantity = quantity
                    .checked_add_exact(value.quantity)
                    .map_err(|_| ActionError::Invalid)?;
                settled = settled
                    .checked_add_exact(value.quantity)
                    .map_err(|_| ActionError::Invalid)?;
                book_cost = book_cost
                    .checked_add_exact(value.book_cost)
                    .map_err(|_| ActionError::Invalid)?;
            }
            Step::Effect(value) => {
                if unsettled != zero() {
                    return Err(ActionError::Invalid);
                }
                quantity = scale_successor_position_quantity(quantity, value)?;
                settled = scale_successor_position_quantity(settled, value)?;
            }
            Step::Trade(value) => {
                let gross = value
                    .quantity
                    .checked_mul_lossless(value.execution_price)
                    .map_err(|_| ActionError::Invalid)?;
                let charges = value
                    .fee
                    .checked_add_exact(value.tax)
                    .map_err(|_| ActionError::Invalid)?;
                let settlement_quantity = if value.settlement_ms <= q.business_ms {
                    &mut settled
                } else {
                    &mut unsettled
                };
                match value.side {
                    crate::trade_executions::TradeSide::Buy => {
                        quantity = quantity
                            .checked_add_exact(value.quantity)
                            .map_err(|_| ActionError::Invalid)?;
                        *settlement_quantity = settlement_quantity
                            .checked_add_exact(value.quantity)
                            .map_err(|_| ActionError::Invalid)?;
                        book_cost = book_cost
                            .checked_add_exact(
                                gross
                                    .checked_add_exact(charges)
                                    .map_err(|_| ActionError::Invalid)?,
                            )
                            .map_err(|_| ActionError::Invalid)?;
                    }
                    crate::trade_executions::TradeSide::Sell => {
                        if value.quantity.decimal() > quantity.decimal()
                            || quantity.decimal() <= Decimal::ZERO
                        {
                            return Err(ActionError::Invalid);
                        }
                        let allocated = if value.quantity == quantity {
                            book_cost
                        } else {
                            let average = book_cost
                                .decimal()
                                .checked_div(quantity.decimal())
                                .map(|amount| {
                                    amount.round_dp_with_strategy(
                                        16,
                                        RoundingStrategy::MidpointNearestEven,
                                    )
                                })
                                .ok_or(ActionError::Invalid)?;
                            D::from_decimal(average)
                                .checked_mul_lossless(value.quantity)
                                .map_err(|_| ActionError::Invalid)?
                        };
                        let proceeds = gross
                            .checked_sub_exact(charges)
                            .map_err(|_| ActionError::Invalid)?;
                        if proceeds.decimal() < Decimal::ZERO {
                            return Err(ActionError::Invalid);
                        }
                        quantity = quantity
                            .checked_sub_exact(value.quantity)
                            .map_err(|_| ActionError::Invalid)?;
                        *settlement_quantity = settlement_quantity
                            .checked_sub_exact(value.quantity)
                            .map_err(|_| ActionError::Invalid)?;
                        book_cost = book_cost
                            .checked_sub_exact(allocated)
                            .map_err(|_| ActionError::Invalid)?;
                        realized = realized
                            .checked_add_exact(
                                proceeds
                                    .checked_sub_exact(allocated)
                                    .map_err(|_| ActionError::Invalid)?,
                            )
                            .map_err(|_| ActionError::Invalid)?;
                    }
                }
            }
        }
    }
    let average_cost = if quantity.decimal().is_zero() {
        None
    } else {
        Some(D::from_decimal(
            book_cost
                .decimal()
                .checked_div(quantity.decimal())
                .map(|value| value.round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven))
                .ok_or(ActionError::Invalid)?,
        ))
    };
    let version = if foreign_target {
        CROSS_CURRENCY_SUCCESSOR_POSITION_TRADE_EFFECTS_VERSION
    } else {
        "successor-delivery-position-v4-target-trades-effects"
    };
    let fingerprint = fingerprint(&(version, q, &base.delivered, &active, &ordered_effects));
    let input_count = (base.delivered.len() + active.len() + ordered_effects.len()) as u64;
    Ok(SuccessorPositionView {
        version: version.into(),
        request: q.clone(),
        status: CostStatus::Ready,
        issue: None,
        delivered: base.delivered,
        position: Some(PositionProjection {
            owner: q.context.owner.clone(),
            account: q.context.account.clone(),
            catalog: q.catalog.clone(),
            instrument: q.instrument.clone(),
            currency: target_currency,
            as_of_ms: q.business_ms,
            settled_quantity: settled,
            unsettled_quantity: unsettled,
            book_cost,
            average_cost,
            realized_pnl: realized,
            input_fingerprint: fingerprint.clone(),
            input_count,
            cost_basis_version: version.into(),
        }),
        input_fingerprint: fingerprint,
        writes_trades_or_cash: false,
    })
}
pub fn preview(
    q: &ActionRequest,
    i: &ActionInputs,
    action_id: &str,
    d: &ActionDetails,
) -> Result<(ActionReport, Option<ActionCandidate>)> {
    evaluate(q, i, Some((action_id, d, None)))
}
fn apply_versioned(
    i: &ActionInputs,
    c: &ApplyAction,
    actor: &ProjectionActor,
    frozen_version: Option<&str>,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    let (_, candidate) = evaluate(
        &c.request,
        i,
        Some((&c.action_id, &c.details, frozen_version)),
    )?;
    let candidate = candidate.ok_or(ActionError::Stale)?;
    if fingerprint(&candidate) != c.expected_fingerprint {
        return Err(ActionError::Stale);
    }
    let r = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::Apply {
            candidate: Box::new(candidate),
            review: Box::new(c.review.clone()),
            authorization: Box::new(c.authorization.clone()),
        },
    };
    if !record_valid(&r) {
        return Err(ActionError::HumanRequired);
    }
    let mut records = i.records.clone();
    records.push(r.clone());
    active(&records, &r.scope).map_err(|_| ActionError::Stale)?;
    Ok(r)
}
pub fn apply(i: &ActionInputs, c: &ApplyAction, actor: &ProjectionActor) -> Result<ActionRecord> {
    apply_versioned(i, c, actor, None)
}
pub fn validate_applied_record(
    i: &ActionInputs,
    c: &ApplyAction,
    expected: &ActionRecord,
    actor: &ProjectionActor,
) -> Result<()> {
    let ActionRecordBody::Apply { candidate, .. } = &expected.body else {
        return Err(ActionError::Invalid);
    };
    let actual = apply_versioned(i, c, actor, Some(&candidate.version))?;
    if &actual != expected {
        return Err(ActionError::Stale);
    }
    Ok(())
}
pub fn deliver_successor_position(
    i: &ActionInputs,
    c: &DeliverSuccessorPosition,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id)
        || !valid_id(&c.application_id)
        || !hash(&c.expected_entitlement_fingerprint)
        || !text(&c.evidence)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
    {
        return Err(ActionError::Invalid);
    }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready {
        return Err(ActionError::Stale);
    }
    let entitlement = report
        .successor_positions
        .iter()
        .find(|value| {
            value.application_id == c.application_id
                && fingerprint(value) == c.expected_entitlement_fingerprint
        })
        .ok_or(ActionError::Stale)?;
    if entitlement.position_booked
        || entitlement.listing.is_none()
        || entitlement.listing_revision.is_none()
    {
        return Err(ActionError::Stale);
    }
    if let Some(rights) = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id) {
        let binding = active_rights_exercise_cash_bindings(&i.records, &c.request.scope).map_err(|_| ActionError::Stale)?
            .into_iter().find(|record| matches!(&record.body, ActionRecordBody::BindRightsExerciseCash { application_id, .. } if application_id == &c.application_id))
            .ok_or(ActionError::Stale)?;
        if rights.abandoned || rights.expired || !rights.exercise_booked || !rights.cash_booked || binding.recorded_ms >= c.recorded_ms {
            return Err(ActionError::Stale);
        }
    }
    let record = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::DeliverSuccessorPosition {
            application_id: c.application_id.clone(),
            expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
            evidence: c.evidence.clone(),
        },
    };
    if !record_valid(&record) {
        return Err(ActionError::Invalid);
    }
    let mut records = i.records.clone();
    records.push(record.clone());
    active_successor_deliveries(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_successor_position_delivery(
    i: &ActionInputs,
    c: &RevokeSuccessorPositionDelivery,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i
        .records
        .iter()
        .find(|record| record.id == c.target)
        .ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope
        || !valid_id(&c.id)
        || !valid_id(&c.target)
        || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::DeliverSuccessorPosition { .. })
    {
        return Err(ActionError::Invalid);
    }
    let record = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeSuccessorPositionDelivery {
            target: c.target.clone(),
            reason: c.reason.clone(),
        },
    };
    if !record_valid(&record) {
        return Err(ActionError::Invalid);
    }
    let mut records = i.records.clone();
    records.push(record.clone());
    active_successor_deliveries(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn confirm_merger_cash_receivable(
    i: &ActionInputs,
    c: &ConfirmMergerCashReceivable,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id)
        || !valid_id(&c.application_id)
        || !hash(&c.expected_entitlement_fingerprint)
        || !text(&c.evidence)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
    {
        return Err(ActionError::Invalid);
    }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready {
        return Err(ActionError::Stale);
    }
    let entitlement = report
        .merger_cash_receivables
        .iter()
        .find(|value| value.application_id == c.application_id)
        .ok_or(ActionError::Stale)?;
    if entitlement.receivable_confirmed
        || entitlement.cash_booked
        || fingerprint(entitlement) != c.expected_entitlement_fingerprint
    {
        return Err(ActionError::Stale);
    }
    let record = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::ConfirmMergerCashReceivable {
            application_id: c.application_id.clone(),
            expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
            evidence: c.evidence.clone(),
        },
    };
    if !record_valid(&record) {
        return Err(ActionError::Invalid);
    }
    let mut records = i.records.clone();
    records.push(record.clone());
    active_merger_cash_receivables(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_merger_cash_receivable(
    i: &ActionInputs,
    c: &RevokeMergerCashReceivable,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i
        .records
        .iter()
        .find(|record| record.id == c.target)
        .ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope
        || !valid_id(&c.id)
        || !valid_id(&c.target)
        || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::ConfirmMergerCashReceivable { .. })
    {
        return Err(ActionError::Invalid);
    }
    let record = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeMergerCashReceivable {
            target: c.target.clone(),
            reason: c.reason.clone(),
        },
    };
    if !record_valid(&record) {
        return Err(ActionError::Invalid);
    }
    let mut records = i.records.clone();
    records.push(record.clone());
    active_merger_cash_receivables(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn abandon_rights_entitlement(
    i: &ActionInputs,
    c: &AbandonRightsEntitlement,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id) || !valid_id(&c.application_id) || !hash(&c.expected_entitlement_fingerprint)
        || !text(&c.evidence) || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms) {
        return Err(ActionError::Invalid);
    }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id).ok_or(ActionError::Stale)?;
    if entitlement.abandoned || entitlement.expired || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold
        || fingerprint(entitlement) != c.expected_entitlement_fingerprint { return Err(ActionError::Stale); }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::AbandonRightsEntitlement { application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(), evidence: c.evidence.clone() },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_abandonments(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_rights_entitlement_abandonment(
    i: &ActionInputs,
    c: &RevokeRightsEntitlementAbandonment,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i.records.iter().find(|record| record.id == c.target).ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope || !valid_id(&c.id) || !valid_id(&c.target) || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::AbandonRightsEntitlement { .. }) { return Err(ActionError::Invalid); }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let ActionRecordBody::AbandonRightsEntitlement { application_id, .. } = &original.body else { unreachable!() };
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == *application_id).ok_or(ActionError::Stale)?;
    if entitlement.expired || !entitlement.abandoned { return Err(ActionError::Stale); }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeRightsEntitlementAbandonment { target: c.target.clone(), reason: c.reason.clone() },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_abandonments(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn exercise_rights_entitlement(
    i: &ActionInputs,
    c: &ExerciseRightsEntitlement,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id) || !valid_id(&c.application_id) || !hash(&c.expected_entitlement_fingerprint)
        || !text(&c.evidence) || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms) {
        return Err(ActionError::Invalid);
    }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id).ok_or(ActionError::Stale)?;
    if entitlement.abandoned || entitlement.expired || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold
        || fingerprint(entitlement) != c.expected_entitlement_fingerprint { return Err(ActionError::Stale); }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::ExerciseRightsEntitlement {
            application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(), evidence: c.evidence.clone(),
        },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_exercises(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_rights_entitlement_exercise(
    i: &ActionInputs,
    c: &RevokeRightsEntitlementExercise,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i.records.iter().find(|record| record.id == c.target).ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope || !valid_id(&c.id) || !valid_id(&c.target) || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::ExerciseRightsEntitlement { .. }) { return Err(ActionError::Invalid); }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let ActionRecordBody::ExerciseRightsEntitlement { application_id, .. } = &original.body else { unreachable!() };
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == *application_id).ok_or(ActionError::Stale)?;
    if entitlement.expired || entitlement.abandoned || !entitlement.exercise_booked || entitlement.cash_booked { return Err(ActionError::Stale); }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeRightsEntitlementExercise { target: c.target.clone(), reason: c.reason.clone() },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_exercises(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn bind_rights_exercise_cash(
    i: &ActionInputs,
    c: &BindRightsExerciseCash,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id) || !valid_id(&c.application_id) || !hash(&c.expected_entitlement_fingerprint)
        || !valid_id(&c.cash_root) || !text(&c.evidence)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms) { return Err(ActionError::Invalid); }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id).ok_or(ActionError::Stale)?;
    let exercise = active_rights_exercises(&i.records, &c.request.scope).map_err(|_| ActionError::Stale)?
        .into_iter().find(|record| matches!(&record.body, ActionRecordBody::ExerciseRightsEntitlement { application_id, .. } if application_id == &c.application_id))
        .ok_or(ActionError::Stale)?;
    if entitlement.abandoned || entitlement.expired || entitlement.sold || !entitlement.exercise_booked || entitlement.cash_booked
        || exercise.recorded_ms >= c.recorded_ms || fingerprint(entitlement) != c.expected_entitlement_fingerprint { return Err(ActionError::Stale); }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::BindRightsExerciseCash {
            application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
            cash_root: c.cash_root.clone(), evidence: c.evidence.clone(),
        },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_exercise_cash_bindings(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_rights_exercise_cash_binding(
    i: &ActionInputs,
    c: &RevokeRightsExerciseCashBinding,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i.records.iter().find(|record| record.id == c.target).ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope || !valid_id(&c.id) || !valid_id(&c.target) || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::BindRightsExerciseCash { .. }) { return Err(ActionError::Invalid); }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let ActionRecordBody::BindRightsExerciseCash { application_id, .. } = &original.body else { unreachable!() };
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == *application_id).ok_or(ActionError::Stale)?;
    if entitlement.abandoned || entitlement.expired || !entitlement.exercise_booked || !entitlement.cash_booked { return Err(ActionError::Stale); }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeRightsExerciseCashBinding { target: c.target.clone(), reason: c.reason.clone() },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_exercise_cash_bindings(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn sell_rights_entitlement(
    i: &ActionInputs,
    c: &SellRightsEntitlement,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id) || !valid_id(&c.application_id) || !hash(&c.expected_entitlement_fingerprint)
        || !valid_id(&c.cash_root) || !text(&c.evidence)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms) { return Err(ActionError::Invalid); }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id).ok_or(ActionError::Stale)?;
    if entitlement.abandoned || entitlement.expired || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold || entitlement.sold_quantity.is_some()
        || fingerprint(entitlement) != c.expected_entitlement_fingerprint { return Err(ActionError::Stale); }
    if c.quantity.as_ref().is_some_and(|value| value.decimal() <= Decimal::ZERO || value.decimal().fract() != Decimal::ZERO || value.decimal() > entitlement.quantity.decimal()) {
        return Err(ActionError::Invalid);
    }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::SellRightsEntitlement {
            application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
            quantity: c.quantity, cash_root: c.cash_root.clone(), evidence: c.evidence.clone(),
        },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_sales(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_rights_entitlement_sale(
    i: &ActionInputs,
    c: &RevokeRightsEntitlementSale,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i.records.iter().find(|record| record.id == c.target).ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope || !valid_id(&c.id) || !valid_id(&c.target) || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::SellRightsEntitlement { .. }) { return Err(ActionError::Invalid); }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready { return Err(ActionError::Stale); }
    let ActionRecordBody::SellRightsEntitlement { application_id, .. } = &original.body else { unreachable!() };
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == *application_id).ok_or(ActionError::Stale)?;
    if entitlement.expired || entitlement.sold_quantity.is_none() || entitlement.abandoned || entitlement.exercise_booked || entitlement.cash_booked {
        return Err(ActionError::Stale);
    }
    let record = ActionRecord {
        id: c.id.clone(), scope: c.request.scope.clone(), operator: c.request.scope.context.owner.clone(), recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeRightsEntitlementSale { target: c.target.clone(), reason: c.reason.clone() },
    };
    if !record_valid(&record) { return Err(ActionError::Invalid); }
    let mut records = i.records.clone(); records.push(record.clone());
    active_rights_sales(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn bind_merger_cash_receivable_cash(
    i: &ActionInputs,
    c: &BindMergerCashReceivableCash,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    if !valid_id(&c.id)
        || !valid_id(&c.application_id)
        || !hash(&c.expected_entitlement_fingerprint)
        || !valid_id(&c.cash_root)
        || !text(&c.evidence)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
    {
        return Err(ActionError::Invalid);
    }
    let report = replay(&c.request, i)?;
    if report.status != CostStatus::Ready {
        return Err(ActionError::Stale);
    }
    let entitlement = report
        .merger_cash_receivables
        .iter()
        .find(|value| value.application_id == c.application_id)
        .ok_or(ActionError::Stale)?;
    let confirmation = active_merger_cash_receivables(&i.records, &c.request.scope)
        .map_err(|_| ActionError::Stale)?
        .into_iter()
        .find(|record| {
            matches!(
                &record.body,
                ActionRecordBody::ConfirmMergerCashReceivable { application_id, .. }
                    if application_id == &c.application_id
            )
        })
        .ok_or(ActionError::Stale)?;
    if !entitlement.receivable_confirmed
        || entitlement.cash_booked
        || confirmation.recorded_ms >= c.recorded_ms
        || fingerprint(entitlement) != c.expected_entitlement_fingerprint
    {
        return Err(ActionError::Stale);
    }
    let record = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::BindMergerCashReceivableCash {
            application_id: c.application_id.clone(),
            expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
            cash_root: c.cash_root.clone(),
            evidence: c.evidence.clone(),
        },
    };
    if !record_valid(&record) {
        return Err(ActionError::Invalid);
    }
    let mut records = i.records.clone();
    records.push(record.clone());
    active_merger_cash_bindings(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke_merger_cash_receivable_cash_binding(
    i: &ActionInputs,
    c: &RevokeMergerCashReceivableCashBinding,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i
        .records
        .iter()
        .find(|record| record.id == c.target)
        .ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    if c.request.scope != original.scope
        || !valid_id(&c.id)
        || !valid_id(&c.target)
        || !text(&c.reason)
        || !(c.request.known_ms..=MAX_TIME_MS).contains(&c.recorded_ms)
        || !matches!(original.body, ActionRecordBody::BindMergerCashReceivableCash { .. })
    {
        return Err(ActionError::Invalid);
    }
    let record = ActionRecord {
        id: c.id.clone(),
        scope: c.request.scope.clone(),
        operator: c.request.scope.context.owner.clone(),
        recorded_ms: c.recorded_ms,
        body: ActionRecordBody::RevokeMergerCashReceivableCashBinding {
            target: c.target.clone(),
            reason: c.reason.clone(),
        },
    };
    if !record_valid(&record) {
        return Err(ActionError::Invalid);
    }
    let mut records = i.records.clone();
    records.push(record.clone());
    active_merger_cash_bindings(&records, &record.scope).map_err(|_| ActionError::Stale)?;
    Ok(record)
}
pub fn revoke(
    i: &ActionInputs,
    id: &str,
    target: &str,
    recorded_ms: i64,
    reason: &str,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    let original = i
        .records
        .iter()
        .find(|r| r.id == target)
        .ok_or(ActionError::Invalid)?;
    human(&original.scope, actor)?;
    let r = ActionRecord {
        id: id.into(),
        scope: original.scope.clone(),
        operator: original.scope.context.owner.clone(),
        recorded_ms,
        body: ActionRecordBody::Revoke {
            target: target.into(),
            reason: reason.into(),
        },
    };
    let mut records = i.records.clone();
    records.push(r.clone());
    active(&records, &r.scope).map_err(|_| ActionError::Stale)?;
    Ok(r)
}
