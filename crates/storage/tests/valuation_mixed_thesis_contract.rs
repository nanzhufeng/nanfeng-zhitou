#[path = "../test-support/valuation_fixture.rs"]
mod fixture;

use fixture::*;
use nanfeng_core::{
    research::{self, EvidenceKind, EvidenceStance, ResearchFact, ThesisEvidence, PublishThesis},
    valuation::{self, CalculationStatus, OpportunityStatus, ThesisHealth, ValuationFact},
};
use nanfeng_storage::{
    research as research_store, securities, valuation as valuation_store,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};

#[test]
fn mixed_formal_thesis_selected_fact_calculation_publication_and_opportunity_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mixed-valuation.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([22; 32]))).unwrap();
    db.migrate(&[
        Migration { version: 1, name: "identities", sql: securities::SCHEMA },
        Migration { version: 2, name: "research", sql: research_store::FACT_SCHEMA },
        Migration { version: 3, name: "valuations", sql: valuation_store::FACT_SCHEMA },
        Migration { version: 4, name: "valuation reports", sql: valuation_store::CACHE_SCHEMA },
    ]).unwrap();
    let b = book();
    securities::create_catalog(&mut db, b.catalog).unwrap();
    for evidence in b.evidence { securities::save_evidence(&mut db, evidence).unwrap(); }
    for instrument in b.instruments { securities::save_instrument(&mut db, instrument).unwrap(); }

    let public = research_fixture::evidence(20);
    let mut opinion = research_fixture::evidence(21);
    opinion.kind = EvidenceKind::AuthorOpinion;
    research_store::save_original(&mut db, &research_fixture::original()).unwrap();
    research_store::save_evidence(&mut db, &public).unwrap();
    research_store::save_evidence(&mut db, &opinion).unwrap();
    let mut thesis = research_fixture::candidate(&public);
    thesis.evidence.push(ThesisEvidence {
        anchor: research_fixture::anchor(&opinion),
        stance: EvidenceStance::Support,
    });
    research_store::save_candidate(&mut db, &thesis).unwrap();
    let research_history = vec![
        ResearchFact::Original(research_fixture::original()),
        ResearchFact::Evidence(public.clone()),
        ResearchFact::Evidence(opinion.clone()),
        ResearchFact::Candidate(thesis.clone()),
    ];
    let published_thesis = research_store::publish(&mut db, &PublishThesis {
        id: id(40), candidate_id: thesis.id.clone(),
        expected_candidate_fingerprint: research::fingerprint(&thesis),
        expected_review_fingerprint: research::review_fingerprint(&research_history, &thesis.id),
        confirmed_ms: 50, reason: "人工确认混合引用的合成 Thesis".into(),
    }, &human()).unwrap();

    let mut candidate = candidate();
    candidate.thesis.fingerprint = research::fingerprint(&published_thesis);
    candidate.financial_evidence = vec![research_fixture::anchor(&public)];
    let mut bad = candidate.clone();
    bad.financial_evidence = vec![research_fixture::anchor(&opinion)];
    let mut current_research = research_history;
    current_research.push(ResearchFact::Publication(published_thesis.clone()));
    let invalid_calculation = valuation::calculate(&bad, &current_research, &book()).unwrap();
    assert!(matches!(invalid_calculation.status, CalculationStatus::Unknown(_)));

    valuation_store::save_candidate(&mut db, &candidate).unwrap();
    let calculation = valuation_store::calculate_candidate(&db, &candidate.id).unwrap();
    assert!(matches!(calculation.status, CalculationStatus::Computed(_)));
    let publish_command = command(&db);
    let publication = valuation_store::publish(&mut db, &publish_command, &human()).unwrap();
    assert_eq!(publication.frozen_candidate.financial_evidence, candidate.financial_evidence);
    assert_eq!(publication.frozen_candidate.thesis.id, published_thesis.id);

    let observation = observation(&db);
    valuation_store::save_observation(&mut db, &observation, &human()).unwrap();
    let ready = valuation_store::refresh_report(&mut db, &request()).unwrap();
    assert_eq!(ready.status, OpportunityStatus::ReadyForReview);
    let mut invalidated = observation;
    invalidated.id = id(8021);
    invalidated.recorded_ms = 81;
    invalidated.thesis_health = ThesisHealth::Invalid;
    valuation_store::save_observation(&mut db, &invalidated, &human()).unwrap();
    let mut risk_request = request();
    risk_request.observation_id = invalidated.id;
    let risk = valuation_store::refresh_report(&mut db, &risk_request).unwrap();
    assert_eq!(risk.status, OpportunityStatus::Review);
    assert!(risk.gates.iter().any(|gate| gate.name == "thesis" && gate.state == valuation::GateState::Fail));
    drop(db);

    let reopened = EncryptedDatabase::open(&path, Some(&DatabaseKey::from_bytes([22; 32]))).unwrap();
    assert_eq!(valuation_store::load_fact(&reopened, &publication.id).unwrap(), ValuationFact::Publication(publication));
    assert!(valuation_store::load_report(&reopened, &request()).is_err());
    assert_eq!(valuation_store::load_report(&reopened, &risk_request).unwrap(), risk);
}
