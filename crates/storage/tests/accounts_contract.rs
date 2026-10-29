use nanfeng_core::{accounts::AccountState, events::*};
use nanfeng_storage::{
    accounts::*,
    events::{self, JournalError},
    vault::*,
};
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
fn command(n: u32) -> Command {
    Command {
        context: context(),
        id: id(n),
        events: vec![NewEvent {
            id: id(n + 100),
            evidence: Evidence {
                source: "registry-fixture".into(),
                natural_key: format!("{n}"),
                version: "1".into(),
                raw: vec![0, 255],
            },
            action: Action::Record {
                fact: CashFact {
                    amount: "9007199254740993.12345678".parse().unwrap(),
                    currency: "USD".into(),
                    effective_ms: 100,
                    order: n,
                    order_domain: "confirmed".into(),
                },
            },
        }],
    }
}
fn catalog() -> [Migration<'static>; 2] {
    [
        Migration {
            version: 1,
            name: "cash",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account_registry",
            sql: SCHEMA,
        },
    ]
}
fn fixture() -> (tempfile::TempDir, DatabaseKey, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("registry.db"), Some(&key)).unwrap();
    db.migrate(&catalog()).unwrap();
    (dir, key, db)
}
fn enabled(db: &mut EncryptedDatabase) {
    register_currency(db, &id(1), "USD", 2, 100).unwrap();
    set_currency_enabled(db, &id(1), "USD", 1, true, 100).unwrap();
    open_account(db, &id(1), &id(2), "USD", 100).unwrap();
    set_account_state(db, &id(1), &id(2), 1, AccountState::Active, 100).unwrap();
}
#[test]
fn registry_blocks_unknown_draft_disabled_closed_but_preserves_precision_and_retry() {
    let (dir, key, mut db) = fixture();
    assert!(open_account(&mut db, &id(1), &id(2), "USD", 100).is_err());
    register_currency(&mut db, &id(1), "USD", 2, 100).unwrap();
    assert!(open_account(&mut db, &id(1), &id(2), "USD", 100).is_err());
    set_currency_enabled(&mut db, &id(1), "USD", 1, true, 100).unwrap();
    open_account(&mut db, &id(1), &id(2), "USD", 100).unwrap();
    assert!(events::append(&mut db, &command(10), || Ok(100)).is_err());
    set_account_state(&mut db, &id(1), &id(2), 1, AccountState::Active, 100).unwrap();
    let receipt = events::append(&mut db, &command(10), || Ok(100)).unwrap();
    set_currency_enabled(&mut db, &id(1), "USD", 2, false, 100).unwrap();
    assert!(events::append(&mut db, &command(11), || Ok(100)).is_err());
    assert_eq!(
        events::append(&mut db, &command(10), || panic!("committed retry")).unwrap(),
        receipt
    );
    set_account_state(&mut db, &id(1), &id(2), 2, AccountState::Closed, 99).unwrap();
    set_currency_enabled(&mut db, &id(1), "USD", 3, true, 100).unwrap();
    assert!(events::append(&mut db, &command(11), || Ok(100)).is_err());
    assert!(set_account_state(&mut db, &id(1), &id(2), 3, AccountState::Active, 100).is_err());
    drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("registry.db"), Some(&key)).unwrap();
    assert_eq!(
        read_account(&db, &id(1), &id(2)).unwrap().state,
        AccountState::Closed
    );
    let j = events::read_journal(&db, &context()).unwrap();
    assert_eq!(
        j.records()[0]
            .event
            .action
            .fact()
            .unwrap()
            .amount
            .to_string(),
        "9007199254740993.12345678"
    );
    assert_eq!(
        events::append(&mut db, &command(10), || Err(JournalError::Clock)).unwrap(),
        receipt
    );
}
#[test]
fn registry_is_owner_scoped_and_definitions_and_history_cannot_be_rewritten() {
    let (_, _, mut db) = fixture();
    enabled(&mut db);
    assert_eq!(
        set_account_state(&mut db, &id(1), &id(2), 1, AccountState::Active, 100)
            .unwrap()
            .revision,
        2
    );
    assert_eq!(
        set_currency_enabled(&mut db, &id(1), "USD", 1, true, 100)
            .unwrap()
            .revision,
        2
    );
    let history_rows:i64=db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM account_history)+(SELECT COUNT(*) FROM currency_history)",[],|r|r.get(0))).unwrap();
    assert_eq!(history_rows, 4);
    register_currency(&mut db, &id(3), "USD", 4, 100).unwrap();
    assert_eq!(read_currency(&db, &id(1), "USD").unwrap().minor_unit, 2);
    assert_eq!(read_currency(&db, &id(3), "USD").unwrap().minor_unit, 4);
    assert!(open_account(&mut db, &id(3), &id(2), "USD", 100).is_err());
    assert!(register_currency(&mut db, &id(1), "USD", 4, 100).is_err());
    assert!(
        db.write(|tx| tx.execute(
            "UPDATE currency_registry SET minor_unit=4 WHERE owner=?1",
            [id(1)]
        ))
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("DELETE FROM currency_history", []))
            .is_err()
    );
    assert!(
        db.write(|tx| tx.execute(
            "INSERT OR REPLACE INTO account_history SELECT * FROM account_history",
            []
        ))
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute(
            "UPDATE cash_accounts SET state='active',revision=revision+2",
            []
        ))
        .is_err()
    );
    assert!(set_account_state(&mut db, &id(3), &id(2), 2, AccountState::Closed, 100).is_err());
}
#[test]
fn registry_migration_refuses_legacy_contexts_without_mapping() {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("legacy.db"), Some(&key)).unwrap();
    db.migrate(&catalog()[..1]).unwrap();
    db.write(|tx| {
        tx.execute(
            "INSERT INTO cash_accounts(owner,account,currency) VALUES (?1,?2,'UNKNOWN')",
            [id(1), id(2)],
        )
    })
    .unwrap();
    assert!(db.migrate(&catalog()).is_err());
    let (version,rows):(u32,u32)=db.read(|cn|cn.query_row("SELECT (SELECT MAX(version) FROM __nf_schema_migrations),(SELECT COUNT(*) FROM cash_accounts)",[],|r|Ok((r.get(0)?,r.get(1)?)))).unwrap();
    assert_eq!((version, rows), (1, 1));
}

