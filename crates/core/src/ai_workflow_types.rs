use crate::{
    ai_routing::FrozenPlan,
    decimal::DecimalValue as D,
    research::{EvidenceAnchor, ResearchScope},
    valuation::ValuationPublication,
};
use serde::{Deserialize, Serialize};
pub const WORKFLOW_VERSION: &str = "local-ai-judgment-chain-v1";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingVerification {
    Unconfigured,
    UnverifiedPlaceholder,
    Configured,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderBinding {
    pub provider: String,
    pub endpoint: Option<String>,
    pub model_id: Option<String>,
    pub verification: BindingVerification,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageBinding {
    pub stage_id: String,
    pub provider: ProviderBinding,
    pub reservation: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<ProviderCredentialRef>,
}
/// An opaque system-store reference. Never contains the provider secret.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderCredentialRef {
    pub owner: String,
    pub provider: String,
    pub id: String,
    pub version: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputClass {
    PublicEvidence,
    PrivateResearch,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputPermission {
    pub anchor: EvidenceAnchor,
    pub class: InputClass,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivacyScope {
    pub local_only: bool,
    pub allow_private: bool,
    pub policy_version: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub currency: String,
    pub limit: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenTask {
    pub id: String,
    pub scope: ResearchScope,
    pub purpose: String,
    pub plan: FrozenPlan,
    pub include_preparation: bool,
    pub bindings: Vec<StageBinding>,
    pub inputs: Vec<InputPermission>,
    pub source_fingerprint: String,
    pub calculation: Option<Box<ValuationPublication>>,
    pub privacy: PrivacyScope,
    pub budget: Budget,
    pub created_ms: i64,
    pub created_by: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartAttempt {
    pub id: String,
    pub task_id: String,
    pub stage_index: usize,
    pub request_id: String,
    pub started_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    pub id: String,
    pub task_id: String,
    pub stage_index: usize,
    pub stage_id: String,
    pub ordinal: u32,
    pub request_id: String,
    pub provider: ProviderBinding,
    pub reservation: D,
    pub input_fingerprint: String,
    pub started_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageKind {
    Reported,
    Estimated,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub cache_tokens: Option<u64>,
    pub kind: UsageKind,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "amount", rename_all = "snake_case")]
pub enum CostStatus {
    Reported(D),
    Estimated(D),
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostRecord {
    pub status: CostStatus,
    pub currency: String,
    pub price_version: String,
    pub source: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptOutcome {
    Succeeded,
    Unavailable,
    Failed,
    ResultUnknown,
    InvalidOutput,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericClaim {
    pub value: D,
    pub unit: String,
    pub citation: EvidenceAnchor,
    pub source_excerpt: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CandidateContent {
    EvidenceSummary {
        summary: String,
    },
    Analysis {
        thesis: String,
        counter_arguments: Vec<String>,
        invalidation_conditions: Vec<String>,
    },
    Review {
        agreements: Vec<String>,
        disputes: Vec<String>,
        omitted_risks: Vec<String>,
        number_corrections: Vec<String>,
        confidence_explanation: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateResult {
    pub schema_version: String,
    pub citations: Vec<EvidenceAnchor>,
    pub numeric_claims: Vec<NumericClaim>,
    pub content: CandidateContent,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishAttempt {
    pub id: String,
    pub attempt_id: String,
    pub stage_result_id: String,
    pub outcome: AttemptOutcome,
    pub reported_provider: ProviderBinding,
    pub input_fingerprint: String,
    pub finished_ms: i64,
    pub usage: Usage,
    pub cost: CostRecord,
    pub raw_response: Vec<u8>,
    /// Only domain-validated candidates survive persistence for external tasks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate: Option<CandidateResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transport_status: Option<ProviderTransportStatus>,
    pub detail: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ProviderTransportStatus {NotSent, AttemptedUnknown, ResponseReceived}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttemptFinished {
    pub command: FinishAttempt,
    pub task_id: String,
    pub effective_outcome: AttemptOutcome,
    pub validation_errors: Vec<String>,
    pub elapsed_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageResult {
    pub id: String,
    pub task_id: String,
    pub stage_index: usize,
    pub attempt_id: String,
    pub completion_id: String,
    pub candidate: CandidateResult,
    pub input_fingerprint: String,
    pub validated_ms: i64,
    pub candidate_only: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetryApproval {
    pub id: String,
    pub task_id: String,
    pub previous_attempt_id: String,
    pub accepts_possible_duplicate_charge: bool,
    pub approved_by: String,
    pub approved_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostResolution {
    pub id: String,
    pub task_id: String,
    pub attempt_id: String,
    pub cost: CostRecord,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    AcceptCandidate,
    RejectCandidate,
    NeedsEvidence,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanReview {
    pub id: String,
    pub task_id: String,
    pub expected_history_fingerprint: String,
    pub decision: ReviewDecision,
    pub reviewed_ms: i64,
    pub reviewed_by: String,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cancellation {
    pub id: String,
    pub task_id: String,
    pub cancelled_ms: i64,
    pub cancelled_by: String,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum WorkflowFact {
    Task(Box<FrozenTask>),
    Attempt(Attempt),
    Finished(Box<AttemptFinished>),
    Stage(Box<StageResult>),
    Retry(RetryApproval),
    Cost(CostResolution),
    Review(HumanReview),
    Cancelled(Cancellation),
}
impl WorkflowFact {
    pub fn id(&self) -> &str {
        match self {
            Self::Task(v) => &v.id,
            Self::Attempt(v) => &v.id,
            Self::Finished(v) => &v.command.id,
            Self::Stage(v) => &v.id,
            Self::Retry(v) => &v.id,
            Self::Cost(v) => &v.id,
            Self::Review(v) => &v.id,
            Self::Cancelled(v) => &v.id,
        }
    }
    pub fn task_id(&self) -> &str {
        match self {
            Self::Task(v) => &v.id,
            Self::Attempt(v) => &v.task_id,
            Self::Finished(v) => &v.task_id,
            Self::Stage(v) => &v.task_id,
            Self::Retry(v) => &v.task_id,
            Self::Cost(v) => &v.task_id,
            Self::Review(v) => &v.task_id,
            Self::Cancelled(v) => &v.task_id,
        }
    }
    pub fn recorded_ms(&self) -> i64 {
        match self {
            Self::Task(v) => v.created_ms,
            Self::Attempt(v) => v.started_ms,
            Self::Finished(v) => v.command.finished_ms,
            Self::Stage(v) => v.validated_ms,
            Self::Retry(v) => v.approved_ms,
            Self::Cost(v) => v.confirmed_ms,
            Self::Review(v) => v.reviewed_ms,
            Self::Cancelled(v) => v.cancelled_ms,
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Task(_) => "task",
            Self::Attempt(_) => "attempt",
            Self::Finished(_) => "finished",
            Self::Stage(_) => "stage",
            Self::Retry(_) => "retry",
            Self::Cost(_) => "cost",
            Self::Review(_) => "review",
            Self::Cancelled(_) => "cancelled",
        }
    }
    pub fn dedup_key(&self) -> String {
        match self {
            Self::Attempt(v) => format!("request:{}", v.request_id),
            Self::Finished(v) => format!("completion:{}", v.command.attempt_id),
            Self::Stage(v) => format!("stage:{}", v.stage_index),
            Self::Retry(v) => format!("retry:{}", v.previous_attempt_id),
            Self::Cost(v) => format!("cost:{}", v.attempt_id),
            Self::Review(_) => "review".into(),
            Self::Cancelled(_) => "cancelled".into(),
            Self::Task(_) => "task".into(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Queued,
    ResultUnknown,
    CostUnknown,
    PausedBudget,
    PendingPreparation,
    PendingCoreJudgment,
    PreliminaryOnly,
    PendingIndependentReview,
    PendingExtremeReview,
    Failed,
    AwaitingHumanReview,
    NeedsEvidence,
    ReviewedCandidate,
    RejectedCandidate,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageProgress {
    pub index: usize,
    pub stage_id: String,
    pub role: crate::ai_routing::Role,
    pub provider: ProviderBinding,
    pub attempts: Vec<Attempt>,
    pub completed: Option<StageResult>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskReport {
    pub version: String,
    pub task: FrozenTask,
    pub state: TaskState,
    pub stages: Vec<StageProgress>,
    pub completed_stages: Vec<StageResult>,
    pub known_cost: D,
    pub estimated_cost_included: bool,
    pub unknown_cost_attempts: Vec<String>,
    pub remaining_budget: Option<D>,
    pub next_stage: Option<usize>,
    pub input_fingerprint: String,
    pub formal_write_allowed: bool,
    pub real_api_called: bool,
}
#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("AI 任务、阶段、尝试或引用无效")]
    Invalid,
    #[error("任务冻结状态或幂等键冲突")]
    Conflict,
    #[error("预算不足或费用未知")]
    Budget,
    #[error("尝试结果未决，不能自动重复请求")]
    Unresolved,
    #[error("需要所属用户的明确审阅或重试授权")]
    HumanRequired,
    #[error(transparent)]
    Route(#[from] crate::ai_routing::RouteError),
    #[error(transparent)]
    Research(#[from] crate::research::ResearchError),
    #[error(transparent)]
    Valuation(#[from] crate::valuation::ValuationError),
}
