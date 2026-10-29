use nanfeng_core::ai_workflow::WorkflowFact;
use nanfeng_storage::{
    ai_workflow as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "ai_workflow_fixture.rs"]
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
        Some(&DatabaseKey::from_bytes([23; 32])),
    )?;
    match mode {
        "task-before" => {
            store::create_task_with_checkpoint(&mut db, &task(), || std::process::exit(241))?
        }
        "task-after" => {
            store::create_task(&mut db, &task())?;
            std::process::exit(242)
        }
        "start-before" => {
            store::begin_with_checkpoint(&mut db, &start_command(0), || std::process::exit(243))?;
        }
        "start-after" => {
            store::begin(&mut db, &start_command(0))?;
            std::process::exit(244)
        }
        "finish-between" | "finish-before" | "finish-after" => {
            let WorkflowFact::Attempt(a) = store::load_fact(&db, &id(9100))? else {
                return Err("attempt".into());
            };
            let cmd = finish_command(&a);
            if mode == "finish-between" {
                store::finish_with_checkpoint(&mut db, &cmd, |i| {
                    if i == 0 {
                        std::process::exit(245)
                    }
                })?;
            } else if mode == "finish-before" {
                store::finish_with_checkpoint(&mut db, &cmd, |i| {
                    if i == 1 {
                        std::process::exit(246)
                    }
                })?;
            } else {
                store::finish(&mut db, &cmd)?;
                std::process::exit(247)
            }
        }
        "complete-rest" => {
            for i in 1..3 {
                let a = store::begin(&mut db, &start_command(i))?;
                store::finish(&mut db, &finish_command(&a))?;
            }
        }
        "review-before" => {
            let r = review(&db);
            store::review_with_checkpoint(&mut db, &r, &human(), || std::process::exit(248))?;
        }
        "review-after" => {
            let r = review(&db);
            store::review_candidate(&mut db, &r, &human())?;
            std::process::exit(249)
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &task().id, || std::process::exit(250))?;
        }
        "cache-after" => {
            store::refresh_report(&mut db, &task().id)?;
            std::process::exit(251)
        }
        "inspect" => {
            let count: i64 = db.read(|cn| {
                cn.query_row("SELECT count(*) FROM ai_workflow_facts", [], |r| r.get(0))
            })?;
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row(
                    "SELECT report_json FROM ai_workflow_report_cache",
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
                serde_json::json!({"count":count,"history":store::load_history(&db,&task().id).ok(),"raw":raw,"loaded":store::load_report(&db,&task().id).ok()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
