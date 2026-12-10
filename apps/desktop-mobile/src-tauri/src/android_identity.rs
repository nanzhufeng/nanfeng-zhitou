//! Android wiring for the shared native identity protocol and encrypted owners.
use crate::{android_keys::AndroidKeyStore, identity_protocol::{Request,Response}, mobile_identity::{Runtime,Transport}};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::sync::{Arc,Mutex,OnceLock,atomic::{AtomicU64,Ordering}};
use tauri::{Manager,plugin::{PluginHandle,TauriPlugin}};

struct TransportHandle(PluginHandle<tauri::Wry>);
struct Notifications {handle:PluginHandle<tauri::Wry>,generation:String}
impl crate::mobile_identity::automation::NotificationPlatform for Notifications {
    fn command(&self,mut request:Value)->Result<Value,String>{
        request["generation"]=json!(self.generation);
        self.handle.run_mobile_plugin("notification",request).map_err(|_|"ANDROID_NOTIFICATION_UNAVAILABLE".into())
    }
}
#[derive(Default)]
struct Session {
    runtime:Option<Runtime<AndroidKeyStore>>, generation:String,
    resume:Option<(String,String,String)>,
    automation_receipt:Option<(String,crate::mobile_identity::automation::Session)>,
}
impl Session {
    fn suspend(&mut self) {
        if let Some(mut runtime)=self.runtime.take() {
            self.resume=runtime.resume_identity();
            self.automation_receipt=self.resume.as_ref().map(|identity|(identity.0.clone(),runtime.suspend_automation()));
        }
        self.generation.clear();
    }
}
#[derive(Default,Clone)]
pub struct IdentityState {session:Arc<Mutex<Session>>, invalidated:Arc<AtomicU64>}
#[path="android_broker_month.rs"]
pub(crate) mod broker_month;
#[path="android_ai.rs"]
mod ai;
static STATE:OnceLock<IdentityState>=OnceLock::new();

pub fn init()->TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("identity-transport").setup(|app,api| {
        app.manage(TransportHandle(api.register_android_plugin(
            "com.nanzhufeng.zhitou.poc","IdentityTransportPlugin")?));
        let state=IdentityState::default();
        STATE.set(state.clone()).map_err(|_|"身份状态已初始化")?;
        app.manage(state.clone());start_automation(&state,app.clone())?;broker_month::start_auto(&state,app.clone())?;Ok(())
    }).build()
}

fn start_automation(state:&IdentityState,app:tauri::AppHandle)->Result<(),String>{
    let weak=Arc::downgrade(&state.session);let invalidated=state.invalidated.clone();
    std::thread::Builder::new().name("android-local-watch".into()).stack_size(8*1024*1024).spawn(move||loop{
        std::thread::sleep(std::time::Duration::from_secs(5));let Some(shared)=weak.upgrade()else{break};
        let epoch=invalidated.load(Ordering::SeqCst);
        if let Ok(mut session)=shared.try_lock(){
            if invalidated.load(Ordering::SeqCst)!=epoch{session.suspend();continue}
            if let Some(runtime)=session.runtime.as_mut(){
                if let Ok(elapsed)=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH){
                    if let Ok(now)=i64::try_from(elapsed.as_millis()){runtime.automation_tick(now,|keys|keys.verify_asset_lease().is_ok());}
                    use tauri::Emitter;
                    if invalidated.load(Ordering::SeqCst)==epoch{
                        runtime.automation_forward(|keys|keys.verify_asset_lease().is_ok(),|payload|
                            app.emit("local-watch-notification-activated",payload).map_err(|_|"ANDROID_NOTIFICATION_NAVIGATION_FAILED".into()));
                    }
                }
            }
            if invalidated.load(Ordering::SeqCst)!=epoch{session.suspend();}
        }
    }).map(|_|()).map_err(|_|"ANDROID_SCHEDULER_UNAVAILABLE".into())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_nanzhufeng_zhitou_poc_NativeIdentitySession_invalidate(
    _env:jni::JNIEnv<'_>,_class:jni::objects::JClass<'_>) {
    if let Some(state)=STATE.get() {
        state.invalidated.fetch_add(1,Ordering::SeqCst);
        if let Ok(mut session)=state.session.try_lock() {session.suspend();}
    }
}

