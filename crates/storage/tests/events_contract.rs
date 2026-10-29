use nanfeng_core::events::*;
use nanfeng_storage::{events::*, vault::*};
#[path = "../test-support/registry_fixture.rs"]
mod registry_fixture;
use registry_fixture::ready_account as register_account;

fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}
fn event(n: u32, time: i64, order: u32) -> NewEvent {
    NewEvent {
        id: id(n),
        evidence: Evidence {
            source: "synthetic".into(),
            natural_key: format!("record-{n}"),
            version: "1".into(),
            raw: vec![0, 255, 16, 128],
        },
        action: Action::Record {
            fact: CashFact {
                amount: "9007199254740993.12345678".parse().unwrap(),
                currency: "USD".into(),
                effective_ms: time,
                order,
                order_domain: "confirmed-fixture-order".into(),
            },
        },
    }
}
fn command(n: u32, events: Vec<NewEvent>) -> Command {
    Command {
        context: context(),
        id: id(n),
        events,
    }
}
fn db() -> (tempfile::TempDir, DatabaseKey, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("events.db"), Some(&key)).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "isolated_cash_events",
            sql: SCHEMA,
        },
        Migration {
            version: 2,
            name: "account_registry",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
    ])
    .unwrap();
    register_account(&mut db, &context()).unwrap();
    (dir, key, db)
}

#[test]
fn exact_facts_replay_and_late_business_order_survive_reopen() {
    let (dir, key, mut db) = db();
    let c = command(50, vec![event(10, 200, 1), event(11, 100, 1)]);
    let receipt = append(&mut db, &c, || Ok(999)).unwrap();
    assert_eq!(
        append(&mut db, &c, || panic!("retry must not read clock")).unwrap(),
        receipt
    );
    let mut changed = c.clone();
    changed.events[0].evidence.raw.push(1);
    assert!(append(&mut db, &changed, || Ok(999)).is_err());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("events.db"), Some(&key)).unwrap();
    let journal = read_journal(&db, &context()).unwrap();
    assert_eq!(journal.active_at(1).unwrap()[0].event.id, id(10));
    let active = journal.active_at(i64::MAX).unwrap();
    assert_eq!(active[0].event.id, id(11));
    assert_eq!(active[1].event.evidence.raw, vec![0, 255, 16, 128]);
    let Action::Record { fact } = &active[1].event.action else {
        panic!()
    };
    assert_eq!(fact.amount.to_string(), "9007199254740993.12345678");
}

#[test]
fn ambiguity_duplicates_and_partial_batches_are_rejected_atomically() {
    let (_, _, mut db) = db();
    append(&mut db, &command(50, vec![event(10, 100, 1)]), || Ok(99)).unwrap();
    for e in [
        event(11, 100, 1),
        {
            let mut e = event(12, 100, 2);
            if let Action::Record { fact } = &mut e.action {
                fact.order_domain = "other-source-order".into();
            }
            e
        },
        {
            let mut e = event(13, 200, 1);
            e.evidence.natural_key = "record-10".into();
            e
        },
    ] {
        assert!(append(&mut db, &command(51, vec![event(14, 300, 1), e]), || Ok(99)).is_err());
        assert_eq!(read_journal(&db, &context()).unwrap().records().len(), 1);
    }
    let mut missing = event(15, 400, 1);
    missing.evidence.natural_key.clear();
    assert!(append(&mut db, &command(52, vec![missing]), || Ok(99)).is_err());
    append(&mut db, &command(53, vec![event(16, 100, 2)]), || Ok(99)).unwrap();
    assert_eq!(
        read_journal(&db, &context())
            .unwrap()
            .active_at(i64::MAX)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn revisions_and_reversals_keep_original_history_and_refuse_branches() {
    let (_, _, mut db) = db();
    append(&mut db, &command(50, vec![event(10, 100, 1)]), || Ok(200)).unwrap();
    let Action::Record { mut fact } = event(20, 100, 1).action else {
        panic!()
    };
    fact.amount = "-0.00000001".parse().unwrap();
    let mut revision = event(11, 100, 1);
    revision.action = Action::Revise {
        target: id(10),
        fact,
        reason: "synthetic correction".into(),
    };
    append(&mut db, &command(51, vec![revision.clone()]), || Ok(199)).unwrap();
    let mut branch = revision.clone();
    branch.id = id(12);
    branch.evidence.natural_key = "branch".into();
    assert!(append(&mut db, &command(52, vec![branch]), || Ok(201)).is_err());
    let mut reversal = event(13, 100, 1);
    reversal.action = Action::Reverse {
        target: id(11),
        reason: "synthetic cancel".into(),
    };
    append(&mut db, &command(53, vec![reversal.clone()]), || Ok(199)).unwrap();
    let j = read_journal(&db, &context()).unwrap();
    assert_eq!(j.active_at(1).unwrap()[0].event.id, id(10));
    assert_eq!(j.active_at(2).unwrap()[0].event.id, id(11));
    assert!(j.active_at(3).unwrap().is_empty());
    reversal.id = id(14);
    reversal.evidence.natural_key = "repeat-reverse".into();
    assert!(append(&mut db, &command(54, vec![reversal.clone()]), || Ok(199)).is_err());
    let mut other = context();
    other.account = id(3);
    register_account(&mut db, &other).unwrap();
    let mut c = command(55, vec![reversal]);
    c.context = other;
    assert!(append(&mut db, &c, || Ok(199)).is_err());
    assert!(
        db.write(|tx| tx.execute("UPDATE cash_events SET payload=X'00'", []))
            .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("DELETE FROM cash_events", []))
            .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("DELETE FROM cash_commands", []))
            .is_err()
    );
    db.write(|tx| tx.execute("DELETE FROM cash_heads", []))
        .unwrap();
    rebuild_heads(&mut db, &context()).unwrap();
    assert_eq!(
        read_journal(&db, &context()).unwrap().records(),
        j.records()
    );
}

