//! Shared original public bootstrap; no historical Journal or archive injection.
use super::*;
use crate::ledger::Request as F;
use nanfeng_storage::ledger_workflow::Input;
pub(super) struct Opened {
 pub base:std::path::PathBuf,pub keys:Arc<Keys>,pub runtime:Runtime<Keys>,pub service:Service,
 pub access:String,pub source:String,pub account:String,pub reference:BrokerCredentialRef,pub root:tempfile::TempDir,
}
pub(super) fn open()->Opened {
 let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());let mut runtime=Runtime::open(base.clone(),keys.clone()).unwrap();let mut service=Service{mismatch:false,offline:false};let access=runtime.dispatch(login(),&mut service).unwrap().access_id;
 let mut send=|operation|{let r=runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.clone(),operation:Box::new(operation)},&mut service).unwrap();assert!(r.error.is_none(),"public bootstrap failed: {:?}",r.error);*r.finance.unwrap()};
 let p=send(F::Preview{input:Input::Account{label:"ISOLATED Native old generic fee review".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"SYNTHETIC ONLY; never a user vault".into()},currency:Some("USD".into()),listing:None}).preview.unwrap();let account=send(F::Confirm{token:p.token}).snapshot.unwrap().account.id;
 let reference=BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1};runtime.broker_credentials(&profile().key(),&access,Command::Set{reference:reference.clone(),secret:SecretInput::new(Zeroizing::new("ISOLATED_NOT_REAL_IBKR".into())),confirmed:true},&Platform::default(),&mut service).unwrap();
 let source=runtime.broker_month_view(&profile().key(),&access).unwrap().source;
 Opened{root,base,keys,runtime,service,access,source,account,reference}
}
