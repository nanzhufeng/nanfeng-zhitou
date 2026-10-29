use nanfeng_core::ai_routing::{FrozenPlan, Mode, Risk};
use nanfeng_storage::{
    ai_routing::{read, save},
    vault::{DatabaseKey, EncryptedDatabase},
};
fn plan() -> FrozenPlan {
    FrozenPlan::new(
        "p".into(),
        Mode::AutoDeep,
        vec![Risk::ConflictingEvidence],
        1,
        "q".into(),
        "s".into(),
        "x".into(),
        "b".into(),
        "r".into(),
    )
    .unwrap()
}
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = a[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&a[1]),
        Some(&DatabaseKey::from_bytes([7; 32])),
    )?;
    let id = "00000000000000000000000000000001";
    match mode {
        "before" => db.write(|tx| {
            let hash = "0".repeat(64);
            tx.execute(
                "INSERT INTO ai_frozen_plans VALUES(?1,X'7B7D',?2,1)",
                [id, &hash],
            )?;
            std::process::exit(95)
        })?,
        "after" => {
            save(&mut db, id, &plan(), 1)?;
            std::process::exit(96)
        }
        "read" => println!("{}", read(&db, id)?.stages.len()),
        _ => return Err("mode".into()),
    };
    Ok(())
}
