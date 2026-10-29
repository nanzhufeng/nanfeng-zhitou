use nanfeng_core::{
    corporate_action_proposals::FrozenPositionSnapshot,
    corporate_actions::{
        CorporateActionKind, CorporateActionObservation, CorporateActionResolution,
        CorporateActionState, CorporateActionTerms,
    },
    position_projection::PositionProjection,
};
use nanfeng_storage::{corporate_action_proposals, corporate_actions, vault::*};

fn id(value: u32) -> String {
    format!("{value:032x}")
}
fn action() -> CorporateActionObservation {
    CorporateActionObservation {
        id: id(11),
        catalog: id(1),
        instrument: id(3),
        listing: id(4),
        listing_revision: 1,
        kind: CorporateActionKind::Split,
        terms: CorporateActionTerms {
            ratio_numerator: Some("2".parse().unwrap()),
            ratio_denominator: Some("1".parse().unwrap()),
            cash_per_unit: None,
            cash_in_lieu_per_fractional_successor_unit: None,
            successor_instrument: None,
            successors: vec![],
        },
        state: CorporateActionState::Pending,
        effective_ms: 100,
        recorded_ms: 200,
        source: "synthetic".into(),
        semantic_version: "v1".into(),
        raw: vec![11],
    }
}
fn position() -> FrozenPositionSnapshot {
    FrozenPositionSnapshot {
        id: id(12),
        projection: PositionProjection {
            owner: id(20),
            account: id(21),
            catalog: id(1),
            instrument: id(3),
            currency: "USD".into(),
            as_of_ms: 99,
            settled_quantity: "3".parse().unwrap(),
            unsettled_quantity: "0".parse().unwrap(),
            book_cost: "30".parse().unwrap(),
            average_cost: None,
            realized_pnl: "0".parse().unwrap(),
            input_fingerprint: "0".repeat(64),
            input_count: 1,
            cost_basis_version: "x".into(),
        },
    }
}
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = arguments[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&arguments[1]),
        Some(&DatabaseKey::from_bytes([7; 32])),
    )?;
    match mode {
        "before" => db.write(|tx| { tx.execute("INSERT INTO corporate_action_observations VALUES('0000000000000000000000000000000a','00000000000000000000000000000001','00000000000000000000000000000003','00000000000000000000000000000004',1,'split','pending',100,200,'synthetic','v1',X'0A',?1,X'7B7D',?1)", [&"0".repeat(64)])?; std::process::exit(101) })?,
        "after" => { corporate_actions::save(&mut db, &action())?; corporate_action_proposals::refresh(&mut db,&CorporateActionResolution::Pending(Box::new(action())),&position())?; std::process::exit(102) }
        "read" => match corporate_action_proposals::load(&db,&CorporateActionResolution::Pending(Box::new(action())),&position()){Ok(_)=>println!("1"),Err(_)=>println!("0")},
        "stale-position" => { let mut p=position(); p.projection.settled_quantity="4".parse()?; println!("{}",u8::from(corporate_action_proposals::load(&db,&CorporateActionResolution::Pending(Box::new(action())),&p).is_err())); }
        "stale-action" => { let mut a=action(); a.raw=vec![9]; println!("{}",u8::from(corporate_action_proposals::load(&db,&CorporateActionResolution::Pending(Box::new(a)),&position()).is_err())); }
        _ => return Err("mode".into()),
    };
    Ok(())
}
