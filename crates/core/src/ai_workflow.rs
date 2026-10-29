//! Durable stages, attempts, budget and candidate review. Transport belongs to Native.
#[path = "ai_workflow_types.rs"]
mod types;
use crate::{
    ai_routing::{Role, Stage},
    decimal::DecimalValue as D,
    identity::valid_id,
    research::{self, ResearchEvidence, ResearchFact, fingerprint},
    securities::IdentitySnapshot,
};
use rust_decimal::Decimal;
pub use types::*;
type Result<T> = std::result::Result<T, WorkflowError>;
fn text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 4096 && !s.contains('\0')
}
fn time(t: i64) -> bool {
    (0..=253_402_300_799_999).contains(&t)
}
fn zero() -> D {
    D::from_decimal(Decimal::ZERO)
}
fn positive(v: D) -> bool {
    v.decimal() > Decimal::ZERO
}
fn nonnegative(v: D) -> bool {
    v.decimal() >= Decimal::ZERO
}
fn owner(actual: &str, t: &FrozenTask) -> Result<()> {
    if actual == t.scope.owner {
        Ok(())
    } else {
        Err(WorkflowError::HumanRequired)
    }
}
pub fn stages(t: &FrozenTask) -> Vec<&Stage> {
    let mut s = vec![];
    if t.include_preparation {
        s.push(&t.plan.preparation_stage)
    }
    s.extend(&t.plan.stages);
    s
}
fn binding(v: &ProviderBinding) -> bool {
    text(&v.provider)
        && v.model_id
            .as_ref()
            .is_none_or(|s| text(s) && !s.chars().any(char::is_control))
        && match v.verification {
            BindingVerification::Unconfigured => v.endpoint.is_none() && v.model_id.is_none(),
            BindingVerification::UnverifiedPlaceholder => {
                v.model_id.is_some()
                    && v.endpoint.as_ref().is_some_and(|s| {
                        s.starts_with("https://")
                            && s.len() <= 2048
                            && !s.contains(['@', '?', '#'])
                            && !s.chars().any(|c| c.is_control() || c.is_whitespace())
                            && s.strip_prefix("https://").is_some_and(|r| {
                                !r.split('/').next().unwrap_or_default().is_empty()
                            })
                    })
            }
            BindingVerification::Configured => v.model_id.is_some()
                && v.endpoint.as_ref().is_some_and(|s| text(s) && s.len() <= 2048
                    && !s.contains(['@', '?', '#'])
                    && !s.chars().any(|c| c.is_control() || c.is_whitespace())),
        }
}
fn linked<'a>(
    r: &'a [ResearchFact],
    t: &FrozenTask,
    a: &research::EvidenceAnchor,
) -> Result<&'a ResearchEvidence> {
    let e = r
        .iter()
        .find_map(|f| match f {
            ResearchFact::Evidence(e) if e.id == a.evidence_id => Some(e),
            _ => None,
        })
        .ok_or(WorkflowError::Invalid)?;
    if e.scope != t.scope
        || fingerprint(e) != a.fingerprint
        || e.collected_ms > t.plan.evidence_cutoff_ms
    {
        return Err(WorkflowError::Invalid);
    }
    Ok(e)
}
pub fn source_fingerprint(
    t: &FrozenTask,
    r: &[ResearchFact],
    b: &IdentitySnapshot,
) -> Result<String> {
    research::validate_history(r, b)?;
    t.scope.validate(b)?;
    let mut selected = vec![];
    for p in &t.inputs {
        let e = linked(r, t, &p.anchor)?;
        let o = r
            .iter()
            .find(|f| matches!(f,ResearchFact::Original(o) if o.id==e.original_report_id))
            .ok_or(WorkflowError::Invalid)?;
        selected.push((p, e, o));
    }
    if let Some(p) = &t.calculation {
        if p.frozen_candidate.scope != t.scope
            || p.confirmed_ms > t.plan.evidence_cutoff_ms
            || p.confirmed_by != t.scope.owner
            || p.version == 0
            || crate::valuation::calculate(&p.frozen_candidate, r, b)? != p.calculation
        {
            return Err(WorkflowError::Invalid);
        }
        // Independent review receives all calculation inputs, not only an upstream model summary.
        if p.frozen_candidate
            .financial_evidence
            .iter()
            .any(|a| !t.inputs.iter().any(|i| &i.anchor == a))
        {
            return Err(WorkflowError::Invalid);
        }
    }
    Ok(fingerprint(&(WORKFLOW_VERSION, selected, &t.calculation)))
}
pub fn validate_task(t: &FrozenTask, r: &[ResearchFact], b: &IdentitySnapshot) -> Result<()> {
    t.plan.validate()?;
    t.scope.validate(b)?;
    if !valid_id(&t.id)
        || !text(&t.purpose)
        || !time(t.created_ms)
        || !time(t.plan.evidence_cutoff_ms)
        || t.plan.evidence_cutoff_ms > t.created_ms
        || t.created_by != t.scope.owner
        || t.privacy.policy_version != t.plan.privacy_policy_version
        || !positive(t.budget.limit)
        || t.budget.currency.len() != 3
        || !t.budget.currency.bytes().all(|c| c.is_ascii_uppercase())
        || t.inputs.is_empty()
        || t.inputs.len() > 128
        || t.source_fingerprint != source_fingerprint(t, r, b)?
    {
        return Err(WorkflowError::Invalid);
    }
    if [
        &t.plan.policy_version,
        &t.plan.prompt_version,
        &t.plan.schema_version,
        &t.plan.privacy_policy_version,
        &t.plan.budget_version,
        &t.plan.price_version,
    ]
    .iter()
    .any(|s| !text(s))
    {
        return Err(WorkflowError::Invalid);
    }
    let mut ids = std::collections::BTreeSet::new();
    for i in &t.inputs {
        if !ids.insert(&i.anchor.evidence_id)
            || (i.class == InputClass::PrivateResearch && !t.privacy.allow_private)
        {
            return Err(WorkflowError::Invalid);
        }
    }
    let route = stages(t);
    if route.len() != t.bindings.len() {
        return Err(WorkflowError::Invalid);
    }
    let mut stage_ids = std::collections::BTreeSet::new();
    for (s, binding_value) in route.iter().zip(&t.bindings) {
        let p = &binding_value.provider;
        if !valid_id(&binding_value.stage_id)
            || !stage_ids.insert(&binding_value.stage_id)
            || !binding(p)
            || !positive(binding_value.reservation)
            || s.provider.provider_display.as_ref() != Some(&p.provider)
            || s.provider.provider_model_id != p.model_id
            || s.provider.endpoint_configured != p.endpoint.is_some()
        {
            return Err(WorkflowError::Invalid);
        }
        if t.privacy.local_only {
            if binding_value.credential.is_some() || p.verification == BindingVerification::Configured {
                return Err(WorkflowError::Invalid);
            }
        } else {
            let Some(key) = &binding_value.credential else { return Err(WorkflowError::Invalid) };
            if p.verification != BindingVerification::Configured || key.owner != t.scope.owner
                || key.provider != p.provider || !valid_id(&key.id) || key.version == 0 {
                return Err(WorkflowError::Invalid);
            }
        }
    }
    Ok(())
}
fn task(h: &[WorkflowFact]) -> Result<&FrozenTask> {
    match h.first() {
        Some(WorkflowFact::Task(t)) => Ok(t),
        _ => Err(WorkflowError::Invalid),
    }
}
fn attempt<'a>(h: &'a [WorkflowFact], id: &str) -> Result<&'a Attempt> {
    h.iter()
        .find_map(|f| match f {
            WorkflowFact::Attempt(a) if a.id == id => Some(a),
            _ => None,
        })
        .ok_or(WorkflowError::Invalid)
}
fn finished<'a>(h: &'a [WorkflowFact], id: &str) -> Option<&'a AttemptFinished> {
    h.iter().find_map(|f| match f {
        WorkflowFact::Finished(v) if v.command.attempt_id == id => Some(v.as_ref()),
        _ => None,
    })
}
fn completed(h: &[WorkflowFact]) -> Vec<StageResult> {
    h.iter()
        .filter_map(|f| match f {
            WorkflowFact::Stage(s) => Some(s.as_ref().clone()),
            _ => None,
        })
        .collect()
}
fn closed(h: &[WorkflowFact]) -> bool {
    h.iter()
        .any(|f| matches!(f, WorkflowFact::Review(_) | WorkflowFact::Cancelled(_)))
}
fn cost_valid(c: &CostRecord, t: &FrozenTask) -> bool {
    c.currency == t.budget.currency
        && c.price_version == t.plan.price_version
        && text(&c.source)
        && match c.status {
            CostStatus::Reported(v) | CostStatus::Estimated(v) => nonnegative(v),
            CostStatus::Unknown => true,
        }
}
fn total(h: &[WorkflowFact]) -> Result<(D, bool, Vec<String>)> {
    let mut sum = zero();
    let mut estimated = false;
    let mut unknown = vec![];
    for a in h.iter().filter_map(|f| match f {
        WorkflowFact::Attempt(a) => Some(a),
        _ => None,
    }) {
        let resolution = h.iter().find_map(|f| match f {
            WorkflowFact::Cost(c) if c.attempt_id == a.id => Some(&c.cost),
            _ => None,
        });
        let c = resolution.or_else(|| finished(h, &a.id).map(|f| &f.command.cost));
        match c.map(|c| &c.status) {
            Some(CostStatus::Reported(v)) => {
                sum = sum
                    .checked_add_exact(*v)
                    .map_err(|_| WorkflowError::Budget)?
            }
            Some(CostStatus::Estimated(v)) => {
                estimated = true;
                sum = sum
                    .checked_add_exact(*v)
                    .map_err(|_| WorkflowError::Budget)?;
            }
            _ => unknown.push(a.id.clone()),
        }
    }
    Ok((sum, estimated, unknown))
}
fn stage_input(t: &FrozenTask, h: &[WorkflowFact], i: usize) -> String {
    fingerprint(&(WORKFLOW_VERSION, t, i, completed(h)))
}
fn build_attempt(h: &[WorkflowFact], cmd: &StartAttempt) -> Result<Attempt> {
    let t = task(h)?;
    let done = completed(h);
    let stages = stages(t);
    if closed(h)
        || cmd.task_id != t.id
        || cmd.stage_index != done.len()
        || cmd.stage_index >= stages.len()
        || !valid_id(&cmd.id)
        || !valid_id(&cmd.request_id)
        || !time(cmd.started_ms)
        || h.iter().any(|f| f.recorded_ms() > cmd.started_ms)
    {
        return Err(WorkflowError::Invalid);
    }
    let attempts: Vec<_> = h
        .iter()
        .filter_map(|f| match f {
            WorkflowFact::Attempt(a) if a.stage_index == cmd.stage_index => Some(a),
            _ => None,
        })
        .collect();
    if let Some(previous) = attempts.last() {
        let outcome = finished(h, &previous.id).ok_or(WorkflowError::Unresolved)?;
        if outcome.effective_outcome == AttemptOutcome::Succeeded
            || !h
                .iter()
                .any(|f| matches!(f,WorkflowFact::Retry(v) if v.previous_attempt_id==previous.id))
        {
            return Err(WorkflowError::Unresolved);
        }
    }
    let (spent, _, unknown) = total(h)?;
    let frozen = &t.bindings[cmd.stage_index];
    if !unknown.is_empty()
        || spent
            .checked_add_exact(frozen.reservation)
            .map_err(|_| WorkflowError::Budget)?
            .decimal()
            > t.budget.limit.decimal()
    {
        return Err(WorkflowError::Budget);
    }
    if h.iter()
        .any(|f| matches!(f,WorkflowFact::Attempt(a) if a.request_id==cmd.request_id))
    {
        return Err(WorkflowError::Conflict);
    }
    Ok(Attempt {
        id: cmd.id.clone(),
        task_id: t.id.clone(),
        stage_index: cmd.stage_index,
        stage_id: frozen.stage_id.clone(),
        ordinal: u32::try_from(attempts.len() + 1).map_err(|_| WorkflowError::Invalid)?,
        request_id: cmd.request_id.clone(),
        provider: frozen.provider.clone(),
        reservation: frozen.reservation,
        input_fingerprint: stage_input(t, h, cmd.stage_index),
        started_ms: cmd.started_ms,
    })
}
pub fn begin_attempt(
    h: &[WorkflowFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
    cmd: &StartAttempt,
) -> Result<Attempt> {
    validate_history(h, r, b)?;
    build_attempt(h, cmd)
}
fn strings(v: &[String], required: bool) -> bool {
    (!required || !v.is_empty()) && v.len() <= 128 && v.iter().all(|s| text(s))
}
fn validate_candidate(
    c: &CandidateResult,
    t: &FrozenTask,
    r: &[ResearchFact],
    index: usize,
) -> bool {
    if c.schema_version != t.plan.schema_version
        || c.citations.is_empty()
        || c.citations.len() > 128
        || c.numeric_claims.len() > 128
    {
        return false;
    }
    let mut seen = std::collections::BTreeSet::new();
    for a in &c.citations {
        if !seen.insert(&a.evidence_id) || !t.inputs.iter().any(|i| &i.anchor == a) {
            return false;
        }
    }
    for n in &c.numeric_claims {
        if !text(&n.unit) || !text(&n.source_excerpt) || !c.citations.contains(&n.citation) {
            return false;
        }
        let Ok(e) = linked(r, t, &n.citation) else {
            return false;
        };
        let Some(raw) = e
            .document
            .get(e.locator.byte_start as usize..e.locator.byte_end as usize)
        else {
            return false;
        };
        if !String::from_utf8_lossy(raw).contains(&n.source_excerpt)
            || !n
                .source_excerpt
                .split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
                .any(|s| s.parse::<D>().is_ok_and(|d| d == n.value))
        {
            return false;
        }
    }
    match (stages(t)[index].role, &c.content) {
        (
            Role::BackgroundEvidence | Role::EvidenceOnly,
            CandidateContent::EvidenceSummary { summary },
        ) => text(summary),
        (
            Role::Preliminary | Role::CoreJudgment,
            CandidateContent::Analysis {
                thesis,
                counter_arguments,
                invalidation_conditions,
            },
        ) => {
            text(thesis)
                && strings(counter_arguments, true)
                && strings(invalidation_conditions, true)
        }
        (
            Role::IndependentReview | Role::ExtremeReview,
            CandidateContent::Review {
                agreements,
                disputes,
                omitted_risks,
                number_corrections,
                confidence_explanation,
            },
        ) => {
            strings(agreements, false)
                && strings(disputes, false)
                && strings(omitted_risks, false)
                && strings(number_corrections, false)
                && text(confidence_explanation)
        }
        _ => false,
    }
}
fn build_finish(
    h: &[WorkflowFact],
    r: &[ResearchFact],
    cmd: &FinishAttempt,
) -> Result<Vec<WorkflowFact>> {
    let t = task(h)?;
    let a = attempt(h, &cmd.attempt_id)?;
    if finished(h, &a.id).is_some()
        || !valid_id(&cmd.id)
        || !valid_id(&cmd.stage_result_id)
        || cmd.id == cmd.stage_result_id
        || !time(cmd.finished_ms)
        || cmd.finished_ms < a.started_ms
        || h.iter().any(|f| f.recorded_ms() > cmd.finished_ms)
        || cmd.raw_response.len() > 1_048_576
        || (!t.privacy.local_only && !cmd.raw_response.is_empty())
        || (t.privacy.local_only && cmd.candidate.is_some())
        || (t.privacy.local_only && cmd.transport_status.is_some())
        || (cmd.outcome != AttemptOutcome::Succeeded && cmd.candidate.is_some())
        || !text(&cmd.detail)
        || !binding(&cmd.reported_provider)
        || !cost_valid(&cmd.cost, t)
    {
        return Err(WorkflowError::Invalid);
    }
    let usage = &cmd.usage;
    if (usage.kind == UsageKind::Unknown
        && (usage.input_tokens.is_some()
            || usage.output_tokens.is_some()
            || usage.cache_tokens.is_some()))
        || (usage.kind == UsageKind::Reported
            && (usage.input_tokens.is_none() || usage.output_tokens.is_none()))
        || usage
            .cache_tokens
            .zip(usage.input_tokens)
            .is_some_and(|(cache, input)| cache > input)
    {
        return Err(WorkflowError::Invalid);
    }
    let mut errors = vec![];
    let mut candidate = None;
    if cmd.outcome == AttemptOutcome::Succeeded {
        if cmd.reported_provider != a.provider {
            errors.push("provider_binding_mismatch".into())
        }
        if cmd.input_fingerprint != a.input_fingerprint {
            errors.push("frozen_input_mismatch".into())
        }
        let parsed = if t.privacy.local_only {
            serde_json::from_slice::<CandidateResult>(&cmd.raw_response).ok()
        } else { cmd.candidate.clone() };
        match parsed {
            Some(c) if validate_candidate(&c, t, r, a.stage_index) => candidate = Some(c),
            _ => errors.push("schema_role_or_citation_invalid".into()),
        }
    }
    let effective = if cmd.outcome == AttemptOutcome::Succeeded && !errors.is_empty() {
        AttemptOutcome::InvalidOutput
    } else {
        cmd.outcome
    };
    // Reject invalid external candidates before any fact can be serialized into the vault.
    // The caller records a fixed InvalidOutput receipt instead, without the rejected text.
    if !t.privacy.local_only && !errors.is_empty() {
        return Err(WorkflowError::Invalid);
    }
    let finish = AttemptFinished {
        command: cmd.clone(),
        task_id: t.id.clone(),
        effective_outcome: effective,
        validation_errors: errors,
        elapsed_ms: cmd.finished_ms - a.started_ms,
    };
    let mut out = vec![WorkflowFact::Finished(Box::new(finish))];
    if effective == AttemptOutcome::Succeeded {
        out.push(WorkflowFact::Stage(Box::new(StageResult {
            id: cmd.stage_result_id.clone(),
            task_id: t.id.clone(),
            stage_index: a.stage_index,
            attempt_id: a.id.clone(),
            completion_id: cmd.id.clone(),
            candidate: candidate.ok_or(WorkflowError::Invalid)?,
            input_fingerprint: a.input_fingerprint.clone(),
            validated_ms: cmd.finished_ms,
            candidate_only: true,
        })));
    }
    Ok(out)
}
pub fn finish_attempt(
    h: &[WorkflowFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
    cmd: &FinishAttempt,
) -> Result<Vec<WorkflowFact>> {
    validate_history(h, r, b)?;
    let out = build_finish(h, r, cmd)?;
    let mut all = h.to_vec();
    all.extend(out.clone());
    validate_history(&all, r, b)?;
    Ok(out)
}
fn missing_review(t: &FrozenTask) -> bool {
    !t.plan.risks.is_empty()
        && !stages(t)
            .iter()
            .any(|s| matches!(s.role, Role::IndependentReview | Role::ExtremeReview))
}
pub fn validate_append(
    h: &[WorkflowFact],
    f: &WorkflowFact,
    r: &[ResearchFact],
    b: &IdentitySnapshot,
) -> Result<()> {
    if !valid_id(f.id())
        || !time(f.recorded_ms())
        || h.iter().any(|v| {
            v.id() == f.id()
                || v.dedup_key() == f.dedup_key()
                || v.task_id() != f.task_id()
                || v.recorded_ms() > f.recorded_ms()
        })
    {
        return Err(WorkflowError::Invalid);
    }
    if let Some(WorkflowFact::Finished(previous)) = h.last()
        && previous.effective_outcome == AttemptOutcome::Succeeded
        && !matches!(f, WorkflowFact::Stage(_))
    {
        return Err(WorkflowError::Invalid);
    }
    if let WorkflowFact::Task(t) = f {
        if !h.is_empty() {
            return Err(WorkflowError::Invalid);
        }
        return validate_task(t, r, b);
    }
    let t = task(h)?;
    match f {
        WorkflowFact::Task(_) => return Err(WorkflowError::Invalid),
        WorkflowFact::Attempt(a) => {
            let cmd = StartAttempt {
                id: a.id.clone(),
                task_id: a.task_id.clone(),
                stage_index: a.stage_index,
                request_id: a.request_id.clone(),
                started_ms: a.started_ms,
            };
            if build_attempt(h, &cmd)? != *a {
                return Err(WorkflowError::Conflict);
            }
        }
        WorkflowFact::Finished(v) => {
            if build_finish(h, r, &v.command)?.first() != Some(f) {
                return Err(WorkflowError::Conflict);
            }
        }
        WorkflowFact::Stage(s) => {
            let Some(WorkflowFact::Finished(v)) = h.last() else {
                return Err(WorkflowError::Invalid);
            };
            let expected = build_finish(&h[..h.len() - 1], r, &v.command)?;
            if expected.get(1) != Some(f) || s.stage_index != completed(h).len() {
                return Err(WorkflowError::Conflict);
            }
        }
        WorkflowFact::Retry(v) => {
            owner(&v.approved_by, t)?;
            let a = attempt(h, &v.previous_attempt_id)?;
            let end = finished(h, &a.id).ok_or(WorkflowError::Unresolved)?;
            if closed(h)||end.effective_outcome==AttemptOutcome::Succeeded||a.stage_index!=completed(h).len()||!text(&v.reason)||!v.accepts_possible_duplicate_charge
                ||h.iter().any(|f|matches!(f,WorkflowFact::Attempt(n) if n.stage_index==a.stage_index&&n.ordinal>a.ordinal)){return Err(WorkflowError::Invalid)}
        }
        WorkflowFact::Cost(v) => {
            owner(&v.confirmed_by, t)?;
            let original = finished(h, &v.attempt_id).ok_or(WorkflowError::Invalid)?;
            if !matches!(original.command.cost.status, CostStatus::Unknown)
                || matches!(v.cost.status, CostStatus::Unknown)
                || !cost_valid(&v.cost, t)
                || !text(&v.reason)
            {
                return Err(WorkflowError::Invalid);
            }
        }
        WorkflowFact::Review(v) => {
            owner(&v.reviewed_by, t)?;
            if closed(h)
                || completed(h).len() != stages(t).len()
                || !total(h)?.2.is_empty()
                || !text(&v.reason)
                || v.expected_history_fingerprint != fingerprint(&h)
                || (v.decision == ReviewDecision::AcceptCandidate && missing_review(t))
            {
                return Err(WorkflowError::Invalid);
            }
        }
        WorkflowFact::Cancelled(v) => {
            owner(&v.cancelled_by, t)?;
            if closed(h) || !text(&v.reason) {
                return Err(WorkflowError::Invalid);
            }
        }
    }
    Ok(())
}
pub fn validate_history(
    h: &[WorkflowFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
) -> Result<()> {
    if h.is_empty() {
        return Err(WorkflowError::Invalid);
    }
    for (i, f) in h.iter().enumerate() {
        validate_append(&h[..i], f, r, b)?;
    }
    if matches!(h.last(),Some(WorkflowFact::Finished(v)) if v.effective_outcome==AttemptOutcome::Succeeded)
    {
        return Err(WorkflowError::Invalid);
    }
    Ok(())
}
pub fn report(
    h: &[WorkflowFact],
    r: &[ResearchFact],
    b: &IdentitySnapshot,
    id: &str,
) -> Result<TaskReport> {
    validate_history(h, r, b)?;
    let t = task(h)?;
    if t.id != id {
        return Err(WorkflowError::Invalid);
    }
    let done = completed(h);
    let roles = stages(t);
    let (known, estimated, unknown) = total(h)?;
    let remaining = if unknown.is_empty() {
        Some(
            t.budget
                .limit
                .checked_sub_exact(known)
                .map_err(|_| WorkflowError::Budget)?,
        )
    } else {
        None
    };
    let next = (done.len() < roles.len()).then_some(done.len());
    let last = h.iter().rev().find_map(|f| match f {
        WorkflowFact::Attempt(a) => Some(a),
        _ => None,
    });
    let mut state = TaskState::Queued;
    if let Some(a) = last {
        match finished(h, &a.id) {
            None => state = TaskState::ResultUnknown,
            Some(f) => match f.effective_outcome {
                AttemptOutcome::ResultUnknown => state = TaskState::ResultUnknown,
                AttemptOutcome::Unavailable => {
                    state = match roles[a.stage_index].role {
                        Role::BackgroundEvidence => TaskState::PendingPreparation,
                        Role::CoreJudgment
                            if done
                                .iter()
                                .any(|s| roles[s.stage_index].role == Role::Preliminary) =>
                        {
                            TaskState::PreliminaryOnly
                        }
                        Role::IndependentReview => TaskState::PendingIndependentReview,
                        Role::ExtremeReview => TaskState::PendingExtremeReview,
                        _ => TaskState::PendingCoreJudgment,
                    }
                }
                AttemptOutcome::Failed | AttemptOutcome::InvalidOutput => state = TaskState::Failed,
                AttemptOutcome::Succeeded => {}
            },
        }
    }
    let retry = last.is_some_and(|a| {
        h.iter()
            .any(|f| matches!(f,WorkflowFact::Retry(v) if v.previous_attempt_id==a.id))
    });
    if retry {
        state = TaskState::Queued;
    }
    if state == TaskState::Queued {
        if !unknown.is_empty() {
            state = TaskState::CostUnknown;
        } else if next.is_some_and(|i| {
            remaining.is_none_or(|v| v.decimal() < t.bindings[i].reservation.decimal())
        }) {
            state = TaskState::PausedBudget;
        } else if next.is_none() {
            state = if missing_review(t) {
                TaskState::PendingIndependentReview
            } else {
                TaskState::AwaitingHumanReview
            };
        }
    }
    for f in h {
        match f {
            WorkflowFact::Review(v) => {
                state = match v.decision {
                    ReviewDecision::AcceptCandidate => TaskState::ReviewedCandidate,
                    ReviewDecision::RejectCandidate => TaskState::RejectedCandidate,
                    ReviewDecision::NeedsEvidence => TaskState::NeedsEvidence,
                }
            }
            WorkflowFact::Cancelled(_) => state = TaskState::Cancelled,
            _ => {}
        }
    }
    let progress = roles
        .iter()
        .enumerate()
        .map(|(i, s)| StageProgress {
            index: i,
            stage_id: t.bindings[i].stage_id.clone(),
            role: s.role,
            provider: t.bindings[i].provider.clone(),
            attempts: h
                .iter()
                .filter_map(|f| match f {
                    WorkflowFact::Attempt(a) if a.stage_index == i => Some(a.clone()),
                    _ => None,
                })
                .collect(),
            completed: done.iter().find(|s| s.stage_index == i).cloned(),
        })
        .collect();
    Ok(TaskReport {
        version: WORKFLOW_VERSION.into(),
        task: t.clone(),
        state,
        stages: progress,
        completed_stages: done,
        known_cost: known,
        estimated_cost_included: estimated,
        unknown_cost_attempts: unknown,
        remaining_budget: remaining,
        next_stage: next,
        input_fingerprint: fingerprint(&(WORKFLOW_VERSION, h, t.source_fingerprint.as_str())),
        formal_write_allowed: false,
        real_api_called: h.iter().any(|f|matches!(f,WorkflowFact::Finished(v)
            if v.command.transport_status==Some(ProviderTransportStatus::ResponseReceived))),
    })
}
