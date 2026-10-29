use nanfeng_storage::{
    fund_overlap as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "fund_overlap_fixture.rs"]
mod fixture;
use fixture::*;
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|a| a.to_str()).ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(args.get(1).ok_or("path")?),
        Some(&DatabaseKey::from_bytes([19; 32])),
    )?;
    let d = disclosure(102, 10, 100);
    let mut h = direct();
    h.id = id(201);
    h.evidence.record_key = "direct-201".into();
    match mode {
        "disclosure-before" => {
            store::save_disclosure_with_checkpoint(&mut db, &d, || std::process::exit(211))?
        }
        "disclosure-after" => {
            store::save_disclosure(&mut db, &d)?;
            std::process::exit(212)
        }
        "direct-before" => {
            store::save_direct_with_checkpoint(&mut db, &h, || std::process::exit(213))?
        }
        "direct-after" => {
            store::save_direct(&mut db, &h)?;
            std::process::exit(214)
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &request(), || std::process::exit(215))?;
        }
        "cache-after" => {
            store::refresh(&mut db, &request())?;
            std::process::exit(216)
        }
        "inspect" => {
            let facts: i64 = db.read(|cn| {
                cn.query_row("SELECT count(*) FROM fund_overlap_facts", [], |r| r.get(0))
            })?;
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row("SELECT report_json FROM fund_overlap_cache", [], |r| {
                    r.get(0)
                })
                .optional()
            })?;
            let raw = raw
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({"facts":facts,
                "disclosure":store::load_disclosure(&db,&d.id).ok(),"direct":store::load_direct(&db,&h.id).ok(),
                "original_direct":store::load_direct(&db,&id(200))?,"original_disclosure":store::load_disclosure(&db,&id(100))?,
                "raw":raw,"loaded":store::load(&db,&request()).ok()}))?
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
