#![allow(dead_code, unused_imports)]
#[path = "research_fixture.rs"]
pub mod research_fixture;
use nanfeng_core::{
    ai_routing::{FrozenPlan, Mode},
    ai_workflow::*,
    decimal::DecimalValue,
    research::{ResearchFact, fingerprint},
};
pub use research_fixture::{book, human, id, scope};
pub fn d(s: &str) -> DecimalValue {
    s.parse().unwrap()
}
pub fn inputs() -> Vec<ResearchFact> {
    research_fixture::facts()
}
pub fn task() -> FrozenTask {
    let mut plan = FrozenPlan::new(
        "AI_ROUTING_OVERRIDE_20260902-v1".into(),
        Mode::AutoStandard,
        vec![],
        40,
        "prompt-v1".into(),
        "candidate-v1".into(),
        "local-only-v1".into(),
        "budget-v1".into(),
        "synthetic-price-v1".into(),
    )
    .unwrap();
    for (i, s) in std::iter::once(&mut plan.preparation_stage)
        .chain(&mut plan.stages)
        .enumerate()
    {
        s.provider.provider_display = Some(format!("synthetic-provider-{i}"));
        s.provider.endpoint_configured = true;
        s.provider.provider_model_id = Some(format!("unverified-placeholder-{i}"));
    }
    let bindings = std::iter::once(&plan.preparation_stage)
        .chain(&plan.stages)
        .enumerate()
        .map(|(i, _)| StageBinding {
            stage_id: id(9010 + i as u32),
            provider: ProviderBinding {
                provider: format!("synthetic-provider-{i}"),
                endpoint: Some(format!("https://stage-{i}.example.invalid/v1")),
                model_id: Some(format!("unverified-placeholder-{i}")),
                verification: BindingVerification::UnverifiedPlaceholder,
            },
            reservation: d("2"),
            credential: None,
        })
        .collect();
    let mut t = FrozenTask {
        id: id(9001),
        scope: scope(),
        purpose: "合成本地分析生命周期".into(),
        plan,
        include_preparation: true,
        bindings,
        inputs: vec![InputPermission {
            anchor: research_fixture::anchor(&research_fixture::evidence(20)),
            class: InputClass::PublicEvidence,
        }],
        source_fingerprint: String::new(),
        calculation: None,
        privacy: PrivacyScope {
            local_only: true,
            allow_private: false,
            policy_version: "local-only-v1".into(),
        },
        budget: Budget {
            currency: "USD".into(),
            limit: d("10"),
        },
        created_ms: 50,
        created_by: scope().owner,
    };
    t.source_fingerprint = source_fingerprint(&t, &inputs(), &book()).unwrap();
    t
}
pub fn start_command(stage: usize) -> StartAttempt {
    StartAttempt {
        id: id(9100 + stage as u32),
        task_id: id(9001),
        stage_index: stage,
        request_id: id(9200 + stage as u32),
        started_ms: 60 + stage as i64 * 20,
    }
}
pub fn result(stage: usize) -> CandidateResult {
    let role = if stage == 0 {
        CandidateContent::EvidenceSummary {
            summary: "合成资料整理".into(),
        }
    } else {
        CandidateContent::Analysis {
            thesis: "仅为合成候选".into(),
            counter_arguments: vec!["保留反证".into()],
            invalidation_conditions: vec!["待验证条件".into()],
        }
    };
    CandidateResult {
        schema_version: "candidate-v1".into(),
        citations: vec![research_fixture::anchor(&research_fixture::evidence(20))],
        numeric_claims: vec![],
        content: role,
    }
}
pub fn cost() -> CostRecord {
    CostRecord {
        status: CostStatus::Reported(d("1")),
        currency: "USD".into(),
        price_version: "synthetic-price-v1".into(),
        source: "synthetic receipt".into(),
    }
}
pub fn finish_command(a: &Attempt) -> FinishAttempt {
    FinishAttempt {
        id: id(9300 + a.stage_index as u32),
        attempt_id: a.id.clone(),
        stage_result_id: id(9400 + a.stage_index as u32),
        outcome: AttemptOutcome::Succeeded,
        reported_provider: a.provider.clone(),
        input_fingerprint: a.input_fingerprint.clone(),
        finished_ms: a.started_ms + 5,
        usage: Usage {
            input_tokens: Some(10),
            output_tokens: Some(5),
            cache_tokens: Some(0),
            kind: UsageKind::Reported,
        },
        cost: cost(),
        raw_response: serde_json::to_vec(&result(a.stage_index)).unwrap(),
        candidate: None,
        transport_status: None,
        detail: "local simulation; no API request".into(),
    }
}
pub fn completed() -> Vec<WorkflowFact> {
    let mut h = vec![WorkflowFact::Task(Box::new(task()))];
    for i in 0..3 {
        let a = begin_attempt(&h, &inputs(), &book(), &start_command(i)).unwrap();
        h.push(WorkflowFact::Attempt(a.clone()));
        h.extend(finish_attempt(&h, &inputs(), &book(), &finish_command(&a)).unwrap());
    }
    h
}
pub fn human_review(h: &[WorkflowFact]) -> HumanReview {
    HumanReview {
        id: id(9600),
        task_id: id(9001),
        expected_history_fingerprint: fingerprint(&h),
        decision: ReviewDecision::AcceptCandidate,
        reviewed_ms: 120,
        reviewed_by: scope().owner,
        reason: "合成候选人工审阅，未发布正式观点".into(),
    }
}
