use nanfeng_storage::broker_credentials::{Backend,BrokerCredentialRef,BrokerSecretStore,Error,ScopedSecrets};
use std::{cell::RefCell,collections::BTreeMap,rc::Rc};
use zeroize::Zeroizing;
#[derive(Clone,Default)]struct Platform(Rc<RefCell<BTreeMap<String,Vec<u8>>>>);
impl Backend for Platform{
 fn read(&self,key:&str)->Result<Zeroizing<Vec<u8>>,Error>{self.0.borrow().get(key).cloned().map(Zeroizing::new).ok_or(Error::Missing)}
 fn create(&self,key:&str,value:&[u8])->Result<(),Error>{let mut rows=self.0.borrow_mut();if rows.contains_key(key){return Err(Error::AlreadyExists)}rows.insert(key.into(),value.into());Ok(())}
 fn delete(&self,key:&str)->Result<bool,Error>{Ok(self.0.borrow_mut().remove(key).is_some())}
}
#[test]fn broker_token_is_scoped_immutable_redacted_reopened_and_explicitly_deleted(){
 let owner="1".repeat(32);let reference=BrokerCredentialRef{owner:owner.clone(),id:"2".repeat(32),version:1};
 let platform=Platform::default();let store=ScopedSecrets::new(owner.clone(),platform.clone()).unwrap();
 assert_eq!(store.exists(&reference),Ok(false));assert_eq!(store.get(&reference).err(),Some(Error::Missing));
 assert_eq!(store.set(&reference,Zeroizing::new("SYNTHETIC_BROKER_TOKEN_NOT_REAL".into())),Ok(()));
 assert_eq!(store.exists(&reference),Ok(true));
 let reopened=ScopedSecrets::new(owner,platform.clone()).unwrap();let secret=reopened.get(&reference).unwrap();
 assert_eq!(secret.expose(),"SYNTHETIC_BROKER_TOKEN_NOT_REAL");assert_eq!(format!("{secret:?}"),"BrokerSecret([REDACTED])");
 assert_eq!(reopened.set(&reference,Zeroizing::new("SYNTHETIC_REPLACEMENT".into())),Err(Error::AlreadyExists));
 let another=ScopedSecrets::new("3".repeat(32),platform.clone()).unwrap();assert_eq!(another.exists(&reference),Err(Error::OwnerMismatch));assert_eq!(another.delete(&reference),Err(Error::OwnerMismatch));
 assert_eq!(reopened.get(&reference).unwrap().expose(),"SYNTHETIC_BROKER_TOKEN_NOT_REAL");
 let other_ref=BrokerCredentialRef{owner:"3".repeat(32),..reference.clone()};
 assert_eq!(another.set(&other_ref,Zeroizing::new("SYNTHETIC_OTHER_OWNER".into())),Ok(()));
 assert_eq!(reopened.get(&reference).unwrap().expose(),"SYNTHETIC_BROKER_TOKEN_NOT_REAL");
 assert_eq!(another.delete(&other_ref),Ok(true));
 assert_eq!(reopened.delete(&reference),Ok(true));assert_eq!(reopened.exists(&reference),Ok(false));assert_eq!(reopened.delete(&reference),Ok(false));
 assert!(platform.0.borrow().is_empty());
}
#[test]fn broker_presence_does_not_hide_unavailable_corrupt_or_invalid_credentials(){
 struct Broken;
 impl Backend for Broken{
  fn read(&self,_:&str)->Result<Zeroizing<Vec<u8>>,Error>{Err(Error::Unavailable)}
  fn create(&self,_:&str,_:&[u8])->Result<(),Error>{panic!("unavailable store must not be overwritten")}
  fn delete(&self,_:&str)->Result<bool,Error>{Err(Error::Unavailable)}
 }
 let reference=BrokerCredentialRef{owner:"1".repeat(32),id:"2".repeat(32),version:1};let broken=ScopedSecrets::new(reference.owner.clone(),Broken).unwrap();
 assert_eq!(broken.exists(&reference),Err(Error::Unavailable));assert_eq!(broken.set(&reference,Zeroizing::new("SYNTHETIC".into())),Err(Error::Unavailable));
 assert_eq!(broken.set(&reference,Zeroizing::new("contains whitespace".into())),Err(Error::InvalidSecret));
 let invalid=BrokerCredentialRef{version:0,..reference};assert_eq!(broken.delete(&invalid),Err(Error::InvalidReference));
 struct Corrupt;
 impl Backend for Corrupt{
  fn read(&self,_:&str)->Result<Zeroizing<Vec<u8>>,Error>{Ok(Zeroizing::new(vec![255]))}
  fn create(&self,_:&str,_:&[u8])->Result<(),Error>{panic!("corrupt slot must not be overwritten")}
  fn delete(&self,_:&str)->Result<bool,Error>{Ok(false)}
 }
 let valid=BrokerCredentialRef{version:1,..invalid};let corrupt=ScopedSecrets::new(valid.owner.clone(),Corrupt).unwrap();
 assert_eq!(corrupt.exists(&valid),Err(Error::InvalidSecret));assert_eq!(corrupt.get(&valid).err(),Some(Error::InvalidSecret));
}