fn endpoint()->Result<&'static str,String> {
    if let Some(base)=option_env!("NANFENG_ANDROID_IDENTITY_BASE") {
        if base.starts_with("https://") && !base.ends_with('/') {return Ok(base);}
        return Err("IDENTITY_ENDPOINT_INVALID".into());
    }
    // The existing local invitation service can be bound to an isolated emulator
    // with an explicit ADB reverse. This is only an engineering build transport.
    if cfg!(all(feature="foundation-probe",debug_assertions)) {return Ok("http://127.0.0.1:17365");}
    Err("IDENTITY_SERVICE_NOT_CONFIGURED".into())
}
#[derive(Deserialize)]
struct Reply {status:u16,body:String}
struct NativeTransport {handle:PluginHandle<tauri::Wry>}
pub(crate) fn cloud_network_diagnostics(app:&tauri::AppHandle)->Vec<crate::local_diagnostics::CloudNetworkEntry>{
    let Some(handle)=app.try_state::<TransportHandle>() else {return Vec::new()};
    #[derive(Deserialize)]
    struct Snapshot {entries:Vec<crate::local_diagnostics::CloudNetworkEntry>}
    handle.0.run_mobile_plugin::<Snapshot>("cloudDiagnostics",json!({}))
        .map(|snapshot|snapshot.entries.into_iter().rev().take(32).collect::<Vec<_>>().into_iter().rev().collect())
        .unwrap_or_default()
}
impl NativeTransport {
    fn request(&mut self,path:&str,body:Option<Value>,token:Option<&str>)->Result<Value,String> {
        let google=matches!(path,"/google-login"|"/remembered-profile"|"/remembered-logout") || token.is_some_and(|v|v.starts_with("nanfeng-google-v1:"))
            || path=="/health" && endpoint().is_err();
        let base=if google {""} else {endpoint()?};
        let args=json!({"base":base,"path":path,"body":body.map(|v|v.to_string()),"token":token});
        let reply:Reply=self.handle.run_mobile_plugin(if google {"cloudRequest"} else {"request"},args).map_err(|_|"NETWORK_UNAVAILABLE")?;
        if reply.body.len()>65536 {return Err("AUTH_PROTOCOL".into());}
        let raw=zeroize::Zeroizing::new(reply.body);
        let value:Value=serde_json::from_str(&raw).map_err(|_|"AUTH_PROTOCOL")?;
        if !(200..300).contains(&reply.status) {
            let code=value.get("code").and_then(Value::as_str).unwrap_or("AUTH_PROTOCOL");
            // Only protocol error codes cross the native boundary, never an arbitrary server body.
            if code.len()>80 || !code.bytes().all(|b|b.is_ascii_uppercase() || b==b'_') {
                return Err("AUTH_PROTOCOL".into());
            }
            return Err(code.into());
        }
        Ok(value)
    }
}
impl Transport for NativeTransport {
    fn post(&mut self,path:&str,body:Value,token:Option<&str>)->Result<Value,String> {
        self.request(path,Some(body),token)
    }
}

