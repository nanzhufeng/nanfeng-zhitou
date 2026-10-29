#![allow(dead_code, unused_imports)]
#[path = "../../core/tests/support/watch_jobs_fixture.rs"]
mod core_fixture;
pub use core_fixture::{
    book, calendar, d, finish, human, id, job, listing, open, research_fixture, scope, start,
};
use nanfeng_storage::{
    market_sessions, research, securities, valuation,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
    watch_jobs as store,
};
pub fn populate_research(db: &mut EncryptedDatabase) {
    let b = book();
    securities::create_catalog(db, b.catalog).unwrap();
    for e in b.evidence {
        securities::save_evidence(db, e).unwrap();
    }
    for i in b.instruments {
        securities::save_instrument(db, i).unwrap();
    }
    research::save_original(db, &research_fixture::original()).unwrap();
    research::save_evidence(db, &research_fixture::evidence(20)).unwrap();
    research::save_candidate(
        db,
        &research_fixture::candidate(&research_fixture::evidence(20)),
    )
    .unwrap();
    research::publish(
        db,
        &research_fixture::publish_command(&research_fixture::facts()),
        &human(),
    )
    .unwrap();
}
pub fn add_calendar(db: &mut EncryptedDatabase) {
    securities::save_listing(db, listing()).unwrap();
    market_sessions::save(db, &calendar()).unwrap();
}
pub fn add_change(db: &mut EncryptedDatabase) {
    let mut e = research_fixture::evidence(21);
    e.collected_ms = 150;
    research::save_evidence(db, &e).unwrap();
}
pub fn run(db: &mut EncryptedDatabase, n: u32) {
    store::open(db, &open(n)).unwrap();
    let a = store::begin(db, &start(n)).unwrap();
    store::finish(db, &finish(&a)).unwrap();
}
pub fn populate(db: &mut EncryptedDatabase) {
    store::create_job(db, &job()).unwrap();
    run(db, 0);
    add_change(db);
    run(db, 1);
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("watch.db"),
        Some(&DatabaseKey::from_bytes([24; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "identity",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 2,
            name: "research",
            sql: research::FACT_SCHEMA,
        },
        Migration {
            version: 3,
            name: "valuation",
            sql: valuation::FACT_SCHEMA,
        },
        Migration {
            version: 4,
            name: "calendar",
            sql: market_sessions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "watch facts",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 6,
            name: "watch cache",
            sql: store::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    populate_research(&mut db);
    add_calendar(&mut db);
    (dir, db)
}
