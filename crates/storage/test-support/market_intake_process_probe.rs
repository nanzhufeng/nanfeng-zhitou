use nanfeng_storage::{
    market_intake as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "market_intake_fixture.rs"]
mod fixture;
use fixture::*;
fn main() {
    if let Err(e) = execute() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|s| s.to_str()).ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(args.get(1).ok_or("path")?),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )?;
    match mode {
        "archive-before" => {
            let r = records().remove(0);
            store::archive_with_checkpoint(&mut db, &r.request, &r.raw, || {
                std::process::exit(121)
            })?;
        }
        "archive-after" => {
            prepare(&mut db);
            std::process::exit(122)
        }
        "confirm-between" | "confirm-before" | "confirm-after" => {
            let c = store::load_snapshot(&db, &id(15200))
                .map(|s| s.command)
                .unwrap_or(command(&store::inspect(&db, &query())?));
            if mode == "confirm-between" {
                store::confirm_with_checkpoint(&mut db, &c, &human(), |i| {
                    if i == 0 {
                        std::process::exit(123)
                    }
                })?;
            } else if mode == "confirm-before" {
                store::confirm_with_checkpoint(&mut db, &c, &human(), |i| {
                    if i == 2 {
                        std::process::exit(124)
                    }
                })?;
            } else {
                store::confirm_snapshot(&mut db, &c, &human())?;
                std::process::exit(125)
            }
        }
        "late" => {
            late(&mut db);
            std::process::exit(126)
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &query(), || std::process::exit(130))?;
        }
        "cache-after" => {
            store::refresh_preview(&mut db, &query())?;
            std::process::exit(131)
        }
        "inspect" => {
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row(
                    "SELECT report_json FROM market_intake_preview_cache",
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
                serde_json::json!({"counts":counts(&db),"raw":raw,"loaded":store::load_preview(&db,&query()).ok(),"snapshot":store::load_snapshot(&db,&id(15200)).ok()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
