//! Isolated synthetic database only; credentials are addressed by a random key ID.
#[cfg(target_os = "windows")]
fn main() {
    if run().is_err() {
        eprintln!("identity process rejected");
        std::process::exit(1)
    }
}
#[cfg(not(target_os = "windows"))]
fn main() {
    std::process::exit(1)
}
#[cfg(target_os = "windows")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use nanfeng_core::securities::*;
    use nanfeng_storage::{
        credentials::{KeyId, WindowsKeyStore},
        events::audit_cash_store,
        securities::*,
        vault::EncryptedDatabase,
    };
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err("arguments".into());
    }
    let mode = args[0].to_str().ok_or("mode")?;
    if ![
        "read",
        "before",
        "after",
        "retry",
        "review-before",
        "review-after",
    ]
    .contains(&mode)
    {
        return Err("mode".into());
    }
    let key_id: KeyId = args[2].to_str().ok_or("id")?.parse()?;
    let key = WindowsKeyStore::new()?.load(&key_id)?;
    let mut db = EncryptedDatabase::open(std::path::Path::new(&args[1]), Some(&key))?;
    let id = |n: u32| format!("{n:032x}");
    let book = read_book(&db, &id(900))?;
    if mode == "before" {
        db.write(|tx| {
            tx.execute("INSERT INTO listing_versions SELECT catalog,listing,3,evidence,'fixture revision',400 FROM listing_versions WHERE revision=2",[])?;
            tx.execute("INSERT INTO listing_periods SELECT catalog,listing,3,ordinal,symbol,from_ms,to_ms FROM listing_periods WHERE revision=2",[])?;
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM listing_versions",[],|r|r.get::<_,i64>(0))?,3);
            std::process::exit(71)
        })?;
    }
    if mode == "after" || mode == "retry" {
        let mut next = book.listing_version(&id(920), 2).ok_or("listing")?.clone();
        next.revision = 3;
        next.reason = "fixture revision".into();
        next.recorded_ms = 400;
        save_listing(&mut db, next)?;
        if mode == "after" {
            std::process::exit(72)
        }
    }
    if mode == "review-before" {
        db.write(|tx| {
            tx.execute("INSERT INTO identity_mappings SELECT catalog,id,3,left_id,right_id,relation,evidence,confidence,'revoked',reviewer,'fixture revocation',400,created_ms FROM identity_mappings WHERE revision=2",[])?;
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM identity_mappings",[],|r|r.get::<_,i64>(0))?,3);
            std::process::exit(74)
        })?;
    }
    if mode == "review-after" {
        let m = book.mapping(&id(930)).ok_or("mapping")?.review(
            2,
            MappingState::Revoked,
            ManualDecision {
                reviewer: id(940),
                reason: "fixture revocation".into(),
                recorded_ms: 400,
            },
        )?;
        save_mapping(&mut db, m)?;
        std::process::exit(73)
    }
    println!(
        "{}",
        serde_json::json!({"identity":read_book(&db,&id(900))?.snapshot(),"audit":audit_cash_store(&db)?})
    );
    Ok(())
}
