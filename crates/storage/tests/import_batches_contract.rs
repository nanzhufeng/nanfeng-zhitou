#[path = "../test-support/import_batches_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{import_batches::*, research::bytes_hash};
use nanfeng_storage::{
    import_batches as store, trade_executions as trades,
    vault::{DatabaseKey, EncryptedDatabase},
};
fn executions(db: &EncryptedDatabase) -> Vec<nanfeng_core::trade_executions::TradeExecution> {
    let t = request().template;
    trades::list(db, &t.owner, &t.account).unwrap()
}
fn cash_count(db: &EncryptedDatabase) -> i64 {
    db.read(|cn| cn.query_row("SELECT count(*) FROM cash_events", [], |r| r.get(0)))
        .unwrap()
}
#[test]
fn confirmed_import_source_reads_share_the_callers_transaction_without_committing_it() {
    let (_dir,mut db)=database();prepare(&mut db);
    let preview=store::refresh_report(&mut db,&request().id).unwrap().preview;
    let expected=store::confirm_import(&mut db,&command(&preview),&human()).unwrap();
    let before=executions(&db);
    let (actual,owned)=db.read(|cn|{
        let tx=cn.unchecked_transaction()?;
        let actual=store::load_commit(&db,&request().id);
        let owned=!cn.is_autocommit();tx.rollback()?;
        Ok((actual,owned))
    }).unwrap();
    assert_eq!(actual.unwrap(),Some(expected));assert!(owned);
    assert!(db.read(|cn|Ok(cn.is_autocommit())).unwrap());assert_eq!(executions(&db),before);
    let (rejected,owned)=db.read(|cn|{
        let tx=cn.unchecked_transaction()?;
        let rejected=store::load_commit(&db,"missing-batch").is_err();
        let owned=!cn.is_autocommit();tx.rollback()?;
        Ok((rejected,owned))
    }).unwrap();
    assert!(rejected);assert!(owned);
    assert!(db.read(|cn|Ok(cn.is_autocommit())).unwrap());assert_eq!(executions(&db),before);
}
#[test]
fn archive_and_preview_do_not_write_but_human_confirmation_appends_existing_trade_facts() {
    let (dir, mut db) = database();
    prepare(&mut db);
    let p = store::refresh_report(&mut db, &request().id)
        .unwrap()
        .preview;
    assert!(executions(&db).is_empty());
    assert_eq!(cash_count(&db), 0);
    assert!(store::load_commit(&db, &request().id).unwrap().is_none());
    assert!(store::confirm_import(&mut db, &command(&p), &ImportActor::Automated).is_err());
    let receipt = store::confirm_import(&mut db, &command(&p), &human()).unwrap();
    assert_eq!(receipt.imported.len(), 1);
    assert_eq!(executions(&db), receipt.imported);
    assert_eq!(cash_count(&db), 0);
    let position = nanfeng_core::position_projection::project(&executions(&db), 110).unwrap();
    assert_eq!(position.settled_quantity.to_string(), "2.5");
    assert_eq!(position.book_cost.to_string(), "25.635");
    assert!(matches!(
        nanfeng_core::trade_cash_effects::derive(&executions(&db), 110, None),
        Err(nanfeng_core::trade_cash_effects::TradeCashError::MissingOpening)
    ));
    let effects = nanfeng_core::trade_cash_effects::derive(
        &executions(&db),
        110,
        Some("100".parse().unwrap()),
    )
    .unwrap();
    assert_eq!(effects[0].amount.to_string(), "-25.635");
    assert!(store::load_report(&db, &request().id).is_err());
    let r = store::refresh_report(&mut db, &request().id).unwrap();
    assert_eq!(
        store::confirm_import(&mut db, &command(&p), &human()).unwrap(),
        receipt
    );
    assert!(store::confirm_import(&mut db, &command(&p), &ImportActor::Automated).is_err());
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("import.db"),
        Some(&DatabaseKey::from_bytes([25; 32])),
    )
    .unwrap();
    assert_eq!(store::load_report(&db, &request().id).unwrap(), r);
    assert_eq!(executions(&db).len(), 1);
}
#[test]
fn bad_rows_are_explicitly_skipped_and_immutable_archive_is_never_rewritten() {
    let (_dir, mut db) = database();
    let raw = csv(&[line(12100), line(12101).replace("10.25", "oops")]);
    store::archive_bytes(&mut db, &request(), &raw).unwrap();
    let p = store::refresh_report(&mut db, &request().id)
        .unwrap()
        .preview;
    assert_eq!(p.rows[1].status, RowStatus::Invalid);
    let mut cmd = command(&p);
    cmd.decisions[1].choice = RowChoice::Import;
    assert!(store::confirm_import(&mut db, &cmd, &human()).is_err());
    assert!(executions(&db).is_empty());
    cmd.decisions[1].choice = RowChoice::Skip;
    assert_eq!(
        store::confirm_import(&mut db, &cmd, &human())
            .unwrap()
            .imported
            .len(),
        1
    );
    assert_eq!(store::load_batch(&db, &request().id).unwrap().raw, raw);
    for sql in [
        "UPDATE import_batch_facts SET recorded_ms=999",
        "DELETE FROM import_batch_facts",
        "INSERT OR REPLACE INTO import_batch_facts SELECT * FROM import_batch_facts",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err());
    }
}

