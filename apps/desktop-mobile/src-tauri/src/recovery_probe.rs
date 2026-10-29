//! Native command boundary. No recovery secret or arbitrary frontend path input.
use crate::{
    recovery_workflow::{RecoveryView, RecoveryWorkflow},
    windows_file_source::{RecoveryPicker, pick_recovery_path},
};
use nanfeng_storage::credentials::WindowsKeyStore;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::Manager;

#[derive(Default)]
pub struct RecoveryState(Mutex<Option<RecoveryWorkflow<WindowsKeyStore>>>);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecoveryAction {
    Prepare,
    SaveMaterial,
    Acknowledge,
    SelectBackup,
    VerifyMaterial,
    Restore,
    Read,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryResponse {
    view: RecoveryView,
    error: Option<String>,
}

#[tauri::command]
pub async fn recovery_probe_action(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    action: RecoveryAction,
    candidate_id: Option<String>,
    confirmed: bool,
) -> Result<RecoveryResponse, String> {
    if window.label() != "main" {
        return Err("请从工程主窗口使用恢复流程。".into());
    }
    let owner = window.hwnd().map_err(|_| "无法定位工程窗口。")?.0 as usize;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<RecoveryState>();
        let mut guard = state
            .0
            .try_lock()
            .map_err(|_| "另一个恢复操作仍在进行，请先完成或取消。")?;
        if guard.is_none() {
            let root = app
                .path()
                .app_local_data_dir()
                .map_err(|_| "无法定位独立恢复工程目录。")?
                .join("foundation-recovery-v1");
            let keys = Arc::new(WindowsKeyStore::new().map_err(|e| e.to_string())?);
            *guard = Some(RecoveryWorkflow::new(root, keys)?);
        }
        let flow = guard.as_mut().ok_or("恢复工程状态不可用。")?;
        let id = candidate_id.as_deref().unwrap_or("");
        let mut cancelled = false;
        let result = (|| -> Result<(), String> {
            match action {
                RecoveryAction::Prepare => flow.prepare_export(),
                RecoveryAction::Acknowledge => flow.acknowledge_export(id, confirmed),
                RecoveryAction::Restore => flow.confirm_restore(id, confirmed),
                RecoveryAction::Read => flow.read_latest(),
                RecoveryAction::SaveMaterial
                | RecoveryAction::SelectBackup
                | RecoveryAction::VerifyMaterial => {
                    let (purpose, folder) = match action {
                        RecoveryAction::SaveMaterial => {
                            (RecoveryPicker::SaveMaterial, flow.folder("materials"))
                        }
                        RecoveryAction::SelectBackup => {
                            flow.reset_pending();
                            (RecoveryPicker::Backup, flow.folder("backups"))
                        }
                        _ => {
                            flow.invalidate_verification(id)?;
                            (RecoveryPicker::Material, flow.folder("materials"))
                        }
                    };
                    let name = format!("{}.nfzrecovery", uuid::Uuid::new_v4());
                    let selected = std::thread::Builder::new()
                        .name("recovery-picker-sta".into())
                        .spawn(move || pick_recovery_path(owner, purpose, &folder, &name))
                        .map_err(|_| "无法打开恢复文件窗口。")?
                        .join()
                        .map_err(|_| "恢复文件窗口意外结束。")??;
                    let Some(path) = selected else {
                        cancelled = true;
                        return Ok(());
                    };
                    match action {
                        RecoveryAction::SaveMaterial => flow.export_material(id, &path),
                        RecoveryAction::SelectBackup => flow.select_backup(&path),
                        _ => flow.verify_material(id, &path),
                    }
                }
            }
        })();
        Ok(RecoveryResponse {
            view: flow.view(cancelled),
            error: result.err(),
        })
    })
    .await
    .map_err(|_| "恢复工程任务意外结束。")?
}
