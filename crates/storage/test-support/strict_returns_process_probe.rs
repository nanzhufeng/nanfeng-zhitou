#[path = "strict_returns_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_storage::{
    strict_returns as store,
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
        Some(&DatabaseKey::from_bytes([27; 32])),
    )?;
    let s = fixture().1;
    match mode {
        "save-before" => {
            store::save_with_checkpoint(&mut db, &s, || std::process::exit(151))?;
        }
        "save-after" => {
            store::save(&mut db, &s)?;
            std::process::exit(152)
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &context(), &s.analysis.id, || {
                std::process::exit(153)
            })?;
        }
        "cache-after" => {
            store::refresh(&mut db, &context(), &s.analysis.id)?;
            std::process::exit(154)
        }
        "correct" => {
            let new = correct(&mut db);
            store::save(&mut db, &new)?;
            std::process::exit(155)
        }
        "damage-cache" => {
            db.write(|tx| {
                tx.execute(
                    "UPDATE strict_return_cache SET report_sha256=?1",
                    ["0".repeat(64)],
                )
            })?;
            std::process::exit(156)
        }
        "inspect" => {
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row("SELECT report_json FROM strict_return_cache", [], |r| {
                    r.get(0)
                })
                .optional()
            })?;
            let raw = raw
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            println!(
                "{}",
                serde_json::json!({"counts":counts(&db),"old":store::load(&db,&context(),&s.analysis.id).ok(),"new":store::load(&db,&context(),&id(17301)).ok(),"raw":raw,"cached":store::load_cache(&db,&context(),&s.analysis.id).ok()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
