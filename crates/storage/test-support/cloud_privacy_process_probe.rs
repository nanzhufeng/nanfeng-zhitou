//! Isolated process contract; fixed key and paths are test-only.
use nanfeng_core::cloud_privacy::OutboundClass;
use nanfeng_storage::{
    cloud_privacy::{self, record_denial},
    vault::{DatabaseKey, EncryptedDatabase},
};
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("args".into());
    };
    let mode = args[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[1]),
        Some(&DatabaseKey::from_bytes([12; 32])),
    )?;
    match mode {
        "before" => {
            db.write(|tx|{ tx.execute("INSERT INTO cloud_privacy_records(outcome,data_class,decided_ms) VALUES('denied','cash_event',10)",[])?; std::process::exit(93) })?;
        }
        "after" => {
            record_denial(&mut db, OutboundClass::Portfolio, 11)?;
            std::process::exit(94)
        }
        "read" => {
            let facts = db.read(|cn| {
                cloud_privacy::audit_facts(cn).map_err(|_| rusqlite::Error::InvalidQuery)
            })?;
            println!("{}", facts.0)
        }
        _ => return Err("mode".into()),
    };
    Ok(())
}