#[test]
fn lifecycle_audit_detects_history_damage_and_sql_rejects_disabled_contexts() {
    let (_, _, mut db) = fixture();
    enabled(&mut db);
    events::append(&mut db, &command(10), || Ok(100)).unwrap();
    let before = events::audit_cash_store(&db).unwrap();
    set_account_state(&mut db, &id(1), &id(2), 2, AccountState::Closed, 100).unwrap();
    let closed = events::audit_cash_store(&db).unwrap();
    assert_ne!(before.facts_sha256, closed.facts_sha256);
    assert!(db.write(|tx|tx.execute("INSERT INTO cash_commands(owner,account,id,command,receipt) SELECT owner,account,?1,command,receipt FROM cash_commands",[id(11)])).is_err());
    assert!(db.write(|tx|tx.execute("INSERT INTO cash_events(seq,owner,account,id,command_id,root,root_source,root_key,revision,source,natural_key,source_version,target,amount,currency,effective_ms,business_order,order_domain,recorded_ms,payload,payload_sha,account_revision,currency_revision) SELECT 2,owner,account,?1,command_id,?1,root_source,'new-root',1,source,'new-source',source_version,NULL,amount,currency,200,1,order_domain,recorded_ms,payload,payload_sha,3,currency_revision FROM cash_events WHERE seq=1",[id(111)])).is_err());
    db.write(|tx|tx.execute_batch("DROP TRIGGER currency_update; DROP TRIGGER currency_update_history; UPDATE currency_registry SET minor_unit=4;")).unwrap();
    db.verify_integrity().unwrap();
    assert!(events::audit_cash_store(&db).is_err());
}
