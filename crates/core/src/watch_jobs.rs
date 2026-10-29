//! Pure local observation and inbox facts. No host clock, network, AI dispatch or ledger writes.
#[path = "watch_jobs_types.rs"]
mod types;
use crate::{
    ai_workflow::{CostRecord, CostStatus},
    decimal::DecimalValue as D,
    identity::valid_id,
    market_sessions::{self, MarketSessionQuery, MarketSessionResolution, MarketSessionStatus},
    research::{self, ResearchFact, fingerprint},
    securities::IdentitySnapshot,
    valuation::{self, OpportunityReport, OpportunityRequest, OpportunityStatus},
};
use rust_decimal::Decimal;
pub use types::*;
type Result<T> = std::result::Result<T, WatchError>;
fn text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 4096 && !s.contains('\0')
}
fn time(t: i64) -> bool {
    (0..=253_402_300_799_999).contains(&t)
}
fn positive(v: D) -> bool {
    v.decimal() > Decimal::ZERO
}
fn zero() -> D {
    D::from_decimal(Decimal::ZERO)
}
pub fn notification_handling_state(
    actions: &[NotificationHandling],
    notification_id: &str,
    now: i64,
) -> NotificationHandlingState {
    match actions.iter().rev().find(|a| a.notification_id == notification_id) {
        None => NotificationHandlingState::Unread,
        Some(a) => match a.kind {
            NotificationHandlingKind::Acknowledge => NotificationHandlingState::Acknowledged,
            NotificationHandlingKind::Close => NotificationHandlingState::Closed,
            NotificationHandlingKind::Snooze if a.snoozed_until_ms.is_some_and(|until| now < until) => {
                NotificationHandlingState::Snoozed
            }
            NotificationHandlingKind::Snooze => NotificationHandlingState::Unread,
        },
    }
}
pub fn validate_notification_handling(
    history: &[WatchFact],
    prior: &[NotificationHandling],
    next: &NotificationHandling,
) -> Result<()> {
    let Some(WatchFact::Job(job)) = history.first() else {
        return Err(WatchError::Invalid);
    };
    let notice = history.iter().find_map(|fact| match fact {
        WatchFact::Notification(value) if value.id == next.notification_id => Some(value),
        _ => None,
    }).ok_or(WatchError::Invalid)?;
    if !valid_id(&next.id)
        || !time(next.handled_ms)
        || next.handled_ms < notice.created_ms
        || next.job_id != job.id
        || notice.job_id != job.id
        || next.handled_by != job.scope.owner
        || next.reason.len() > 4096
        || next.reason.contains('\0')
        || prior.iter().any(|action| action.id == next.id)
        || prior.iter().any(|action| action.notification_id == next.notification_id
            && action.handled_ms >= next.handled_ms)
        || notification_handling_state(prior, &next.notification_id, next.handled_ms)
            == NotificationHandlingState::Closed
    {
        return Err(WatchError::Invalid);
    }
    match next.kind {
        NotificationHandlingKind::Acknowledge => {
            if next.snoozed_until_ms.is_some()
                || notification_handling_state(prior, &next.notification_id, next.handled_ms)
                    == NotificationHandlingState::Acknowledged
            {
                return Err(WatchError::Invalid);
            }
        }
        NotificationHandlingKind::Snooze => {
            if !next.snoozed_until_ms.is_some_and(|until| time(until) && until > next.handled_ms) {
                return Err(WatchError::Invalid);
            }
        }
        NotificationHandlingKind::Close => {
            if next.snoozed_until_ms.is_some() || next.reason.trim().is_empty() {
                return Err(WatchError::Invalid);
            }
        }
    }
    Ok(())
}
pub fn validate_job(j: &WatchJob, b: &IdentitySnapshot) -> Result<()> {
    j.scope.validate(b)?;
    if !valid_id(&j.id)
        || j.source_decision.as_ref().is_some_and(|id|!j.local_schedule||!valid_id(id))
        || !text(&j.task_key)
        || j.roots.is_empty()
        || j.roots.len() > 32
        || j.roots.iter().any(|id| !valid_id(id))
        || j.opportunity_observation
            .as_ref()
            .is_some_and(|id| !valid_id(id))
        || !time(j.created_ms)
        || !time(j.first_due_ms)
        || j.first_due_ms < j.created_ms
        || j.interval_ms <= 0
        || j.cutoff_lag_ms < 0
        || j.cutoff_lag_ms > j.first_due_ms
        || j.backoff.initial_ms <= 0
        || j.backoff.maximum_ms < j.backoff.initial_ms
        || !(1..=10).contains(&j.backoff.max_attempts)
        || !j.privacy.local_only
        || !text(&j.privacy.version)
        || (!j.local_schedule && (!positive(j.budget.limit) || !positive(j.budget.reservation)))
        || (j.local_schedule && (j.budget.limit != zero() || j.budget.reservation != zero() || !j.calendar.listing.is_empty() || j.calendar.revision != 0 || j.calendar.timezone != "Etc/UTC" || j.calendar.utc_offset_minutes != 0 || j.privacy.version != "ordinary-local-watch-v1" || j.budget.price_version != "local-no-external-cost-v1"))
        || !text(&j.budget.version)
        || !text(&j.budget.price_version)
        || j.budget.currency.len() != 3
        || !j.budget.currency.bytes().all(|c| c.is_ascii_uppercase())
        || j.created_by != j.scope.owner
        || !(-840..=840).contains(&j.calendar.utc_offset_minutes)
    {
        return Err(WatchError::Invalid);
    }
    if !j.local_schedule && !b.listing_versions.iter().any(|l| {
        l.id == j.calendar.listing
            && l.revision == j.calendar.revision
            && l.catalog == j.scope.catalog
            && l.instrument == j.scope.entity
            && l.timezone == j.calendar.timezone
            && l.recorded_ms <= j.created_ms
    }) {
        return Err(WatchError::Invalid);
    }
    let unique: std::collections::BTreeSet<_> = j.roots.iter().collect();
    if unique.len() != j.roots.len() {
        return Err(WatchError::Invalid);
    }
    Ok(())
}
fn job(h: &[WatchFact]) -> Result<&WatchJob> {
    match h.first() {
        Some(WatchFact::Job(j)) => Ok(j),
        _ => Err(WatchError::Invalid),
    }
}
fn run<'a>(h: &'a [WatchFact], id: &str) -> Result<&'a WatchRun> {
    h.iter()
        .find_map(|f| match f {
            WatchFact::Run(r) if r.id == id => Some(r.as_ref()),
            _ => None,
        })
        .ok_or(WatchError::Invalid)
}
fn attempt<'a>(h: &'a [WatchFact], id: &str) -> Result<&'a WatchAttempt> {
    h.iter()
        .find_map(|f| match f {
            WatchFact::Attempt(a) if a.id == id => Some(a),
            _ => None,
        })
        .ok_or(WatchError::Invalid)
}
fn completion<'a>(h: &'a [WatchFact], id: &str) -> Option<&'a WatchCompletion> {
    h.iter().find_map(|f| match f {
        WatchFact::Completion(c) if c.command.attempt_id == id => Some(c.as_ref()),
        _ => None,
    })
}
fn last_attempt<'a>(h: &'a [WatchFact], id: &str) -> Option<&'a WatchAttempt> {
    h.iter().rev().find_map(|f| match f {
        WatchFact::Attempt(a) if a.run_id == id => Some(a),
        _ => None,
    })
}
fn cancelled(h: &[WatchFact]) -> bool {
    h.iter().any(|f| matches!(f, WatchFact::Cancel(_)))
}
fn success(o: RunOutcome) -> bool {
    matches!(
        o,
        RunOutcome::Initialized | RunOutcome::Unchanged | RunOutcome::Changed
    )
}
fn retryable(o: RunOutcome) -> bool {
    matches!(
        o,
        RunOutcome::Offline
            | RunOutcome::Sleeping
            | RunOutcome::RateLimited
            | RunOutcome::SourceFailed
            | RunOutcome::ResultUnknown
    )
}
fn cost_valid(c: &CostRecord, j: &WatchJob) -> bool {
    c.currency == j.budget.currency
        && c.price_version == j.budget.price_version
        && text(&c.source)
        && match c.status {
            CostStatus::Reported(v) | CostStatus::Estimated(v) => v.decimal() >= Decimal::ZERO,
            CostStatus::Unknown => true,
        }
}
fn total(h: &[WatchFact]) -> Result<(D, bool, Vec<String>)> {
    let mut sum = zero();
    let mut estimate = false;
    let mut unknown = vec![];
    for a in h.iter().filter_map(|f| match f {
        WatchFact::Attempt(a) => Some(a),
        _ => None,
    }) {
        let cost = h
            .iter()
            .find_map(|f| match f {
                WatchFact::Cost(v) if v.attempt_id == a.id => Some(&v.cost),
                _ => None,
            })
            .or_else(|| completion(h, &a.id).map(|c| &c.command.cost));
        match cost.map(|c| &c.status) {
            Some(CostStatus::Reported(v)) => {
                sum = sum.checked_add_exact(*v).map_err(|_| WatchError::Budget)?
            }
            Some(CostStatus::Estimated(v)) => {
                estimate = true;
                sum = sum.checked_add_exact(*v).map_err(|_| WatchError::Budget)?;
            }
            _ => unknown.push(a.id.clone()),
        }
    }
    Ok((sum, estimate, unknown))
}
fn budget_ready(h: &[WatchFact], j: &WatchJob) -> Result<()> {
    let (spent, _, unknown) = total(h)?;
    if !unknown.is_empty()
        || spent
            .checked_add_exact(j.budget.reservation)
            .map_err(|_| WatchError::Budget)?
            .decimal()
            > j.budget.limit.decimal()
    {
        return Err(WatchError::Budget);
    }
    Ok(())
}
fn opportunity(
    j: &WatchJob,
    s: &WatchSources,
    b: &IdentitySnapshot,
    cutoff: i64,
) -> Option<OpportunityReport> {
    j.opportunity_observation.as_ref().and_then(|id| {
        valuation::report(
            &s.valuations,
            &s.research,
            b,
            &OpportunityRequest {
                scope: j.scope.clone(),
                observation_id: id.clone(),
                as_of_ms: cutoff,
            },
        )
        .ok()
    })
}
pub fn validate_sources(
    j: &WatchJob,
    s: &WatchSources,
    b: &IdentitySnapshot,
    cutoff: i64,
) -> Result<()> {
    if (j.local_schedule && !s.calendar.is_empty()) || s.research.len() > 512
        || s.valuations.len() > 512
        || s.calendar.len() > 2048
        || s.research
            .iter()
            .any(|f| f.scope() != &j.scope || f.recorded_ms() > cutoff)
        || s.valuations
            .iter()
            .any(|f| f.scope() != &j.scope || f.recorded_ms() > cutoff)
    {
        return Err(WatchError::Invalid);
    }
    research::validate_history(&s.research, b)?;
    valuation::validate_history(&s.valuations, &s.research, b)?;
    for o in &s.calendar {
        o.validate()?;
        if o.catalog != j.scope.catalog
            || o.listing != j.calendar.listing
            || o.listing_revision != j.calendar.revision
            || o.timezone != j.calendar.timezone
            || o.utc_offset_minutes != j.calendar.utc_offset_minutes
            || o.recorded_ms > cutoff
        {
            return Err(WatchError::Invalid);
        }
    }
    Ok(())
}
fn content(j: &WatchJob, s: &WatchSources, b: &IdentitySnapshot, cutoff: i64) -> Option<String> {
    let selected: Vec<_> = s
        .research
        .iter()
        .filter_map(|f| match f {
            ResearchFact::Evidence(e) if j.roots.contains(&e.original_report_id) => Some(e),
            _ => None,
        })
        .collect();
    if selected.is_empty() {
        return None;
    }
    let roots: Vec<_> = s
        .research
        .iter()
        .filter(|f| matches!(f,ResearchFact::Original(o) if j.roots.contains(&o.id)))
        .collect();
    if roots.len() != j.roots.len()
        || j.roots
            .iter()
            .any(|root| !selected.iter().any(|e| &e.original_report_id == root))
    {
        return None;
    }
    let op = opportunity(j, s, b, cutoff);
    if j.opportunity_observation.is_some() && op.is_none() {
        return None;
    }
    let semantic = op
        .as_ref()
        .map(|v| (&v.valuation, &v.thesis, &v.calculation, &v.gates, v.status));
    Some(fingerprint(&(WATCH_VERSION, selected, roots, semantic)))
}
fn terminal(h: &[WatchFact], r: &WatchRun, j: &WatchJob) -> bool {
    last_attempt(h, &r.id)
        .and_then(|a| completion(h, &a.id).map(|c| (a, c)))
        .is_some_and(|(a, c)| {
            c.outcome != RunOutcome::ResultUnknown
                && (!retryable(c.outcome) || a.ordinal >= j.backoff.max_attempts)
        })
}
fn build_run(
    h: &[WatchFact],
    s: &WatchSources,
    b: &IdentitySnapshot,
    cmd: &OpenRun,
) -> Result<WatchRun> {
    let j = job(h)?;
    if cancelled(h)
        || cmd.job_id != j.id
        || !valid_id(&cmd.id)
        || !time(cmd.triggered_ms)
        || cmd.triggered_ms < cmd.scheduled_ms
        || h.iter().any(|f| f.recorded_ms() > cmd.triggered_ms)
    {
        return Err(WatchError::Invalid);
    }
    let last = h.iter().rev().find_map(|f| match f {
        WatchFact::Run(r) => Some(r.as_ref()),
        _ => None,
    });
    let due = if let Some(r) = last {
        if !terminal(h, r, j) {
            return Err(WatchError::Unresolved);
        }
        let a = last_attempt(h, &r.id).ok_or(WatchError::Invalid)?;
        completion(h, &a.id)
            .and_then(|c| c.next_due_ms)
            .ok_or(WatchError::Unresolved)?
    } else {
        j.first_due_ms
    };
    if cmd.scheduled_ms != due {
        return Err(WatchError::NotDue);
    }
    let cutoff = cmd
        .triggered_ms
        .checked_sub(j.cutoff_lag_ms)
        .ok_or(WatchError::Invalid)?;
    validate_sources(j, s, b, cutoff)?;
    if !j.privacy.allow_evaluation && (s != &WatchSources::default()) {
        return Err(WatchError::Privacy);
    }
    Ok(WatchRun {
        id: cmd.id.clone(),
        job_id: j.id.clone(),
        scheduled_ms: cmd.scheduled_ms,
        triggered_ms: cmd.triggered_ms,
        data_cutoff_ms: cutoff,
        job_fingerprint: fingerprint(j),
        sources: s.clone(),
        source_fingerprint: fingerprint(&(WATCH_VERSION, s)),
        content_fingerprint: content(j, s, b, cutoff),
    })
}
pub fn open_run(
    h: &[WatchFact],
    s: &WatchSources,
    b: &IdentitySnapshot,
    cmd: &OpenRun,
) -> Result<WatchRun> {
    validate_history(h, b)?;
    build_run(h, s, b, cmd)
}
/// Pure, caller-clocked local scheduling seam. It only materializes the next
/// persisted due run; transport, leases and background execution remain out of scope.
pub fn open_due_run(
    h: &[WatchFact],
    s: &WatchSources,
    b: &IdentitySnapshot,
    id: String,
    now_ms: i64,
) -> Result<WatchRun> {
    let j = job(h)?;
    let due = report(h, b, &j.id)?.next_due_ms.ok_or(WatchError::Unresolved)?;
    if now_ms < due {
        return Err(WatchError::NotDue);
    }
    open_run(
        h,
        s,
        b,
        &OpenRun {
            id,
            job_id: j.id.clone(),
            scheduled_ms: due,
            triggered_ms: now_ms,
        },
    )
}
fn build_start(h: &[WatchFact], cmd: &StartWatchAttempt) -> Result<WatchAttempt> {
    let j = job(h)?;
    let r = run(h, &cmd.run_id)?;
    if cancelled(h)
        || !valid_id(&cmd.id)
        || !valid_id(&cmd.request_id)
        || !time(cmd.started_ms)
        || cmd.started_ms < r.triggered_ms
        || h.iter().any(|f| f.recorded_ms() > cmd.started_ms)
        || h.iter().rev().find_map(|f| match f {
            WatchFact::Run(v) => Some(v.id.as_str()),
            _ => None,
        }) != Some(r.id.as_str())
    {
        return Err(WatchError::Invalid);
    }
    if !j.privacy.allow_evaluation {
        return Err(WatchError::Privacy);
    }
    let ordinal = if let Some(a) = last_attempt(h, &r.id) {
        let c = completion(h, &a.id).ok_or(WatchError::Unresolved)?;
        if !retryable(c.outcome) || a.ordinal >= j.backoff.max_attempts {
            return Err(WatchError::Invalid);
        }
        if c.outcome == RunOutcome::ResultUnknown
            && !h
                .iter()
                .any(|f| matches!(f,WatchFact::Retry(v) if v.previous_attempt_id==a.id))
        {
            return Err(WatchError::Unresolved);
        }
        if cmd.started_ms < c.next_due_ms.ok_or(WatchError::NotDue)? {
            return Err(WatchError::NotDue);
        }
        a.ordinal + 1
    } else {
        1
    };
    budget_ready(h, j)?;
    if h.iter()
        .any(|f| matches!(f,WatchFact::Attempt(a) if a.request_id==cmd.request_id))
    {
        return Err(WatchError::Conflict);
    }
    Ok(WatchAttempt {
        id: cmd.id.clone(),
        job_id: j.id.clone(),
        run_id: r.id.clone(),
        ordinal,
        request_id: cmd.request_id.clone(),
        input_fingerprint: fingerprint(&(WATCH_VERSION, r)),
        reservation: j.budget.reservation,
        started_ms: cmd.started_ms,
    })
}
pub fn start_attempt(
    h: &[WatchFact],
    b: &IdentitySnapshot,
    cmd: &StartWatchAttempt,
) -> Result<WatchAttempt> {
    validate_history(h, b)?;
    build_start(h, cmd)
}
fn calendar_outcome(j: &WatchJob, r: &WatchRun) -> Result<Option<RunOutcome>> {
    if j.local_schedule { return Ok(None); }
    Ok(
        match market_sessions::resolve(
            &r.sources.calendar,
            MarketSessionQuery {
                catalog: &j.scope.catalog,
                listing: &j.calendar.listing,
                listing_revision: j.calendar.revision,
                timezone: &j.calendar.timezone,
                utc_offset_minutes: j.calendar.utc_offset_minutes,
                instant_ms: r.triggered_ms,
                as_of: r.data_cutoff_ms,
            },
        )? {
            MarketSessionResolution::Unknown { .. } => Some(RunOutcome::UnknownCalendar),
            MarketSessionResolution::Conflict { .. } => Some(RunOutcome::DataConflict),
            MarketSessionResolution::Observed {
                status: MarketSessionStatus::Trading,
                ..
            } => None,
            MarketSessionResolution::Observed {
                status: MarketSessionStatus::Unknown,
                ..
            } => Some(RunOutcome::UnknownCalendar),
            _ => Some(RunOutcome::WaitingCalendar),
        },
    )
}
fn outcome(
    h: &[WatchFact],
    j: &WatchJob,
    r: &WatchRun,
    b: &IdentitySnapshot,
    runtime: RuntimeState,
) -> Result<RunOutcome> {
    if cancelled(h) {
        return Ok(RunOutcome::Cancelled);
    }
    let failure = match runtime {
        RuntimeState::Ready => None,
        RuntimeState::Offline => Some(RunOutcome::Offline),
        RuntimeState::Sleeping => Some(RunOutcome::Sleeping),
        RuntimeState::RateLimited => Some(RunOutcome::RateLimited),
        RuntimeState::SourceFailed => Some(RunOutcome::SourceFailed),
        RuntimeState::ResultUnknown => Some(RunOutcome::ResultUnknown),
        RuntimeState::PrivacyDenied => Some(RunOutcome::PrivacyDenied),
    };
    if let Some(o) = failure {
        return Ok(o);
    }
    if let Some(o) = calendar_outcome(j, r)? {
        return Ok(o);
    }
    if r.content_fingerprint.is_none()
        || opportunity(j, &r.sources, b, r.data_cutoff_ms)
            .is_some_and(|p| p.status == OpportunityStatus::Unknown)
    {
        return Ok(RunOutcome::UnknownData);
    }
    let previous = h.iter().rev().find_map(|f| match f {
        WatchFact::Completion(c) if success(c.outcome) => Some(c),
        _ => None,
    });
    Ok(if let Some(c) = previous {
        if run(h, &c.run_id)?.content_fingerprint == r.content_fingerprint {
            RunOutcome::Unchanged
        } else {
            RunOutcome::Changed
        }
    } else {
        RunOutcome::Initialized
    })
}
fn notifications(
    h: &[WatchFact],
    j: &WatchJob,
    r: &WatchRun,
    b: &IdentitySnapshot,
    cmd: &FinishWatchAttempt,
    o: RunOutcome,
) -> Vec<WatchNotification> {
    let mut kinds = vec![];
    if o == RunOutcome::Changed {
        kinds.push(NotificationKind::SourceChanged)
    }
    if success(o)
        && o != RunOutcome::Unchanged
        && let Some(p) = opportunity(j, &r.sources, b, r.data_cutoff_ms)
    {
        match p.status {
            OpportunityStatus::Risk => kinds.push(NotificationKind::Risk),
            OpportunityStatus::Review | OpportunityStatus::ReadyForReview => {
                kinds.push(NotificationKind::OpportunityReview)
            }
            _ => {}
        }
    }
    if o == RunOutcome::DataConflict {
        kinds.push(NotificationKind::DataConflict)
    } else if !success(o) && !matches!(o, RunOutcome::WaitingCalendar | RunOutcome::Cancelled) {
        kinds.push(NotificationKind::TaskFailure)
    }
    let episode = h
        .iter()
        .rev()
        .find_map(|f| match f {
            WatchFact::Completion(c) if success(c.outcome) => Some(c.run_id.as_str()),
            _ => None,
        })
        .unwrap_or("initial");
    let mut result = vec![];
    for kind in kinds {
        let dedup = if matches!(
            kind,
            NotificationKind::TaskFailure | NotificationKind::DataConflict
        ) {
            fingerprint(&(j.task_key.as_str(), kind, o, episode))
        } else {
            fingerprint(&(j.task_key.as_str(), kind, &r.content_fingerprint))
        };
        if h.iter()
            .any(|f| matches!(f,WatchFact::Notification(n) if n.dedup_key==dedup))
        {
            continue;
        }
        let title = match kind {
            NotificationKind::SourceChanged => "来源快照出现变化",
            NotificationKind::OpportunityReview => "机会条件待人工复核",
            NotificationKind::Risk => "观察到风险或限制",
            NotificationKind::DataConflict => "来源数据存在冲突",
            NotificationKind::TaskFailure => "观察任务未正常完成",
        };
        let action = match kind {
            NotificationKind::SourceChanged => ActionTarget::OpenResearch(j.scope.entity.clone()),
            NotificationKind::OpportunityReview | NotificationKind::Risk => j
                .opportunity_observation
                .clone()
                .map(ActionTarget::ReviewOpportunity)
                .unwrap_or(ActionTarget::InspectJob(j.id.clone())),
            _ => ActionTarget::InspectJob(j.id.clone()),
        };
        result.push(WatchNotification {
            id: fingerprint(&(WATCH_VERSION, &j.id, &dedup))[..32].into(),
            job_id: j.id.clone(),
            run_id: r.id.clone(),
            completion_id: cmd.id.clone(),
            dedup_key: dedup,
            kind,
            created_ms: cmd.finished_ms,
            data_cutoff_ms: r.data_cutoff_ms,
            source_fingerprint: r.source_fingerprint.clone(),
            title: title.into(),
            action,
            local_inbox_only: true,
        });
    }
    result
}
fn build_finish(
    h: &[WatchFact],
    b: &IdentitySnapshot,
    cmd: &FinishWatchAttempt,
) -> Result<Vec<WatchFact>> {
    let j = job(h)?;
    let a = attempt(h, &cmd.attempt_id)?;
    let r = run(h, &a.run_id)?;
    if completion(h, &a.id).is_some()
        || !valid_id(&cmd.id)
        || !time(cmd.finished_ms)
        || cmd.finished_ms < a.started_ms
        || h.iter().any(|f| f.recorded_ms() > cmd.finished_ms)
        || !cost_valid(&cmd.cost, j)
        || !text(&cmd.detail)
        || cmd.retry_after_ms.is_some_and(|t| !time(t))
    {
        return Err(WatchError::Invalid);
    }
    let o = outcome(h, j, r, b, cmd.runtime)?;
    let next = if o == RunOutcome::Cancelled {
        None
    } else if retryable(o) && a.ordinal < j.backoff.max_attempts {
        let delay = j
            .backoff
            .initial_ms
            .checked_mul(1i64 << (a.ordinal - 1))
            .ok_or(WatchError::Invalid)?
            .min(j.backoff.maximum_ms);
        Some(
            cmd.finished_ms
                .checked_add(delay)
                .ok_or(WatchError::Invalid)?
                .max(cmd.retry_after_ms.unwrap_or(0)),
        )
    } else {
        Some(
            r.scheduled_ms
                .checked_add(j.interval_ms)
                .ok_or(WatchError::Invalid)?
                .max(cmd.finished_ms)
                .max(cmd.retry_after_ms.unwrap_or(0)),
        )
    };
    if next.is_some_and(|t| !time(t)) {
        return Err(WatchError::Invalid);
    }
    let notices = notifications(h, j, r, b, cmd, o);
    let mut out = vec![WatchFact::Completion(Box::new(WatchCompletion {
        command: cmd.clone(),
        job_id: j.id.clone(),
        run_id: r.id.clone(),
        outcome: o,
        next_due_ms: next,
        notification_ids: notices.iter().map(|n| n.id.clone()).collect(),
    }))];
    out.extend(
        notices
            .into_iter()
            .map(|n| WatchFact::Notification(Box::new(n))),
    );
    Ok(out)
}
pub fn finish_attempt(
    h: &[WatchFact],
    b: &IdentitySnapshot,
    cmd: &FinishWatchAttempt,
) -> Result<Vec<WatchFact>> {
    validate_history(h, b)?;
    let out = build_finish(h, b, cmd)?;
    let mut all = h.to_vec();
    all.extend(out.clone());
    validate_history(&all, b)?;
    Ok(out)
}
fn pending(h: &[WatchFact]) -> Option<&str> {
    let (i, c) = h.iter().enumerate().rev().find_map(|(i, f)| match f {
        WatchFact::Completion(c) => Some((i, c)),
        _ => None,
    })?;
    c.notification_ids.get(h.len() - i - 1).map(String::as_str)
}
pub fn validate_append(h: &[WatchFact], f: &WatchFact, b: &IdentitySnapshot) -> Result<()> {
    if !valid_id(f.id())
        || !time(f.recorded_ms())
        || h.iter().any(|v| {
            v.id() == f.id()
                || v.job_id() != f.job_id()
                || (v.kind() == f.kind() && v.dedup_key() == f.dedup_key())
                || v.recorded_ms() > f.recorded_ms()
        })
        || pending(h).is_some_and(|id| id != f.id())
    {
        return Err(WatchError::Invalid);
    }
    if let WatchFact::Job(j) = f {
        if !h.is_empty() {
            return Err(WatchError::Invalid);
        }
        return validate_job(j, b);
    }
    let j = job(h)?;
    match f {
        WatchFact::Job(_) => return Err(WatchError::Invalid),
        WatchFact::Run(r) => {
            let cmd = OpenRun {
                id: r.id.clone(),
                job_id: r.job_id.clone(),
                scheduled_ms: r.scheduled_ms,
                triggered_ms: r.triggered_ms,
            };
            if build_run(h, &r.sources, b, &cmd)? != **r {
                return Err(WatchError::Conflict);
            }
        }
        WatchFact::Attempt(a) => {
            let cmd = StartWatchAttempt {
                id: a.id.clone(),
                run_id: a.run_id.clone(),
                request_id: a.request_id.clone(),
                started_ms: a.started_ms,
            };
            if build_start(h, &cmd)? != *a {
                return Err(WatchError::Conflict);
            }
        }
        WatchFact::Completion(c) => {
            if build_finish(h, b, &c.command)?.first() != Some(f) {
                return Err(WatchError::Conflict);
            }
        }
        WatchFact::Notification(n) => {
            let (i, c) = h
                .iter()
                .enumerate()
                .find_map(|(i, f)| match f {
                    WatchFact::Completion(c) if c.command.id == n.completion_id => Some((i, c)),
                    _ => None,
                })
                .ok_or(WatchError::Invalid)?;
            let expected = build_finish(&h[..i], b, &c.command)?;
            if expected.get(h.len() - i) != Some(f) {
                return Err(WatchError::Conflict);
            }
        }
        WatchFact::Retry(v) => {
            if v.approved_by != j.scope.owner {
                return Err(WatchError::HumanRequired);
            }
            let a = attempt(h, &v.previous_attempt_id)?;
            let c = completion(h, &a.id).ok_or(WatchError::Unresolved)?;
            if cancelled(h)
                || c.outcome != RunOutcome::ResultUnknown
                || !v.accepts_duplicate_risk
                || !text(&v.reason)
                || a.ordinal >= j.backoff.max_attempts
                || last_attempt(h, &a.run_id) != Some(a)
            {
                return Err(WatchError::Invalid);
            }
        }
        WatchFact::Cost(v) => {
            if v.confirmed_by != j.scope.owner {
                return Err(WatchError::HumanRequired);
            }
            let c = completion(h, &v.attempt_id).ok_or(WatchError::Invalid)?;
            if !matches!(c.command.cost.status, CostStatus::Unknown)
                || matches!(v.cost.status, CostStatus::Unknown)
                || !cost_valid(&v.cost, j)
                || !text(&v.reason)
            {
                return Err(WatchError::Invalid);
            }
        }
        WatchFact::Cancel(v) => {
            if v.cancelled_by != j.scope.owner {
                return Err(WatchError::HumanRequired);
            }
            if !j.cancellable || cancelled(h) || !text(&v.reason) {
                return Err(WatchError::Invalid);
            }
        }
    }
    Ok(())
}
pub fn validate_history(h: &[WatchFact], b: &IdentitySnapshot) -> Result<()> {
    if h.is_empty() {
        return Err(WatchError::Invalid);
    }
    for (i, f) in h.iter().enumerate() {
        validate_append(&h[..i], f, b)?;
    }
    if pending(h).is_some() {
        return Err(WatchError::Invalid);
    }
    Ok(())
}
pub fn report(h: &[WatchFact], b: &IdentitySnapshot, id: &str) -> Result<WatchReport> {
    validate_history(h, b)?;
    let j = job(h)?;
    if j.id != id {
        return Err(WatchError::Invalid);
    }
    let (known, estimated, unknown) = total(h)?;
    let remaining = if unknown.is_empty() {
        Some(
            j.budget
                .limit
                .checked_sub_exact(known)
                .map_err(|_| WatchError::Budget)?,
        )
    } else {
        None
    };
    let runs: Vec<_> = h
        .iter()
        .filter_map(|f| match f {
            WatchFact::Run(r) => Some(r),
            _ => None,
        })
        .map(|r| {
            let attempts: Vec<_> = h
                .iter()
                .filter_map(|f| match f {
                    WatchFact::Attempt(a) if a.run_id == r.id => Some(a.clone()),
                    _ => None,
                })
                .collect();
            let completions: Vec<_> = h
                .iter()
                .filter_map(|f| match f {
                    WatchFact::Completion(c) if c.run_id == r.id => Some(c.as_ref().clone()),
                    _ => None,
                })
                .collect();
            RunProgress {
                run: r.as_ref().clone(),
                attempts,
                outcome: completions.last().map(|c| c.outcome),
                completions,
            }
        })
        .collect();
    let mut state = JobState::Ready;
    let mut next = Some(j.first_due_ms);
    if let Some(r) = runs.last() {
        next = Some(r.run.triggered_ms);
        if let Some(a) = r.attempts.last() {
            if let Some(c) = completion(h, &a.id) {
                next = c.next_due_ms;
                state = match c.outcome {
                    RunOutcome::Initialized | RunOutcome::Unchanged | RunOutcome::Changed => {
                        JobState::Ready
                    }
                    RunOutcome::WaitingCalendar => JobState::Waiting,
                    RunOutcome::UnknownCalendar
                    | RunOutcome::UnknownData
                    | RunOutcome::DataConflict => JobState::Unknown,
                    RunOutcome::ResultUnknown => JobState::ResultUnknown,
                    RunOutcome::PrivacyDenied => JobState::PausedPrivacy,
                    RunOutcome::Cancelled => JobState::Cancelled,
                    _ => {
                        if a.ordinal < j.backoff.max_attempts {
                            JobState::Backoff
                        } else {
                            JobState::Failed
                        }
                    }
                };
            } else {
                state = JobState::ResultUnknown;
                next = None;
            }
        }
    }
    if state != JobState::ResultUnknown && budget_ready(h, j).is_err() {
        state = JobState::PausedBudget;
    }
    if !j.privacy.allow_evaluation {
        state = JobState::PausedPrivacy;
    }
    if cancelled(h) {
        state = JobState::Cancelled;
        next = None;
    }
    let notices = h
        .iter()
        .filter_map(|f| match f {
            WatchFact::Notification(n) => Some(n.as_ref().clone()),
            _ => None,
        })
        .collect();
    Ok(WatchReport {
        version: WATCH_VERSION.into(),
        job: j.clone(),
        state,
        next_due_ms: next,
        runs,
        notifications: notices,
        known_cost: known,
        estimated_cost_included: estimated,
        unknown_cost_attempts: unknown,
        remaining_budget: remaining,
        input_fingerprint: fingerprint(&(WATCH_VERSION, h)),
        network_allowed: false,
        financial_write_allowed: false,
        ai_dispatch_allowed: false,
    })
}
