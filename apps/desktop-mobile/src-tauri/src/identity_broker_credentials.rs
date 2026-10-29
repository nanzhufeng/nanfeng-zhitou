//! Dedicated broker credential channel, outside AI routing/settings and financial writes.
use super::*;
pub(super) fn action<K:KeyRepository>(state:&Mutex<Option<Runtime<K>>>,key:String,access_id:String,
    command:nanfeng_storage::broker_secret_bindings::Command,backend:&impl nanfeng_storage::broker_credentials::Backend)
    ->Result<nanfeng_storage::broker_secret_bindings::Status,String>{
    let mut guard=state.lock().map_err(|_|"IDENTITY_UNAVAILABLE")?;
    let runtime=guard.as_mut().ok_or("NOT_SIGNED_IN")?;
    runtime.act(Request::Finance{key,access_id,operation:Box::new(crate::ledger::Request::Accounts)})?;
    if runtime.finance_workspace.is_some(){return Err("BROKER_READONLY_WORKSPACE".into())}
    runtime.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.broker_credentials(backend,command)
}
