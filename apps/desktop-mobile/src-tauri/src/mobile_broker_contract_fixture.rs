#[derive(Default)] struct Keys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for Keys {
 fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{let mut rows=self.0.lock().unwrap();if rows.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}let secret=[(rows.len()+1) as u8;32];rows.insert(id.to_string(),secret);DatabaseKey::from_secret(&secret).map_err(|_|CredentialError::Unavailable)}
 fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{DatabaseKey::from_secret(self.0.lock().unwrap().get(&id.to_string()).ok_or(CredentialError::Missing)?).map_err(|_|CredentialError::Unavailable)}
}
struct Service{mismatch:bool,offline:bool}
fn profile()->Profile{Profile{authority:"1".repeat(32),user_id:"2".repeat(32),username:"isolated".into(),email:"isolated@example.test".into(),device_id:"3".repeat(32),device_label:"contract".into(),verified_ms:1000,expires_ms:9000000000000}}
impl Transport for Service {
 fn post(&mut self,path:&str,_body:Value,token:Option<&str>)->Result<Value,String>{if self.offline{return Err("NETWORK_UNAVAILABLE".into())}if path=="/logout"{return Ok(json!({}))}let mut p=profile();if path=="/session"{assert_eq!(token,Some("isolated-secret"));if self.mismatch{p.user_id="4".repeat(32)}}let mut value=serde_json::to_value(p).unwrap();if path=="/login"{value["token"]=json!("isolated-secret")}Ok(value)}
}
fn login()->Request{Request::Login{identifier:"isolated".into(),password:"test-only".into(),device_label:"contract".into()}}
#[derive(Default)]struct Platform(Mutex<HashMap<String,Vec<u8>>>);
impl Backend for Platform {
 fn read(&self,k:&str)->Result<Zeroizing<Vec<u8>>,Error>{self.0.lock().unwrap().get(k).cloned().map(Zeroizing::new).ok_or(Error::Missing)}
 fn create(&self,k:&str,s:&[u8])->Result<(),Error>{let mut rows=self.0.lock().unwrap();if rows.contains_key(k){return Err(Error::AlreadyExists)}rows.insert(k.into(),s.into());Ok(())}
 fn delete(&self,k:&str)->Result<bool,Error>{Ok(self.0.lock().unwrap().remove(k).is_some())}
}