#[test]
fn bom_crlf_batch_confirms_atomically_and_reopens_without_raw_byte_drift() {
    let (dir, mut db) = database();
    let mut raw = b"\xEF\xBB\xBF".to_vec();
    raw.extend_from_slice(
        &String::from_utf8(csv(&[line(12100)]))
            .unwrap()
            .replace('\n', "\r\n")
            .into_bytes(),
    );
    let saved = store::archive_bytes(&mut db, &request(), &raw).unwrap();
    assert_eq!(saved.raw, raw);
    assert!(executions(&db).is_empty());

    let p = store::refresh_report(&mut db, &request().id)
        .unwrap()
        .preview;
    assert_eq!(p.rows[0].status, RowStatus::New);
    let receipt = store::confirm_import(&mut db, &command(&p), &human()).unwrap();
    assert_eq!(receipt.imported.len(), 1);
    assert_eq!(executions(&db), receipt.imported);
    drop(db);

    let reopened = EncryptedDatabase::open(
        &dir.path().join("import.db"),
        Some(&DatabaseKey::from_bytes([25; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_batch(&reopened, &request().id).unwrap().raw,
        raw
    );
    assert_eq!(
        store::load_commit(&reopened, &request().id).unwrap(),
        Some(receipt)
    );
    assert_eq!(executions(&reopened).len(), 1);
}
#[test]
fn concurrent_import_invalidates_preview_then_duplicate_import_is_explicit_zero_write() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let first = store::refresh_report(&mut db, &request().id)
        .unwrap()
        .preview;
    let mut second = request();
    second.id = id(12001);
    store::archive_bytes(&mut db, &second, &csv(&[line(12100)])).unwrap();
    let before = store::refresh_report(&mut db, &second.id).unwrap().preview;
    store::confirm_import(&mut db, &command(&first), &human()).unwrap();
    let mut old = command(&before);
    old.id = id(12201);
    assert!(store::confirm_import(&mut db, &old, &human()).is_err());
    assert!(store::load_report(&db, &second.id).is_err());
    let now = store::refresh_report(&mut db, &second.id).unwrap().preview;
    assert_eq!(now.rows[0].status, RowStatus::Duplicate);
    let mut cmd = command(&now);
    cmd.id = id(12201);
    let c = store::confirm_import(&mut db, &cmd, &human()).unwrap();
    assert!(c.imported.is_empty());
    assert_eq!(executions(&db).len(), 1);
}
#[test]
fn currency_lifecycle_change_blocks_confirmation_without_losing_the_archive() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let r = store::refresh_report(&mut db, &request().id).unwrap();
    let t = request().template;
    nanfeng_storage::accounts::set_currency_enabled(&mut db, &t.owner, "USD", 2, false, 105)
        .unwrap();
    assert!(store::confirm_import(&mut db, &command(&r.preview), &human()).is_err());
    assert!(store::load_report(&db, &request().id).is_err());
    let blocked = store::refresh_report(&mut db, &request().id).unwrap();
    assert!(!blocked.preview.issues.is_empty());
    assert!(store::confirm_import(&mut db, &command(&blocked.preview), &human()).is_err());
    assert!(executions(&db).is_empty());
    assert!(
        !store::load_batch(&db, &request().id)
            .unwrap()
            .raw
            .is_empty()
    );
}
#[test]
fn schema42_disables_the_actorless_legacy_confirmation_path() {
    let (_dir, mut db) = database();
    let raw = csv(&[line(12100)]);
    let p = nanfeng_core::import_sessions::preview("legacy".into(), "synthetic.csv".into(), &raw)
        .unwrap();
    nanfeng_storage::import_sessions::save_preview(&mut db, &p).unwrap();
    assert!(
        nanfeng_storage::import_sessions::confirm_session(
            &mut db,
            &p.id,
            &p.fingerprint,
            &raw,
            &request().template
        )
        .is_err()
    );
    assert!(executions(&db).is_empty());
}
#[test]
fn forged_preview_candidate_or_commit_cannot_be_repaired_by_rehashing() {
    for kind in 0..3 {
        let (_dir, mut db) = database();
        populate(&mut db);
        let mut r = store::load_report(&db, &request().id).unwrap();
        if kind == 0 {
            r.preview.rows[0].status = RowStatus::Duplicate;
            let bytes = serde_json::to_vec(&r).unwrap();
            db.write(|tx| {
                tx.execute(
                    "UPDATE import_batch_report_cache SET report_json=?1,report_sha256=?2",
                    rusqlite::params![bytes, bytes_hash(&bytes)],
                )
            })
            .unwrap();
            assert!(store::load_report(&db, &request().id).is_err());
            store::refresh_report(&mut db, &request().id).unwrap();
        } else {
            let f = if kind == 1 {
                let mut b = store::load_batch(&db, &request().id).unwrap();
                b.rows[0].value.as_mut().unwrap().quantity = "9".parse().unwrap();
                ImportFact::Batch(Box::new(b))
            } else {
                let mut c = store::load_commit(&db, &request().id).unwrap().unwrap();
                c.imported.clear();
                ImportFact::Commit(Box::new(c))
            };
            let bytes = serde_json::to_vec(&f).unwrap();
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER import_batch_facts_no_update")?;
                tx.execute(
                    "UPDATE import_batch_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                    rusqlite::params![bytes, bytes_hash(&bytes), f.id()],
                )
            })
            .unwrap();
            assert!(store::load_batch(&db, &request().id).is_err());
            assert!(store::refresh_report(&mut db, &request().id).is_err());
            assert_eq!(executions(&db).len(), 1);
        }
    }
}

