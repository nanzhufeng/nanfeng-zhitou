#[path = "portfolio_returns_fixture.rs"]
mod fixture;
use nanfeng_storage::{
    portfolio_returns as store,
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
    let fee_tax = mode.starts_with("fee-");
    let mode = mode.strip_prefix("fee-").unwrap_or(mode);
    let cross_day = mode.starts_with("cross-");
    let revised = mode.starts_with("revised-");
    let action = mode
        .strip_prefix("cross-")
        .or_else(|| mode.strip_prefix("revised-"))
        .unwrap_or(mode);
    let q = if fee_tax && revised {
        fixture::fee_tax_revised_request()
    } else if fee_tax {
        fixture::fee_tax_request()
    } else if revised {
        fixture::revised_request()
    } else if cross_day {
        fixture::cross_day_request()
    } else {
        fixture::request()
    };
    match action {
        "transfer-before" | "transfer-after" => {
            let c = if fee_tax {
                fixture::fee_tax_transfer_command(&db)
            } else if cross_day {
                fixture::cross_day_transfer_command(&db)
            } else {
                fixture::transfer_command(&db)
            };
            store::confirm_transfer_with_checkpoint(&mut db, &c, &fixture::human(), || {
                if action == "transfer-before" {
                    std::process::exit(191)
                }
            })
            .unwrap();
            std::process::exit(192)
        }
        "revision-before" | "revision-after" => {
            let c = if fee_tax {
                fixture::fee_tax_revision_command(&db)
            } else {
                fixture::revision_command(&db)
            };
            store::confirm_transfer_revision_with_checkpoint(
                &mut db,
                &c,
                &fixture::human(),
                || {
                    if action == "revision-before" {
                        std::process::exit(200)
                    }
                },
            )
            .unwrap();
            std::process::exit(201)
        }
        "snapshot-before" | "snapshot-after" => {
            let c = fixture::command(&db, &q, 51400);
            store::save_snapshot_with_checkpoint(&mut db, &c, &fixture::human(), || {
                if action == "snapshot-before" {
                    std::process::exit(193)
                }
            })
            .unwrap();
            std::process::exit(194)
        }
        "cache-before" | "cache-after" => {
            store::refresh_with_checkpoint(&mut db, &fixture::id(51450), &q, || {
                if action == "cache-before" {
                    std::process::exit(195)
                }
            })
            .unwrap();
            std::process::exit(196)
        }
        "account" => {
            fixture::append_account(&mut db);
            std::process::exit(197)
        }
        "fx" => {
            fixture::late_fx(&mut db);
            std::process::exit(198)
        }
        "damage" => {
            db.write(|tx| tx.execute("UPDATE portfolio_return_cache SET body_sha256='bad'", []))
                .unwrap();
            std::process::exit(199)
        }
        "inspect" => {
            let raw: Option<(Vec<u8>, String)> = db
                .read(|cn| {
                    use rusqlite::OptionalExtension;
                    cn.query_row(
                        "SELECT body_json,body_sha256 FROM portfolio_return_cache",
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
                serde_json::json!({"counts":fixture::counts(&db),"accounts":accounts,"current":store::inspect(&db,&q).unwrap(),"approval":store::load_transfer(&db,&q.portfolio.owner,&fixture::id(51300)).ok(),"revision":store::load_transfer_revision(&db,&q.portfolio.owner,&fixture::id(51310)).ok(),"old":store::load_snapshot(&db,&q.portfolio.owner,&fixture::id(51400)).ok(),"cache":store::load_cache(&db,&q.portfolio.owner,&fixture::id(51450)).ok(),"raw":raw})
            );
        }
        _ => panic!("unknown mode"),
    }
}
