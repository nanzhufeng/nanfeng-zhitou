use crate::{
    decimal::DecimalValue as D,
    research::{EvidenceAnchor, ResearchActor, ResearchScope},
};
use serde::{Deserialize, Serialize};
pub const VALUATION_VERSION: &str = "fcff-forward-multiple-v1";
pub const PE_FORWARD_VERSION: &str = "pe-forward-equity-v1";
pub const EQUITY_FCF_FORWARD_VERSION: &str = "equity-fcf-forward-multiple-v1";
pub const FCFF_DCF_VERSION: &str = "fcff-dcf-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionAnchor {
    pub id: String,
    pub fingerprint: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Units,
    Thousands,
    Millions,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    NormalizedPositiveNonFinancial,
    FinancialBusiness,
    UnstableOrNegative,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValuationModel {
    FcffForwardMultiple,
    PriceEarnings,
    EquityFreeCashFlowMultiple,
    FcffDcf,
}
impl Default for ValuationModel {
    fn default() -> Self {
        Self::FcffForwardMultiple
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub fcff: Option<D>,
    pub multiple: Option<D>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerShareScenario {
    /// Bear/Base/Bull normalized EPS or equity free cash flow per share.
    pub value: Option<D>,
    /// The corresponding P/E or P/FCF multiple.
    pub multiple: Option<D>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DcfScenario {
    /// Consecutive annual FCFF amounts in the declared monetary unit.
    pub annual_fcff: Vec<D>,
    pub terminal_growth: Option<D>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DcfInputs {
    pub discount_rate: Option<D>,
    pub scenarios: [DcfScenario; 3],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValuationCandidate {
    pub id: String,
    pub scope: ResearchScope,
    pub valuation_id: String,
    pub base_publication: Option<String>,
    pub thesis: VersionAnchor,
    pub financial_evidence: Vec<EvidenceAnchor>,
    pub applicability: Applicability,
    pub applicability_reason: String,
    #[serde(default)]
    pub model: ValuationModel,
    pub currency: Option<String>,
    pub monetary_unit: Option<Unit>,
    pub share_unit: Option<Unit>,
    pub as_of_ms: i64,
    pub forecast_start_ms: i64,
    pub forecast_end_ms: i64,
    pub created_ms: i64,
    pub valid_until_ms: i64,
    /// Fixed order Bear, Base, Bull. FCFF is next-year normalized unlevered cash flow.
    pub scenarios: [Scenario; 3],
    /// Required only by direct equity models. It cannot be silently derived from FCFF.
    #[serde(default)]
    pub per_share_scenarios: Option<[PerShareScenario; 3]>,
    #[serde(default)]
    pub dcf: Option<DcfInputs>,
    pub excess_cash: Option<D>,
    pub interest_bearing_debt: Option<D>,
    pub basic_shares: Option<D>,
    pub incremental_dilution: Option<D>,
    pub ideal_margin: Option<D>,
    pub attractive_margin: Option<D>,
    pub assumptions: Vec<String>,
    pub risks: Vec<String>,
    pub author: ResearchActor,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComputedValues {
    #[serde(default)]
    pub model: ValuationModel,
    pub currency: String,
    /// Present only for enterprise-value models. Direct equity models must not invent a bridge.
    pub diluted_shares: Option<D>,
    pub net_cash: Option<D>,
    pub scenarios: [D; 3],
    pub fair_range: [D; 2],
    pub ideal_range: [D; 2],
    pub attractive_price: D,
    /// Model-specific 3x3 sensitivity: FCFF × multiple, per-share input × multiple,
    /// or Bear/Base/Bull DCF scenario × (WACC -1%, base WACC, WACC +1%).
    pub sensitivity: [[D; 3]; 3],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "details", rename_all = "snake_case")]
pub enum CalculationStatus {
    Computed(Box<ComputedValues>),
    Unknown(Vec<String>),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValuationCalculation {
    pub formula_version: String,
    pub candidate_fingerprint: String,
    pub source_fingerprint: String,
    pub status: CalculationStatus,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublishValuation {
    pub id: String,
    pub candidate_id: String,
    pub expected_calculation_fingerprint: String,
    pub expected_review_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValuationPublication {
    pub id: String,
    pub frozen_candidate: Box<ValuationCandidate>,
    pub calculation: ValuationCalculation,
    pub version: u32,
    pub research_count: usize,
    pub review_fingerprint: String,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThesisHealth {
    Valid,
    Invalid,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceQuality {
    Complete,
    Weak,
    Unknown,
}
pub const OPPORTUNITY_PORTFOLIO_SOURCE_VERSION: &str = "opportunity-portfolio-source-v1";
pub const OPPORTUNITY_CONCENTRATION_SOURCE_VERSION: &str = "opportunity-concentration-source-v1";
/// One explicit, user-labelled security category in a frozen portfolio source.
/// Labels are opaque local terms; they are never inferred from names, codes, or market data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityConcentrationMapping {
    pub catalog: String,
    pub instrument: String,
    pub category: String,
    pub position_value: D,
}
/// Immutable category allocation derived from a complete, user-confirmed mapping of a frozen portfolio.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityConcentrationSource {
    pub version: String,
    pub category: String,
    pub category_value: D,
    pub mappings: Vec<OpportunityConcentrationMapping>,
    pub mapping_fingerprint: String,
}
/// Frozen, report-currency portfolio amounts consumed by an opportunity observation.
/// Storage owns the proof that these values come from the referenced sources.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityPortfolioSource {
    pub version: String,
    pub summary_id: String,
    pub summary_fingerprint: String,
    pub as_of_ms: i64,
    pub report_currency: String,
    pub investable_cash: D,
    pub portfolio_value: D,
    pub position_value: D,
    pub position_projection_fingerprint: String,
    pub market_input_fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concentration_source: Option<OpportunityConcentrationSource>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityObservation {
    pub id: String,
    pub scope: ResearchScope,
    pub valuation: VersionAnchor,
    pub recorded_ms: i64,
    pub observed_ms: i64,
    pub valid_until_ms: i64,
    pub price: Option<D>,
    pub currency: Option<String>,
    pub price_evidence: Option<EvidenceAnchor>,
    pub thesis_health: ThesisHealth,
    pub evidence_quality: EvidenceQuality,
    pub latest_financials_processed: Option<bool>,
    pub cooldown_elapsed: Option<bool>,
    /// All money is absolute currency units, including portfolio and order budget (fees included).
    pub order_budget: Option<D>,
    pub investable_cash: Option<D>,
    pub minimum_cash_reserve: Option<D>,
    pub liquidity_capacity: Option<D>,
    pub portfolio_value: Option<D>,
    pub position_value: Option<D>,
    pub concentration_value: Option<D>,
    pub position_limit: Option<D>,
    pub concentration_limit: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_source: Option<OpportunityPortfolioSource>,
    pub assessment_reason: String,
    pub recorded_by: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ValuationFact {
    Candidate(ValuationCandidate),
    Publication(ValuationPublication),
    Observation(OpportunityObservation),
}
impl ValuationFact {
    pub fn id(&self) -> &str {
        match self {
            Self::Candidate(v) => &v.id,
            Self::Publication(v) => &v.id,
            Self::Observation(v) => &v.id,
        }
    }
    pub fn scope(&self) -> &ResearchScope {
        match self {
            Self::Candidate(v) => &v.scope,
            Self::Publication(v) => &v.frozen_candidate.scope,
            Self::Observation(v) => &v.scope,
        }
    }
    pub fn recorded_ms(&self) -> i64 {
        match self {
            Self::Candidate(v) => v.created_ms,
            Self::Publication(v) => v.confirmed_ms,
            Self::Observation(v) => v.recorded_ms,
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Candidate(_) => "candidate",
            Self::Publication(_) => "publication",
            Self::Observation(_) => "observation",
        }
    }
    pub fn dedup_key(&self) -> String {
        match self {
            Self::Publication(p) => format!(
                "publication:{}:{}",
                p.frozen_candidate.valuation_id, p.version
            ),
            _ => format!("{}:{}", self.kind(), self.id()),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityRequest {
    pub scope: ResearchScope,
    pub observation_id: String,
    pub as_of_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateState {
    Pass,
    Fail,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityGate {
    pub name: String,
    pub state: GateState,
    pub reason: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpportunityStatus {
    Watching,
    ReadyForReview,
    Review,
    Risk,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityReport {
    pub version: String,
    pub request: OpportunityRequest,
    pub valuation: VersionAnchor,
    pub thesis: VersionAnchor,
    pub calculation: ValuationCalculation,
    pub observation: OpportunityObservation,
    pub gates: Vec<OpportunityGate>,
    pub status: OpportunityStatus,
    pub input_fingerprint: String,
    /// Advisory only. This module has no trade/ledger write permissions.
    pub blocks_execution_record: bool,
}
#[derive(Debug, thiserror::Error)]
pub enum ValuationError {
    #[error("估值输入、版本引用或顺序无效")]
    Invalid,
    #[error("估值或审阅版本冲突")]
    Conflict,
    #[error("估值缺少可计算输入或模型不适用")]
    Unknown,
    #[error(transparent)]
    Research(#[from] crate::research::ResearchError),
}
