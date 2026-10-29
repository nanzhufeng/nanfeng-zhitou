#[path = "portfolio_aggregation_fixture.rs"]
mod fixture;
use nanfeng_storage::{
    portfolio_aggregation as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mode = &args[1];
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[2]),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    let q = fixture::request();
    match mode.as_str() {
        "snapshot-before" | "snapshot-after" => {
            let c = fixture::command(&db, &q, 31400);
            store::save_snapshot_with_checkpoint(&mut db, &c, &fixture::human(), || {
                if mode == "snapshot-before" {
                    std::process::exit(181)
                }
            })
            .unwrap();
            std::process::exit(182)
        }
        "cache-before" | "cache-after" => {
            store::refresh_with_checkpoint(&mut db, &fixture::id(31450), &q, || {
                if mode == "cache-before" {
                    std::process::exit(183)
                }
            })
            .unwrap();
            std::process::exit(184)
        }
        "account" => {
            fixture::append_account(&mut db);
            std::process::exit(185)
        }
        "fx" => {
            fixture::late_fx(&mut db);
            std::process::exit(186)
        }
        "damage" => {
            db.write(|tx| tx.execute("UPDATE portfolio_aggregate_cache SET body_sha256='bad'", []))
                .unwrap();
            std::process::exit(187)
        }
        "inspect" => {
            let raw: Option<(Vec<u8>, String)> = db
                .read(|cn| {
                    use rusqlite::OptionalExtension;
                    cn.query_row(
                        "SELECT body_json,body_sha256 FROM portfolio_aggregate_cache",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                })
                .unwrap();
            let accounts: i64 = db
                .read(|cn| cn.query_row("SELECT COUNT(*) FROM cash_accounts", [], |r| r.get(0)))
                .unwrap();
            println!(
                "{}",
                serde_json::json!({"counts":fixture::counts(&db),"accounts":accounts,"current":store::inspect(&db,&q).unwrap(),"old":store::load_snapshot(&db,&q.owner,&fixture::id(31400)).ok(),"cache":store::load_cache(&db,&q.owner,&fixture::id(31450)).ok(),"raw":raw})
            );
        }
        _ => panic!("unknown mode"),
    }
}
