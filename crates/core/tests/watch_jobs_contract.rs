#[path = "support/watch_jobs_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::watch_jobs::*;
use nanfeng_core::{
    ai_workflow::CostStatus, market_sessions::MarketSessionStatus, research::ResearchFact,
    valuation::ValuationFact,
};

fn begun(j: WatchJob, s: WatchSources) -> (Vec<WatchFact>, WatchAttempt) {
    let mut h = vec![WatchFact::Job(Box::new(j))];
    let r = open_run(&h, &s, &book(), &open(0)).unwrap();
    h.push(WatchFact::Run(Box::new(r)));
    let a = start_attempt(&h, &book(), &start(0)).unwrap();
    h.push(WatchFact::Attempt(a.clone()));
    (h, a)
}
fn changed_sources() -> WatchSources {
    let mut s = sources();
    let mut e = research_fixture::evidence(21);
    e.collected_ms = 150;
    s.research.push(ResearchFact::Evidence(e));
    s
}
#[test]
fn persisted_due_schedule_recovers_once_after_delayed_restart_without_bypassing_guards() {
    let h = vec![WatchFact::Job(Box::new(job()))];
    let recovered: Vec<WatchFact> = serde_json::from_str(&serde_json::to_string(&h).unwrap()).unwrap();
    let first = open_due_run(&recovered, &sources(), &book(), id(10900), 180).unwrap();
    assert_eq!((first.scheduled_ms, first.triggered_ms), (100, 180));
    let mut persisted = recovered;
    persisted.push(WatchFact::Run(Box::new(first)));
    assert!(matches!(open_due_run(&persisted, &sources(), &book(), id(10901), 181), Err(WatchError::Unresolved)));
    let cancel = WatchFact::Cancel(WatchCancellation { id:id(10902), job_id:job().id, cancelled_by:scope().owner, cancelled_ms:182, reason:"stop persisted local scheduler".into() });
    persisted.push(cancel);
    assert!(open_due_run(&persisted, &sources(), &book(), id(10903), 300).is_err());
}
#[test]
fn first_snapshot_baselines_and_unchanged_runs_stay_quiet() {
    let mut h = vec![WatchFact::Job(Box::new(job()))];
    run_success(&mut h, 0, sources());
    let first = report(&h, &book(), &job().id).unwrap();
    assert_eq!(first.state, JobState::Ready);
    assert!(first.notifications.is_empty());
    run_success(&mut h, 1, sources());
    let next = report(&h, &book(), &job().id).unwrap();
    assert!(next.notifications.is_empty());
    assert_eq!(next.runs[1].outcome, Some(RunOutcome::Unchanged));
    assert_eq!(next.next_due_ms, Some(300));
}

#[test]
fn calendar_absence_holiday_and_conflict_never_infer_trading() {
    let mut partial_job = job();
    partial_job.roots.push(id(11));
    let (mut h, a) = begun(partial_job, sources());
    h.extend(finish_attempt(&h, &book(), &finish(&a)).unwrap());
    assert_eq!(
        report(&h, &book(), &job().id).unwrap().runs[0].outcome,
        Some(RunOutcome::UnknownData)
    );
    for (calendar, expected, notices) in [
        (vec![], RunOutcome::UnknownCalendar, 1),
        (
            {
                let mut c = calendar();
                c.status = MarketSessionStatus::Holiday;
                vec![c]
            },
            RunOutcome::WaitingCalendar,
            0,
        ),
        (
            {
                let c = calendar();
                let mut other = c.clone();
                other.id = id(7201);
                other.status = MarketSessionStatus::Closed;
                vec![c, other]
            },
            RunOutcome::DataConflict,
            1,
        ),
    ] {
        let mut s = sources();
        s.calendar = calendar;
        let mut h = vec![WatchFact::Job(Box::new(job()))];
        run_success(&mut h, 0, s);
        let r = report(&h, &book(), &job().id).unwrap();
        assert_eq!(r.runs[0].outcome, Some(expected));
        assert_eq!(r.notifications.len(), notices);
    }
}

