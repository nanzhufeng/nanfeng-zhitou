//! Key identifiers and a local credential boundary. No enumeration or roaming.
use crate::vault::DatabaseKey;
#[cfg(target_os = "windows")]
use keyring_core::{Entry, api::CredentialStoreApi};
#[cfg(target_os = "windows")]
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
#[cfg(target_os = "windows")]
use zeroize::Zeroizing;

#[cfg(target_os = "windows")]
static OPERATIONS: Mutex<()> = Mutex::new(());
#[cfg(target_os = "windows")]
const SERVICE: &str = "com.nanzhufeng.zhitou.keys.v1";

#[derive(thiserror::Error, Debug)]
pub enum CredentialError {
    #[error("系统凭据存储不可用")]
    Unavailable,
    #[error("系统安全存储资源错误（Windows 8）：本地密钥操作未完成。请保留数据目录，排查系统凭据存储后重试；此错误不代表密码错误或凭据容量已满。")]
    ResourceUnavailable,
    #[error("系统安全存储无法访问：请检查当前 Windows 登录会话与凭据存储权限，保留数据目录后重试；此错误不代表身份密码错误。")]
    AccessUnavailable,
    #[error("本地密钥不存在")]
    Missing,
    #[error("密钥标识已存在，不会覆盖")]
    AlreadyExists,
    #[error("密钥标识无效")]
    InvalidIdentifier,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct KeyId(String);

impl KeyId {
    pub fn generate() -> Result<Self, CredentialError> {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|_| CredentialError::Unavailable)?;
        Ok(Self(bytes.iter().map(|b| format!("{b:02x}")).collect()))
    }
}

impl TryFrom<String> for KeyId {
    type Error = CredentialError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<KeyId> for String {
    fn from(value: KeyId) -> Self {
        value.0
    }
}

pub trait KeyRepository {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError>;
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError>;
}

impl std::fmt::Display for KeyId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::str::FromStr for KeyId {
    type Err = CredentialError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() != 32
            || !value
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(CredentialError::InvalidIdentifier);
        }
        Ok(Self(value.to_owned()))
    }
}

#[cfg(target_os = "windows")]
pub struct WindowsKeyStore {
    store: Arc<windows_native_keyring_store::Store>,
}

#[cfg(target_os = "windows")]
impl WindowsKeyStore {
    pub fn new() -> Result<Self, CredentialError> {
        Ok(Self {
            store: windows_native_keyring_store::Store::new().map_err(map_error)?,
        })
    }

    fn entry(&self, id: &KeyId) -> Result<Entry, CredentialError> {
        let target = format!("{SERVICE}/{}", id.0);
        self.store
            .build(
                SERVICE,
                &id.0,
                Some(&HashMap::from([
                    ("persistence", "Local"),
                    ("target", target.as_str()),
                ])),
            )
            .map_err(map_error)
    }

    /// Callers own single-instance application access; this also serializes
    /// operations across adapter instances inside the current process.
    pub fn create(&self, id: &KeyId, key: &DatabaseKey) -> Result<(), CredentialError> {
        let _guard = OPERATIONS
            .lock()
            .map_err(|_| CredentialError::Unavailable)?;
        let entry = self.entry(id)?;
        match entry.get_secret() {
            Ok(existing) => {
                drop(Zeroizing::new(existing));
                return Err(CredentialError::AlreadyExists);
            }
            Err(keyring_core::Error::NoEntry) => {}
            Err(error) => return Err(map_error(error)),
        }
        entry.set_secret(key.secret_bytes()).map_err(map_error)
    }

    pub fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let _guard = OPERATIONS
            .lock()
            .map_err(|_| CredentialError::Unavailable)?;
        let entry = self.entry(id)?;
        let attributes = entry.get_attributes().map_err(map_error)?;
        if !attributes
            .get("persistence")
            .is_some_and(|p| p.eq_ignore_ascii_case("local"))
        {
            return Err(CredentialError::Unavailable);
        }
        let secret = Zeroizing::new(entry.get_secret().map_err(map_error)?);
        DatabaseKey::from_secret(&secret).map_err(|_| CredentialError::Unavailable)
    }

    /// Only removes the explicitly identified key in this application's namespace.
    pub fn remove(&self, id: &KeyId) -> Result<(), CredentialError> {
        let _guard = OPERATIONS
            .lock()
            .map_err(|_| CredentialError::Unavailable)?;
        self.entry(id)?.delete_credential().map_err(map_error)
    }
}

