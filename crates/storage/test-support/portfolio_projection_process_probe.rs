#[path = "portfolio_projection_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_storage::{
    portfolio_projection as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
fn main() {
    if let Err(e) = execute() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|v| v.to_str()).ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(args.get(1).ok_or("path")?),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )?;
    match mode {
        "snapshot-before" | "snapshot-after" => {
            let cmd = store::load_snapshot(&db, &id(16200))
                .map(|s| s.command)
                .unwrap_or(command(&store::inspect(&db, &request())?));
            if mode == "snapshot-before" {
                store::save_with_checkpoint(&mut db, &cmd, &human(), || std::process::exit(141))?;
            } else {
                store::save_snapshot(&mut db, &cmd, &human())?;
                std::process::exit(142)
            }
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &request(), || std::process::exit(143))?;
        }
        "cache-after" => {
            store::refresh(&mut db, &request())?;
            std::process::exit(144)
        }
        "correct" => {
            correct(&mut db);
            std::process::exit(145)
        }
        "inspect" => {
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row(
                    "SELECT report_json FROM portfolio_projection_cache",
                    [],
                    |r| r.get(0),
                )
                .optional()
            })?;
            let raw = raw
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            println!(
                "{}",
                serde_json::json!({"counts":counts(&db),"snapshot":store::load_snapshot(&db,&id(16200)).ok(),"raw":raw,"loaded":store::load(&db,&request()).ok()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
