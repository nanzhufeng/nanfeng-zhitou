#[path = "support/ai_workflow_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::ai_workflow::*;
use nanfeng_core::{
    ai_routing::{Mode, Risk, Role},
    research::fingerprint,
};
fn append(h: &mut Vec<WorkflowFact>, f: WorkflowFact) {
    validate_append(h, &f, &inputs(), &book()).unwrap();
    h.push(f);
}
#[test]
fn unknown_fees_preserve_success_and_pause_until_explicit_cost_resolution() {
    let mut h = vec![WorkflowFact::Task(Box::new(task()))];
    let a = begin_attempt(&h, &inputs(), &book(), &start_command(0)).unwrap();
    h.push(WorkflowFact::Attempt(a.clone()));
    let mut cmd = finish_command(&a);
    cmd.cost.status = CostStatus::Unknown;
    h.extend(finish_attempt(&h, &inputs(), &book(), &cmd).unwrap());
    let r = report(&h, &inputs(), &book(), &task().id).unwrap();
    assert_eq!(r.state, TaskState::CostUnknown);
    assert_eq!(r.completed_stages.len(), 1);
    assert_eq!(r.remaining_budget, None);
    assert_eq!(r.unknown_cost_attempts, vec![a.id.clone()]);
    assert!(begin_attempt(&h, &inputs(), &book(), &start_command(1)).is_err());
    append(
        &mut h,
        WorkflowFact::Cost(CostResolution {
            id: id(9500),
            task_id: task().id,
            attempt_id: a.id,
            cost: cost(),
            confirmed_by: scope().owner,
            confirmed_ms: 70,
            reason: "合成费用人工核实".into(),
        }),
    );
    assert!(begin_attempt(&h, &inputs(), &book(), &start_command(1)).is_ok());
    let mut low = task();
    low.budget.limit = d("1");
    let h = vec![WorkflowFact::Task(Box::new(low))];
    assert_eq!(
        report(&h, &inputs(), &book(), &task().id).unwrap().state,
        TaskState::PausedBudget
    );
    assert!(begin_attempt(&h, &inputs(), &book(), &start_command(0)).is_err());
}
#[test]
fn unresolved_attempt_needs_terminal_reconciliation_cost_and_human_retry() {
    let mut h = vec![WorkflowFact::Task(Box::new(task()))];
    let a = begin_attempt(&h, &inputs(), &book(), &start_command(0)).unwrap();
    h.push(WorkflowFact::Attempt(a.clone()));
    let retry = RetryApproval {
        id: id(9501),
        task_id: task().id,
        previous_attempt_id: a.id.clone(),
        accepts_possible_duplicate_charge: true,
        approved_by: scope().owner,
        approved_ms: 70,
        reason: "明确接受合成重试重复费用风险".into(),
    };
    assert!(validate_append(&h, &WorkflowFact::Retry(retry.clone()), &inputs(), &book()).is_err());
    let mut cmd = finish_command(&a);
    cmd.outcome = AttemptOutcome::ResultUnknown;
    cmd.cost.status = CostStatus::Unknown;
    cmd.raw_response.clear();
    h.extend(finish_attempt(&h, &inputs(), &book(), &cmd).unwrap());
    append(&mut h, WorkflowFact::Retry(retry));
    let mut next = start_command(0);
    next.id = id(9109);
    next.request_id = id(9209);
    next.started_ms = 90;
    assert!(begin_attempt(&h, &inputs(), &book(), &next).is_err());
    append(
        &mut h,
        WorkflowFact::Cost(CostResolution {
            id: id(9502),
            task_id: task().id,
            attempt_id: a.id.clone(),
            cost: cost(),
            confirmed_by: scope().owner,
            confirmed_ms: 80,
            reason: "本地费用核实".into(),
        }),
    );
    let retried = begin_attempt(&h, &inputs(), &book(), &next).unwrap();
    assert_eq!(retried.ordinal, 2);
    assert_eq!(retried.provider, a.provider);
    assert_ne!(retried.request_id, a.request_id);
}
#[test]
fn malformed_wrong_role_or_unfrozen_citations_keep_fees_without_advancing() {
    for case in 0..5 {
        let mut h = vec![WorkflowFact::Task(Box::new(task()))];
        let a = begin_attempt(&h, &inputs(), &book(), &start_command(0)).unwrap();
        h.push(WorkflowFact::Attempt(a.clone()));
        let mut cmd = finish_command(&a);
        match case {
            0 => cmd.raw_response = b"invalid json".to_vec(),
            1 => cmd.raw_response = serde_json::to_vec(&result(1)).unwrap(),
            2 => {
                let mut c = result(0);
                c.citations[0].fingerprint = "0".repeat(64);
                cmd.raw_response = serde_json::to_vec(&c).unwrap();
            }
            3 => cmd.reported_provider.model_id = Some("different-placeholder".into()),
            _ => {
                let mut c = result(0);
                c.numeric_claims.push(NumericClaim {
                    value: d("999"),
                    unit: "USD".into(),
                    citation: c.citations[0].clone(),
                    source_excerpt: "999".into(),
                });
                cmd.raw_response = serde_json::to_vec(&c).unwrap();
            }
        }
        let out = finish_attempt(&h, &inputs(), &book(), &cmd).unwrap();
        assert_eq!(out.len(), 1);
        h.extend(out);
        let r = report(&h, &inputs(), &book(), &task().id).unwrap();
        assert_eq!(r.state, TaskState::Failed);
        assert_eq!(r.known_cost, d("1"));
        assert!(r.completed_stages.is_empty());
    }
}
fn with_mode(mode: Mode, risks: Vec<Risk>) -> FrozenTask {
    let mut t = task();
    t.plan = nanfeng_core::ai_routing::FrozenPlan::new(
        t.plan.policy_version,
        mode,
        risks,
        40,
        t.plan.prompt_version,
        t.plan.schema_version,
        t.plan.privacy_policy_version,
        t.plan.budget_version,
        t.plan.price_version,
    )
    .unwrap();
    for (i, s) in std::iter::once(&mut t.plan.preparation_stage)
        .chain(&mut t.plan.stages)
        .enumerate()
    {
        s.provider.provider_display = Some(t.bindings[i].provider.provider.clone());
        s.provider.provider_model_id = t.bindings[i].provider.model_id.clone();
        s.provider.endpoint_configured = true;
    }
    t.bindings.truncate(t.plan.stages.len() + 1);
    t
}
#[test]
fn route_roles_remain_frozen_and_unavailable_opus_never_triggers_fable() {
    let t = with_mode(Mode::AutoStandard, vec![Risk::TradeOrPosition]);
    assert_eq!(
        stages(&t).iter().map(|s| s.role).collect::<Vec<_>>(),
        vec![
            Role::BackgroundEvidence,
            Role::CoreJudgment,
            Role::IndependentReview
        ]
    );
    let mut h = vec![WorkflowFact::Task(Box::new(t.clone()))];
    for i in 0..3 {
        let a = begin_attempt(&h, &inputs(), &book(), &start_command(i)).unwrap();
        h.push(WorkflowFact::Attempt(a.clone()));
        let mut cmd = finish_command(&a);
        if i == 2 {
            cmd.outcome = AttemptOutcome::Unavailable;
            cmd.raw_response.clear();
        }
        h.extend(finish_attempt(&h, &inputs(), &book(), &cmd).unwrap());
    }
    let r = report(&h, &inputs(), &book(), &t.id).unwrap();
    assert_eq!(r.state, TaskState::PendingIndependentReview);
    assert_eq!(r.completed_stages.len(), 2);
    assert_eq!(r.task, t);
    assert!(!r.stages.iter().any(|s| s.role == Role::ExtremeReview));
    let extreme = with_mode(Mode::ManualExtreme, vec![]);
    assert_eq!(
        stages(&extreme).iter().map(|s| s.role).collect::<Vec<_>>(),
        vec![
            Role::BackgroundEvidence,
            Role::IndependentReview,
            Role::ExtremeReview
        ]
    );
}
#[test]
fn human_candidate_review_cannot_publish_and_incomplete_manual_review_cannot_be_accepted() {
    let mut h = completed();
    let mut review = human_review(&h);
    review.reviewed_by = id(9999);
    assert!(validate_append(&h, &WorkflowFact::Review(review), &inputs(), &book()).is_err());
    let review = human_review(&h);
    append(&mut h, WorkflowFact::Review(review));
    let r = report(&h, &inputs(), &book(), &task().id).unwrap();
    assert_eq!(r.state, TaskState::ReviewedCandidate);
    assert!(!r.formal_write_allowed);
    assert!(!r.real_api_called);
    let t = with_mode(Mode::ManualStandard, vec![Risk::ValuationOrBuyPrice]);
    let mut h = vec![WorkflowFact::Task(Box::new(t))];
    for i in 0..2 {
        let a = begin_attempt(&h, &inputs(), &book(), &start_command(i)).unwrap();
        h.push(WorkflowFact::Attempt(a.clone()));
        h.extend(finish_attempt(&h, &inputs(), &book(), &finish_command(&a)).unwrap());
    }
    assert_eq!(
        report(&h, &inputs(), &book(), &task().id).unwrap().state,
        TaskState::PendingIndependentReview
    );
    assert!(
        validate_append(
            &h,
            &WorkflowFact::Review(human_review(&h)),
            &inputs(),
            &book()
        )
        .is_err()
    );
}
#[test]
fn explicit_manual_extreme_persists_independent_five_part_reviews() {
    let t = with_mode(Mode::ManualExtreme, vec![]);
    let mut h = vec![WorkflowFact::Task(Box::new(t))];
    for i in 0..3 {
        let a = begin_attempt(&h, &inputs(), &book(), &start_command(i)).unwrap();
        h.push(WorkflowFact::Attempt(a.clone()));
        let mut cmd = finish_command(&a);
        if i > 0 {
            let mut c = result(i);
            c.content = CandidateContent::Review {
                agreements: vec!["同意有来源的事实".into()],
                disputes: vec!["争议保留待人工判断".into()],
                omitted_risks: vec!["遗漏风险".into()],
                number_corrections: vec!["数字仅建议修正，不覆盖程序值".into()],
                confidence_explanation: "证据覆盖有限，非校准概率".into(),
            };
            cmd.raw_response = serde_json::to_vec(&c).unwrap();
        }
        h.extend(finish_attempt(&h, &inputs(), &book(), &cmd).unwrap());
    }
    let r = report(&h, &inputs(), &book(), &task().id).unwrap();
    assert_eq!(r.state, TaskState::AwaitingHumanReview);
    assert_eq!(r.completed_stages.len(), 3);
    assert!(matches!(
        r.completed_stages[2].candidate.content,
        CandidateContent::Review { .. }
    ));
    assert!(!r.formal_write_allowed);
}
#[test]
fn frozen_sources_privacy_and_stage_commit_are_replayed_not_trusted() {
    let h = completed();
    let mut new_inputs = inputs();
    let mut e = research_fixture::evidence(21);
    e.collected_ms = 130;
    new_inputs.push(nanfeng_core::research::ResearchFact::Evidence(e));
    assert_eq!(
        report(&h, &inputs(), &book(), &task().id).unwrap(),
        report(&h, &new_inputs, &book(), &task().id).unwrap()
    );
    let mut t = task();
    t.inputs[0].class = InputClass::PrivateResearch;
    t.source_fingerprint = source_fingerprint(&t, &inputs(), &book()).unwrap();
    assert!(validate_task(&t, &inputs(), &book()).is_err());
    let mut forged = h.clone();
    let WorkflowFact::Stage(s) = &mut forged[3] else {
        panic!()
    };
    s.candidate.content = CandidateContent::EvidenceSummary {
        summary: "tampered".into(),
    };
    assert!(validate_history(&forged, &inputs(), &book()).is_err());
    let mut half = h[..3].to_vec();
    assert!(validate_history(&half, &inputs(), &book()).is_err());
    half.push(h[3].clone());
    assert!(validate_history(&half, &inputs(), &book()).is_ok());
    assert_ne!(fingerprint(&forged), fingerprint(&h));
}
#[test]
fn successful_attempt_commits_candidate_before_next_stage() {
    let task = task();
    let mut h = vec![WorkflowFact::Task(Box::new(task.clone()))];
    let start = begin_attempt(&h, &inputs(), &book(), &start_command(0)).unwrap();
    h.push(WorkflowFact::Attempt(start.clone()));
    assert!(begin_attempt(&h, &inputs(), &book(), &start_command(1)).is_err());
    assert_eq!(
        report(&h, &inputs(), &book(), &task.id).unwrap().state,
        TaskState::ResultUnknown
    );
    let facts = finish_attempt(&h, &inputs(), &book(), &finish_command(&start)).unwrap();
    assert_eq!(facts.len(), 2);
    h.extend(facts);
    assert!(begin_attempt(&h, &inputs(), &book(), &start_command(1)).is_ok());
    let report = report(&h, &inputs(), &book(), &task.id).unwrap();
    assert_eq!(report.completed_stages.len(), 1);
    assert_eq!(report.known_cost, d("1"));
}
