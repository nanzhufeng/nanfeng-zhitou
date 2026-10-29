//! Durable credential references and unknown outcomes in the existing private vault.
//! No Token bytes, Token digest, AI toggle, connection claim, or ledger side effect.
use crate::{broker_credentials::{Backend,BrokerCredentialRef,BrokerSecretStore,ScopedSecrets,Error},credentials::KeyRepository,identity_workspace::PrivateWorkspace};
use serde::{Deserialize,Serialize};
use rusqlite::params;
use zeroize::Zeroizing;
pub(crate) const SCHEMA:&str="CREATE TABLE broker_secret_bindings(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL CHECK(revision>=0),value TEXT NOT NULL); INSERT INTO broker_secret_bindings VALUES(1,0,'{\"version\":1,\"references\":[]}');";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum State{Pending,Stored,Deleting,Deleted}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding{pub reference:BrokerCredentialRef,pub state:State}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored{version:u32,references:Vec<Binding>}
#[derive(Debug,Serialize)]
pub struct Status{pub revision:u64,pub references:Vec<Binding>,pub configured:Option<bool>}
pub struct SecretInput(Zeroizing<String>);
impl<'de> Deserialize<'de> for SecretInput{fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{String::deserialize(d).map(|s|Self(Zeroizing::new(s)))}}
impl SecretInput{pub fn new(secret:Zeroizing<String>)->Self{Self(secret)}}
/// Dedicated non-Debug/non-Serialize command. No get operation exposes Token to JS.
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Command{Status{reference:Option<BrokerCredentialRef>},Set{reference:BrokerCredentialRef,secret:SecretInput,confirmed:bool},Delete{reference:BrokerCredentialRef,confirmed:bool}}
impl<K:KeyRepository> PrivateWorkspace<K>{
 pub fn read_broker_bindings(&mut self)->Result<Status,String>{
  let (revision,raw):(i64,String)=self.broker_settings_database().read(|cn|cn.query_row("SELECT revision,value FROM broker_secret_bindings WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?)))).map_err(|_|"BROKER_BINDINGS_UNAVAILABLE")?;
  let stored:Stored=serde_json::from_str(&raw).map_err(|_|"BROKER_BINDINGS_INVALID")?;
  if stored.version!=1||stored.references.len()>32||revision<0||revision>9_007_199_254_740_990{return Err("BROKER_BINDINGS_INVALID".into())}
  let owner=&self.profile().user_id;let mut ids=std::collections::BTreeSet::new();
  for b in &stored.references{if b.reference.owner!=*owner||!nanfeng_core::identity::valid_id(&b.reference.id)||b.reference.version==0||!ids.insert((b.reference.id.clone(),b.reference.version)){return Err("BROKER_BINDINGS_INVALID".into())}}
  Ok(Status{revision:revision as u64,references:stored.references,configured:None})
 }
 fn write_broker_bindings(&mut self,old:u64,references:Vec<Binding>)->Result<(),String>{
  if references.len()>32{return Err("BROKER_BINDINGS_CAPACITY".into())}
  let raw=serde_json::to_string(&Stored{version:1,references}).map_err(|_|"BROKER_BINDINGS_INVALID")?;
  let changed=self.broker_settings_database().write(|tx|tx.execute("UPDATE broker_secret_bindings SET revision=?1,value=?2 WHERE id=1 AND revision=?3",params![(old+1) as i64,raw,old as i64])).map_err(|_|"BROKER_BINDINGS_UNAVAILABLE")?;
  if changed!=1{return Err("BROKER_BINDINGS_CONFLICT".into())}Ok(())
 }
 pub fn broker_credentials(&mut self,backend:&impl Backend,command:Command)->Result<Status,String>{
  let mut status=self.read_broker_bindings()?;
  let secrets=ScopedSecrets::new(self.profile().user_id.clone(),backend).map_err(|e|e.to_string())?;
  match command{
   Command::Status{reference}=>{if let Some(reference)=reference{if !status.references.iter().any(|r|r.reference==reference){return Err("BROKER_REFERENCE_UNKNOWN".into())}status.configured=Some(secrets.exists(&reference).map_err(|e|e.to_string())?)}Ok(status)},
   Command::Set{reference,secret,confirmed}=>{
    if !confirmed{return Err("BROKER_CREDENTIAL_CONFIRMATION_REQUIRED".into())}
    // Validate owner and format before persisting a pending receipt.
    match secrets.exists(&reference){Ok(_)|Err(Error::Unavailable)=>{},Err(e)=>return Err(e.to_string())}
    if !crate::provider_credentials::valid_secret(&secret.0){return Err(Error::InvalidSecret.to_string())}
    if let Some(existing)=status.references.iter().find(|r|r.reference==reference){if matches!(existing.state,State::Deleted|State::Deleting){return Err("BROKER_REFERENCE_RETIRED".into())}}
    else{status.references.push(Binding{reference:reference.clone(),state:State::Pending});self.write_broker_bindings(status.revision,status.references)?;status=self.read_broker_bindings()?;}
    match secrets.set(&reference,secret.0.clone()){
     Ok(())=>{},Err(Error::AlreadyExists)=>{let actual=secrets.get(&reference).map_err(|e|e.to_string())?;if actual.expose()!=secret.0.as_str(){return Err(Error::AlreadyExists.to_string())}},Err(e)=>return Err(e.to_string())
    }
    let item=status.references.iter_mut().find(|r|r.reference==reference).ok_or("BROKER_REFERENCE_UNKNOWN")?;
    if item.state!=State::Stored{item.state=State::Stored;self.write_broker_bindings(status.revision,status.references)?;}
    let mut current=self.read_broker_bindings()?;current.configured=Some(true);Ok(current)
   },
   Command::Delete{reference,confirmed}=>{
    if !confirmed{return Err("BROKER_CREDENTIAL_CONFIRMATION_REQUIRED".into())}
    let binding=status.references.iter_mut().find(|r|r.reference==reference).ok_or("BROKER_REFERENCE_UNKNOWN")?;
    if binding.state!=State::Deleted{binding.state=State::Deleting;self.write_broker_bindings(status.revision,status.references)?;status=self.read_broker_bindings()?;}
    secrets.delete(&reference).map_err(|e|e.to_string())?;
    let binding=status.references.iter_mut().find(|r|r.reference==reference).ok_or("BROKER_REFERENCE_UNKNOWN")?;
    if binding.state!=State::Deleted{binding.state=State::Deleted;self.write_broker_bindings(status.revision,status.references)?;}
    let mut current=self.read_broker_bindings()?;current.configured=Some(false);Ok(current)
   }
  }
 }
}
