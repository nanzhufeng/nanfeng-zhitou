//! Owns the active encrypted generation and its process lease.
use crate::{
    credentials::{CredentialError, KeyId, KeyRepository},
    vault::{DatabaseKey, EncryptedDatabase, VaultError},
};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(thiserror::Error, Debug)]
pub enum ManagedVaultError {
    #[error("数据目录尚未完成初始化")]
    Uninitialized,
    #[error("数据目录已存在，不会覆盖")]
    AlreadyExists,
    #[error("该数据目录正在由另一个程序使用")]
    InUse,
    #[error("数据目录记录损坏或版本不兼容")]
    InvalidHead,
    #[error("该恢复目标尚未完成校验与发布，请保留并使用新的恢复目录")]
    RecoveryIncomplete,
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Credential(#[from] CredentialError),
    #[error("本地文件操作失败")]
    Io(#[from] std::io::Error),
}

pub struct ManagedVault<K: KeyRepository> {
    database: EncryptedDatabase,
    keys: Arc<K>,
    root: PathBuf,
    head: Head,
    // Fields drop in declaration order: release the lease after the connection.
    _lease: File,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    format_version: u32,
    revision: u64,
    vault_id: KeyId,
    key_id: KeyId,
}

impl<K: KeyRepository> ManagedVault<K> {
    pub fn create(root: &Path, keys: Arc<K>) -> Result<Self, ManagedVaultError> {
        fs::create_dir(root).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                ManagedVaultError::AlreadyExists
            } else {
                error.into()
            }
        })?;
        let lease = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(root.join(".lease"))?;
        acquire(&lease)?;
        fs::create_dir(root.join("heads"))?;
        let head = Head {
            format_version: 1,
            revision: 1,
            vault_id: KeyId::generate()?,
            key_id: KeyId::generate()?,
        };
        write_record(root, &root.join("initializing.json"), &head)?;
        let key = keys.create_random(&head.key_id)?;
        Self::finish_initialization(root, keys, lease, head, key)
    }

    fn finish_initialization(
        root: &Path,
        keys: Arc<K>,
        lease: File,
        head: Head,
        key: DatabaseKey,
    ) -> Result<Self, ManagedVaultError> {
        let path = database_path(root, &head);
        if !path.exists() {
            drop(EncryptedDatabase::create_initialized(
                &path,
                Some(&key),
                |tx| {
                    tx.execute_batch(crate::vault::MANAGED_IDENTITY_SCHEMA)?;
                    tx.execute(
                        "INSERT INTO __nf_vault_identity VALUES (1, ?1, ?2, ?3)",
                        rusqlite::params![
                            head.vault_id.to_string(),
                            head.key_id.to_string(),
                            head.revision as i64
                        ],
                    )?;
                    Ok(())
                },
            )?);
        }
        drop(key);
        let database = EncryptedDatabase::open(&path, Some(&keys.load(&head.key_id)?))?;
        verify_head(&database, &head)?;
        publish_head(root, &head)?;
        mark_initialized(root, &head)?;
        Ok(Self {
            database,
            keys,
            root: root.to_owned(),
            head,
            _lease: lease,
        })
    }

    pub fn open(root: &Path, keys: Arc<K>) -> Result<Self, ManagedVaultError> {
        let lease = OpenOptions::new()
            .read(true)
            .write(true)
            .open(root.join(".lease"))?;
        acquire(&lease)?;
        let head = match latest_head(root) {
            Ok(head) => head,
            Err(ManagedVaultError::Uninitialized) => {
                if root.join("restore-candidate.json").exists() {
                    return Err(ManagedVaultError::RecoveryIncomplete);
                }
                if root.join("initialized.json").exists() {
                    return Err(ManagedVaultError::InvalidHead);
                }
                let head = read_record(&root.join("initializing.json"), 1)?;
                // An initialization record cannot supersede later generations.
                // If publication records were lost, require explicit recovery
                // instead of silently selecting (or recreating) generation one.
                let expected = database_path(root, &head);
                for entry in fs::read_dir(root)? {
                    let path = entry?.path();
                    if path.extension().and_then(|value| value.to_str()) == Some("db")
                        && path != expected
                    {
                        return Err(ManagedVaultError::InvalidHead);
                    }
                }
                let key = match keys.load(&head.key_id) {
                    Ok(key) => key,
                    Err(CredentialError::Missing) if !database_path(root, &head).exists() => {
                        keys.create_random(&head.key_id)?
                    }
                    Err(error) => return Err(error.into()),
                };
                return Self::finish_initialization(root, keys, lease, head, key);
            }
            Err(error) => return Err(error),
        };
        let key = keys.load(&head.key_id)?;
        let database = EncryptedDatabase::open(&database_path(root, &head), Some(&key))?;
        verify_head(&database, &head)?;
        mark_initialized(root, &head)?;
        Ok(Self {
            database,
            keys,
            root: root.to_owned(),
            head,
            _lease: lease,
        })
    }

    pub fn database(&mut self) -> &mut EncryptedDatabase {
        &mut self.database
    }

    pub fn revision(&self) -> u64 {
        self.head.revision
    }

    pub(crate) fn source_identity(&self) -> String {
        format!("{}#{}", self.root.display(), self.head.vault_id)
    }

    pub fn create_recovery_backup(
        &mut self,
        destination: &Path,
        policy: &crate::recovery::BackupPolicy<'_, '_>,
    ) -> Result<
        (
            crate::recovery::BackupManifest,
            crate::recovery::RecoveryCode,
        ),
        crate::recovery::RecoveryError,
    > {
        verify_head(&self.database, &self.head)?;
        crate::recovery::create_backup(
            &mut self.database,
            destination,
            self.head.vault_id.clone(),
            self.head.revision,
            policy,
        )
    }

    /// Only a fully verified portable backup may enter this path. A failed new
    /// root remains unpublished; normal open cannot resume it as a blank vault.
    pub(crate) fn restore_verified(
        root: &Path,
        keys: Arc<K>,
        source: &mut EncryptedDatabase,
        verify: impl FnOnce(&EncryptedDatabase) -> Result<(), VaultError>,
    ) -> Result<Self, ManagedVaultError> {
        fs::create_dir(root).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                ManagedVaultError::AlreadyExists
            } else {
                error.into()
            }
        })?;
        let lease = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(root.join(".lease"))?;
        acquire(&lease)?;
        fs::create_dir(root.join("heads"))?;
        let head = Head {
            format_version: 1,
            revision: 1,
            vault_id: KeyId::generate()?,
            key_id: KeyId::generate()?,
        };
        // Intentionally NOT initializing.json: an interrupted recovery must
        // never be treated as an incomplete empty-vault initialization.
        write_record(root, &root.join("restore-candidate.json"), &head)?;
        let key = keys.create_random(&head.key_id)?;
        let path = database_path(root, &head);
        source.backup_to(&path, &key)?;
        let mut candidate = EncryptedDatabase::open(&path, Some(&key))?;
        candidate.write(|tx| {
            let changed = tx.execute("UPDATE __nf_vault_identity SET vault_id=?1, key_id=?2, revision=1 WHERE singleton=1",
                rusqlite::params![head.vault_id.to_string(), head.key_id.to_string()])?;
            if changed != 1 { return Err(rusqlite::Error::InvalidQuery); }
            Ok(())
        })?;
        drop(candidate);
        drop(key);
        let candidate = EncryptedDatabase::open(&path, Some(&keys.load(&head.key_id)?))?;
        verify_head(&candidate, &head)?;
        candidate.verify_integrity()?;
        candidate.verify_relations()?;
        verify(&candidate)?;
        // Recheck after the domain reader; it must not leave invalid data.
        candidate.verify_integrity()?;
        candidate.verify_relations()?;
        verify_head(&candidate, &head)?;
        mark_initialized(root, &head)?;
        publish_head(root, &head)?;
        Ok(Self {
            database: candidate,
            keys,
            root: root.to_owned(),
            head,
            _lease: lease,
        })
    }

    /// Publish a new encrypted generation only after its persisted key and data
    /// have been reopened and verified. Older generations remain recoverable.
    pub fn rotate_key(&mut self) -> Result<(), ManagedVaultError> {
        let revision = self
            .head
            .revision
            .checked_add(1)
            .filter(|value| *value <= i64::MAX as u64)
            .ok_or(ManagedVaultError::InvalidHead)?;
        let head = Head {
            format_version: 1,
            revision,
            vault_id: self.head.vault_id.clone(),
            key_id: KeyId::generate()?,
        };
        let key = self.keys.create_random(&head.key_id)?;
        let path = database_path(&self.root, &head);
        self.database.backup_to(&path, &key)?;
        let mut candidate = EncryptedDatabase::open(&path, Some(&key))?;
        candidate.write(|tx| {
            tx.execute(
                "UPDATE __nf_vault_identity SET key_id=?1, revision=?2 WHERE singleton=1",
                rusqlite::params![head.key_id.to_string(), head.revision as i64],
            )
        })?;
        drop(candidate);
        drop(key);
        let candidate = EncryptedDatabase::open(&path, Some(&self.keys.load(&head.key_id)?))?;
        candidate.verify_integrity()?;
        verify_head(&candidate, &head)?;
        publish_head(&self.root, &head)?;
        self.database = candidate;
        self.head = head;
        Ok(())
    }
}

