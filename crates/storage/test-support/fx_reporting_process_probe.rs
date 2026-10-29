#[path = "fx_reporting_fixture.rs"]
mod fixture;
use nanfeng_storage::{
    fx_reporting as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mode = &args[1];
    let path_mode = mode.starts_with("path-");
    let action = mode.strip_prefix("path-").unwrap_or(mode);
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[2]),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    let q = if path_mode {
        fixture::path_request()
    } else {
        fixture::request()
    };
    match action {
        "context-before" | "context-after" => {
            store::save_context_with_checkpoint(
                &mut db,
                &fixture::shanghai_fx().contexts[0],
                &fixture::human(),
                || {
                    if action == "context-before" {
                        std::process::exit(171)
                    }
                },
            )
            .unwrap();
            std::process::exit(172)
        }
        "snapshot-before" | "snapshot-after" => {
            let c = fixture::command(&db, &q, 22700);
            store::save_snapshot_with_checkpoint(&mut db, &c, &fixture::human(), || {
                if action == "snapshot-before" {
                    std::process::exit(173)
                }
            })
            .unwrap();
            std::process::exit(174)
        }
        "cache-before" | "cache-after" => {
            store::refresh_with_checkpoint(&mut db, &fixture::id(22750), &q, || {
                if action == "cache-before" {
                    std::process::exit(175)
                }
            })
            .unwrap();
            std::process::exit(176)
        }
        "late" => {
            if path_mode {
                fixture::late_path_conflict(&mut db);
            } else {
                fixture::late(&mut db);
            }
            std::process::exit(177)
        }
        "damage-cache" => {
            db.write(|tx| tx.execute("UPDATE fx_reporting_cache SET body_sha256='bad'", []))
                .unwrap();
            std::process::exit(178)
        }
        "inspect" => {
            let raw: Option<(Vec<u8>, String)> = db
                .read(|cn| {
                    use rusqlite::OptionalExtension;
                    cn.query_row(
                        "SELECT body_json,body_sha256 FROM fx_reporting_cache",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                })
                .unwrap();
            println!(
                "{}",
                serde_json::json!({"counts":fixture::counts(&db),"current":store::inspect(&db,&q).unwrap(),"old":store::load_snapshot(&db,&q.owner,&fixture::id(22700)).ok(),"cache":store::load_cache(&db,&q.owner,&fixture::id(22750)).ok(),"raw":raw})
            );
        }
        _ => panic!("unknown mode"),
    }
}
