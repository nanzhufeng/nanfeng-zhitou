#[cfg(target_os = "windows")]
fn main() {
    if probe::run().is_err() {
        eprintln!("cash recovery process rejected");
        std::process::exit(1)
    }
}
#[cfg(not(target_os = "windows"))]
fn main() {
    std::process::exit(1)
}
#[cfg(target_os = "windows")]
mod probe {
    use nanfeng_storage::{
        cash_recovery::VerifiedCashBackup,
        credentials::WindowsKeyStore,
        events::{append, audit_cash_store},
        managed::ManagedVault,
        recovery::{BackupPolicy, RecoveryCode, VerifiedBackup},
    };
    use std::{io::Read, path::PathBuf, sync::Arc};
    use zeroize::Zeroizing;
    #[path = "../cash_recovery_fixture.rs"]
    #[allow(dead_code)]
    mod fixture;
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        if args.len() != 4 {
            return Err("arguments".into());
        }
        let mode = args[0].to_str().ok_or("mode")?;
        if !["restore", "after", "read"].contains(&mode) {
            return Err("mode".into());
        }
        let root = PathBuf::from(&args[1]);
        let package = PathBuf::from(&args[2]);
        let scratch = PathBuf::from(&args[3]);
        let keys = Arc::new(WindowsKeyStore::new()?);
        let mut vault = if mode == "read" {
            ManagedVault::open(&root, keys)?
        } else {
            let mut bytes = Zeroizing::new(Vec::new());
            std::io::stdin().take(513).read_to_end(&mut bytes)?;
            if bytes.len() > 512 {
                return Err("material length".into());
            }
            let code = RecoveryCode::parse(std::str::from_utf8(&bytes)?)?;
            let catalog = fixture::catalog();
            let policy = BackupPolicy {
                data_version: 5,
                algorithm_version: 1,
                catalog: &catalog,
            };
            let backup = VerifiedCashBackup::new(VerifiedBackup::open_in(
                &package, &code, &policy, &scratch,
            )?)?;
            backup.restore_to_new(&root, keys)?
        };
        if mode == "after" {
            std::process::exit(43)
        }
        let audit = audit_cash_store(vault.database())?;
        let receipt = append(vault.database(), &fixture::command(1), || {
            panic!("restored command must already exist")
        })?;
        if receipt.sequences != vec!["1"] {
            return Err("receipt mismatch".into());
        }
        println!("{}", serde_json::to_string(&audit)?);
        Ok(())
    }
}
