//! Diagnostics accepts no free text: sensitive values cannot enter its journal.
use std::{collections::VecDeque, io::Write, sync::{Mutex, OnceLock}, time::{SystemTime, UNIX_EPOCH}};
use serde::Serialize;
use tauri::Manager;

#[derive(Clone, serde::Deserialize, Serialize)]
#[serde(rename_all="SCREAMING_SNAKE_CASE")]
pub(crate) enum CloudOperation { Settings, User, Refresh, Login, Logout, BackendCheck, Other }
#[derive(Clone, serde::Deserialize, Serialize)]
#[serde(rename_all="SCREAMING_SNAKE_CASE")]
pub(crate) enum CloudOutcome { Success, Dns, Timeout, Connect, Tls, Io, Server, RateLimit, Auth, Protocol }
#[derive(Clone, serde::Deserialize, Serialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct CloudNetworkEntry {
    at:u64, operation:CloudOperation, outcome:CloudOutcome, status:u16, elapsed_ms:u64, attempt:u8,
}

const LIMIT: usize = 128;
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Event { IdentityAction, Boot, Authentication, SessionCheck, Logout, Devices, Preferences, PrivateSample, Finance, PdfExtraction, HealthCheck, Export }
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Outcome { Completed, Failed }
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry { at: u64, event: Event, outcome: Outcome }
static JOURNAL: OnceLock<Mutex<VecDeque<Entry>>> = OnceLock::new();
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|v| v.as_secs()).unwrap_or(0) }
pub(crate) fn record(event: Event, outcome: Outcome) {
    if let Ok(mut entries) = JOURNAL.get_or_init(Default::default).lock() {
        if entries.len() == LIMIT { entries.pop_front(); }
        entries.push_back(Entry { at: now(), event, outcome });
    }
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Report {
    schema: &'static str, app_version: &'static str, git_commit: &'static str, source_state: &'static str,
    platform: &'static str,
    build_epoch_seconds: &'static str, checked_at: u64,
    identity_service: &'static str, bundled_resources: &'static str,
    diagnostic_directory: &'static str, private_database: &'static str,
    journal_scope: &'static str, entries: Vec<Entry>,
    cloud_network:Vec<CloudNetworkEntry>,
}
fn root(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let base = crate::identity_workspace_root::resolve_identity_client_base(
        app.path().app_local_data_dir().map_err(|_| "无法定位诊断目录")?.join("identity-client-v1"),
        crate::identity_workspace_root::configured_probe_root())?;
    Ok(base.parent().ok_or("无法定位诊断目录")?.join("diagnostics-v1"))
}
fn directory_check(path: &std::path::Path) -> bool {
    if std::fs::create_dir_all(path).is_err() { return false; }
    // Unique temporary file, removed on every return by tempfile's RAII.
    tempfile::NamedTempFile::new_in(path).and_then(|mut f| { f.write_all(b"diagnostic-check")?; f.as_file().sync_all() }).is_ok()
}
#[tauri::command]
pub(crate) async fn local_diagnostic_check(app: tauri::AppHandle) -> Result<CheckReceipt, String> {
    let directory = root(&app)?.display().to_string();
    Ok(CheckReceipt { report: check_report(app).await?, directory })
}
#[derive(Serialize)]
pub(crate) struct CheckReceipt { report: Report, directory: String }
async fn check_report(app: tauri::AppHandle) -> Result<Report, String> {
    #[cfg(target_os = "android")]
    let identity = if crate::android_identity::native_transport_registered(&app) {
        match crate::android_identity::identity_service_status(app.clone()).await {
            crate::android_identity::ServiceStatus::Ready => "ready",
            crate::android_identity::ServiceStatus::Offline => "offline",
            crate::android_identity::ServiceStatus::Incompatible => "incompatible",
        }
    } else { "offline" };
    tauri::async_runtime::spawn_blocking(move || {
        // Read-only loopback probe. Never starts/restarts the identity service.
        #[cfg(target_os = "windows")]
        let identity = match crate::identity_client::probe_service_status() {
            crate::identity_client::ServiceStatus::Ready => "ready",
            crate::identity_client::ServiceStatus::Offline => "offline",
            crate::identity_client::ServiceStatus::Incompatible => "incompatible",
        };
        #[cfg(target_os = "windows")]
        let bundled = app.path().resource_dir().ok().is_some_and(|p| {
            let p = p.join("runtime-resources/identity-service");
            p.join("node.exe").is_file() && p.join("src/server.mjs").is_file()
                && p.join("node_modules/better-auth").is_dir()
        });
        #[cfg(target_os = "android")]
        let bundled = crate::android_identity::native_transport_registered(&app);
        let writable = root(&app).is_ok_and(|p| directory_check(&p));
        #[cfg(target_os="android")]
        let cloud_network=crate::android_identity::cloud_network_diagnostics(&app);
        #[cfg(not(target_os="android"))]
        let cloud_network=Vec::new();
        record(Event::HealthCheck, if identity == "ready" && bundled && writable { Outcome::Completed } else { Outcome::Failed });
        let entries = JOURNAL.get_or_init(Default::default).lock().map_err(|_| "诊断记录暂不可读，请重试")?.iter().cloned().collect();
        Ok(Report { schema: "nanfeng-local-diagnostics-v1", app_version: env!("CARGO_PKG_VERSION"),
            platform: if cfg!(target_os = "android") { "android" } else { "windows" },
            git_commit: env!("NANFENG_BUILD_COMMIT"), source_state: env!("NANFENG_BUILD_SOURCE_STATE"), build_epoch_seconds: env!("NANFENG_BUILD_EPOCH_SECONDS"),
            checked_at: now(), identity_service: identity, bundled_resources: if bundled { "present" } else { "missing" },
            diagnostic_directory: if writable { "writable" } else { "unavailable" }, private_database: "not_checked",
            journal_scope: "current_process_bounded_code_only", entries, cloud_network })
    }).await.map_err(|_| "自检中断，请重试")?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportReceipt { file_name: String, directory: String, bytes: usize }
// The renderer submits no text or path. Export rechecks and builds its own typed report.
#[tauri::command]
pub(crate) async fn local_diagnostic_export(app: tauri::AppHandle) -> Result<ExportReceipt, String> {
    let report = check_report(app.clone()).await?;
    let result = (|| {
        let directory = root(&app)?;
        std::fs::create_dir_all(&directory).map_err(|_| "诊断目录不可写，请检查磁盘后重试")?;
        let file_name = format!("nanfeng-diagnostics-{}.json", uuid::Uuid::new_v4());
        let bytes = serde_json::to_vec_pretty(&report).map_err(|_| "诊断编码失败")?;
        let mut temporary = tempfile::NamedTempFile::new_in(&directory).map_err(|_| "诊断文件创建失败")?;
        temporary.write_all(&bytes).and_then(|_| temporary.as_file().sync_all()).map_err(|_| "诊断文件写入失败")?;
        temporary.persist_noclobber(directory.join(&file_name)).map_err(|_| "诊断文件保存失败")?;
        Ok(ExportReceipt { file_name, directory: directory.display().to_string(), bytes: bytes.len() })
    })();
    record(Event::Export, if result.is_ok() { Outcome::Completed } else { Outcome::Failed });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloud_network_diagnostics_reject_free_text_and_secret_fields(){
        let entry=serde_json::json!({"at":1,"operation":"USER","outcome":"DNS","status":0,"elapsedMs":3,"attempt":1});
        assert!(serde_json::from_value::<CloudNetworkEntry>(entry.clone()).is_ok());
        let mut secret=entry.clone();secret["token"]=serde_json::json!("must never enter diagnostics");
        assert!(serde_json::from_value::<CloudNetworkEntry>(secret).is_err());
        let mut text=entry;text["outcome"]=serde_json::json!("arbitrary server text");
        assert!(serde_json::from_value::<CloudNetworkEntry>(text).is_err());
    }
    #[test]
    fn journal_is_bounded_and_serializes_only_closed_codes() {
        for _ in 0..LIMIT+12 { record(Event::IdentityAction, Outcome::Failed); }
        let entries = JOURNAL.get_or_init(Default::default).lock().unwrap();
        assert_eq!(entries.len(), LIMIT);
        for entry in entries.iter() {
            let value = serde_json::to_value(entry).unwrap();
            assert_eq!(value.as_object().unwrap().len(), 3);
            assert_eq!(value["event"], "identity_action");
            assert_eq!(value["outcome"], "failed");
        }
    }
    #[test]
    fn writable_check_removes_probe_and_detects_file_as_directory() {
        let temporary = tempfile::tempdir().unwrap();
        assert!(directory_check(temporary.path()));
        assert_eq!(std::fs::read_dir(temporary.path()).unwrap().count(), 0);
        let file = temporary.path().join("not-directory"); std::fs::write(&file, b"unchanged").unwrap();
        assert!(!directory_check(&file));
        assert_eq!(std::fs::read(file).unwrap(), b"unchanged");
    }
}
