use nanfeng_core::{
    corporate_action_apply_authorizations::CorporateActionApplyAuthorization,
    corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{
        CorporateActionReview, ReviewDecision, proposal_output_fingerprint,
    },
};
use nanfeng_storage::{
    corporate_action_apply_authorizations as auth, corporate_action_reviews, vault::*,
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
        reason: "p".into(),
        recorded_ms: 1,
        supersedes: None,
    }
}
fn authorization() -> CorporateActionApplyAuthorization {
    let r = review();
    CorporateActionApplyAuthorization {
        id: id(5),
        review_id: r.id,
        action_id: r.action_id,
        position_id: r.position_id,
        proposal_input_fingerprint: r.proposal_input_fingerprint,
        proposal_output_fingerprint: r.proposal_output_fingerprint,
        operator: id(6),
        reason: "p".into(),
        recorded_ms: 2,
    }
}
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[1]),
        Some(&DatabaseKey::from_bytes([8; 32])),
    )?;
    if mode == "before" {
        db.write(|tx| {
            tx.execute(
                "INSERT INTO corporate_action_apply_authorizations VALUES(?1,?2,?3,?4,X'7B7D',?5)",
                [id(5), id(3), id(1), id(2), "0".repeat(64)],
            )?;
            std::process::exit(141)
        })?;
    } else if mode == "after" {
        let p = proposal();
        let r = review();
        corporate_action_reviews::save(&mut db, &r, &p, &p)?;
        auth::save(&mut db, &authorization(), &r, &p, &p)?;
        std::process::exit(142);
    } else if mode == "read" {
        let n: i64 = db.read(|c| {
            c.query_row(
                "SELECT count(*) FROM corporate_action_apply_authorizations",
                [],
                |r| r.get(0),
            )
        })?;
        println!("{n}");
    } else {
        return Err("mode".into());
    }
    Ok(())
}
