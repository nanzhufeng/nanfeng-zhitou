//! Provider secrets have their own namespace and variable-length contract.
//! DatabaseKey/KeyRepository remain unchanged; secrets never enter the business vault.
use nanfeng_core::ai_workflow::ProviderCredentialRef;
use zeroize::Zeroizing;
pub trait ProviderKeyRepository {
    fn load(&self, reference: &ProviderCredentialRef) -> Result<Zeroizing<String>, &'static str>;
}
pub fn valid_reference(reference: &ProviderCredentialRef) -> bool {
    nanfeng_core::identity::valid_id(&reference.owner)
        && nanfeng_core::identity::valid_id(&reference.id) && reference.version > 0
        && !reference.provider.trim().is_empty() && reference.provider.len() <= 256
        && !reference.provider.chars().any(char::is_control)
}
pub fn valid_secret(secret: &str) -> bool {
    !secret.is_empty() && secret.len() <= 4096
        && !secret.chars().any(|c|c.is_control() || c.is_whitespace())
}
#[cfg(target_os="windows")]
pub struct WindowsProviderKeyStore {store: std::sync::Arc<windows_native_keyring_store::Store>}
#[cfg(target_os="windows")]
impl WindowsProviderKeyStore {
    pub fn new() -> Result<Self,&'static str> {
        windows_native_keyring_store::Store::new().map(|store|Self {store})
            .map_err(|_|"AI系统凭据存储不可用")
    }
    fn entry(&self, reference: &ProviderCredentialRef) -> Result<keyring_core::Entry,&'static str> {
        use keyring_core::api::CredentialStoreApi;
        use sha2::{Digest,Sha256};
        if !valid_reference(reference) {return Err("AI凭据引用无效")}
        let provider = format!("{:x}",Sha256::digest(reference.provider.as_bytes()));
        let target = format!("com.nanzhufeng.zhitou.provider-keys.v1/{}/{}/{}/{}",
            reference.owner,provider,reference.id,reference.version);
        self.store.build("com.nanzhufeng.zhitou.provider-keys.v1",&reference.id,
            Some(&std::collections::HashMap::from([("persistence","Local"),("target",target.as_str())])))
            .map_err(|_|"AI系统凭据存储不可用")
    }
    // Immutable version: existing credentials are never overwritten or deleted.
    pub fn create(&self, reference: &ProviderCredentialRef, secret: Zeroizing<String>) -> Result<(),&'static str> {
        if !valid_secret(&secret) {return Err("AI凭据格式无效")}
        let entry=self.entry(reference)?;
        match entry.get_secret() {
            Ok(bytes)=> {drop(Zeroizing::new(bytes));return Err("AI凭据版本已存在，禁止覆盖")},
            Err(keyring_core::Error::NoEntry)=>{},
            Err(_)=>return Err("AI系统凭据存储不可用"),
        }
        entry.set_secret(secret.as_bytes()).map_err(|_|"AI系统凭据写入失败；未保存业务配置")?;
        let actual=self.load(reference)?;
        if actual.as_str()!=secret.as_str() {return Err("AI凭据安全读回失败；未保存业务配置")}
        Ok(())
    }
}
#[cfg(target_os="windows")]
impl ProviderKeyRepository for WindowsProviderKeyStore {
    fn load(&self, reference: &ProviderCredentialRef) -> Result<Zeroizing<String>,&'static str> {
        let entry=self.entry(reference)?;
        let attributes=entry.get_attributes().map_err(|_|"AI系统凭据不可用")?;
        if !attributes.get("persistence").is_some_and(|s|s.eq_ignore_ascii_case("local")) {
            return Err("AI系统凭据保护方式不符")
        }
        let bytes=Zeroizing::new(entry.get_secret().map_err(|_|"AI凭据缺失或系统存储不可用")?);
        let text=std::str::from_utf8(&bytes).map_err(|_|"AI凭据格式无效")?;
        if !valid_secret(text) {return Err("AI凭据格式无效")}
        Ok(Zeroizing::new(text.to_owned()))
    }
}
