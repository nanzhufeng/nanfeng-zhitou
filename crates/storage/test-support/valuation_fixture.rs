#![allow(dead_code, unused_imports)]
#[path = "../../core/tests/support/valuation_fixture.rs"]
mod core_fixture;
pub use core_fixture::{book, candidate, d, human, id, request, research_fixture, scope};
use nanfeng_core::{
    research::{ResearchFact, fingerprint},
    valuation::*,
};
use nanfeng_storage::{
    research as research_store, securities, valuation as store,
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
    let cmd = research_fixture::publish_command(&research_fixture::facts());
    research_store::publish(db, &cmd, &human()).unwrap();
}
pub fn command(db: &EncryptedDatabase) -> PublishValuation {
    PublishValuation {
        id: id(8010),
        candidate_id: id(8001),
        expected_calculation_fingerprint: fingerprint(
            &store::calculate_candidate(db, &id(8001)).unwrap(),
        ),
        expected_review_fingerprint: store::current_review_fingerprint(db, &id(8001)).unwrap(),
        confirmed_ms: 70,
        reason: "人工审阅合成假设".into(),
    }
}
pub fn observation(db: &EncryptedDatabase) -> OpportunityObservation {
    let ValuationFact::Publication(p) = store::load_fact(db, &id(8010)).unwrap() else {
        panic!()
    };
    let mut o = core_fixture::observation();
    o.valuation = VersionAnchor {
        id: p.id.clone(),
        fingerprint: fingerprint(&p),
    };
    o
}
pub fn populate(db: &mut EncryptedDatabase) {
    store::save_candidate(db, &candidate()).unwrap();
    let cmd = command(db);
    store::publish(db, &cmd, &human()).unwrap();
    let o = observation(db);
    store::save_observation(db, &o, &human()).unwrap();
}
pub fn late_evidence(db: &mut EncryptedDatabase) {
    let mut e = research_fixture::evidence(21);
    e.collected_ms = 85;
    research_store::save_evidence(db, &e).unwrap();
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("valuation.db"),
        Some(&DatabaseKey::from_bytes([22; 32])),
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
            name: "research",
            sql: research_store::FACT_SCHEMA,
        },
        Migration {
            version: 3,
            name: "valuations",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 4,
            name: "valuation reports",
            sql: store::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    populate_research(&mut db);
    store::save_candidate(&mut db, &candidate()).unwrap();
    (dir, db)
}
pub fn research_publication(db: &EncryptedDatabase) -> ResearchFact {
    research_store::load_fact(db, &id(40)).unwrap()
}
