#![allow(dead_code)]
#[path = "../../core/tests/support/fund_overlap_fixture.rs"]
mod core_fixture;
pub use core_fixture::*;
use nanfeng_storage::{
    fund_overlap, securities,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn populate_identity(db: &mut EncryptedDatabase) {
    let book = identities();
    securities::create_catalog(db, book.catalog).unwrap();
    for e in book.evidence {
        securities::save_evidence(db, e).unwrap();
    }
    for i in book.instruments {
        securities::save_instrument(db, i).unwrap();
    }
}
pub fn populate(db: &mut EncryptedDatabase) {
    populate_identity(db);
    fund_overlap::save_direct(db, &direct()).unwrap();
    fund_overlap::save_disclosure(db, &disclosure(100, 10, 100)).unwrap();
    fund_overlap::save_disclosure(db, &disclosure(101, 11, 100)).unwrap();
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("overlap.db"),
        Some(&DatabaseKey::from_bytes([19; 32])),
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
            name: "overlap facts",
            sql: fund_overlap::FACT_SCHEMA,
        },
        Migration {
            version: 3,
            name: "overlap cache",
            sql: fund_overlap::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    populate(&mut db);
    (dir, db)
}
