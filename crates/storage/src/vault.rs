use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior};
use sha2::{Digest, Sha256};
use std::{fmt::Write, fs::OpenOptions, path::Path, time::Duration};
use zeroize::Zeroizing;

const APPLICATION_ID: i32 = 0x4e465a54;
const MIGRATION_SCHEMA:&str="CREATE TABLE __nf_schema_migrations (version INTEGER PRIMARY KEY CHECK(version > 0), name TEXT NOT NULL, checksum TEXT NOT NULL)";
pub(crate) const MANAGED_IDENTITY_SCHEMA:&str="CREATE TABLE __nf_vault_identity(singleton INTEGER PRIMARY KEY CHECK(singleton=1), vault_id TEXT NOT NULL, key_id TEXT NOT NULL, revision INTEGER NOT NULL CHECK(revision > 0))";
fn metadata_table(connection:&Connection,name:&str,expected:&str)->Result<(),VaultError>{
    let rows=connection.prepare("SELECT type,tbl_name,sql FROM sqlite_schema WHERE name=?1 LIMIT 2")?
        .query_map([name],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,Option<String>>(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if rows.len()!=1 || rows[0].0!="table" || rows[0].1!=name || rows[0].2.as_deref()!=Some(expected){
        schema_diagnostic(&format!("metadata table={} expected_sha256={:x} observed_sha256={:x} rows={}", name, Sha256::digest(expected.as_bytes()), Sha256::digest(rows.first().and_then(|r|r.2.as_deref()).unwrap_or("").as_bytes()), rows.len()));
        return Err(VaultError::MigrationMismatch)
    }
    Ok(())
}

// Only schema identifiers, counts and digests: never keys, paths, account IDs or row data.
fn schema_diagnostic(message: &str) {
    #[cfg(target_os = "android")]
    {
        #[link(name = "log")]
        unsafe extern "C" {
            fn __android_log_write(priority: libc::c_int, tag: *const libc::c_char, text: *const libc::c_char) -> libc::c_int;
        }
        if let Ok(message) = std::ffi::CString::new(message) {
            // SAFETY: both NUL-terminated strings remain alive for the synchronous call.
            unsafe { __android_log_write(6, c"NfVaultSchema".as_ptr(), message.as_ptr()); }
        }
    }
    #[cfg(not(target_os = "android"))]
    eprintln!("NfVaultSchema: {message}");
}

#[derive(thiserror::Error, Debug)]
pub enum VaultError {
    #[error("本地数据密钥不可用")]
    KeyUnavailable,
    #[error("目标已存在，不会覆盖")]
    AlreadyExists,
    #[error("数据无法打开，请检查密钥与文件")]
    InvalidVault,
    #[error("数据操作失败")]
    Database(#[from] rusqlite::Error),
    #[error("文件操作失败")]
    Io(#[from] std::io::Error),
    #[error("当前构建不具备所需的数据库加密能力")]
    EncryptionUnavailable,
    #[error("数据库版本与当前程序不兼容")]
    MigrationMismatch,
    #[error("备份或恢复尚未完成")]
    BackupIncomplete,
}

pub struct DatabaseKey(Zeroizing<[u8; 32]>);

impl DatabaseKey {
    pub(crate) fn secret_bytes(&self) -> &[u8] {
        self.0.as_ref()
    }

    pub fn from_secret(secret: &[u8]) -> Result<Self, VaultError> {
        if secret.len() != 32 {
            return Err(VaultError::KeyUnavailable);
        }
        let mut bytes = Zeroizing::new([0u8; 32]);
        bytes.copy_from_slice(secret);
        Ok(Self(bytes))
    }

    pub fn generate() -> Result<Self, VaultError> {
        let mut bytes = Zeroizing::new([0u8; 32]);
        getrandom::fill(bytes.as_mut()).map_err(|_| VaultError::KeyUnavailable)?;
        Ok(Self(bytes))
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    fn literal(&self) -> Zeroizing<String> {
        let mut value = Zeroizing::new(String::with_capacity(67));
        value.push_str("x'");
        for byte in self.0.iter() {
            write!(&mut *value, "{byte:02x}").expect("writing to string");
        }
        value.push('\'');
        value
    }
}

pub struct EncryptedDatabase {
    connection: Connection,
}

/// A complete, append-only catalog owned by the storage module, never UI input.
pub struct Migration<'a> {
    pub version: u32,
    pub name: &'a str,
    pub sql: &'a str,
}

impl EncryptedDatabase {
    /// Database primitive. The application must coordinate backup and credential
    /// recovery before invoking this; it is not a cross-store atomic operation.
    pub fn rotate_key(&mut self, new_key: &DatabaseKey) -> Result<(), VaultError> {
        self.verify_integrity()?;
        // A rekey in WAL mode leaves main-file pages encrypted with the prior
        // key until checkpoint. Require an exclusive journal-mode transition
        // before changing keys, so verification covers the rewritten file.
        let mode: String =
            self.connection
                .pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))?;
        if !mode.eq_ignore_ascii_case("delete") {
            return Err(VaultError::InvalidVault);
        }
        self.connection
            .pragma_update(None, "rekey", new_key.literal().as_str())?;
        self.verify_integrity()?;
        self.configure()
    }

    pub fn backup_to(
        &mut self,
        destination: &Path,
        backup_key: &DatabaseKey,
    ) -> Result<(), VaultError> {
        if destination.exists() {
            return Err(VaultError::AlreadyExists);
        }
        let parent = destination
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let staging = tempfile::Builder::new()
            .prefix(".nf-backup-")
            .tempfile_in(parent)?
            .into_temp_path();
        let staging_name = staging.to_str().ok_or(VaultError::BackupIncomplete)?;
        let key_literal = backup_key.literal();
        self.connection.execute(
            "ATTACH DATABASE ?1 AS nf_backup KEY ?2",
            rusqlite::params![staging_name, key_literal.as_str()],
        )?;
        let export = (|| -> Result<(), VaultError> {
            let transaction = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Deferred)?;
            transaction.query_row("SELECT sqlcipher_export('nf_backup')", [], |_| Ok(()))?;
            transaction.pragma_update(Some("nf_backup"), "application_id", APPLICATION_ID)?;
            transaction.commit()?;
            Ok(())
        })();
        let detach = self.connection.execute_batch("DETACH DATABASE nf_backup");
        export?;
        detach?;
        let check = Self::keyed_connection(&staging, backup_key)?;
        check.validate_identity()?;
        check.verify_integrity()?;
        drop(check);
        OpenOptions::new().write(true).open(&staging)?.sync_all()?;
        staging.persist_noclobber(destination).map_err(|failure| {
            if failure.error.kind() == std::io::ErrorKind::AlreadyExists {
                VaultError::AlreadyExists
            } else {
                VaultError::Io(failure.error)
            }
        })?;
        Ok(())
    }

    pub fn restore_to_new(
        backup: &Path,
        backup_key: &DatabaseKey,
        destination: &Path,
        key: &DatabaseKey,
    ) -> Result<Self, VaultError> {
        // Do not configure WAL or migrate the backup artifact. All main-database
        // statements here are reads; only the newly attached staging file is written.
        let mut source = Self::keyed_connection(backup, backup_key)?;
        source.validate_identity()?;
        source.verify_integrity()?;
        source.backup_to(destination, key)?;
        Self::open(destination, Some(key))
    }

    pub fn verify_integrity(&self) -> Result<(), VaultError> {
        let mut statement = self.connection.prepare("PRAGMA cipher_integrity_check")?;
        if statement.query([])?.next()?.is_some() {
            return Err(VaultError::InvalidVault);
        }
        let result: String = self
            .connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if result != "ok" {
            return Err(VaultError::InvalidVault);
        }
        Ok(())
    }

    pub fn migrate(&mut self, catalog: &[Migration<'_>]) -> Result<(), VaultError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let applied = checked_migrations(&transaction, catalog)?;
        for item in &catalog[applied.len()..] {
            transaction.execute_batch(item.sql)?;
            transaction.execute(
                "INSERT INTO __nf_schema_migrations(version, name, checksum) VALUES (?1, ?2, ?3)",
                rusqlite::params![
                    item.version,
                    item.name,
                    format!("{:x}", Sha256::digest(item.sql.as_bytes()))
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Read-only compatibility and actual schema fingerprint; never migrates a backup.
    pub(crate) fn schema_signature(
        &self,
        catalog: &[Migration<'_>],
    ) -> Result<(u32, String), VaultError> {
        let applied = checked_migrations(&self.connection, catalog)?;
        let mut statement = self.connection.prepare("SELECT type, name, tbl_name, sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY type, name")?;
        let objects = statement
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let bytes =
            serde_json::to_vec(&(&applied, objects)).map_err(|_| VaultError::InvalidVault)?;
        Ok((applied.len() as u32, format!("{:x}", Sha256::digest(bytes))))
    }

    pub(crate) fn verify_relations(&self) -> Result<(), VaultError> {
        if self
            .connection
            .prepare("PRAGMA foreign_key_check")?
            .query([])?
            .next()?
            .is_some()
        {
            return Err(VaultError::InvalidVault);
        }
        Ok(())
    }

    pub fn cipher_version(&self) -> Result<String, VaultError> {
        Ok(self
            .connection
            .pragma_query_value(None, "cipher_version", |row| row.get(0))?)
    }

    pub fn create(path: &Path, key: Option<&DatabaseKey>) -> Result<Self, VaultError> {
        Self::create_initialized(path, key, |_| Ok(()))
    }

    pub(crate) fn create_initialized(
        path: &Path,
        key: Option<&DatabaseKey>,
        initialize: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<()>,
    ) -> Result<Self, VaultError> {
        let key = key.ok_or(VaultError::KeyUnavailable)?;
        if path.exists() {
            return Err(VaultError::AlreadyExists);
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let staging = tempfile::Builder::new()
            .prefix(".nf-create-")
            .tempfile_in(parent)?
            .into_temp_path();
        let mut database = Self::keyed_connection(&staging, key)?;
        let transaction = database.connection.transaction()?;
        transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
        transaction.execute_batch(MIGRATION_SCHEMA)?;
        initialize(&transaction)?;
        transaction.commit()?;
        drop(database);
        OpenOptions::new().write(true).open(&staging)?.sync_all()?;
        staging.persist_noclobber(path).map_err(|failure| {
            if failure.error.kind() == std::io::ErrorKind::AlreadyExists {
                VaultError::AlreadyExists
            } else {
                VaultError::Io(failure.error)
            }
        })?;
        Self::open(path, Some(key))
    }

    pub fn open(path: &Path, key: Option<&DatabaseKey>) -> Result<Self, VaultError> {
        let key = key.ok_or(VaultError::KeyUnavailable)?;
        let database = Self::keyed_connection(path, key)?;
        database.validate_identity()?;
        database.configure()?;
        Ok(database)
    }

    fn validate_identity(&self) -> Result<(), VaultError> {
        let application_id: i32 = self
            .connection
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .map_err(|_| VaultError::InvalidVault)?;
        if application_id != APPLICATION_ID {
            return Err(VaultError::InvalidVault);
        }
        // sqlite_schema is intrinsic metadata: reject a forged VIEW before its count/query.
        metadata_table(&self.connection,"__nf_schema_migrations",MIGRATION_SCHEMA)?;
        self.connection
            .query_row("SELECT count(*) FROM __nf_schema_migrations", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|_| VaultError::InvalidVault)?;
        Ok(())
    }

    fn keyed_connection(path: &Path, key: &DatabaseKey) -> Result<Self, VaultError> {
        let connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let key_literal = key.literal();
        connection
            .pragma_update(None, "key", key_literal.as_str())
            .map_err(|_| VaultError::InvalidVault)?;
        let database = Self { connection };
        if database
            .cipher_version()
            .map_err(|_| VaultError::EncryptionUnavailable)?
            .is_empty()
        {
            return Err(VaultError::EncryptionUnavailable);
        }
        Ok(database)
    }

    fn configure(&self) -> Result<(), VaultError> {
        self.connection.busy_timeout(Duration::from_secs(5))?;
        self.connection.pragma_update(None, "foreign_keys", true)?;
        // SQLCipher 4.14's Windows warning logger allocates with sqlite3_malloc.
        // With full-memory locking enabled, a VirtualLock quota failure recurses
        // through that logger until the stack overflows (ADR-004).
        // Keep SQLCipher's default crypto-buffer sanitization on Windows.
        #[cfg(not(target_os = "windows"))]
        self.connection
            .pragma_update(None, "cipher_memory_security", true)?;
        self.connection.pragma_update(None, "journal_mode", "WAL")?;
        Ok(())
    }

    pub fn write<T>(
        &mut self,
        operation: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> Result<T, VaultError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let value = operation(&transaction)?;
        transaction.commit()?;
        Ok(value)
    }

    pub(crate) fn write_domain<T, E: From<VaultError>>(
        &mut self,
        operation: impl FnOnce(&Transaction<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(VaultError::from)?;
        let value = operation(&transaction)?;
        transaction.commit().map_err(VaultError::from)?;
        Ok(value)
    }

    pub fn read<T>(
        &self,
        query: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, VaultError> {
        Ok(query(&self.connection)?)
    }
    pub(crate) fn validate_managed_metadata(&self)->Result<(),VaultError>{
        metadata_table(&self.connection,"__nf_vault_identity",MANAGED_IDENTITY_SCHEMA)
    }
    pub(crate) fn read_domain<T, E: From<VaultError>>(
        &self,
        query: impl FnOnce(&Connection) -> Result<T, E>,
    ) -> Result<T, E> {
        query(&self.connection)
    }
}

fn checked_migrations(
    connection: &Connection,
    catalog: &[Migration<'_>],
) -> Result<Vec<(u32, String, String)>, VaultError> {
    metadata_table(connection,"__nf_schema_migrations",MIGRATION_SCHEMA)?;
    if catalog
        .iter()
        .enumerate()
        .any(|(index, item)| item.version as usize != index + 1 || item.name.is_empty())
    {
        schema_diagnostic("invalid compiled migration catalog");
        return Err(VaultError::MigrationMismatch);
    }
    let mut statement = connection
        .prepare("SELECT version, name, checksum FROM __nf_schema_migrations ORDER BY version")?;
    let applied = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, u32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if applied.len() > catalog.len() {
        schema_diagnostic(&format!("catalog ahead applied={} compiled={}", applied.len(), catalog.len()));
        return Err(VaultError::MigrationMismatch);
    }
    for (index, (version, name, checksum)) in applied.iter().enumerate() {
        let expected = &catalog[index];
        let expected_checksum = format!("{:x}", Sha256::digest(expected.sql.as_bytes()));
        if *version != expected.version
            || name != expected.name
            || (*checksum != expected_checksum
                && !crate::migration_checksum_compat::matches_released_variant(&expected_checksum, checksum))
        {
            let recorded = if checksum.len() == 64 && checksum.bytes().all(|b| b.is_ascii_hexdigit()) { checksum.as_str() } else { "invalid-digest" };
            schema_diagnostic(&format!("migration version={} expected_version={} name_matches={} expected_sha256={} recorded_sha256={}", version, expected.version, name == expected.name, expected_checksum, recorded));
            return Err(VaultError::MigrationMismatch);
        }
    }
    Ok(applied)
}
