use nanfeng_core::watch_jobs::WatchFact;
use nanfeng_storage::{
    vault::{DatabaseKey, EncryptedDatabase},
    watch_jobs as store,
};
use rusqlite::OptionalExtension;
#[path = "watch_jobs_fixture.rs"]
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
        Some(&DatabaseKey::from_bytes([24; 32])),
    )?;
    match mode {
        "job-before" => store::create_with_checkpoint(&mut db, &job(), || std::process::exit(61))?,
        "job-after" => {
            store::create_job(&mut db, &job())?;
            std::process::exit(62)
        }
        "baseline" => {
            run(&mut db, 0);
            add_change(&mut db);
        }
        "run-before" => {
            store::open_with_checkpoint(&mut db, &open(1), || std::process::exit(63))?;
        }
        "run-after" => {
            store::open(&mut db, &open(1))?;
            std::process::exit(64)
        }
        "start-before" => {
            store::begin_with_checkpoint(&mut db, &start(1), || std::process::exit(65))?;
        }
        "start-after" => {
            store::begin(&mut db, &start(1))?;
            std::process::exit(66)
        }
        "finish-between" | "finish-before" | "finish-after" => {
            let WatchFact::Attempt(a) = store::load_fact(&db, &start(1).id)? else {
                return Err("attempt".into());
            };
            let cmd = finish(&a);
            if mode == "finish-between" {
                store::finish_with_checkpoint(&mut db, &cmd, |i| {
                    if i == 0 {
                        std::process::exit(67)
                    }
                })?;
            } else if mode == "finish-before" {
                store::finish_with_checkpoint(&mut db, &cmd, |i| {
                    if i == 1 {
                        std::process::exit(68)
                    }
                })?;
            } else {
                store::finish(&mut db, &cmd)?;
                std::process::exit(69)
            }
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &job().id, || std::process::exit(70))?;
        }
        "cache-after" => {
            store::refresh_report(&mut db, &job().id)?;
            std::process::exit(71)
        }
        "cancel" => store::cancel(
            &mut db,
            &nanfeng_core::watch_jobs::WatchCancellation {
                id: id(10950),
                job_id: job().id,
                cancelled_by: scope().owner,
                cancelled_ms: 220,
                reason: "stop".into(),
            },
            &human(),
        )?,
        "inspect" => {
            let count: i64 = db.read(|cn| {
                cn.query_row("SELECT count(*) FROM watch_job_facts", [], |r| r.get(0))
            })?;
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row("SELECT report_json FROM watch_job_report_cache", [], |r| {
                    r.get(0)
                })
                .optional()
            })?;
            let raw = raw
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            println!(
                "{}",
                serde_json::json!({"count":count,"history":store::load_history(&db,&job().id).ok(),"raw":raw,"loaded":store::load_report(&db,&job().id).ok()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
