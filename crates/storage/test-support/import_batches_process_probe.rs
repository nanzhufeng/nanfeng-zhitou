use nanfeng_storage::{
    import_batches as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "import_batches_fixture.rs"]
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
        Some(&DatabaseKey::from_bytes([25; 32])),
    )?;
    let raw = csv(&[line(12100), line(12101).replace("2.5", "3.5")]);
    match mode {
        "archive-before" => {
            store::archive_with_checkpoint(&mut db, &request(), &raw, || std::process::exit(81))?;
        }
        "archive-after" => {
            store::archive_bytes(&mut db, &request(), &raw)?;
            std::process::exit(82)
        }
        "confirm-between" | "confirm-before" | "confirm-after" => {
            let cmd = if let Some(c) = store::load_commit(&db, &request().id)? {
                c.command
            } else {
                command(&store::load_report(&db, &request().id)?.preview)
            };
            if mode == "confirm-between" {
                store::confirm_with_checkpoint(&mut db, &cmd, &human(), |i| {
                    if i == 0 {
                        std::process::exit(83)
                    }
                })?;
            } else if mode == "confirm-before" {
                store::confirm_with_checkpoint(&mut db, &cmd, &human(), |i| {
                    if i == 2 {
                        std::process::exit(84)
                    }
                })?;
            } else {
                store::confirm_import(&mut db, &cmd, &human())?;
                std::process::exit(85)
            }
        }
        "cache-before" => {
            store::refresh_with_checkpoint(&mut db, &request().id, || std::process::exit(90))?;
        }
        "cache-after" => {
            store::refresh_report(&mut db, &request().id)?;
            std::process::exit(91)
        }
        "inspect" => {
            let counts: Vec<i64> = db.read(|cn| {
                ["import_batch_facts", "trade_executions", "cash_events"]
                    .iter()
                    .map(|table| {
                        cn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                    })
                    .collect()
            })?;
            let raw: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row(
                    "SELECT report_json FROM import_batch_report_cache",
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
                serde_json::json!({"counts":counts,"raw":raw,"loaded":store::load_report(&db,&request().id).ok(),"receipt":store::load_commit(&db,&request().id).ok().flatten()})
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
