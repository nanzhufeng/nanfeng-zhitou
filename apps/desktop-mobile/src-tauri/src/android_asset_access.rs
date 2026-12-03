//! System authentication adapter, independent of invitation identity and ledger ownership.
use serde::{Deserialize, Serialize};
use tauri::{plugin::{PluginHandle, TauriPlugin}, Manager};

struct AccessHandle(PluginHandle<tauri::Wry>);
pub fn init() -> TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("asset-access")
        .setup(|app, api| {
            app.manage(AccessHandle(api.register_android_plugin(
                "com.nanzhufeng.zhitou.poc", "AssetAccessPlugin")?));
            Ok(())
        }).build()
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Status,
    Unlock,
    Lock,
    ForgetWindow,
    Configure,
    SetAutoLock { minutes: u32 },
    SetEntryActive { active: bool },
    Acknowledge { generation: String },
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Status {
    supported: bool,
    auto_lock_minutes: u32,
    device_secure: bool,
    unlocked: bool,
    remaining_ms: Option<u64>,
    generation: String,
    scope_generation: String,
    authenticating: bool,
    method: String,
    reason: String,
}
impl Status {
    pub(crate) fn authorized(&self)->bool {self.supported && self.device_secure && self.unlocked}
    pub(crate) fn same_authorized_scope(&self, before: &Self) -> bool {
        self.supported && self.device_secure && self.unlocked
            && self.scope_generation == before.scope_generation
    }
    pub(crate) fn generation(&self) -> &str { &self.generation }
}

#[tauri::command]
pub async fn asset_access_action(app: tauri::AppHandle, request: Request) -> Result<Status, String> {
    let (command, arguments) = match request {
        Request::SetEntryActive { active } => ("setEntryActive", serde_json::json!({"active":active})),
        Request::Status => ("status", serde_json::json!({})),
        Request::Unlock => ("unlock", serde_json::json!({})),
        Request::Lock => ("lock", serde_json::json!({})),
        Request::ForgetWindow => ("forgetWindow", serde_json::json!({})),
        Request::SetAutoLock { minutes } => {
            if ![30,60,120,240,480,720,1440].contains(&minutes) { return Err("锁定时间必须为30分钟至24小时的可选档位。".into()); }
            ("setAutoLock", serde_json::json!({"minutes":minutes}))
        },
        Request::Configure => ("configure", serde_json::json!({})),
        Request::Acknowledge { generation } => ("acknowledge", serde_json::json!({"generation":generation})),
    };
    app.state::<AccessHandle>().0.run_mobile_plugin_async(command, arguments)
        .await.map_err(|_| "系统资产验证未完成，请返回前台后重试。".into())
}

// A lease holds the native epoch captured before any sensitive I/O. A later successful
// authentication cannot rescue a result from an older lifecycle/identity generation.
pub struct Lease(crate::android_keys::AndroidKeyStore);
impl Lease {
    pub fn acquire(app: &tauri::AppHandle) -> Result<Self, String> {
        crate::android_keys::AndroidKeyStore::new(app).map(Self)
            .map_err(|_| "私人资料已锁定，请先完成系统资产验证。".into())
    }
    pub fn verify(&self) -> Result<(), String> {
        self.0.verify_asset_lease()
            .map_err(|_| "私人资料授权已失效，请重新验证后读取。".into())
    }
    pub fn generation(&self) -> String { self.0.asset_generation() }
}

/// Recheck after worker completion as well as before I/O. The worker's old
/// result must not become readable while queued behind a foreground transition.
pub async fn guarded<T, F>(app: tauri::AppHandle, operation: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&tauri::AppHandle, &Lease) -> Result<T, String> + Send + 'static,
{
    let (result, lease) = tauri::async_runtime::spawn_blocking(move || {
        let lease = Lease::acquire(&app)?;
        let result = operation(&app, &lease)?;
        lease.verify()?;
        Ok::<_, String>((result, lease))
    }).await.map_err(|_| "私人资料处理未完成。".to_owned())??;
    lease.verify()?;
    Ok(result)
}
