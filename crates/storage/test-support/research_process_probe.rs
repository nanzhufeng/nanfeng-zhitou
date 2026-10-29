use nanfeng_core::research::*;
use nanfeng_storage::{
    research as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "research_fixture.rs"]
mod fixture;
use fixture::*;
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|s| s.to_str()).ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(args.get(1).ok_or("path")?),
        Some(&DatabaseKey::from_bytes([21; 32])),
    )?;
    let mut news = evidence(21);
    news.collected_ms = 45;
    match mode {
        "evidence-before" => {
            store::save_evidence_with_checkpoint(&mut db, &news, || std::process::exit(221))?
        }
        "evidence-after" => {
            store::save_evidence(&mut db, &news)?;
            std::process::exit(222)
        }
        "publish-before" => {
            let cmd = command(&db);
            store::publish_with_checkpoint(&mut db, &cmd, &human(), || std::process::exit(223))?;
        }
        "publish-after" => {
            let cmd = command(&db);
            store::publish(&mut db, &cmd, &human())?;
            std::process::exit(224)
        }
        "decision-before" | "decision-after" => {
            let ResearchFact::Publication(p) = store::load_fact(&db, &id(40))? else {
                return Err("publication".into());
            };
            if mode == "decision-before" {
                store::save_decision_with_checkpoint(&mut db, &decision(&p), &human(), || {
                    std::process::exit(227)
                })?;
            } else {
                store::save_decision(&mut db, &decision(&p), &human())?;
                std::process::exit(228)
            }
        }
        "cache-before" => {
            store::refresh_report_with_checkpoint(&mut db, &request(), || std::process::exit(225))?;
        }
        "cache-after" => {
            store::refresh_report(&mut db, &request())?;
            std::process::exit(226)
        }
        "inspect" => {
            let count: i64 = db
                .read(|cn| cn.query_row("SELECT count(*) FROM research_facts", [], |r| r.get(0)))?;
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row("SELECT report_json FROM research_report_cache", [], |r| {
                    r.get(0)
                })
                .optional()
            })?;
            let raw = raw
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            println!(
                "{}",
                serde_json::to_string(
                    &serde_json::json!({"count":count,"evidence":store::load_fact(&db,&id(21)).ok(),
                "publication":store::load_fact(&db,&id(40)).ok(),"decision":store::load_fact(&db,&id(50)).ok(),
                "candidate":store::load_fact(&db,&id(30))?,"raw":raw,"loaded":store::load_report(&db,&request()).ok()})
                )?
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
