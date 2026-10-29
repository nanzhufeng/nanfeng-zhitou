//! Portable SQLCipher snapshots. Recovery material is a separate random secret,
//! never an export of a platform credential and never a substitute for one.
use crate::{
    credentials::{CredentialError, KeyId, KeyRepository},
    managed::{ManagedVault, ManagedVaultError},
    vault::{DatabaseKey, EncryptedDatabase, Migration, VaultError},
};
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"NFZBKP01";
const MAX_MANIFEST: u64 = 16_384;
// A deliberate V00 bound, not a compression ratio or an unlimited allocation.
const MAX_PACKAGE: u64 = 2 * 1024 * 1024 * 1024;
const PROFILE: &str = "sqlcipher-4-raw256-defaults-v1";

#[derive(Debug, thiserror::Error)]
pub enum RecoveryError {
    #[error("恢复材料的格式或校验不正确")]
    InvalidCode,
    #[error("备份格式、完整性或来源校验未通过")]
    InvalidPackage,
    #[error("备份版本与当前程序不兼容")]
    Incompatible,
    #[error("目标已存在，不会覆盖")]
    AlreadyExists,
    #[error("本地备份文件操作失败")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Managed(#[from] ManagedVaultError),
    #[error(transparent)]
    Credential(#[from] CredentialError),
}

/// Versions are supplied by the owning application, never inferred from a file
/// name. Older schema prefixes are readable; this API never applies migrations.
pub struct BackupPolicy<'a, 'sql> {
    pub data_version: u32,
    pub algorithm_version: u32,
    pub catalog: &'a [Migration<'sql>],
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupManifest {
    pub format_version: u32,
    pub backup_id: KeyId,
    pub source_vault_id: KeyId,
    pub source_revision: u64,
    pub created_at_ms: u64,
    pub data_version: u32,
    pub algorithm_version: u32,
    pub schema_version: u32,
    pub schema_sha256: String,
    pub encryption_profile: String,
    pub cipher_version: String,
    pub encrypted_bytes: u64,
    pub encrypted_sha256: String,
}

/// Deliberately has no Debug, Display, Clone or serde implementations. The
/// caller explicitly requests a zeroizing string for a protected user handoff.
pub struct RecoveryCode {
    backup_id: KeyId,
    key: DatabaseKey,
    package_sha256: [u8; 32],
}

impl RecoveryCode {
    pub fn expose(&self) -> Zeroizing<String> {
        let mut value = Zeroizing::new(format!("NFZR1-{}-", self.backup_id));
        for byte in self.key.secret_bytes() {
            write!(&mut *value, "{byte:02x}").expect("writing to string");
        }
        write!(&mut *value, "-{}", hex(&self.package_sha256)).expect("writing to string");
        let checksum = Sha256::digest(value.as_bytes());
        write!(&mut *value, "-{}", hex(&checksum[..4])).expect("writing to string");
        value
    }

