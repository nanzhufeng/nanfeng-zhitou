//! Process-crash fixture, never included in the desktop application.
#[cfg(target_os = "windows")]
fn main() {
    if let Err(error) = windows_probe::run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("This fixture requires the Windows credential adapter.");
    std::process::exit(1);
}

#[cfg(target_os = "windows")]
mod windows_probe {
    use nanfeng_storage::{
        credentials::{CredentialError, KeyId, KeyRepository, WindowsKeyStore},
        managed::ManagedVault,
        vault::DatabaseKey,
    };
    use std::{
        path::PathBuf,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    struct ProbeKeys {
        inner: WindowsKeyStore,
        crash_before_publish: bool,
        reads: AtomicUsize,
    }
    impl KeyRepository for ProbeKeys {
        fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            self.inner.create_random(id)
        }
        fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            if self.crash_before_publish && self.reads.fetch_add(1, Ordering::SeqCst) == 1 {
                std::process::exit(24);
            }
            self.inner.load(id)
        }
    }

    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let mut args = std::env::args_os().skip(1);
        let mode = args
            .next()
            .ok_or("missing mode")?
            .to_str()
            .ok_or("invalid mode")?
            .to_owned();
        let root = PathBuf::from(args.next().ok_or("missing isolated directory")?);
        let keys = Arc::new(ProbeKeys {
            inner: WindowsKeyStore::new()?,
            crash_before_publish: mode == "crash-before-publish",
            reads: AtomicUsize::new(0),
        });
        let mut vault = if mode == "create" {
            ManagedVault::create(&root, keys)?
        } else {
            ManagedVault::open(&root, keys)?
        };
        match mode.as_str() {
            "create" => {
                vault.database().write(|tx| tx.execute_batch("CREATE TABLE process_sample(amount TEXT NOT NULL); INSERT INTO process_sample VALUES ('9007199254740993.12345678');"))?;
            }
            "read" => {}
            "crash-write" => {
                vault
                    .database()
                    .write(|tx| tx.execute("UPDATE process_sample SET amount='272.50'", []))?;
                // Intentional abrupt exit: skip Drop/checkpoint and release handles via the OS.
                std::process::exit(23);
            }
            "rotate" | "crash-before-publish" | "crash-after-publish" => {
                vault.rotate_key()?;
                if mode == "crash-after-publish" {
                    std::process::exit(25);
                }
            }
            _ => return Err("unsupported fixture mode".into()),
        }
        let amount: String = vault.database().read(|conn| {
            conn.query_row("SELECT amount FROM process_sample", [], |row| row.get(0))
        })?;
        println!(
            "{}",
            serde_json::json!({"revision":vault.revision(), "amount":amount})
        );
        Ok(())
    }
}
