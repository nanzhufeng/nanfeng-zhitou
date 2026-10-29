#[path = "../test-support/ai_workflow_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    ai_workflow::*,
    research::{ResearchActor, bytes_hash},
};
use nanfeng_storage::ai_workflow as store;
#[test]
fn successful_chain_and_review_replay_with_idempotent_commands() {
    let (_dir, mut db) = database();
    populate(&mut db);
    let before = store::load_history(&db, &task().id).unwrap();
    assert_eq!(before.len(), 10);
    let a = store::begin(&mut db, &start_command(0)).unwrap();
    store::finish(&mut db, &finish_command(&a)).unwrap();
    assert_eq!(store::load_history(&db, &task().id).unwrap(), before);
    let r = store::refresh_report(&mut db, &task().id).unwrap();
    assert_eq!(r.state, TaskState::AwaitingHumanReview);
    assert_eq!(r.completed_stages.len(), 3);
    assert_eq!(r.known_cost, d("3"));
    let review = review(&db);
    store::review_candidate(&mut db, &review, &human()).unwrap();
    assert!(store::load_report(&db, &task().id).is_err());
    let r = store::refresh_report(&mut db, &task().id).unwrap();
    assert_eq!(r.state, TaskState::ReviewedCandidate);
    assert!(!r.formal_write_allowed);
    assert_eq!(store::load_report(&db, &task().id).unwrap(), r);
}
#[test]
fn incomplete_attempt_cannot_restart_or_skip_to_next_role() {
    let (_dir, mut db) = database();
    store::create_task(&mut db, &task()).unwrap();
    let a = store::begin(&mut db, &start_command(0)).unwrap();
    let mut next = start_command(0);
    next.id = id(9111);
    next.request_id = id(9211);
    next.started_ms = 70;
    assert!(store::begin(&mut db, &next).is_err());
    assert!(store::begin(&mut db, &start_command(1)).is_err());
    let r = store::refresh_report(&mut db, &task().id).unwrap();
    assert_eq!(r.state, TaskState::ResultUnknown);
    assert_eq!(r.unknown_cost_attempts, vec![a.id]);
}
#[test]
fn unknown_cost_and_human_only_resolution_are_persisted() {
    let (_dir, mut db) = database();
    store::create_task(&mut db, &task()).unwrap();
    let a = store::begin(&mut db, &start_command(0)).unwrap();
    let mut cmd = finish_command(&a);
    cmd.cost.status = CostStatus::Unknown;
    store::finish(&mut db, &cmd).unwrap();
    let r = store::refresh_report(&mut db, &task().id).unwrap();
    assert_eq!(r.state, TaskState::CostUnknown);
    assert_eq!(r.completed_stages.len(), 1);
    let resolve = CostResolution {
        id: id(9500),
        task_id: task().id,
        attempt_id: a.id,
        cost: cost(),
        confirmed_by: scope().owner,
        confirmed_ms: 70,
        reason: "synthetic reconciliation".into(),
    };
    let ai = ResearchActor::Ai {
        model: "synthetic".into(),
        prompt_version: "v1".into(),
    };
    assert!(store::resolve_cost(&mut db, &resolve, &ai).is_err());
    store::resolve_cost(&mut db, &resolve, &human()).unwrap();
    assert!(store::begin(&mut db, &start_command(1)).is_ok());
}
#[test]
fn settings_and_new_evidence_do_not_mutate_frozen_task_or_cached_result() {
    let (_dir, mut db) = database();
    populate(&mut db);
    let r = store::refresh_report(&mut db, &task().id).unwrap();
    let mut changed = task();
    changed.plan.prompt_version = "v2".into();
    assert!(store::create_task(&mut db, &changed).is_err());
    let mut e = research_fixture::evidence(21);
    e.collected_ms = 130;
    nanfeng_storage::research::save_evidence(&mut db, &e).unwrap();
    assert_eq!(store::load_report(&db, &task().id).unwrap(), r);
    for sql in [
        "DELETE FROM ai_workflow_facts",
        "UPDATE ai_workflow_facts SET recorded_ms=999",
        "INSERT OR REPLACE INTO ai_workflow_facts SELECT * FROM ai_workflow_facts",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err());
    }
}
#[test]
fn self_consistent_forged_stage_or_cached_report_is_rejected() {
    for kind in 0..2 {
        let (_dir, mut db) = database();
        populate(&mut db);
        let mut r = store::refresh_report(&mut db, &task().id).unwrap();
        if kind == 0 {
            r.known_cost = d("0");
            let bytes = serde_json::to_vec(&r).unwrap();
            db.write(|tx| {
                tx.execute(
                    "UPDATE ai_workflow_report_cache SET report_json=?1,report_sha256=?2",
                    rusqlite::params![bytes, bytes_hash(&bytes)],
                )
            })
            .unwrap();
            assert!(store::load_report(&db, &task().id).is_err());
            assert!(store::refresh_report(&mut db, &task().id).is_ok());
        } else {
            let mut f = store::load_fact(&db, &id(9400)).unwrap();
            let WorkflowFact::Stage(s) = &mut f else {
                panic!()
            };
            s.candidate_only = false;
            let bytes = serde_json::to_vec(&f).unwrap();
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER ai_workflow_facts_no_update")?;
                tx.execute(
                    "UPDATE ai_workflow_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                    rusqlite::params![bytes, bytes_hash(&bytes), id(9400)],
                )
            })
            .unwrap();
            assert!(store::load_history(&db, &task().id).is_err());
            assert!(store::refresh_report(&mut db, &task().id).is_err());
        }
    }
}