    pub fn parse(value: &str) -> Result<Self, RecoveryError> {
        // Only surrounding whitespace may be ignored; no ambiguity/case repair.
        let value = value.trim();
        if value.len() != 177 {
            return Err(RecoveryError::InvalidCode);
        }
        let fields: Vec<_> = value.split('-').collect();
        if fields.len() != 5 || fields[0] != "NFZR1" {
            return Err(RecoveryError::InvalidCode);
        }
        let (body, checksum) = value.rsplit_once('-').ok_or(RecoveryError::InvalidCode)?;
        if hex(&Sha256::digest(body.as_bytes())[..4]) != checksum {
            return Err(RecoveryError::InvalidCode);
        }
        let backup_id = fields[1].parse().map_err(|_| RecoveryError::InvalidCode)?;
        let secret = Zeroizing::new(decode_hex::<32>(fields[2]).ok_or(RecoveryError::InvalidCode)?);
        let package_sha256 = decode_hex::<32>(fields[3]).ok_or(RecoveryError::InvalidCode)?;
        Ok(Self {
            backup_id,
            key: DatabaseKey::from_secret(secret.as_ref())?,
            package_sha256,
        })
    }
}

/// Owns an isolated encrypted copy and an open, verified database. Drop order
/// closes SQLCipher before removing the temporary files (including on Windows).
pub struct VerifiedBackup {
    database: EncryptedDatabase,
    manifest: BackupManifest,
    _directory: tempfile::TempDir,
}

/// Header-only preview of a frozen encrypted file. This is NOT authenticated
/// source evidence until verify succeeds with independently supplied material.
pub struct BackupPreview {
    frozen: tempfile::NamedTempFile,
    manifest: BackupManifest,
}

impl BackupPreview {
    pub fn read_from(
        input: &mut impl Read,
        policy: &BackupPolicy<'_, '_>,
        staging_parent: &Path,
    ) -> Result<Self, RecoveryError> {
        let mut frozen = tempfile::Builder::new()
            .prefix("nf-preview-")
            .tempfile_in(staging_parent)?;
        let (length, _) = copy_hashed(input, &mut frozen, MAX_PACKAGE)?;
        frozen.seek(SeekFrom::Start(0))?;
        let manifest = read_manifest(&mut frozen, length, policy)?;
        Ok(Self { frozen, manifest })
    }

    pub fn unverified_manifest(&self) -> &BackupManifest {
        &self.manifest
    }

    pub fn verify(
        &self,
        code: &RecoveryCode,
        policy: &BackupPolicy<'_, '_>,
        staging_parent: &Path,
    ) -> Result<VerifiedBackup, RecoveryError> {
        VerifiedBackup::open_in(self.frozen.path(), code, policy, staging_parent)
    }
}

impl VerifiedBackup {
    pub fn open(
        path: &Path,
        code: &RecoveryCode,
        policy: &BackupPolicy<'_, '_>,
    ) -> Result<Self, RecoveryError> {
        Self::open_in(path, code, policy, &std::env::temp_dir())
    }