// The same foreground lease/session gate as identity_action, without Provider I/O.
async fn local_ai<T:Send+'static>(app:tauri::AppHandle,state:IdentityState,
    operation:impl FnOnce(&mut Runtime<AndroidKeyStore>,&AndroidKeyStore,&mut NativeTransport)->Result<T,String>+Send+'static)
    -> Result<T,String> {
    let status=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
    if !status.authorized(){return Err("ASSET_ACCESS_LOCKED".into());}
    let handle=app.state::<TransportHandle>().0.clone();let epoch=state.invalidated.load(Ordering::SeqCst);let after=state.clone();
    let (result,keys)=tauri::async_runtime::spawn_blocking(move||std::thread::scope(|scope| {
        std::thread::Builder::new().name("mobile-ai-settings".into()).stack_size(8*1024*1024).spawn_scoped(scope,move|| -> Result<(T,Arc<AndroidKeyStore>),String> {
            let keys=Arc::new(AndroidKeyStore::new(&app).map_err(|_|"ASSET_ACCESS_LOCKED")?);
            let mut session=state.session.lock().map_err(|_|"IDENTITY_UNAVAILABLE")?;
            if state.invalidated.load(Ordering::SeqCst)!=epoch {session.suspend();return Err("ASSET_ACCESS_CHANGED".into());}
            let generation=keys.asset_generation();let mut transport=NativeTransport{handle};
            if session.generation!=generation {session.suspend();}
            if session.runtime.is_none() {
                let base=app.path().app_local_data_dir().map_err(|_|"IDENTITY_UNAVAILABLE")?.join("identity-mobile-v1");
                let mut runtime=Runtime::open(base,keys.clone())?;
                if let Some(resume)=session.resume.take(){runtime.restore_native_identity(resume,&mut transport)?;}
                session.runtime=Some(runtime);session.generation=generation;
            }
            keys.verify_asset_lease().map_err(|_|"ASSET_ACCESS_CHANGED")?;
            let result=operation(session.runtime.as_mut().ok_or("NOT_SIGNED_IN")?,&keys,&mut transport);
            if keys.verify_asset_lease().is_err() || state.invalidated.load(Ordering::SeqCst)!=epoch {
                session.suspend();return Err("ASSET_ACCESS_CHANGED".into());
            }
            Ok((result?,keys))
        }).map_err(|_|"AI_SETTINGS_UNAVAILABLE")?.join().map_err(|_|"AI_SETTINGS_RESULT_UNKNOWN".to_owned())?
    })).await.map_err(|_|"AI_SETTINGS_RESULT_UNKNOWN")??;
    if keys.verify_asset_lease().is_err() || after.invalidated.load(Ordering::SeqCst)!=epoch {
        if let Ok(mut session)=after.session.lock(){session.suspend();}
        return Err("ASSET_ACCESS_CHANGED".into());
    }
    Ok(result)
}
#[tauri::command]
pub fn identity_ai_route(mode:nanfeng_core::ai_routing::Mode,risks:Vec<nanfeng_core::ai_routing::Risk>,include_preparation:bool)
    -> Result<Vec<nanfeng_core::ai_routing::Stage>,String> {
    let mut stages=nanfeng_core::ai_routing::route(mode,&risks).map_err(|_|"AI_ROUTE_INVALID")?;
    if include_preparation {stages.insert(0,nanfeng_core::ai_routing::preparation_stage());}Ok(stages)
}
#[tauri::command]
pub async fn identity_ai_service_settings(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    save:Option<nanfeng_storage::ai_service_settings::Settings>)->Result<nanfeng_storage::ai_service_settings::Settings,String> {
    local_ai(app,state.inner().clone(),move|runtime,keys,transport|runtime.ai_service_settings(&key,&access_id,save,keys,transport)).await
}
#[tauri::command]
pub async fn identity_provider_key_reveal(
    app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    revision:u64,reference:nanfeng_core::ai_workflow::ProviderCredentialRef,
)->Result<zeroize::Zeroizing<String>,String>{
    local_ai(app,state.inner().clone(),move|runtime,keys,transport|
        runtime.ai_reveal_provider_key(&key,&access_id,revision,&reference,keys,transport)).await
}
#[tauri::command]
pub async fn identity_provider_key_save(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    provider:String,secret:String)->Result<nanfeng_core::ai_workflow::ProviderCredentialRef,String> {
    let secret=zeroize::Zeroizing::new(secret);
    local_ai(app,state.inner().clone(),move|runtime,keys,transport|runtime.save_provider_key(&key,&access_id,provider,secret,transport,
        |reference,secret|keys.create_provider(reference,secret))).await
}
#[tauri::command]
pub async fn identity_broker_credentials(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    command:nanfeng_storage::broker_secret_bindings::Command)->Result<nanfeng_storage::broker_secret_bindings::Status,String>{
    // local_ai is the shared foreground authorization worker; it does not gate AI enablement.
    local_ai(app,state.inner().clone(),move|runtime,keys,transport|runtime.broker_credentials(&key,&access_id,command,keys,transport)).await
}
#[derive(Serialize)]
pub struct ConnectionView {current_session:bool,receipt:nanfeng_storage::ai_service_settings::ConnectionReceipt}
#[tauri::command]
pub async fn identity_ai_connection_test(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,key:String,access_id:String,test:Option<Value>)
    -> Result<Vec<ConnectionView>,String> {
    ai::connection(app,state.inner().clone(),key,access_id,test).await
}
#[derive(Serialize)]
#[serde(rename_all="snake_case")]
pub enum ServiceStatus {Ready,Offline,Incompatible}
pub(crate) fn native_transport_registered(app:&tauri::AppHandle)->bool {
    app.try_state::<TransportHandle>().is_some()
}
#[tauri::command]
pub async fn identity_service_status(app:tauri::AppHandle)->ServiceStatus {
    let handle=app.state::<TransportHandle>().0.clone();
    tauri::async_runtime::spawn_blocking(move|| {
        match (NativeTransport{handle}).request("/health",None,None) {
            Ok(v) if matches!(v.get("service").and_then(Value::as_str),Some("nanfeng-local-identity"|"nanfeng-google-identity"))
                && v.get("protocol").and_then(Value::as_u64)==Some(1)=>ServiceStatus::Ready,
            Ok(_)=>ServiceStatus::Incompatible,Err(_)=>ServiceStatus::Offline,
        }
    }).await.unwrap_or(ServiceStatus::Offline)
}
#[tauri::command]
pub async fn identity_action(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,request:Request)
    ->Result<Response,String> {
    let revoke=matches!(&request,Request::Logout|Request::Revoke{..}|Request::ResetPassword{..});
    let replacing=matches!(&request,Request::GoogleLogin|Request::Login{..}|Request::Offline{..}) && {
        let session=state.session.lock().map_err(|_|"IDENTITY_UNAVAILABLE")?;
        session.resume.is_some() || session.runtime.as_ref().and_then(|runtime|runtime.resume_identity()).is_some()
    };
    if replacing {
        crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Lock).await?;
        let mut session=state.session.lock().map_err(|_|"IDENTITY_UNAVAILABLE")?;
        session.suspend();session.resume=None;session.automation_receipt=None;
    }
    if revoke {
        // Persist revocation before a provider can time out or the process can die.
        // Retain the current foreground lease just long enough for the original logout/revoke flow.
        crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::ForgetWindow).await?;
    }
    let result=identity_action_inner(app.clone(),state,request).await;
    let denied=result.as_ref().is_ok_and(|response|response.revokes_asset_window());
    if revoke || denied {
        crate::android_asset_access::asset_access_action(app,crate::android_asset_access::Request::Lock).await?;
    }
    result
}