#[test]
fn sql_constraints_independently_reject_a_revision_of_a_reversed_head() {
    let (_, _, mut db) = db();
    append(&mut db, &command(50, vec![event(10, 100, 1)]), || Ok(200)).unwrap();
    let mut reverse = event(11, 100, 1);
    reverse.action = Action::Reverse {
        target: id(10),
        reason: "cancel".into(),
    };
    append(&mut db, &command(51, vec![reverse]), || Ok(200)).unwrap();
    let result=db.write(|tx|tx.execute("INSERT INTO cash_events(seq,owner,account,id,command_id,root,root_source,root_key,revision,source,natural_key,source_version,target,amount,currency,effective_ms,business_order,order_domain,recorded_ms,payload,payload_sha,account_revision,currency_revision) SELECT 3,owner,account,?1,command_id,root,root_source,root_key,3,source,'illegal-followup',source_version,id,NULL,NULL,NULL,NULL,NULL,recorded_ms,payload,payload_sha,account_revision,currency_revision FROM cash_events WHERE seq=2",[id(12)]));
    assert!(
        result.is_err(),
        "SQLite must reject correction after terminal reversal"
    );
}

#[test]
fn sqlite_replace_cannot_overwrite_immutable_facts_or_receipts() {
    let (_, _, mut db) = db();
    append(&mut db, &command(50, vec![event(10, 100, 1)]), || Ok(200)).unwrap();
    assert!(
        db.write(|tx| tx.execute(
            "INSERT OR REPLACE INTO cash_events SELECT * FROM cash_events WHERE seq=1",
            []
        ))
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute(
            "INSERT OR REPLACE INTO cash_commands SELECT * FROM cash_commands",
            []
        ))
        .is_err()
    );
}

#[test]
fn failed_clock_rolls_back_commands_and_same_source_key_in_another_account_is_valid() {
    let (_, _, mut db) = db();
    let c = command(50, vec![event(10, 100, 1), event(11, 100, 2)]);
    let mut calls = 0;
    assert!(
        append(&mut db, &c, || {
            calls += 1;
            if calls == 2 {
                Err(JournalError::Clock)
            } else {
                Ok(100)
            }
        })
        .is_err()
    );
    assert!(read_journal(&db, &context()).unwrap().records().is_empty());
    append(&mut db, &c, || Ok(100)).unwrap();
    let mut other = context();
    other.account = id(3);
    register_account(&mut db, &other).unwrap();
    let mut different = event(12, 100, 1);
    different.evidence.natural_key = "record-10".into();
    let other_command = Command {
        context: other.clone(),
        id: id(50),
        events: vec![different],
    };
    let receipt = append(&mut db, &other_command, || Ok(100)).unwrap();
    assert_eq!(receipt.sequences, vec!["3"]);
    let heads_before: Vec<String> = db
        .read(|cn| {
            cn.prepare("SELECT id FROM cash_heads ORDER BY id")?
                .query_map([], |r| r.get(0))?
                .collect()
        })
        .unwrap();
    db.write(|tx| tx.execute("DELETE FROM cash_heads WHERE account=?1", [id(2)]))
        .unwrap();
    rebuild_heads(&mut db, &context()).unwrap();
    let heads_after: Vec<String> = db
        .read(|cn| {
            cn.prepare("SELECT id FROM cash_heads ORDER BY id")?
                .query_map([], |r| r.get(0))?
                .collect()
        })
        .unwrap();
    assert_eq!(heads_before, heads_after);
}

#[test]
fn caller_owned_transaction_rolls_back_cash_command_and_heads() {
    let (_dir, _key, mut db) = db();
    let c = command(91, vec![event(92, 400, 1)]);
    let result = db.write(|tx| {
        append_tx(tx, &c, || Ok(500)).map_err(|_| rusqlite::Error::InvalidQuery)?;
        Err::<(), _>(rusqlite::Error::InvalidQuery)
    });
    assert!(result.is_err());
    assert!(read_journal(&db, &context()).unwrap().records().is_empty());
    let r = append(&mut db, &c, || Ok(501)).unwrap();
    assert_eq!(r.sequences, vec!["1"]);
    assert_eq!(append(&mut db, &c, || panic!("idempotent")).unwrap(), r);
}

#[test]
fn reviewed_source_alias_blocks_a_second_cash_event_from_that_source() {
    let (_dir, _key, mut db) = db();
    db.write(|tx| tx.execute_batch(SOURCE_BINDING_SCHEMA))
        .unwrap();
    let c = command(91, vec![event(92, 400, 1)]);
    append(&mut db, &c, || Ok(500)).unwrap();
    let binding = CashSourceBinding {
        context: context(),
        source: "bank-synthetic".into(),
        natural_key: "settlement-1".into(),
        event_id: id(92),
        evidence: Evidence {
            source: "review".into(),
            natural_key: "review-1".into(),
            version: "1".into(),
            raw: b"explicit linkage".to_vec(),
        },
        recorded_ms: 501,
    };
    db.write(|tx| bind_source_tx(tx, &binding).map_err(|_| rusqlite::Error::InvalidQuery))
        .unwrap();
    let mut duplicate = event(94, 401, 1);
    duplicate.evidence.source = binding.source;
    duplicate.evidence.natural_key = binding.natural_key;
    assert!(
        append(&mut db, &command(93, vec![duplicate]), || Ok(502)).is_err(),
        "a reviewed cash source alias must prevent double cash recognition"
    );
    assert_eq!(read_journal(&db, &context()).unwrap().records().len(), 1);
}
