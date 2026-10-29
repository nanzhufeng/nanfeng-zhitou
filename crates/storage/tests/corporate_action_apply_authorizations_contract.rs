use nanfeng_core::{
    corporate_action_apply_authorizations::CorporateActionApplyAuthorization,
    corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{
        CorporateActionReview, ReviewDecision, proposal_output_fingerprint,
    },
};
use nanfeng_storage::{
    corporate_action_apply_authorizations::{self, save},
    corporate_action_reviews,
    vault::*,
};
fn id(n: u32) -> String {
    format!("{n:032x}")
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
fn review() -> CorporateActionReview {
    let p = proposal();
    CorporateActionReview {
        id: id(3),
        action_id: id(1),
        position_id: id(2),
        proposal_input_fingerprint: "0".repeat(64),
        proposal_output_fingerprint: proposal_output_fingerprint(&p),
        decision: ReviewDecision::Approve,
        reviewer: id(4),
        reason: "approve".into(),
        recorded_ms: 1,
        supersedes: None,
    }
}
fn auth() -> CorporateActionApplyAuthorization {
    let r = review();
    CorporateActionApplyAuthorization {
        id: id(5),
        review_id: r.id,
        action_id: r.action_id,
        position_id: r.position_id,
        proposal_input_fingerprint: r.proposal_input_fingerprint,
        proposal_output_fingerprint: r.proposal_output_fingerprint,
        operator: id(6),
        reason: "explicit apply later".into(),
        recorded_ms: 2,
    }
}
#[test]
fn authorization_requires_current_approved_leaf_and_is_idempotent() {
    let d = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &d.path().join("a.db"),
        Some(&DatabaseKey::from_bytes([1; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "reviews",
            sql: corporate_action_reviews::SCHEMA,
        },
        Migration {
            version: 2,
            name: "auth",
            sql: corporate_action_apply_authorizations::SCHEMA,
        },
    ])
    .unwrap();
    let p = proposal();
    let r = review();
    corporate_action_reviews::save(&mut db, &r, &p, &p).unwrap();
    let a = auth();
    save(&mut db, &a, &r, &p, &p).unwrap();
    save(&mut db, &a, &r, &p, &p).unwrap();
    let mut changed = proposal();
    if let CorporateActionProposal::Proposal {
        settled_quantity_after,
        ..
    } = &mut changed
    {
        *settled_quantity_after = "3".parse().unwrap()
    };
    assert!(
        save(
            &mut db,
            &CorporateActionApplyAuthorization {
                id: id(7),
                ..a.clone()
            },
            &r,
            &p,
            &changed
        )
        .is_err()
    );
    let replacement = CorporateActionReview {
        id: id(8),
        decision: ReviewDecision::Reject,
        supersedes: Some(r.id.clone()),
        ..r.clone()
    };
    corporate_action_reviews::save(&mut db, &replacement, &p, &p).unwrap();
    assert!(
        save(
            &mut db,
            &CorporateActionApplyAuthorization { id: id(9), ..a },
            &r,
            &p,
            &p
        )
        .is_err()
    );
}
