use super::*;
use nanfeng_storage::{broker_credentials::{Backend,BrokerCredentialRef,Error},broker_secret_bindings::{Command,SecretInput,State}};
#[derive(Default)]struct Platform(Mutex<HashMap<String,Vec<u8>>>);
impl Backend for Platform{
 fn read(&self,key:&str)->Result<Zeroizing<Vec<u8>>,Error>{self.0.lock().unwrap().get(key).cloned().map(Zeroizing::new).ok_or(Error::Missing)}
 fn create(&self,key:&str,secret:&[u8])->Result<(),Error>{let mut rows=self.0.lock().unwrap();if rows.contains_key(key){return Err(Error::AlreadyExists)}rows.insert(key.into(),secret.into());Ok(())}
 fn delete(&self,key:&str)->Result<bool,Error>{Ok(self.0.lock().unwrap().remove(key).is_some())}
}
struct Unknown{platform:Platform,first:std::sync::atomic::AtomicBool}
impl Backend for Unknown{
 fn read(&self,key:&str)->Result<Zeroizing<Vec<u8>>,Error>{self.platform.read(key)}
 fn create(&self,key:&str,secret:&[u8])->Result<(),Error>{self.platform.create(key,secret)?;if self.first.swap(false,std::sync::atomic::Ordering::SeqCst){Err(Error::Unavailable)}else{Ok(())}}
 fn delete(&self,key:&str)->Result<bool,Error>{self.platform.delete(key)}
}
#[test]fn broker_token_native_authority_ai_off_reopen_unknown_and_retirement_contract(){
 std::thread::Builder::new().name("broker-token-mobile-contract".into()).stack_size(8*1024*1024).spawn(||{
  let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());let base=root.path().join("identity");let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};
  let access=runtime.dispatch(login(),&mut service).unwrap().access_id;let key=profile().key();let platform=Platform::default();let reference=BrokerCredentialRef{owner:profile().user_id,id:"a".repeat(32),version:1};
  let set=||Command::Set{reference:reference.clone(),secret:SecretInput::new(Zeroizing::new("SYNTHETIC_MOBILE_TOKEN_NOT_REAL".into())),confirmed:true};
  assert!(runtime.broker_credentials(&key,"wrong-access",set(),&platform,&mut service).is_err());assert!(platform.0.lock().unwrap().is_empty());
  let before=runtime.workspace.as_mut().unwrap().read_preferences().unwrap();assert!(!before.ai_execution_enabled);
  let saved=runtime.broker_credentials(&key,&access,set(),&platform,&mut service).unwrap();assert_eq!(saved.configured,Some(true));assert_eq!(saved.references.len(),1);assert_eq!(saved.references[0].state,State::Stored);
  let duplicate=runtime.broker_credentials(&key,&access,set(),&platform,&mut service).unwrap();assert_eq!(saved.revision,duplicate.revision);
  assert_eq!(runtime.workspace.as_mut().unwrap().read_preferences().unwrap(),before);
  assert!(!serde_json::to_string(&saved).unwrap().contains("SYNTHETIC_MOBILE_TOKEN"));
  let unknown=Unknown{platform:Platform::default(),first:true.into()};let uncertain_ref=BrokerCredentialRef{id:"b".repeat(32),..reference.clone()};
  let uncertain_set=||Command::Set{reference:uncertain_ref.clone(),secret:SecretInput::new(Zeroizing::new("SYNTHETIC_UNKNOWN_RESULT".into())),confirmed:true};
  assert!(runtime.broker_credentials(&key,&access,uncertain_set(),&unknown,&mut service).unwrap_err().contains("UNAVAILABLE"));
  let pending=runtime.broker_credentials(&key,&access,Command::Status{reference:Some(uncertain_ref.clone())},&unknown,&mut service).unwrap();assert_eq!(pending.configured,Some(true));assert_eq!(pending.references.iter().find(|r|r.reference==uncertain_ref).unwrap().state,State::Pending);
  let verified=runtime.broker_credentials(&key,&access,uncertain_set(),&unknown,&mut service).unwrap();assert_eq!(verified.references.iter().find(|r|r.reference==uncertain_ref).unwrap().state,State::Stored);assert_eq!(unknown.platform.0.lock().unwrap().len(),1);
  runtime.broker_credentials(&key,&access,Command::Delete{reference:uncertain_ref,confirmed:true},&unknown,&mut service).unwrap();
  drop(runtime);let mut runtime=Runtime::open(base,keys).unwrap();let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
  let read=runtime.broker_credentials(&key,&access,Command::Status{reference:Some(reference.clone())},&platform,&mut service).unwrap();assert_eq!(read.configured,Some(true));assert_eq!(read.references.iter().find(|r|r.reference==reference).unwrap().state,State::Stored);
  assert!(runtime.broker_credentials(&key,&access,Command::Delete{reference:reference.clone(),confirmed:false},&platform,&mut service).is_err());assert_eq!(platform.0.lock().unwrap().len(),1);
  let deleted=runtime.broker_credentials(&key,&access,Command::Delete{reference:reference.clone(),confirmed:true},&platform,&mut service).unwrap();assert_eq!(deleted.configured,Some(false));assert_eq!(deleted.references.iter().find(|r|r.reference==reference).unwrap().state,State::Deleted);
  assert!(runtime.broker_credentials(&key,&access,set(),&platform,&mut service).unwrap_err().contains("RETIRED"));assert!(platform.0.lock().unwrap().is_empty());
  runtime.lock();assert!(runtime.broker_credentials(&key,&access,Command::Status{reference:Some(reference)},&platform,&mut service).is_err());
 }).unwrap().join().unwrap();
}