fn acquire(lease: &File) -> Result<(), ManagedVaultError> {
    #[cfg(target_os = "android")]
    {
        use std::os::fd::AsRawFd;
        // Rust 1.97 std File::try_lock returns Unsupported on Android.
        // SAFETY: the borrowed File keeps this descriptor valid for the call.
        // flock does not retain memory or transfer descriptor ownership.
        if unsafe { libc::flock(lease.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(());
        }
        let error = std::io::Error::last_os_error();
        if error.kind() == std::io::ErrorKind::WouldBlock {
            Err(ManagedVaultError::InUse)
        } else {
            Err(ManagedVaultError::Io(error))
        }
    }
    #[cfg(not(target_os = "android"))]
    lease.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => ManagedVaultError::InUse,
        std::fs::TryLockError::Error(error) => ManagedVaultError::Io(error),
    })
}

fn database_path(root: &Path, head: &Head) -> PathBuf {
    root.join(format!("data-{}.db", head.key_id))
}

fn verify_head(database: &EncryptedDatabase, head: &Head) -> Result<(), ManagedVaultError> {
    database.validate_managed_metadata()?;
    let stored: (String, String, i64) = database.read(|conn| {
        conn.query_row(
            "SELECT vault_id, key_id, revision FROM __nf_vault_identity WHERE singleton=1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
    })?;
    if stored
        != (
            head.vault_id.to_string(),
            head.key_id.to_string(),
            head.revision as i64,
        )
    {
        return Err(ManagedVaultError::InvalidHead);
    }
    Ok(())
}

fn latest_head(root: &Path) -> Result<Head, ManagedVaultError> {
    let mut latest: Option<(u64, PathBuf)> = None;
    for entry in fs::read_dir(root.join("heads"))? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or(ManagedVaultError::InvalidHead)?;
        if stem.len() != 20 || !stem.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ManagedVaultError::InvalidHead);
        }
        let revision: u64 = stem.parse().map_err(|_| ManagedVaultError::InvalidHead)?;
        if latest
            .as_ref()
            .is_none_or(|(previous, _)| revision > *previous)
        {
            latest = Some((revision, path));
        }
    }
    let (revision, path) = latest.ok_or(ManagedVaultError::Uninitialized)?;
    read_record(&path, revision)
}