    /// Allows the application to keep interrupted encrypted staging artifacts
    /// within its own workspace; filenames inside the container are never used.
    pub fn open_in(
        path: &Path,
        code: &RecoveryCode,
        policy: &BackupPolicy<'_, '_>,
        staging_parent: &Path,
    ) -> Result<Self, RecoveryError> {
        if !fs::symlink_metadata(path)?.file_type().is_file() {
            return Err(RecoveryError::InvalidPackage);
        }
        let mut input = File::open(path)?;
        if !input.metadata()?.is_file() || input.metadata()?.len() > MAX_PACKAGE {
            return Err(RecoveryError::InvalidPackage);
        }
        let directory = tempfile::Builder::new()
            .prefix("nf-recovery-")
            .tempdir_in(staging_parent)?;
        // Freeze one bounded read. Subsequent validation never reopens the
        // caller's file and cannot mix two revisions of a replaced package.
        let mut frozen = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(directory.path().join("package"))?;
        let (length, digest) = copy_hashed(&mut input, &mut frozen, MAX_PACKAGE)?;
        if digest != code.package_sha256 {
            return Err(RecoveryError::InvalidPackage);
        }
        frozen.seek(SeekFrom::Start(0))?;
        let manifest = read_manifest(&mut frozen, length, policy)?;
        if manifest.backup_id != code.backup_id {
            return Err(RecoveryError::InvalidPackage);
        }
        let path = directory.path().join("snapshot.db");
        let mut output = File::options().write(true).create_new(true).open(&path)?;
        let (payload_size, payload_hash) = copy_hashed(&mut frozen, &mut output, MAX_PACKAGE)?;
        if payload_size != manifest.encrypted_bytes
            || hex(&payload_hash) != manifest.encrypted_sha256
        {
            return Err(RecoveryError::InvalidPackage);
        }
        drop(output);
        let database = EncryptedDatabase::open(&path, Some(&code.key))?;
        database.verify_integrity()?;
        database.verify_relations()?;
        if database.schema_signature(policy.catalog)?
            != (manifest.schema_version, manifest.schema_sha256.clone())
        {
            return Err(RecoveryError::InvalidPackage);
        }
        database.validate_managed_metadata()?;
        let (vault_id, revision, key_id, count): (String, i64, String, i64) = database.read(|c| {
            c.query_row("SELECT vault_id, revision, key_id, (SELECT count(*) FROM __nf_vault_identity) FROM __nf_vault_identity WHERE singleton=1", [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        })?;
        if vault_id != manifest.source_vault_id.to_string()
            || revision != manifest.source_revision as i64
            || count != 1
            || key_id.parse::<KeyId>().is_err()
        {
            return Err(RecoveryError::InvalidPackage);
        }
        Ok(Self {
            database,
            manifest,
            _directory: directory,
        })
    }

    pub fn manifest(&self) -> &BackupManifest {
        &self.manifest
    }

    pub(crate) fn validate_domain<T>(
        &self,
        reader: impl FnOnce(&EncryptedDatabase) -> Result<T, VaultError>,
    ) -> Result<T, VaultError> {
        reader(&self.database)
    }

    /// The domain reader must reconcile all expected data before publication.
    /// The destination must not exist, even as an empty directory.
    pub fn restore_to_new<K: KeyRepository>(
        mut self,
        root: &Path,
        keys: Arc<K>,
        verify: impl FnOnce(&EncryptedDatabase) -> Result<(), VaultError>,
    ) -> Result<ManagedVault<K>, RecoveryError> {
        Ok(ManagedVault::restore_verified(
            root,
            keys,
            &mut self.database,
            verify,
        )?)
    }
}

fn read_manifest(
    input: &mut impl Read,
    length: u64,
    policy: &BackupPolicy<'_, '_>,
) -> Result<BackupManifest, RecoveryError> {
    let mut magic = [0; 8];
    input.read_exact(&mut magic)?;
    let mut size = [0; 4];
    input.read_exact(&mut size)?;
    let size = u32::from_le_bytes(size) as u64;
    if &magic != MAGIC || size == 0 || size > MAX_MANIFEST {
        return Err(RecoveryError::InvalidPackage);
    }
    let mut bytes = vec![0; size as usize];
    input.read_exact(&mut bytes)?;
    let manifest: BackupManifest =
        serde_json::from_slice(&bytes).map_err(|_| RecoveryError::InvalidPackage)?;
    validate_manifest(&manifest, policy)?;
    if manifest.encrypted_bytes.checked_add(12 + size) != Some(length) {
        return Err(RecoveryError::InvalidPackage);
    }
    Ok(manifest)
}

pub(crate) fn create_backup(
    database: &mut EncryptedDatabase,
    destination: &Path,
    source_vault_id: KeyId,
    source_revision: u64,
    policy: &BackupPolicy<'_, '_>,
) -> Result<(BackupManifest, RecoveryCode), RecoveryError> {
    if destination.try_exists()? {
        return Err(RecoveryError::AlreadyExists);
    }
    if policy.data_version == 0 || policy.algorithm_version == 0 {
        return Err(RecoveryError::Incompatible);
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let directory = tempfile::Builder::new()
        .prefix(".nf-recovery-")
        .tempdir_in(parent)?;
    let path = directory.path().join("snapshot.db");
    let key = DatabaseKey::generate()?;
    database.backup_to(&path, &key)?;
    let snapshot = EncryptedDatabase::open(&path, Some(&key))?;
    snapshot.verify_integrity()?;
    snapshot.verify_relations()?;
    let (schema_version, schema_sha256) = snapshot.schema_signature(policy.catalog)?;
    let cipher_version = snapshot.cipher_version()?;
    drop(snapshot);
    let mut payload = File::open(&path)?;
    let (encrypted_bytes, hash) = copy_hashed(&mut payload, &mut std::io::sink(), MAX_PACKAGE)?;
    let manifest = BackupManifest {
        format_version: 1,
        backup_id: KeyId::generate()?,
        source_vault_id,
        source_revision,
        created_at_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| RecoveryError::InvalidPackage)?
            .as_millis()
            .try_into()
            .map_err(|_| RecoveryError::InvalidPackage)?,
        data_version: policy.data_version,
        algorithm_version: policy.algorithm_version,
        schema_version,
        schema_sha256,
        encryption_profile: PROFILE.into(),
        cipher_version,
        encrypted_bytes,
        encrypted_sha256: hex(&hash),
    };
    validate_manifest(&manifest, policy)?;
    let encoded = serde_json::to_vec(&manifest).map_err(|_| RecoveryError::InvalidPackage)?;
    if encoded.len() as u64 > MAX_MANIFEST
        || 12 + encoded.len() as u64 + encrypted_bytes > MAX_PACKAGE
    {
        return Err(RecoveryError::InvalidPackage);
    }
    let mut package = tempfile::Builder::new()
        .prefix(".nf-package-")
        .tempfile_in(parent)?;
    package.write_all(MAGIC)?;
    package.write_all(&(encoded.len() as u32).to_le_bytes())?;
    package.write_all(&encoded)?;
    payload.seek(SeekFrom::Start(0))?;
    std::io::copy(&mut payload, &mut package)?;
    package.as_file().sync_all()?;
    package.seek(SeekFrom::Start(0))?;
    let (_, package_sha256) = copy_hashed(&mut package, &mut std::io::sink(), MAX_PACKAGE)?;
    let code = RecoveryCode {
        backup_id: manifest.backup_id.clone(),
        key,
        package_sha256,
    };
    // Exercise the same reader before making the artifact available.
    drop(VerifiedBackup::open(package.path(), &code, policy)?);
    package.persist_noclobber(destination).map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            RecoveryError::AlreadyExists
        } else {
            RecoveryError::Io(e.error)
        }
    })?;
    Ok((manifest, code))
}

