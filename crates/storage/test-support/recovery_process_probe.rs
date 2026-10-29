//! Isolated recovery/crash fixture; never included in the application shell.
#[cfg(target_os = "windows")]
fn main() {
    if windows_probe::run().is_err() {
        eprintln!("恢复工程验证失败");
        std::process::exit(1);
    }
}
#[cfg(not(target_os = "windows"))]
fn main() {
    std::process::exit(1);
}

#[cfg(target_os = "windows")]
mod windows_probe {
    use nanfeng_storage::{
        credentials::WindowsKeyStore,
        managed::ManagedVault,
        recovery::{BackupPolicy, RecoveryCode, VerifiedBackup},
        vault::{EncryptedDatabase, Migration, VaultError},
    };
    use std::{io::Read, path::PathBuf, sync::Arc};
    use zeroize::Zeroizing;

    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        if args.len() != 4 {
            return Err("invalid fixture arguments".into());
        }
        let mode = args[0].to_str().ok_or("invalid mode")?;
        if ![
            "read",
            "restore",
            "crash-before-publish",
            "crash-after-publish",
        ]
        .contains(&mode)
        {
            return Err("invalid mode".into());
        }
        let root = PathBuf::from(&args[1]);
        let package = PathBuf::from(&args[2]);
        let scratch = PathBuf::from(&args[3]);
        let keys = Arc::new(WindowsKeyStore::new()?);
        let mut vault = if mode == "read" {
            ManagedVault::open(&root, keys)?
        } else {
            // Recovery secrets travel through an anonymous pipe, not argv,
            // environment, stdout, logs or a plaintext fixture file.
            let mut bytes = Zeroizing::new(Vec::new());
            std::io::stdin().take(513).read_to_end(&mut bytes)?;
            if bytes.len() > 512 {
                return Err("oversized material".into());
            }
            let code = RecoveryCode::parse(std::str::from_utf8(&bytes)?)?;
            let catalog = [Migration {
                version: 1,
                name: "recovery_process",
                sql: "CREATE TABLE process_recovery(amount TEXT NOT NULL, raw BLOB NOT NULL); INSERT INTO process_recovery VALUES ('9007199254740993.12345678', X'00FF1080');",
            }];
            let policy = BackupPolicy {
                data_version: 1,
                algorithm_version: 1,
                catalog: &catalog,
            };
            let verified = VerifiedBackup::open_in(&package, &code, &policy, &scratch)?;
            verified.restore_to_new(&root, keys, |db| {
                verify(db)?;
                if mode == "crash-before-publish" {
                    std::process::exit(31);
                }
                Ok(())
            })?
        };
        if mode == "crash-after-publish" {
            std::process::exit(32);
        }
        verify(vault.database())?;
        println!(
            "{}",
            serde_json::json!({"revision": vault.revision(), "verified": true})
        );
        Ok(())
    }

    fn verify(db: &EncryptedDatabase) -> Result<(), VaultError> {
        let sample: (String, Vec<u8>) = db.read(|c| {
            c.query_row("SELECT amount, raw FROM process_recovery", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
        })?;
        if sample != ("9007199254740993.12345678".into(), vec![0, 255, 16, 128]) {
            return Err(VaultError::InvalidVault);
        }
        Ok(())
    }
}
