#![allow(dead_code, unused_imports)]
#[path = "../../core/tests/support/ai_workflow_fixture.rs"]
mod core_fixture;
pub use core_fixture::{
    book, cost, d, finish_command, human, human_review, id, research_fixture, result, scope,
    start_command, task,
};
use nanfeng_core::ai_workflow::*;
use nanfeng_storage::{
    ai_workflow as store, research as research_store, securities,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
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
    research_store::save_original(db, &research_fixture::original()).unwrap();
    research_store::save_evidence(db, &research_fixture::evidence(20)).unwrap();
    research_store::save_candidate(
        db,
        &research_fixture::candidate(&research_fixture::evidence(20)),
    )
    .unwrap();
}
pub fn populate(db: &mut EncryptedDatabase) {
    store::create_task(db, &task()).unwrap();
    for i in 0..3 {
        let a = store::begin(db, &start_command(i)).unwrap();
        store::finish(db, &finish_command(&a)).unwrap();
    }
}
pub fn review(db: &EncryptedDatabase) -> HumanReview {
    human_review(&store::load_history(db, &task().id).unwrap())
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("workflow.db"),
        Some(&DatabaseKey::from_bytes([23; 32])),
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
            sql: research_store::FACT_SCHEMA,
        },
        Migration {
            version: 3,
            name: "workflow",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 4,
            name: "workflow reports",
            sql: store::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    populate_research(&mut db);
    (dir, db)
}