async fn identity_action_inner(app:tauri::AppHandle,state:tauri::State<'_,IdentityState>,request:Request)
    ->Result<Response,String> {
    if matches!(&request,Request::Logout){
        crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::SetEntryActive{active:false}).await?;
        state.invalidated.fetch_add(1,Ordering::SeqCst);
    }
    let request=match request {
        Request::Finance{key,access_id,operation}=>match *operation {
            crate::ledger::Request::AiSendConfirm{token,confirmed}=>{
                ai::send(app.clone(),state.inner().clone(),key.clone(),access_id.clone(),token,confirmed).await?;
                Request::Finance{key,access_id,operation:Box::new(crate::ledger::Request::AiView)}
            },operation=>Request::Finance{key,access_id,operation:Box::new(operation)},
        },other=>other,
    };
    if matches!(&request,Request::Boot|Request::Logout) {
        let status=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
        if !status.authorized() {
            let logout=matches!(&request,Request::Logout);
            let handle=app.state::<TransportHandle>().0.clone();
            let result=tauri::async_runtime::spawn_blocking(move|| {
                let path=if logout{"/remembered-logout"}else{"/remembered-profile"};
                let value=(NativeTransport{handle}).request(path,None,None)?;
                if logout||value.as_object().is_some_and(|v|v.is_empty()){return Ok((None,None))}
                let (profile,avatar)=crate::mobile_identity::google_profile(value)?;
                Ok::<_,String>((Some(profile),avatar))
            }).await.map_err(|_|"GOOGLE_SESSION_UNAVAILABLE")?;
            if logout {
                state.invalidated.fetch_add(1,Ordering::SeqCst);
                if let Ok(mut session)=state.session.lock(){session.suspend();session.resume=None;session.automation_receipt=None;}
            }
            return Ok(match result {
                Ok((profile,avatar))=>Response::remembered_google(profile,avatar,None),
                Err(error)=>Response::remembered_google(None,None,Some(error)),
            });
        }
    }
    if matches!(&request,Request::GoogleLogin|Request::Login{..}|Request::Offline{..}|Request::Activate{..}) {
        let status=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
        if !status.authorized() {
            let status=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Unlock).await?;
            if !status.authorized(){return Err("ASSET_ACCESS_LOCKED".into());}
        }
    }
    let state=state.inner().clone();
    let handle=app.state::<TransportHandle>().0.clone();
    let epoch=state.invalidated.load(Ordering::SeqCst);
    let state_after=state.clone();
    let (result,keys)=tauri::async_runtime::spawn_blocking(move|| {
        std::thread::scope(|scope|std::thread::Builder::new().name("mobile-identity".into())
            .stack_size(8*1024*1024).spawn_scoped(scope,move|| {
                let keys=match AndroidKeyStore::new(&app) {
                    Ok(keys)=>Arc::new(keys),Err(_)=>{
                        if let Ok(mut session)=state.session.lock(){session.suspend();}
                        return Err("ASSET_ACCESS_LOCKED".to_string());
                    }
                };
                let mut session=state.session.lock().map_err(|_|"身份状态需要重启")?;
                if state.invalidated.load(Ordering::SeqCst)!=epoch {session.suspend();return Err("ASSET_ACCESS_CHANGED".into());}
                let mut transport=NativeTransport{handle};
                let generation=keys.asset_generation();
                if session.generation!=generation {session.suspend();}
                if session.runtime.is_none() {
                    let base=app.path().app_local_data_dir().map_err(|_|"无法定位应用身份目录")?.join("identity-mobile-v1");
                    let mut runtime=Runtime::open(base,keys.clone())?;
                    if let Some(resume)=session.resume.take() {
                        let owner=resume.0.clone();runtime.restore_native_identity(resume,&mut transport)?;
                        if let Some((saved_owner,receipt))=session.automation_receipt.take(){
                            if saved_owner!=owner{return Err("IDENTITY_MISMATCH".into())}
                            runtime.restore_automation(&owner,receipt)?;
                        }
                    }
                    session.runtime=Some(runtime);session.generation=generation;
                }
                keys.verify_asset_lease().map_err(|_|"ASSET_ACCESS_CHANGED")?;
                let notification_generation=session.generation.clone();
                session.runtime.as_mut().ok_or("NOT_SIGNED_IN")?.attach_notifications(Arc::new(Notifications{handle:transport.handle.clone(),generation:notification_generation}));
                let result=session.runtime.as_mut().ok_or("NOT_SIGNED_IN")?.dispatch(request,&mut transport);
                if keys.verify_asset_lease().is_err() || state.invalidated.load(Ordering::SeqCst)!=epoch {
                    session.suspend();return Err("ASSET_ACCESS_CHANGED".into());
                }
                Ok((result?,keys))
            }).map_err(|_|"身份任务未启动")?.join().map_err(|_|"身份任务中断")?)
    }).await.map_err(|_|"身份任务未完成")??;
    if keys.verify_asset_lease().is_err() || state_after.invalidated.load(Ordering::SeqCst)!=epoch {
        if let Ok(mut session)=state_after.session.lock(){session.suspend();}
        return Err("ASSET_ACCESS_CHANGED".into());
    }
    Ok(result)
}