#[test]
fn whole_file_finish_failure_rolls_back_written_trades_commits_and_sources() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    db.write(|tx| tx.execute_batch(include_str!("../src/financial_files.sql")))
        .unwrap();
    db.write(|tx|tx.execute("INSERT INTO financial_source_files VALUES('file','owner','synthetic',X'00','hash',X'00','hash')",[])).unwrap();
    let mut second = request();
    second.id = id(12001);
    store::archive_bytes(&mut db, &second, &csv(&[line(12101)])).unwrap();
    let first = store::refresh_report(&mut db, &request().id)
        .unwrap()
        .preview;
    let next = store::refresh_report(&mut db, &second.id).unwrap().preview;
    let mut c2 = command(&next);
    c2.id = id(12201);
    let commands = vec![command(&first), c2];
    let failed = store::confirm_file(
        &mut db,
        &commands,
        &human(),
        |_| Ok(None),
        |tx, commits| {
            let count: i64 =
                tx.query_row("SELECT count(*) FROM trade_executions", [], |r| r.get(0))?;
            assert_eq!(count, 2); // Injection is after both groups have physically written in this transaction.
            tx.execute(
                "INSERT INTO financial_trade_sources VALUES(?1,'file',?2,2,'candidate')",
                rusqlite::params![commits[0].imported[0].id, commits[0].command.batch_id],
            )?;
            Err(store::StoreError::Invalid)
        },
    );
    assert!(failed.is_err());
    assert!(executions(&db).is_empty());
    for cmd in &commands {
        assert!(store::load_commit(&db, &cmd.batch_id).unwrap().is_none());
    }
    let count: i64 = db
        .read(|cn| {
            cn.query_row("SELECT count(*) FROM financial_trade_sources", [], |r| {
                r.get(0)
            })
        })
        .unwrap();
    assert_eq!(count, 0);
    let receipt =
        store::confirm_file(&mut db, &commands, &human(), |_| Ok(None), |_, _| Ok(())).unwrap();
    assert_eq!(receipt.len(), 2);
    assert_eq!(executions(&db).len(), 2);
}
