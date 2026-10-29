use crate::{
    ai_workflow::CostRecord,
    decimal::DecimalValue as D,
    market_sessions::MarketSessionObservation,
    research::{ResearchFact, ResearchScope},
    valuation::ValuationFact,
};
use serde::{Deserialize, Serialize};
fn is_false(value: &bool) -> bool { !*value }
pub const WATCH_VERSION: &str = "local-watch-jobs-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarBinding {
    pub listing: String,
    pub revision: u32,
    pub timezone: String,
    pub utc_offset_minutes: i16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backoff {
    pub initial_ms: i64,
    pub maximum_ms: i64,
    pub max_attempts: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchPrivacy {
    pub local_only: bool,
    pub allow_evaluation: bool,
    pub version: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchBudget {
    pub currency: String,
    pub limit: D,
    pub reservation: D,
    pub version: String,
    pub price_version: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchJob {
    #[serde(default, skip_serializing_if = "is_false")]
    pub local_schedule: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_decision: Option<String>,
    pub id: String,
    pub scope: ResearchScope,
    pub task_key: String,
    pub roots: Vec<String>,
    pub opportunity_observation: Option<String>,
    pub calendar: CalendarBinding,
    pub first_due_ms: i64,
    pub interval_ms: i64,
    pub cutoff_lag_ms: i64,
    pub backoff: Backoff,
    pub privacy: WatchPrivacy,
    pub budget: WatchBudget,
    pub cancellable: bool,
    pub created_ms: i64,
    pub created_by: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchSources {
    pub research: Vec<ResearchFact>,
    pub valuations: Vec<ValuationFact>,
    pub calendar: Vec<MarketSessionObservation>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRun {
    pub id: String,
    pub job_id: String,
    pub scheduled_ms: i64,
    pub triggered_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchRun {
    pub id: String,
    pub job_id: String,
    pub scheduled_ms: i64,
    pub triggered_ms: i64,
    pub data_cutoff_ms: i64,
    pub job_fingerprint: String,
    pub sources: WatchSources,
    pub source_fingerprint: String,
    pub content_fingerprint: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartWatchAttempt {
    pub id: String,
    pub run_id: String,
    pub request_id: String,
    pub started_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchAttempt {
    pub id: String,
    pub job_id: String,
    pub run_id: String,
    pub ordinal: u32,
    pub request_id: String,
    pub input_fingerprint: String,
    pub reservation: D,
    pub started_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeState {
    Ready,
    Offline,
    Sleeping,
    RateLimited,
    SourceFailed,
    ResultUnknown,
    PrivacyDenied,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishWatchAttempt {
    pub id: String,
    pub attempt_id: String,
    pub runtime: RuntimeState,
    pub finished_ms: i64,
    pub retry_after_ms: Option<i64>,
    pub cost: CostRecord,
    pub detail: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    Initialized,
    Unchanged,
    Changed,
    WaitingCalendar,
    UnknownCalendar,
    DataConflict,
    UnknownData,
    Offline,
    Sleeping,
    RateLimited,
    SourceFailed,
    ResultUnknown,
    PrivacyDenied,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchCompletion {
    pub command: FinishWatchAttempt,
    pub job_id: String,
    pub run_id: String,
    pub outcome: RunOutcome,
    pub next_due_ms: Option<i64>,
    pub notification_ids: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    SourceChanged,
    OpportunityReview,
    Risk,
    DataConflict,
    TaskFailure,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum ActionTarget {
    OpenResearch(String),
    ReviewOpportunity(String),
    InspectJob(String),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchNotification {
    pub id: String,
    pub job_id: String,
    pub run_id: String,
    pub completion_id: String,
    pub dedup_key: String,
    pub kind: NotificationKind,
    pub created_ms: i64,
    pub data_cutoff_ms: i64,
    pub source_fingerprint: String,
    pub title: String,
    pub action: ActionTarget,
    pub local_inbox_only: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationHandlingKind {
    Acknowledge,
    Snooze,
    Close,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationHandlingState {
    Unread,
    Acknowledged,
    Snoozed,
    Closed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotificationHandling {
    pub id: String,
    pub job_id: String,
    pub notification_id: String,
    pub handled_by: String,
    pub handled_ms: i64,
    pub kind: NotificationHandlingKind,
    pub snoozed_until_ms: Option<i64>,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchRetry {
    pub id: String,
    pub job_id: String,
    pub previous_attempt_id: String,
    pub accepts_duplicate_risk: bool,
    pub approved_by: String,
    pub approved_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchCostConfirmation {
    pub id: String,
    pub job_id: String,
    pub attempt_id: String,
    pub cost: CostRecord,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchCancellation {
    pub id: String,
    pub job_id: String,
    pub cancelled_by: String,
    pub cancelled_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum WatchFact {
    Job(Box<WatchJob>),
    Run(Box<WatchRun>),
    Attempt(WatchAttempt),
    Completion(Box<WatchCompletion>),
    Notification(Box<WatchNotification>),
    Retry(WatchRetry),
    Cost(WatchCostConfirmation),
    Cancel(WatchCancellation),
}
impl WatchFact {
    pub fn id(&self) -> &str {
        match self {
            Self::Job(v) => &v.id,
            Self::Run(v) => &v.id,
            Self::Attempt(v) => &v.id,
            Self::Completion(v) => &v.command.id,
            Self::Notification(v) => &v.id,
            Self::Retry(v) => &v.id,
            Self::Cost(v) => &v.id,
            Self::Cancel(v) => &v.id,
        }
    }
    pub fn job_id(&self) -> &str {
        match self {
            Self::Job(v) => &v.id,
            Self::Run(v) => &v.job_id,
            Self::Attempt(v) => &v.job_id,
            Self::Completion(v) => &v.job_id,
            Self::Notification(v) => &v.job_id,
            Self::Retry(v) => &v.job_id,
            Self::Cost(v) => &v.job_id,
            Self::Cancel(v) => &v.job_id,
        }
    }
    pub fn recorded_ms(&self) -> i64 {
        match self {
            Self::Job(v) => v.created_ms,
            Self::Run(v) => v.triggered_ms,
            Self::Attempt(v) => v.started_ms,
            Self::Completion(v) => v.command.finished_ms,
            Self::Notification(v) => v.created_ms,
            Self::Retry(v) => v.approved_ms,
            Self::Cost(v) => v.confirmed_ms,
            Self::Cancel(v) => v.cancelled_ms,
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Job(_) => "job",
            Self::Run(_) => "run",
            Self::Attempt(_) => "attempt",
            Self::Completion(_) => "completion",
            Self::Notification(_) => "notification",
            Self::Retry(_) => "retry",
            Self::Cost(_) => "cost",
            Self::Cancel(_) => "cancel",
        }
    }
    pub fn dedup_key(&self) -> String {
        match self {
            Self::Job(v) => v.task_key.clone(),
            Self::Run(v) => format!("due:{}", v.scheduled_ms),
            Self::Attempt(v) => format!("request:{}", v.request_id),
            Self::Completion(v) => v.command.attempt_id.clone(),
            Self::Notification(v) => v.dedup_key.clone(),
            Self::Retry(v) => v.previous_attempt_id.clone(),
            Self::Cost(v) => v.attempt_id.clone(),
            Self::Cancel(_) => "cancel".into(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Ready,
    ResultUnknown,
    Backoff,
    Waiting,
    Unknown,
    PausedBudget,
    PausedPrivacy,
    Failed,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunProgress {
    pub run: WatchRun,
    pub attempts: Vec<WatchAttempt>,
    pub completions: Vec<WatchCompletion>,
    pub outcome: Option<RunOutcome>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchReport {
    pub version: String,
    pub job: WatchJob,
    pub state: JobState,
    pub next_due_ms: Option<i64>,
    pub runs: Vec<RunProgress>,
    pub notifications: Vec<WatchNotification>,
    pub known_cost: D,
    pub estimated_cost_included: bool,
    pub unknown_cost_attempts: Vec<String>,
    pub remaining_budget: Option<D>,
    pub input_fingerprint: String,
    pub network_allowed: bool,
    pub financial_write_allowed: bool,
    pub ai_dispatch_allowed: bool,
}
#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("观察任务、日历、快照或顺序无效")]
    Invalid,
    #[error("观察记录或幂等键冲突")]
    Conflict,
    #[error("尚未到执行或退避时点")]
    NotDue,
    #[error("未决执行不能盲目重试")]
    Unresolved,
    #[error("预算不足或费用未知")]
    Budget,
    #[error("隐私范围拒绝执行")]
    Privacy,
    #[error("需要所属用户明确确认")]
    HumanRequired,
    #[error(transparent)]
    Research(#[from] crate::research::ResearchError),
    #[error(transparent)]
    Valuation(#[from] crate::valuation::ValuationError),
    #[error(transparent)]
    Calendar(#[from] crate::market_sessions::MarketSessionError),
}
