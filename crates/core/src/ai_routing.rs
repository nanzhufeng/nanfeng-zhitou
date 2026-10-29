//! Deterministic local AI task planning. This module never stores a key, endpoint, prompt body,
//! original evidence, or a provider request.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    AutoQuick,
    AutoStandard,
    AutoDeep,
    ManualQuick,
    ManualStandard,
    ManualDeep,
    ManualExtreme,
    RealtimeSentiment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    TradeOrPosition,
    ValuationOrBuyPrice,
    MaterialChange,
    ConflictingEvidence,
    MultiCompanyOrIndustry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    BackgroundEvidence,
    Preliminary,
    CoreJudgment,
    IndependentReview,
    ExtremeReview,
    EvidenceOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayModel {
    #[serde(rename = "DeepSeek V4 Flash")]
    DeepSeekV4Flash,
    #[serde(rename = "DeepSeek V4 Pro")]
    DeepSeekV4Pro,
    #[serde(rename = "GPT-5.6 Sol")]
    Gpt56Sol,
    #[serde(rename = "Claude Opus 5")]
    ClaudeOpus5,
    #[serde(rename = "Claude Fable 5")]
    ClaudeFable5,
    #[serde(rename = "Grok 4.1 Fast")]
    Grok41Fast,
}

/// The local snapshot of the provider selection at task creation. Values remain empty until a
/// later, separately authorized provider integration verifies and freezes them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderSelectionSnapshot {
    pub provider_display: Option<String>,
    pub endpoint_configured: bool,
    pub provider_model_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub role: Role,
    pub display_model: DisplayModel,
    /// P0 preparation and real-time evidence may never make an investment conclusion.
    pub may_produce_investment_conclusion: bool,
    pub provider: ProviderSelectionSnapshot,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RouteError {
    #[error("AUTO 深度必须有高风险原因")]
    MissingRisk,
    #[error("任务冻结字段无效")]
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanReadiness {
    Ready,
    PreliminaryOnly,
    PendingPreparation,
    PendingCoreJudgment,
    PendingIndependentReview,
    PendingExtremeReview,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenPlan {
    pub policy_version: String,
    pub requested_mode: Mode,
    pub effective_mode: Mode,
    pub risks: Vec<Risk>,
    /// P0 batch preparation: classification, extraction, deduplication and evidence summaries.
    pub preparation_stage: Stage,
    /// The ordered judgment/review chain. It excludes P0 so quick mode remains one Pro judgment model.
    pub stages: Vec<Stage>,
    pub evidence_cutoff_ms: i64,
    pub prompt_version: String,
    pub schema_version: String,
    pub privacy_policy_version: String,
    pub budget_version: String,
    pub price_version: String,
}

impl FrozenPlan {
    pub fn validate(&self) -> Result<(), RouteError> {
        if self.evidence_cutoff_ms < 0
            || [
                self.policy_version.as_str(),
                self.prompt_version.as_str(),
                self.schema_version.as_str(),
                self.privacy_policy_version.as_str(),
                self.budget_version.as_str(),
                self.price_version.as_str(),
            ]
            .iter()
            .any(|value| value.is_empty())
            || self.effective_mode != effective_mode(self.requested_mode, &self.risks)?
        {
            return Err(RouteError::Invalid);
        }
        if !same_stage_semantics(&self.preparation_stage, &preparation_stage()) {
            return Err(RouteError::Invalid);
        }
        let expected = route(self.effective_mode, &self.risks)?;
        if self.stages.len() != expected.len()
            || self
                .stages
                .iter()
                .zip(expected)
                .any(|(actual, expected)| !same_stage_semantics(actual, &expected))
        {
            return Err(RouteError::Invalid);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        policy_version: String,
        requested_mode: Mode,
        risks: Vec<Risk>,
        evidence_cutoff_ms: i64,
        prompt_version: String,
        schema_version: String,
        privacy_policy_version: String,
        budget_version: String,
        price_version: String,
    ) -> Result<Self, RouteError> {
        let effective_mode = effective_mode(requested_mode, &risks)?;
        let stages = route(effective_mode, &risks)?;
        let plan = Self {
            policy_version,
            requested_mode,
            effective_mode,
            risks,
            preparation_stage: preparation_stage(),
            stages,
            evidence_cutoff_ms,
            prompt_version,
            schema_version,
            privacy_policy_version,
            budget_version,
            price_version,
        };
        plan.validate()?;
        Ok(plan)
    }
}

pub fn effective_mode(requested: Mode, risks: &[Risk]) -> Result<Mode, RouteError> {
    match requested {
        Mode::AutoQuick | Mode::AutoStandard if !risks.is_empty() => Ok(Mode::AutoDeep),
        Mode::AutoDeep if risks.is_empty() => Err(RouteError::MissingRisk),
        _ => Ok(requested),
    }
}

fn stage(role: Role, display_model: DisplayModel) -> Stage {
    Stage {
        role,
        display_model,
        may_produce_investment_conclusion: !matches!(
            role,
            Role::BackgroundEvidence | Role::EvidenceOnly
        ),
        provider: ProviderSelectionSnapshot::default(),
    }
}

pub fn preparation_stage() -> Stage {
    stage(Role::BackgroundEvidence, DisplayModel::DeepSeekV4Flash)
}

fn same_stage_semantics(actual: &Stage, expected: &Stage) -> bool {
    actual.role == expected.role
        && actual.display_model == expected.display_model
        && actual.may_produce_investment_conclusion == expected.may_produce_investment_conclusion
}

/// Produces one fixed, ordered chain. It never ranks competing models or substitutes a model.
pub fn route(mode: Mode, risks: &[Risk]) -> Result<Vec<Stage>, RouteError> {
    let mode = effective_mode(mode, risks)?;
    Ok(match mode {
        Mode::AutoQuick => vec![stage(Role::Preliminary, DisplayModel::DeepSeekV4Pro)],
        Mode::AutoStandard => vec![
            stage(Role::Preliminary, DisplayModel::DeepSeekV4Pro),
            stage(Role::CoreJudgment, DisplayModel::Gpt56Sol),
        ],
        Mode::AutoDeep => vec![
            stage(Role::CoreJudgment, DisplayModel::Gpt56Sol),
            stage(Role::IndependentReview, DisplayModel::ClaudeOpus5),
        ],
        Mode::ManualQuick => vec![stage(Role::Preliminary, DisplayModel::DeepSeekV4Pro)],
        Mode::ManualStandard => vec![stage(Role::CoreJudgment, DisplayModel::Gpt56Sol)],
        Mode::ManualDeep => vec![
            stage(Role::CoreJudgment, DisplayModel::Gpt56Sol),
            stage(Role::IndependentReview, DisplayModel::ClaudeOpus5),
        ],
        Mode::ManualExtreme => vec![
            stage(Role::IndependentReview, DisplayModel::ClaudeOpus5),
            stage(Role::ExtremeReview, DisplayModel::ClaudeFable5),
        ],
        Mode::RealtimeSentiment => vec![stage(Role::EvidenceOnly, DisplayModel::Grok41Fast)],
    })
}

/// Records an unavailable planned role without changing the frozen chain.
pub fn readiness_when_unavailable(plan: &FrozenPlan, unavailable: &[Role]) -> PlanReadiness {
    if unavailable.contains(&plan.preparation_stage.role) {
        return PlanReadiness::PendingPreparation;
    }
    for stage in &plan.stages {
        if unavailable.contains(&stage.role) {
            return match stage.role {
                Role::CoreJudgment => {
                    if plan
                        .stages
                        .iter()
                        .any(|item| item.role == Role::Preliminary)
                    {
                        PlanReadiness::PreliminaryOnly
                    } else {
                        PlanReadiness::PendingCoreJudgment
                    }
                }
                Role::IndependentReview => PlanReadiness::PendingIndependentReview,
                Role::ExtremeReview => PlanReadiness::PendingExtremeReview,
                Role::BackgroundEvidence => PlanReadiness::PendingPreparation,
                Role::Preliminary | Role::EvidenceOnly => PlanReadiness::PendingCoreJudgment,
            };
        }
    }
    PlanReadiness::Ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_risk_auto_tasks_upgrade_to_fixed_deep_chain() {
        let plan = FrozenPlan::new(
            "policy-v1".into(),
            Mode::AutoStandard,
            vec![Risk::ConflictingEvidence],
            0,
            "prompt-v1".into(),
            "schema-v1".into(),
            "privacy-v1".into(),
            "budget-v1".into(),
            "price-v1".into(),
        )
        .unwrap();
        assert_eq!(plan.requested_mode, Mode::AutoStandard);
        assert_eq!(plan.effective_mode, Mode::AutoDeep);
        assert_eq!(plan.preparation_stage.role, Role::BackgroundEvidence);
        assert_eq!(
            plan.preparation_stage.display_model,
            DisplayModel::DeepSeekV4Flash
        );
        assert!(!plan.preparation_stage.may_produce_investment_conclusion);
        assert_eq!(
            plan.stages
                .iter()
                .map(|stage| stage.display_model)
                .collect::<Vec<_>>(),
            vec![DisplayModel::Gpt56Sol, DisplayModel::ClaudeOpus5]
        );
    }

    #[test]
    fn unavailable_models_do_not_trigger_a_substitute() {
        let standard = FrozenPlan::new(
            "p".into(),
            Mode::AutoStandard,
            vec![],
            0,
            "q".into(),
            "s".into(),
            "x".into(),
            "b".into(),
            "r".into(),
        )
        .unwrap();
        assert_eq!(
            readiness_when_unavailable(&standard, &[Role::CoreJudgment]),
            PlanReadiness::PreliminaryOnly
        );
        assert_eq!(
            readiness_when_unavailable(&standard, &[Role::BackgroundEvidence]),
            PlanReadiness::PendingPreparation
        );
        let deep = FrozenPlan::new(
            "p".into(),
            Mode::AutoDeep,
            vec![Risk::MaterialChange],
            0,
            "q".into(),
            "s".into(),
            "x".into(),
            "b".into(),
            "r".into(),
        )
        .unwrap();
        assert_eq!(
            readiness_when_unavailable(&deep, &[Role::IndependentReview]),
            PlanReadiness::PendingIndependentReview
        );
        assert!(
            route(Mode::AutoDeep, &[Risk::MaterialChange])
                .unwrap()
                .iter()
                .all(|stage| stage.display_model != DisplayModel::ClaudeFable5)
        );
    }
}
