use nanfeng_storage::{
    valuation as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "valuation_fixture.rs"]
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
    let mode = args.first().and_then(|s| s.to_str()).ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(args.get(1).ok_or("path")?),
        Some(&DatabaseKey::from_bytes([22; 32])),
    )?;
    match mode {
        "candidate-before" | "candidate-after" => {
            let mut c = candidate();
            c.id = id(8004);
            c.valuation_id = id(8005);
            if mode == "candidate-before" {
                store::save_candidate_with_checkpoint(&mut db, &c, || std::process::exit(231))?;
            } else {
                store::save_candidate(&mut db, &c)?;
                std::process::exit(232)
            }
        }
        "publish-before" => {
            let cmd = command(&db);
            store::publish_with_checkpoint(&mut db, &cmd, &human(), || std::process::exit(233))?;
        }
        "publish-after" => {
            let cmd = command(&db);
            store::publish(&mut db, &cmd, &human())?;
            std::process::exit(234)
        }
        "observation-before" | "observation-after" => {
            let o = observation(&db);
            if mode == "observation-before" {
                store::save_observation_with_checkpoint(&mut db, &o, &human(), || {
                    std::process::exit(235)
                })?;
            } else {
                store::save_observation(&mut db, &o, &human())?;
                std::process::exit(236)
            }
        }
        "cache-before" => {
            store::refresh_report_with_checkpoint(&mut db, &request(), || std::process::exit(237))?;
        }
        "cache-after" => {
            store::refresh_report(&mut db, &request())?;
            std::process::exit(238)
        }
        "news" => {
            late_evidence(&mut db);
        }
        "inspect" => {
            let count: i64 = db.read(|cn| {
                cn.query_row("SELECT count(*) FROM valuation_facts", [], |r| r.get(0))
            })?;
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row("SELECT report_json FROM valuation_report_cache", [], |r| {
                    r.get(0)
                })
                .optional()
            })?;
            let raw = raw
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            println!(
                "{}",
                serde_json::json!({"count":count,"candidate":store::load_fact(&db,&id(8001))?,"publication":store::load_fact(&db,&id(8010)).ok(),"raw":raw,"loaded":store::load_report(&db,&request()).ok()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