fn read_record(path: &Path, revision: u64) -> Result<Head, ManagedVaultError> {
    let mut bytes = Vec::new();
    File::open(path)?.take(16_385).read_to_end(&mut bytes)?;
    if bytes.len() > 16_384 {
        return Err(ManagedVaultError::InvalidHead);
    }
    let head: Head = serde_json::from_slice(&bytes).map_err(|_| ManagedVaultError::InvalidHead)?;
    if head.format_version != 1
        || head.revision != revision
        || revision == 0
        || revision > i64::MAX as u64
    {
        return Err(ManagedVaultError::InvalidHead);
    }
    Ok(head)
}

fn publish_head(root: &Path, head: &Head) -> Result<(), ManagedVaultError> {
    let directory = root.join("heads");
    write_record(
        &directory,
        &directory.join(format!("{:020}.json", head.revision)),
        head,
    )
}

fn mark_initialized(root: &Path, head: &Head) -> Result<(), ManagedVaultError> {
    let path = root.join("initialized.json");
    if !path.exists() {
        write_record(root, &path, head)?;
    }
    Ok(())
}

fn write_record(
    directory: &Path,
    destination: &Path,
    head: &Head,
) -> Result<(), ManagedVaultError> {
    let mut staging = tempfile::Builder::new()
        .prefix(".publish-")
        .tempfile_in(directory)?;
    let encoded = serde_json::to_vec(head).map_err(|_| ManagedVaultError::InvalidHead)?;
    staging.write_all(&encoded)?;
    staging.as_file().sync_all()?;
    staging
        .persist_noclobber(destination)
        .map_err(|error| ManagedVaultError::Io(error.error))?;
    Ok(())
}
