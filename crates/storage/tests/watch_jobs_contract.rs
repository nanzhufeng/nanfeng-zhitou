#[path = "../test-support/watch_jobs_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    ai_workflow::CostStatus,
    research::{ResearchActor, bytes_hash},
    watch_jobs::*,
};
use nanfeng_storage::{
    vault::{DatabaseKey, EncryptedDatabase},
    watch_jobs as store,
};
#[test]
fn frozen_runs_and_single_notification_survive_idempotent_commands_and_reopen() {
    let (dir, mut db) = database();
    populate(&mut db);
    let h = store::load_history(&db, &job().id).unwrap();
    store::create_job(&mut db, &job()).unwrap();
    store::open(&mut db, &open(1)).unwrap();
    let a = store::begin(&mut db, &start(1)).unwrap();
    store::finish(&mut db, &finish(&a)).unwrap();
    assert_eq!(store::load_history(&db, &job().id).unwrap(), h);
    let r = store::refresh_report(&mut db, &job().id).unwrap();
    assert_eq!(r.notifications.len(), 1);
    assert_eq!(r.runs.len(), 2);
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("watch.db"),
        Some(&DatabaseKey::from_bytes([24; 32])),
    )
    .unwrap();
    assert_eq!(store::load_report(&db, &job().id).unwrap(), r);
    assert_eq!(store::load_history(&db, &job().id).unwrap(), h);
}
#[test]
fn unresolved_attempt_blocks_new_run_and_retry_after_reopen() {
    let (dir, mut db) = database();
    store::create_job(&mut db, &job()).unwrap();
    store::open(&mut db, &open(0)).unwrap();
    store::begin(&mut db, &start(0)).unwrap();
    drop(db);
    let mut db = EncryptedDatabase::open(
        &dir.path().join("watch.db"),
        Some(&DatabaseKey::from_bytes([24; 32])),
    )
    .unwrap();
    let mut retry = start(0);
    retry.id = id(10901);
    retry.request_id = id(10902);
    retry.started_ms = 120;
    assert!(store::begin(&mut db, &retry).is_err());
    assert!(store::open(&mut db, &open(1)).is_err());
    let r = store::refresh_report(&mut db, &job().id).unwrap();
    assert_eq!(r.state, JobState::ResultUnknown);
    assert_eq!(r.next_due_ms, None);
}
#[test]
fn unknown_cost_and_cancellation_require_human_even_on_exact_retry() {
    let (_dir, mut db) = database();
    store::create_job(&mut db, &job()).unwrap();
    store::open(&mut db, &open(0)).unwrap();
    let a = store::begin(&mut db, &start(0)).unwrap();
    let mut c = finish(&a);
    c.cost.status = CostStatus::Unknown;
    store::finish(&mut db, &c).unwrap();
    assert_eq!(
        store::refresh_report(&mut db, &job().id).unwrap().state,
        JobState::PausedBudget
    );
    let ai = ResearchActor::Ai {
        model: "synthetic".into(),
        prompt_version: "v1".into(),
    };
    let v = WatchCostConfirmation {
        id: id(10903),
        job_id: job().id,
        attempt_id: a.id.clone(),
        cost: finish(&a).cost,
        confirmed_by: scope().owner,
        confirmed_ms: 110,
        reason: "local cost reconciled".into(),
    };
    assert!(store::resolve_cost(&mut db, &v, &ai).is_err());
    store::resolve_cost(&mut db, &v, &human()).unwrap();
    assert!(store::resolve_cost(&mut db, &v, &ai).is_err());
    let c = WatchCancellation {
        id: id(10904),
        job_id: job().id,
        cancelled_by: scope().owner,
        cancelled_ms: 120,
        reason: "stop".into(),
    };
    assert!(store::cancel(&mut db, &c, &ai).is_err());
    store::cancel(&mut db, &c, &human()).unwrap();
    assert!(store::cancel(&mut db, &c, &ai).is_err());
    assert_eq!(
        store::refresh_report(&mut db, &job().id).unwrap().state,
        JobState::Cancelled
    );
}
#[test]
fn new_source_only_affects_new_runs_and_immutable_rows_reject_all_replacements() {
    let (_dir, mut db) = database();
    store::create_job(&mut db, &job()).unwrap();
    run(&mut db, 0);
    let r = store::refresh_report(&mut db, &job().id).unwrap();
    add_change(&mut db);
    assert_eq!(store::load_report(&db, &job().id).unwrap(), r);
    let old = store::open(&mut db, &open(0)).unwrap();
    assert_eq!(old, r.runs[0].run);
    run(&mut db, 1);
    assert!(store::load_report(&db, &job().id).is_err());
    assert_eq!(
        store::refresh_report(&mut db, &job().id)
            .unwrap()
            .notifications
            .len(),
        1
    );
    let mut other = job();
    other.id = id(10905);
    assert!(store::create_job(&mut db, &other).is_err());
    for sql in [
        "UPDATE watch_job_facts SET recorded_ms=999",
        "DELETE FROM watch_job_facts",
        "INSERT OR REPLACE INTO watch_job_facts SELECT * FROM watch_job_facts",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err());
    }
}
#[test]
fn forged_cache_notification_or_snapshot_fail_independent_replay() {
    for kind in 0..3 {
        let (_dir, mut db) = database();
        populate(&mut db);
        let mut r = store::refresh_report(&mut db, &job().id).unwrap();
        if kind == 0 {
            r.notifications.clear();
            let bytes = serde_json::to_vec(&r).unwrap();
            db.write(|tx| {
                tx.execute(
                    "UPDATE watch_job_report_cache SET report_json=?1,report_sha256=?2",
                    rusqlite::params![bytes, bytes_hash(&bytes)],
                )
            })
            .unwrap();
            assert!(store::load_report(&db, &job().id).is_err());
            store::refresh_report(&mut db, &job().id).unwrap();
        } else {
            let mut f = if kind == 1 {
                store::load_fact(&db, &r.notifications[0].id).unwrap()
            } else {
                store::load_fact(&db, &open(1).id).unwrap()
            };
            match &mut f {
                WatchFact::Notification(n) => n.local_inbox_only = false,
                WatchFact::Run(v) => v.source_fingerprint = "0".repeat(64),
                _ => panic!(),
            }
            let bytes = serde_json::to_vec(&f).unwrap();
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER watch_job_facts_no_update")?;
                tx.execute(
                    "UPDATE watch_job_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                    rusqlite::params![bytes, bytes_hash(&bytes), f.id()],
                )
            })
            .unwrap();
            assert!(store::load_history(&db, &job().id).is_err());
            assert!(store::refresh_report(&mut db, &job().id).is_err());
        }
    }
}
