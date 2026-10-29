use nanfeng_core::{
    corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{
        CorporateActionReview, ReviewDecision, proposal_output_fingerprint,
    },
};
use nanfeng_storage::{
    corporate_action_reviews::{self, current, save},
    vault::*,
};
fn id(value: u32) -> String {
    format!("{value:032x}")
}
fn proposal() -> CorporateActionProposal {
    CorporateActionProposal::Proposal {
        action_id: id(1),
        position_id: id(2),
        kind: nanfeng_core::corporate_actions::CorporateActionKind::Split,
        settled_quantity_after: "2".parse().unwrap(),
        unsettled_quantity_after: "0".parse().unwrap(),
        book_cost_after: "10".parse().unwrap(),
        cash_entitlement: None,
        rights_entitlement: None,
        successor_position: None,
        successor_positions: vec![],
        source_fingerprint: "0".repeat(64),
    }
}
fn review(
    number: u32,
    decision: ReviewDecision,
    supersedes: Option<String>,
) -> CorporateActionReview {
    let proposal = proposal();
    CorporateActionReview {
        id: id(number),
        action_id: id(1),
        position_id: id(2),
        proposal_input_fingerprint: "0".repeat(64),
        proposal_output_fingerprint: proposal_output_fingerprint(&proposal),
        decision,
        reviewer: id(3),
        reason: "manual review".into(),
        recorded_ms: i64::from(number),
        supersedes,
    }
}
#[test]
fn review_is_append_only_bound_to_frozen_output_and_stale_proposals_cannot_approve() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("reviews.db"),
        Some(&DatabaseKey::from_bytes([2; 32])),
    )
    .unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "reviews",
        sql: corporate_action_reviews::SCHEMA,
    }])
    .unwrap();
    let frozen = proposal();
    let first = review(10, ReviewDecision::Approve, None);
    save(&mut db, &first, &frozen, &frozen).unwrap();
    assert_eq!(current(&db, &id(1), &id(2)).unwrap(), vec![first.clone()]);
    let replacement = review(11, ReviewDecision::Reject, Some(first.id.clone()));
    save(&mut db, &replacement, &frozen, &frozen).unwrap();
    assert_eq!(current(&db, &id(1), &id(2)).unwrap(), vec![replacement]);
    let mut stale = proposal();
    if let CorporateActionProposal::Proposal {
        settled_quantity_after,
        ..
    } = &mut stale
    {
        *settled_quantity_after = "3".parse().unwrap()
    };
    assert!(
        save(
            &mut db,
            &review(12, ReviewDecision::Approve, None),
            &frozen,
            &stale
        )
        .is_err()
    );
    let none = CorporateActionProposal::NoProposal {
        action_id: None,
        reason: "action_conflict".into(),
        source_fingerprint: "0".repeat(64),
    };
    assert!(
        save(
            &mut db,
            &review(13, ReviewDecision::Approve, None),
            &none,
            &none
        )
        .is_err()
    );
}
