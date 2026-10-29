use nanfeng_core::{
    corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{
        CorporateActionReview, ReviewDecision, proposal_output_fingerprint,
    },
};
use nanfeng_storage::{
    corporate_action_reviews::{current, save},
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
        reason: "process".into(),
        recorded_ms: 1,
        supersedes: None,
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
        Some(&DatabaseKey::from_bytes([9; 32])),
    )?;
    match mode {
        "before" => db.write(|tx| {
            tx.execute(
                "INSERT INTO corporate_action_review_history VALUES(?1,?2,?3,?4,?4,'approve',?5,'x',1,NULL,X'7B7D',?4)",
                [id(3), id(1), id(2), "0".repeat(64), id(4)],
            )?;
            std::process::exit(131)
        })?,
        "after" => { let p = proposal(); save(&mut db, &review(), &p, &p)?; std::process::exit(132) }
        "read" => println!("{}", current(&db, &id(1), &id(2))?.len()),
        _ => return Err("mode".into()),
    };
    Ok(())
}