#[test]
fn source_change_produces_one_local_notification_and_freezes_cutoff() {
    let mut h = vec![WatchFact::Job(Box::new(job()))];
    run_success(&mut h, 0, sources());
    run_success(&mut h, 1, changed_sources());
    let r = report(&h, &book(), &job().id).unwrap();
    assert_eq!(r.runs[1].outcome, Some(RunOutcome::Changed));
    assert_eq!(r.notifications.len(), 1);
    assert_eq!(r.notifications[0].kind, NotificationKind::SourceChanged);
    assert!(r.notifications[0].local_inbox_only);
    assert_eq!(r.notifications[0].data_cutoff_ms, 190);
    run_success(&mut h, 2, changed_sources());
    let next = report(&h, &book(), &job().id).unwrap();
    assert_eq!(next.runs[2].outcome, Some(RunOutcome::Unchanged));
    assert_eq!(next.notifications, r.notifications);
    assert_eq!(next.runs[0].run, r.runs[0].run);
}

#[test]
fn notification_handling_keeps_the_frozen_notice_and_rejects_invalid_transitions() {
    let mut history = vec![WatchFact::Job(Box::new(job()))];
    run_success(&mut history, 0, sources());
    run_success(&mut history, 1, changed_sources());
    let notice = report(&history, &book(), &job().id).unwrap().notifications[0].clone();
    let acknowledged = NotificationHandling {
        id: id(9201), job_id: notice.job_id.clone(), notification_id: notice.id.clone(),
        handled_by: job().scope.owner, handled_ms: notice.created_ms + 1,
        kind: NotificationHandlingKind::Acknowledge, snoozed_until_ms: None,
        reason: String::new(),
    };
    assert_eq!(notification_handling_state(&[], &notice.id, acknowledged.handled_ms), NotificationHandlingState::Unread);
    validate_notification_handling(&history, &[], &acknowledged).unwrap();
    assert_eq!(notification_handling_state(&[acknowledged.clone()], &notice.id, acknowledged.handled_ms), NotificationHandlingState::Acknowledged);
    assert!(validate_notification_handling(&history, &[acknowledged.clone()], &acknowledged).is_err());
    let snoozed = NotificationHandling {
        id: id(9202), handled_ms: acknowledged.handled_ms + 1,
        kind: NotificationHandlingKind::Snooze, snoozed_until_ms: Some(acknowledged.handled_ms + 100),
        ..acknowledged.clone()
    };
    validate_notification_handling(&history, &[acknowledged.clone()], &snoozed).unwrap();
    assert_eq!(notification_handling_state(&[acknowledged.clone(), snoozed.clone()], &notice.id, snoozed.handled_ms), NotificationHandlingState::Snoozed);
    assert_eq!(notification_handling_state(&[acknowledged.clone(), snoozed.clone()], &notice.id, acknowledged.handled_ms + 100), NotificationHandlingState::Unread);
    let closed = NotificationHandling {
        id: id(9203), handled_ms: snoozed.handled_ms + 1,
        kind: NotificationHandlingKind::Close, snoozed_until_ms: None,
        reason: "本人已完成来源核对".into(), ..acknowledged.clone()
    };
    validate_notification_handling(&history, &[acknowledged, snoozed], &closed).unwrap();
    assert_eq!(notification_handling_state(&[closed.clone()], &notice.id, closed.handled_ms), NotificationHandlingState::Closed);
    assert!(validate_notification_handling(&history, &[closed.clone()], &NotificationHandling { id: id(9204), ..closed }).is_err());
    assert_eq!(report(&history, &book(), &job().id).unwrap().notifications[0], notice);
}

