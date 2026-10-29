#[path = "action_application_fixture.rs"]
mod fixture;
use nanfeng_storage::{
    action_application as store,
    vault::{DatabaseKey, EncryptedDatabase},
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mode = &args[1];
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[2]),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    let context = fixture::request().scope.context;
    let q = if store::load_record(&db, &context, &fixture::id(19701)).is_ok() {
        fixture::revoked_request()
    } else {
        fixture::current_request()
    };
    match mode.as_str() {
        "apply-before" | "apply-after" => {
            let c = fixture::apply_command(&db);
            store::apply_with_checkpoint(&mut db, &c, &fixture::human(), || {
                if mode == "apply-before" {
                    std::process::exit(161)
                }
            })
            .unwrap();
            std::process::exit(162);
        }
        "snapshot" => {
            let c = fixture::snapshot_command(&db, &q, 1);
            store::save_snapshot(&mut db, &c, &fixture::human()).unwrap();
        }
        "cache-before" | "cache-after" => {
            store::refresh_with_checkpoint(&mut db, &fixture::id(19650), &q, || {
                if mode == "cache-before" {
                    std::process::exit(163)
                }
            })
            .unwrap();
            std::process::exit(164);
        }
        "revoke-before" | "revoke-after" => {
            store::revoke_with_checkpoint(
                &mut db,
                &fixture::revoke_command(),
                &fixture::human(),
                || {
                    if mode == "revoke-before" {
                        std::process::exit(165)
                    }
                },
            )
            .unwrap();
            std::process::exit(166);
        }
        "damage-cache" => {
            db.write(|tx| tx.execute("UPDATE action_projection_cache SET body_sha256='bad'", []))
                .unwrap();
            std::process::exit(167);
        }
        "inspect" => {
            let raw: Option<(Vec<u8>, String)> = db
                .read(|cn| {
                    use rusqlite::OptionalExtension;
                    cn.query_row(
                        "SELECT body_json,body_sha256 FROM action_projection_cache",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                })
                .unwrap();
            println!(
                "{}",
                serde_json::json!({"counts":fixture::counts(&db),"current":store::inspect(&db,&q).unwrap(),"old":store::load_snapshot(&db,&context,&fixture::id(19601)).ok(),"application":store::load_record(&db,&context,&fixture::id(19401)).ok(),"revocation":store::load_record(&db,&context,&fixture::id(19701)).ok(),"cache":store::load_cache(&db,&context,&fixture::id(19650)).ok(),"raw":raw})
            );
        }
        _ => panic!("unknown mode"),
    }
}
