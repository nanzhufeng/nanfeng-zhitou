//! Broker Token namespace; never a DatabaseKey, AI configuration or backup field.
use serde::{Deserialize,Serialize};
use zeroize::Zeroizing;
pub const PROVIDER:&str="ibkr.flex.token";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrokerCredentialRef {pub owner:String,pub id:String,pub version:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq,thiserror::Error)]
pub enum Error {
 #[error("BROKER_CREDENTIAL_REFERENCE_INVALID")] InvalidReference,
 #[error("BROKER_CREDENTIAL_OWNER_MISMATCH")] OwnerMismatch,
 #[error("BROKER_CREDENTIAL_INVALID")] InvalidSecret,
 #[error("BROKER_CREDENTIAL_MISSING")] Missing,
 #[error("BROKER_CREDENTIAL_VERSION_EXISTS")] AlreadyExists,
 #[error("BROKER_CREDENTIAL_UNAVAILABLE")] Unavailable,
 #[error("BROKER_CREDENTIAL_READBACK_FAILED")] Readback,
}
pub struct Secret(Zeroizing<String>);
impl Secret {pub fn expose(&self)->&str {&self.0} pub fn into_zeroizing(self)->Zeroizing<String>{self.0}}
impl std::fmt::Debug for Secret {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("BrokerSecret([REDACTED])")}}
/// Platform boundary: Missing is distinct from unavailable/corrupt storage.
pub trait Backend {
 fn read(&self,slot:&str)->Result<Zeroizing<Vec<u8>>,Error>;
 fn create(&self,slot:&str,secret:&[u8])->Result<(),Error>;
 fn delete(&self,slot:&str)->Result<bool,Error>;
}
impl<T:Backend+?Sized> Backend for &T{
 fn read(&self,slot:&str)->Result<Zeroizing<Vec<u8>>,Error>{(**self).read(slot)}
 fn create(&self,slot:&str,secret:&[u8])->Result<(),Error>{(**self).create(slot,secret)}
 fn delete(&self,slot:&str)->Result<bool,Error>{(**self).delete(slot)}
}
pub trait BrokerSecretStore {
 fn get(&self,reference:&BrokerCredentialRef)->Result<Secret,Error>;
 fn set(&self,reference:&BrokerCredentialRef,secret:Zeroizing<String>)->Result<(),Error>;
 fn delete(&self,reference:&BrokerCredentialRef)->Result<bool,Error>;
 fn exists(&self,reference:&BrokerCredentialRef)->Result<bool,Error>;
}
pub struct ScopedSecrets<B>{owner:String,backend:B}
impl<B:Backend> ScopedSecrets<B>{
 pub fn new(owner:String,backend:B)->Result<Self,Error>{if !nanfeng_core::identity::valid_id(&owner){return Err(Error::InvalidReference)}Ok(Self{owner,backend})}
 fn slot(&self,reference:&BrokerCredentialRef)->Result<String,Error>{
  if !nanfeng_core::identity::valid_id(&reference.owner)||!nanfeng_core::identity::valid_id(&reference.id)||reference.version==0{return Err(Error::InvalidReference)}
  if reference.owner!=self.owner{return Err(Error::OwnerMismatch)}
  use sha2::{Digest,Sha256};Ok(format!("{:x}",Sha256::digest(format!("{PROVIDER}\0{}\0{}\0{}",reference.owner,reference.id,reference.version).as_bytes())))
 }
}
impl<B:Backend> BrokerSecretStore for ScopedSecrets<B>{
 fn get(&self,reference:&BrokerCredentialRef)->Result<Secret,Error>{
  let bytes=self.backend.read(&self.slot(reference)?)?;if bytes.len()>4096{return Err(Error::InvalidSecret)}
  let text=std::str::from_utf8(&bytes).map_err(|_|Error::InvalidSecret)?;
  if !crate::provider_credentials::valid_secret(text){return Err(Error::InvalidSecret)}
  Ok(Secret(Zeroizing::new(text.to_owned())))
 }
 fn set(&self,reference:&BrokerCredentialRef,secret:Zeroizing<String>)->Result<(),Error>{
  let slot=self.slot(reference)?;if !crate::provider_credentials::valid_secret(&secret){return Err(Error::InvalidSecret)}
  match self.get(reference){Ok(_)=>return Err(Error::AlreadyExists),Err(Error::Missing)=>{},Err(e)=>return Err(e)}
  self.backend.create(&slot,secret.as_bytes())?;
  let actual=self.get(reference)?;if actual.expose()!=secret.as_str(){return Err(Error::Readback)}Ok(())
 }
 fn delete(&self,reference:&BrokerCredentialRef)->Result<bool,Error>{self.backend.delete(&self.slot(reference)?)}
 fn exists(&self,reference:&BrokerCredentialRef)->Result<bool,Error>{match self.get(reference){Ok(_)=>Ok(true),Err(Error::Missing)=>Ok(false),Err(e)=>Err(e)}}
}
#[cfg(target_os="windows")]
pub struct WindowsBrokerBackend {store:std::sync::Arc<windows_native_keyring_store::Store>}
#[cfg(target_os="windows")]
impl WindowsBrokerBackend {
 pub fn new()->Result<Self,Error>{windows_native_keyring_store::Store::new().map(|store|Self{store}).map_err(|_|Error::Unavailable)}
 fn entry(&self,slot:&str)->Result<keyring_core::Entry,Error>{
  use keyring_core::api::CredentialStoreApi;
  if slot.len()!=64||!slot.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c)){return Err(Error::InvalidReference)}
  const DOMAIN:&str="com.nanzhufeng.zhitou.broker-keys.v1";let target=format!("{DOMAIN}/{slot}");
  self.store.build(DOMAIN,slot,Some(&std::collections::HashMap::from([("persistence","Local"),("target",target.as_str())]))).map_err(|_|Error::Unavailable)
 }
}
#[cfg(target_os="windows")]
fn windows_error(error:keyring_core::Error)->Error{match error{keyring_core::Error::NoEntry=>Error::Missing,_=>Error::Unavailable}}
#[cfg(target_os="windows")]
impl Backend for WindowsBrokerBackend {
 fn read(&self,slot:&str)->Result<Zeroizing<Vec<u8>>,Error>{
  let entry=self.entry(slot)?;let bytes=Zeroizing::new(entry.get_secret().map_err(windows_error)?);
  let attributes=entry.get_attributes().map_err(windows_error)?;
  if !attributes.get("persistence").is_some_and(|s|s.eq_ignore_ascii_case("local")){return Err(Error::Unavailable)}Ok(bytes)
 }
 fn create(&self,slot:&str,secret:&[u8])->Result<(),Error>{
  static MUTATION:std::sync::Mutex<()>=std::sync::Mutex::new(());
  let _guard=MUTATION.lock().map_err(|_|Error::Unavailable)?;let entry=self.entry(slot)?;
  match entry.get_secret(){Ok(bytes)=>{drop(Zeroizing::new(bytes));return Err(Error::AlreadyExists)},Err(keyring_core::Error::NoEntry)=>{},Err(_)=>return Err(Error::Unavailable)}
  entry.set_secret(secret).map_err(|_|Error::Unavailable)
 }
 fn delete(&self,slot:&str)->Result<bool,Error>{match self.entry(slot)?.delete_credential(){Ok(())=>Ok(true),Err(keyring_core::Error::NoEntry)=>Ok(false),Err(_)=>Err(Error::Unavailable)}}
}