#[test]
fn failures_are_visible_backoff_is_bounded_and_server_delay_survives_attempt_cap() {
    for (runtime, outcome) in [
        (RuntimeState::Offline, RunOutcome::Offline),
        (RuntimeState::Sleeping, RunOutcome::Sleeping),
        (RuntimeState::SourceFailed, RunOutcome::SourceFailed),
        (RuntimeState::PrivacyDenied, RunOutcome::PrivacyDenied),
    ] {
        let (mut h, a) = begun(job(), sources());
        let mut cmd = finish(&a);
        cmd.runtime = runtime;
        h.extend(finish_attempt(&h, &book(), &cmd).unwrap());
        let r = report(&h, &book(), &job().id).unwrap();
        assert_eq!(r.runs[0].outcome, Some(outcome));
        assert_eq!(r.notifications.len(), 1);
    }
    let (mut h, a) = begun(job(), sources());
    let mut cmd = finish(&a);
    cmd.runtime = RuntimeState::Offline;
    h.extend(finish_attempt(&h, &book(), &cmd).unwrap());
    let mut retry = start(0);
    retry.id = id(10500);
    retry.request_id = id(10501);
    retry.started_ms = 114;
    assert!(start_attempt(&h, &book(), &retry).is_err());
    retry.started_ms = 115;
    let a2 = start_attempt(&h, &book(), &retry).unwrap();
    h.push(WatchFact::Attempt(a2.clone()));
    let mut c2 = finish(&a2);
    c2.runtime = RuntimeState::Offline;
    h.extend(finish_attempt(&h, &book(), &c2).unwrap());
    let r = report(&h, &book(), &job().id).unwrap();
    assert_eq!(r.runs[0].completions.len(), 2);
    assert_eq!(r.notifications.len(), 1);
    assert_eq!(r.next_due_ms, Some(139));
    let mut j = job();
    j.backoff.max_attempts = 1;
    let (mut h, a) = begun(j, sources());
    let mut c = finish(&a);
    c.runtime = RuntimeState::RateLimited;
    c.retry_after_ms = Some(900);
    h.extend(finish_attempt(&h, &book(), &c).unwrap());
    assert_eq!(
        report(&h, &book(), &job().id).unwrap().next_due_ms,
        Some(900)
    );
}

#[test]
fn unresolved_attempt_survives_replay_and_requires_explicit_retry_decision() {
    let (h, a) = begun(job(), sources());
    let mut h: Vec<WatchFact> = serde_json::from_str(&serde_json::to_string(&h).unwrap()).unwrap();
    let r = report(&h, &book(), &job().id).unwrap();
    assert_eq!(r.state, JobState::ResultUnknown);
    assert_eq!(r.next_due_ms, None);
    let mut retry = start(0);
    retry.id = id(10500);
    retry.request_id = id(10501);
    retry.started_ms = 120;
    assert!(start_attempt(&h, &book(), &retry).is_err());
    assert!(open_run(&h, &sources(), &book(), &open(1)).is_err());
    let mut c = finish(&a);
    c.runtime = RuntimeState::ResultUnknown;
    h.extend(finish_attempt(&h, &book(), &c).unwrap());
    assert!(start_attempt(&h, &book(), &retry).is_err());
    let mut approval = WatchRetry {
        id: id(10600),
        job_id: job().id,
        previous_attempt_id: a.id,
        accepts_duplicate_risk: true,
        approved_by: id(999),
        approved_ms: 110,
        reason: "verified local attempt; accept duplicate risk".into(),
    };
    assert!(matches!(
        validate_append(&h, &WatchFact::Retry(approval.clone()), &book()),
        Err(WatchError::HumanRequired)
    ));
    approval.approved_by = scope().owner;
    validate_append(&h, &WatchFact::Retry(approval.clone()), &book()).unwrap();
    h.push(WatchFact::Retry(approval));
    assert_eq!(start_attempt(&h, &book(), &retry).unwrap().ordinal, 2);
}

