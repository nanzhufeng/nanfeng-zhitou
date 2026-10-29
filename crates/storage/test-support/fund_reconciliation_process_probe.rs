use nanfeng_storage::{
    fund_orders, fund_reconciliation, fund_statement_snapshots,
    vault::{DatabaseKey, EncryptedDatabase},
};
use rusqlite::OptionalExtension;
#[path = "fund_reconciliation_fixture.rs"]
mod fixture;
use fixture::{id, order, snapshot};
fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|s| s.to_str()).ok_or("mode")?;
    let path = args.get(1).ok_or("path")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(path),
        Some(&DatabaseKey::from_bytes([17; 32])),
    )?;
    match mode {
        "snapshot-before" => {
            fund_statement_snapshots::save_with_checkpoint(&mut db, &snapshot(), || {
                std::process::exit(201)
            })?
        }
        "snapshot-after" => {
            fund_statement_snapshots::save(&mut db, &snapshot())?;
            std::process::exit(202)
        }
        "cache-before" => {
            fund_reconciliation::refresh_with_checkpoint(&mut db, &id(10), || {
                std::process::exit(203)
            })?;
        }
        "cache-after" => {
            fund_reconciliation::refresh(&mut db, &id(10))?;
            std::process::exit(204)
        }
        "pending" => fund_orders::save_order(&mut db, &order(21))?,
        "inspect" => {
            let statements = fund_statement_snapshots::list(&db, &id(2), &id(3))?;
            let (orders, confirmations) = fund_orders::list(&db)?;
            let cache: Option<Vec<u8>> = db.read(|cn| {
                cn.query_row(
                    "SELECT report_json FROM fund_reconciliation_cache WHERE snapshot_id=?1",
                    [id(10)],
                    |r| r.get(0),
                )
                .optional()
            })?;
            let raw = cache
                .map(|b| serde_json::from_slice::<serde_json::Value>(&b))
                .transpose()?;
            let loaded = fund_reconciliation::load(&db, &id(10)).ok();
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({
                    "statements":statements,"orders":orders,"confirmations":confirmations,"raw":raw,"loaded":loaded
                }))?
            );
        }
        _ => return Err("unknown mode".into()),
    }
    Ok(())
}