// Public market GET does not acquire the identity or asset session.
pub(crate) fn public_background(app:&tauri::AppHandle,action:&str)->Result<Value,String>{
 if !["state","enable","disable"].contains(&action){return Err("后台任务操作无效。".into())}
 app.state::<TransportHandle>().0.run_mobile_plugin("publicBackground",json!({"action":action}))
  .map_err(|_|"公开行情后台任务暂不可用，请重新读取；停止结果未确认前请在系统设置中核对应用后台权限。".into())
}
pub(crate) fn public_market_get(app:&tauri::AppHandle,url:&str,max_bytes:usize)->Result<(String,u64),String>{
 let handle=app.state::<TransportHandle>().0.clone();
 let value=handle.run_mobile_plugin::<serde_json::Value>("publicMarket",serde_json::json!({"url":url})).map_err(|error|{
  use tauri::plugin::mobile::PluginInvokeError;
  match error {
   PluginInvokeError::InvokeRejected(reply)=>match reply.message.as_deref(){
    Some("MARKET_DNS_UNAVAILABLE")=>"行情域名解析失败，请检查网络或DNS后重试。",
    Some("MARKET_TLS_UNAVAILABLE")=>"行情安全连接失败，请检查设备时间或网络代理后重试。",
    Some("MARKET_REQUEST_TIMEOUT")=>"行情连接超时，上次报价保留，请稍后重试。",
    Some("MARKET_INVALID_REQUEST")=>"行情原生请求无法解析，请更新应用后重试。",
    Some("MARKET_INVALID_RESPONSE")=>"行情来源响应无法核实，上次报价保留。",
    Some("MARKET_NETWORK_UNAVAILABLE")=>"行情网络连接不可用，请检查网络后重试。",
    Some("MARKET_TRANSPORT_UNAVAILABLE")=>"行情传输暂不可用，请重新进入应用后重试。",
    _=>"行情原生服务未接受请求，请重新进入应用后重试。",
   },
   PluginInvokeError::UnreachableWebview=>"行情页面尚未就绪，请重新进入应用后重试。",
   _=>"行情原生连接未就绪，请重新进入应用后重试。",
  }.to_string()
 })?;
 let status=value.get("status").and_then(serde_json::Value::as_u64).unwrap_or(0);
 if status!=200{return Err(if (100..=599).contains(&status){format!("行情服务暂不可用（HTTP {status}），请稍后重试。")}else{"行情连接响应无效，请重试。".into()})}
 let body=value.get("body").and_then(serde_json::Value::as_str).filter(|s|!s.is_empty()&&s.len()<=max_bytes).ok_or("行情响应无效。")?;
 let fetched=value.get("fetchedMs").and_then(Value::as_u64).filter(|v|*v>0).ok_or("行情采集时间缺失。")?;
 Ok((body.to_owned(),fetched))
}