#[test]
fn job_budget_privacy_cost_and_cancellation_guards_remain_local() {
    let mut invalid = job();
    invalid.task_key.clear();
    assert!(validate_job(&invalid, &book()).is_err());
    let mut j = job();
    j.budget.limit = d("0.5");
    let mut h = vec![WatchFact::Job(Box::new(j))];
    let r = open_run(&h, &sources(), &book(), &open(0)).unwrap();
    h.push(WatchFact::Run(Box::new(r)));
    assert!(matches!(
        start_attempt(&h, &book(), &start(0)),
        Err(WatchError::Budget)
    ));
    assert_eq!(
        report(&h, &book(), &job().id).unwrap().state,
        JobState::PausedBudget
    );
    let mut j = job();
    j.privacy.allow_evaluation = false;
    let h = vec![WatchFact::Job(Box::new(j))];
    assert_eq!(
        report(&h, &book(), &job().id).unwrap().state,
        JobState::PausedPrivacy
    );
    assert!(open_run(&h, &sources(), &book(), &open(0)).is_err());
    let (mut h, a) = begun(job(), sources());
    let mut c = finish(&a);
    c.cost.status = CostStatus::Unknown;
    h.extend(finish_attempt(&h, &book(), &c).unwrap());
    let r = report(&h, &book(), &job().id).unwrap();
    assert_eq!(r.state, JobState::PausedBudget);
    assert_eq!(r.remaining_budget, None);
    let correction = WatchFact::Cost(WatchCostConfirmation {
        id: id(10601),
        job_id: job().id,
        attempt_id: a.id.clone(),
        cost: finish(&a).cost,
        confirmed_by: scope().owner,
        confirmed_ms: 110,
        reason: "confirmed local zero cost".into(),
    });
    validate_append(&h, &correction, &book()).unwrap();
    h.push(correction);
    assert_eq!(
        report(&h, &book(), &job().id).unwrap().remaining_budget,
        Some(d("10"))
    );
    let cancel = WatchFact::Cancel(WatchCancellation {
        id: id(10602),
        job_id: job().id,
        cancelled_by: scope().owner,
        cancelled_ms: 120,
        reason: "stop local observation".into(),
    });
    validate_append(&h, &cancel, &book()).unwrap();
    h.push(cancel);
    let r = report(&h, &book(), &job().id).unwrap();
    assert_eq!(r.state, JobState::Cancelled);
    assert_eq!(r.next_due_ms, None);
    assert!(!r.network_allowed && !r.financial_write_allowed && !r.ai_dispatch_allowed);
    assert!(open_run(&h, &sources(), &book(), &open(1)).is_err());
}

#[test]
fn opportunity_and_risk_only_create_review_actions() {
    for risk in [false, true] {
        let mut j = job();
        j.opportunity_observation = Some(id(8020));
        let mut s = sources();
        s.valuations = valuation_fixture::history();
        if risk {
            let ValuationFact::Observation(o) = s.valuations.last_mut().unwrap() else {
                panic!()
            };
            o.position_limit = Some(d("0.1"));
        }
        let (mut h, a) = begun(j, s);
        h.extend(finish_attempt(&h, &book(), &finish(&a)).unwrap());
        let r = report(&h, &book(), &job().id).unwrap();
        assert_eq!(r.notifications.len(), 1);
        assert_eq!(
            r.notifications[0].kind,
            if risk {
                NotificationKind::Risk
            } else {
                NotificationKind::OpportunityReview
            }
        );
        assert!(matches!(
            r.notifications[0].action,
            ActionTarget::ReviewOpportunity(_)
        ));
        assert!(!r.financial_write_allowed && !r.ai_dispatch_allowed);
    }
}

#[test]
fn forged_snapshot_and_partial_notification_bundle_fail_replay() {
    let mut h = vec![WatchFact::Job(Box::new(job()))];
    run_success(&mut h, 0, sources());
    let mut forged = h.clone();
    let WatchFact::Run(r) = &mut forged[1] else {
        panic!()
    };
    r.content_fingerprint = Some("0".repeat(64));
    assert!(validate_history(&forged, &book()).is_err());
    run_success(&mut h, 1, changed_sources());
    let notice = h.pop().unwrap();
    assert!(matches!(notice, WatchFact::Notification(_)));
    assert!(validate_history(&h, &book()).is_err());
    h.push(notice);
    validate_history(&h, &book()).unwrap();
}

#[test]
fn local_schedule_is_explicit_zero_cost_and_legacy_wire_omits_new_fields() {
    let legacy=job();let wire=serde_json::to_value(&legacy).unwrap();
    assert!(wire.get("local_schedule").is_none());assert!(wire.get("source_decision").is_none());
    assert_eq!(serde_json::from_value::<WatchJob>(wire).unwrap(),legacy);
    let mut local=legacy;local.local_schedule=true;local.calendar.listing.clear();local.calendar.revision=0;local.calendar.timezone="Etc/UTC".into();local.calendar.utc_offset_minutes=0;
    local.privacy.version="ordinary-local-watch-v1".into();local.budget.limit="0".parse().unwrap();local.budget.reservation="0".parse().unwrap();local.budget.price_version="local-no-external-cost-v1".into();
    validate_job(&local,&book()).unwrap();
    let mut charged=local.clone();charged.budget.reservation="0.1".parse().unwrap();assert!(validate_job(&charged,&book()).is_err());
    let mut fictitious=local;fictitious.calendar.listing=id(7100);assert!(validate_job(&fictitious,&book()).is_err());
}