fn validate_manifest(
    m: &BackupManifest,
    policy: &BackupPolicy<'_, '_>,
) -> Result<(), RecoveryError> {
    if m.format_version != 1
        || m.encryption_profile != PROFILE
        || !m.cipher_version.starts_with("4.")
        || m.data_version == 0
        || m.algorithm_version == 0
        || m.data_version != policy.data_version
        || m.algorithm_version != policy.algorithm_version
    {
        return Err(RecoveryError::Incompatible);
    }
    if m.source_revision == 0
        || m.source_revision > i64::MAX as u64
        || m.created_at_ms == 0
        || m.created_at_ms > i64::MAX as u64
        || m.cipher_version.len() > 128
        || m.encrypted_bytes == 0
        || m.encrypted_bytes > MAX_PACKAGE
        || decode_hex::<32>(&m.encrypted_sha256).is_none()
        || decode_hex::<32>(&m.schema_sha256).is_none()
    {
        return Err(RecoveryError::InvalidPackage);
    }
    Ok(())
}

fn copy_hashed(
    input: &mut impl Read,
    output: &mut impl Write,
    limit: u64,
) -> Result<(u64, [u8; 32]), RecoveryError> {
    let mut hash = Sha256::new();
    let mut total = 0u64;
    let mut buffer = [0u8; 65_536];
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        total = total
            .checked_add(count as u64)
            .filter(|n| *n <= limit)
            .ok_or(RecoveryError::InvalidPackage)?;
        output.write_all(&buffer[..count])?;
        hash.update(&buffer[..count]);
    }
    Ok((total, hash.finalize().into()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn decode_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != N * 2
        || !text
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return None;
    }
    let mut bytes = [0; N];
    for (byte, pair) in bytes.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(bytes)
}
