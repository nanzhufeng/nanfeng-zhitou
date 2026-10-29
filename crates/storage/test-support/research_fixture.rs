#![allow(dead_code)]
#[path = "../../core/tests/support/research_fixture.rs"]
mod core_fixture;
pub use core_fixture::*;
use nanfeng_core::research::*;
use nanfeng_storage::{
    research as store, securities,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn populate_identity(db: &mut EncryptedDatabase) {
    let b = book();
    securities::create_catalog(db, b.catalog).unwrap();
    for e in b.evidence {
        securities::save_evidence(db, e).unwrap();
    }
    for i in b.instruments {
        securities::save_instrument(db, i).unwrap();
    }
}
pub fn populate_draft(db: &mut EncryptedDatabase) {
    populate_identity(db);
    store::save_original(db, &original()).unwrap();
    let e = evidence(20);
    store::save_evidence(db, &e).unwrap();
    store::save_candidate(db, &candidate(&e)).unwrap();
}
pub fn command(db: &EncryptedDatabase) -> PublishThesis {
    PublishThesis {
        expected_review_fingerprint: store::current_review_fingerprint(db, &id(30)).unwrap(),
        ..publish_command(&facts())
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> ThesisPublication {
    populate_draft(db);
    let p = store::publish(db, &command(db), &human()).unwrap();
    store::save_decision(db, &decision(&p), &human()).unwrap();
    p
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("research.db"),
        Some(&DatabaseKey::from_bytes([21; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "identities",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 2,
            name: "research facts",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 3,
            name: "research reports",
            sql: store::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    populate_draft(&mut db);
    (dir, db)
}
