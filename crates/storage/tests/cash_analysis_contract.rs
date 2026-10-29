use nanfeng_core::{cash_analysis::TwrStatus, events::Command};
use nanfeng_storage::{cash_analysis::*, events::append, vault::*};
#[path = "../test-support/registry_fixture.rs"]
mod registry;
#[path = "../../core/test-support/cash_analysis_fixture.rs"]
mod sample;
fn fixture() -> (
    tempfile::TempDir,
    DatabaseKey,
    EncryptedDatabase,
    nanfeng_core::cash_analysis::CashAnalysisSpec,
) {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("analysis.db"), Some(&key)).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash",
            sql: nanfeng_storage::events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "identities",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "analysis",
            sql: SCHEMA,
        },
    ])
    .unwrap();
    let (journal, spec) = sample::fixture();
    registry::ready_account(&mut db, journal.context()).unwrap();
    for record in journal.records() {
        append(
            &mut db,
            &Command {
                context: journal.context().clone(),
                id: record.event.id.clone(),
                events: vec![record.event.clone()],
            },
            || Ok(record.recorded_ms),
        )
        .unwrap();
    }
    (dir, key, db, spec)
}
#[test]
fn frozen_analysis_replays_exact_balances_and_returns_after_reopen() {
    let (dir, key, mut db, spec) = fixture();
    assert!(save_analysis(&mut db, spec.clone()).unwrap());
    assert!(!save_analysis(&mut db, spec.clone()).unwrap());
    let expected = read_analysis(&db, &spec.balance.context, &spec.id).unwrap();
    assert_eq!(expected.result.cash.closing.to_string(), "2310");
    match &expected.result.twr {
        TwrStatus::Computed { rate } => assert_eq!(rate.to_string(), "0.21"),
        other => panic!("{other:?}"),
    };
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("analysis.db"), Some(&key)).unwrap();
    assert_eq!(
        read_analysis(&db, &spec.balance.context, &spec.id).unwrap(),
        expected
    );
}
#[test]
fn later_correction_cannot_reinterpret_a_frozen_analysis_or_reuse_its_id() {
    let (_dir, _key, mut db, spec) = fixture();
    save_analysis(&mut db, spec.clone()).unwrap();
    let old = read_analysis(&db, &spec.balance.context, &spec.id).unwrap();
    let (journal, _) = sample::fixture();
    let mut event = journal.records()[0].event.clone();
    event.id = format!("{:032x}", 13);
    event.evidence.version = "2".into();
    let mut fact = event.action.fact().unwrap().clone();
    fact.amount = "999".parse().unwrap();
    event.action = nanfeng_core::events::Action::Revise {
        target: journal.records()[0].event.id.clone(),
        fact,
        reason: "late correction".into(),
    };
    append(
        &mut db,
        &Command {
            context: spec.balance.context.clone(),
            id: event.id.clone(),
            events: vec![event],
        },
        || Ok(1),
    )
    .unwrap();
    assert_eq!(
        read_analysis(&db, &spec.balance.context, &spec.id).unwrap(),
        old
    );
    assert!(!save_analysis(&mut db, spec.clone()).unwrap());
    let mut conflict = spec.clone();
    conflict.recorded_ms += 1;
    assert!(save_analysis(&mut db, conflict).is_err());
    let mut stale = spec;
    stale.id = format!("{:032x}", 91);
    stale.balance.known_seq = 4;
    assert!(save_analysis(&mut db, stale).is_err());
}
#[test]
fn direct_sql_cannot_rewrite_seals_bind_the_wrong_event_or_future_knowledge() {
    let (_dir, _key, mut db, spec) = fixture();
    save_analysis(&mut db, spec.clone()).unwrap();
    for table in [
        "cash_analysis_requests",
        "cash_analysis_refs",
        "cash_analysis_commits",
    ] {
        assert!(
            db.write(|tx| tx.execute(
                &format!("INSERT OR REPLACE INTO {table} SELECT * FROM {table}"),
                []
            ))
            .is_err()
        );
    }
    let rejected=db.write(|tx|{
  tx.execute("INSERT INTO cash_analysis_requests SELECT owner,account,?1,known_seq,algorithm,recorded_ms,payload,payload_sha FROM cash_analysis_requests",[format!("{:032x}",91)])?;
  tx.execute("INSERT INTO cash_analysis_refs SELECT owner,account,?1,event_id,2 FROM cash_analysis_refs WHERE event_seq=1",[format!("{:032x}",91)])
 });
    assert!(format!("{:?}", rejected.unwrap_err()).contains("invalid analysis event reference"));
    assert!(db.write(|tx|tx.execute("INSERT INTO cash_analysis_requests SELECT owner,account,?1,999,algorithm,recorded_ms,payload,payload_sha FROM cash_analysis_requests",[format!("{:032x}",92)])).is_err());
    assert!(read_analysis(&db, &spec.balance.context, &format!("{:032x}", 91)).is_err());
    db.write(|tx|tx.execute_batch("DROP TRIGGER cash_analysis_commits_no_update; UPDATE cash_analysis_commits SET refs_sha=zeroblob(32);")).unwrap();
    assert!(read_analysis(&db, &spec.balance.context, &spec.id).is_err());
}