#[cfg(target_os = "windows")]
impl KeyRepository for WindowsKeyStore {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let key = DatabaseKey::generate().map_err(|_| CredentialError::Unavailable)?;
        self.create(id, &key)?;
        Ok(key)
    }

    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        WindowsKeyStore::load(self, id)
    }
}

#[cfg(target_os = "windows")]
fn map_error(error: keyring_core::Error) -> CredentialError {
    match error {
        keyring_core::Error::NoEntry => CredentialError::Missing,
        keyring_core::Error::NoStorageAccess(_) => CredentialError::AccessUnavailable,
        keyring_core::Error::PlatformFailure(error)
            if is_windows_resource_error(error.as_ref()) => CredentialError::ResourceUnavailable,
        _ => CredentialError::Unavailable,
    }
}

/// The locked Windows store's PlatformError type is private. Its Display for
/// code 8 is exactly this literal (utils.rs in version 1.1.0). Compare while
/// formatting, without allocating, retaining or returning platform text. Any
/// unknown wording, suffix or code fails closed to the generic safe message.
#[cfg(target_os = "windows")]
fn is_windows_resource_error(error: &(dyn std::error::Error + Send + Sync)) -> bool {
    struct ExactLiteral<'a> { remaining: &'a str, rejected: bool }
    impl std::fmt::Write for ExactLiteral<'_> {
        fn write_str(&mut self, value: &str) -> std::fmt::Result {
            if !self.rejected {
                if let Some(remaining) = self.remaining.strip_prefix(value) {
                    self.remaining = remaining;
                    return Ok(());
                }
            }
            self.rejected = true;
            Err(std::fmt::Error)
        }
    }
    let mut expected = ExactLiteral { remaining: "Windows error code 8", rejected: false };
    std::fmt::write(&mut expected, format_args!("{error}")).is_ok()
        && !expected.rejected && expected.remaining.is_empty()
}

#[cfg(all(test, target_os = "windows"))]
mod error_contract {
    use super::*;

    #[derive(Debug)]
    struct SyntheticPlatformError(&'static str);
    impl std::fmt::Display for SyntheticPlatformError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(self.0)
        }
    }
    impl std::error::Error for SyntheticPlatformError {}

    #[test]
    fn windows_resource_failure_has_safe_actionable_feedback() {
        let error = keyring_core::Error::PlatformFailure(Box::new(
            SyntheticPlatformError("Windows error code 8"),
        ));
        assert_eq!(map_error(error).to_string(),
            "系统安全存储资源错误（Windows 8）：本地密钥操作未完成。请保留数据目录，排查系统凭据存储后重试；此错误不代表密码错误或凭据容量已满。");
    }

    #[test]
    fn unknown_platform_messages_never_escape_the_credential_boundary() {
        for text in ["private-target=secret", "Windows error code 8 private-target=secret",
            "Windows error code 80", "Windows error code 8\n", "Windows error code 14"] {
            let error = keyring_core::Error::PlatformFailure(Box::new(SyntheticPlatformError(text)));
            assert_eq!(map_error(error).to_string(), "系统凭据存储不可用");
        }
        assert!(matches!(map_error(keyring_core::Error::NoEntry), CredentialError::Missing));
    }

    #[test]
    fn storage_access_failure_does_not_disclose_its_platform_detail() {
        let error = keyring_core::Error::NoStorageAccess(Box::new(SyntheticPlatformError("secret-target")));
        assert_eq!(map_error(error).to_string(),
            "系统安全存储无法访问：请检查当前 Windows 登录会话与凭据存储权限，保留数据目录后重试；此错误不代表身份密码错误。");
    }
}
