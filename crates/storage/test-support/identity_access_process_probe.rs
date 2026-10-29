//! Independent-process local identity state probe. It never creates a real
//! account, provider credential, or network request.
#[cfg(target_os = "windows")]
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
#[cfg(not(target_os = "windows"))]
fn main() {
    std::process::exit(1)
}

#[cfg(target_os = "windows")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use nanfeng_storage::{
        credentials::{KeyId, WindowsKeyStore},
        identity_access::{audit_identity_access, read_directory, revoke_principal},
        vault::EncryptedDatabase,
    };
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 4 {
        return Err("arguments".into());
    }
    let mode = args[0].to_str().ok_or("mode")?;
    if !["read", "before", "after"].contains(&mode) {
        return Err("mode".into());
    }
    let key_id: KeyId = args[2].to_str().ok_or("key")?.parse()?;
    let principal = args[3].to_str().ok_or("principal")?;
    let key = WindowsKeyStore::new()?.load(&key_id)?;
    let mut db = EncryptedDatabase::open(std::path::Path::new(&args[1]), Some(&key))?;
    if mode == "before" {
        db.write(|tx| {
            tx.execute("INSERT INTO auth_principal_states(principal,revision,state,changed_ms) VALUES(?1,2,'revoked',101)", [principal])?;
            std::process::exit(91)
        })?;
    }
    if mode == "after" {
        revoke_principal(&mut db, principal, 1, 101)?;
        std::process::exit(92)
    }
    let directory = read_directory(&db)?;
    let status = directory.status(principal)?;
    println!(
        "{}",
        serde_json::json!({"state": match status.state { nanfeng_core::auth::PrincipalState::Active=>"active", nanfeng_core::auth::PrincipalState::Revoked=>"revoked" }, "audit":audit_identity_access(&db)?})
    );
    Ok(())
}
