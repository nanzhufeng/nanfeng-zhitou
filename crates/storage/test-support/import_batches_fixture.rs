#![allow(dead_code, unused_imports)]
#[path = "../../core/tests/support/import_batches_fixture.rs"]
mod core_fixture;
pub use core_fixture::{command, context, csv, human, id, line, request};
#[path = "registry_fixture.rs"]
mod registry;
use nanfeng_core::{
    events::AccountContext,
    securities::{IdentityEvidence, Instrument, InstrumentKind, LocalCatalog},
};
use nanfeng_storage::{
    accounts, events, import_batches as store, import_sessions, securities, trade_executions,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn populate_identity(db: &mut EncryptedDatabase) {
    let r = request();
    let t = r.template;
    registry::ready_account(
        db,
        &AccountContext {
            owner: t.owner,
            account: t.account,
            currency: t.currency,
        },
    )
    .unwrap();
    securities::create_catalog(
        db,
        LocalCatalog {
            id: t.catalog.clone(),
            label: "synthetic import identity".into(),
        },
    )
    .unwrap();
    securities::save_evidence(
        db,
        IdentityEvidence {
            catalog: t.catalog.clone(),
            id: id(6),
            source: "synthetic".into(),
            record_key: "import-identity".into(),
            source_version: "v1".into(),
            raw: b"synthetic only".to_vec(),
            recorded_ms: 1,
        },
    )
    .unwrap();
    securities::save_instrument(
        db,
        Instrument {
            catalog: t.catalog,
            id: t.instrument,
            kind: InstrumentKind::Stock,
            name: "Synthetic import asset".into(),
            evidence: id(6),
            recorded_ms: 1,
        },
    )
    .unwrap();
    securities::save_listing(db, context().listing).unwrap();
}
pub fn prepare(db: &mut EncryptedDatabase) {
    store::archive_bytes(db, &request(), &csv(&[line(12100)])).unwrap();
}
pub fn populate(db: &mut EncryptedDatabase) {
    prepare(db);
    let p = store::refresh_report(db, &request().id).unwrap().preview;
    store::confirm_import(db, &command(&p), &human()).unwrap();
    store::refresh_report(db, &request().id).unwrap();
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("import.db"),
        Some(&DatabaseKey::from_bytes([25; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "identity",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "legacy import",
            sql: import_sessions::SCHEMA,
        },
        Migration {
            version: 6,
            name: "reviewed import",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 7,
            name: "import reports",
            sql: store::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    populate_identity(&mut db);
    (dir, db)
}
