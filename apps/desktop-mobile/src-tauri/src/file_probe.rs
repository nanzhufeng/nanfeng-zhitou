//! Windows engineering file review. Source bytes stay native and are immutable.
use nanfeng_core::file_input::{FileDraft, FileEvidence, ReviewedFile};
use serde::Serialize;
use std::{
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;
use zeroize::Zeroizing;

struct Pending {
    draft: FileDraft,
    bytes: Zeroizing<Vec<u8>>,
}
#[derive(Default)]
pub struct FileState(Mutex<Option<Pending>>);

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum FileSelection {
    Cancelled,
    Ready {
        #[serde(rename = "candidateId")]
        candidate_id: String,
        evidence: FileEvidence,
    },
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredFile {
    document: ReviewedFile,
    confirmed_at: String,
}

#[tauri::command]
pub async fn select_file_probe(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<FileSelection, String> {
    if window.label() != "main" {
        return Err("请从工程主窗口选择文件。".into());
    }
    let owner = window.hwnd().map_err(|_| "无法定位工程窗口。")?.0 as usize;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<FileState>();
        let mut pending = state
            .0
            .try_lock()
            .map_err(|_| "另一个文件操作仍在进行，请先完成或取消。")?;
        *pending = None;
        let selected = std::thread::Builder::new()
            .name("file-picker-sta".into())
            .spawn(move || crate::windows_file_source::pick(owner))
            .map_err(|_| "无法启动文件选择任务。")?
            .join()
            .map_err(|_| "文件选择任务意外结束。")??;
        let Some(selected) = selected else {
            return Ok(FileSelection::Cancelled);
        };
        let candidate_id = uuid::Uuid::new_v4().to_string();
        let draft = FileDraft::from_bytes(candidate_id.clone(), selected.name, &selected.bytes)
            .map_err(|e| e.to_string())?;
        let evidence = draft.evidence().clone();
        *pending = Some(Pending {
            draft,
            bytes: selected.bytes,
        });
        Ok(FileSelection::Ready {
            candidate_id,
            evidence,
        })
    })
    .await
    .map_err(|_| "文件读取任务意外结束。")?
}

#[tauri::command]
pub async fn confirm_file_probe(
    app: tauri::AppHandle,
    candidate_id: String,
    reviewed_text: String,
) -> Result<StoredFile, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<FileState>();
        let guard = state.0.try_lock().map_err(|_| "另一个文件操作仍在进行，请稍后重试。")?;
        let pending = guard.as_ref().ok_or("没有待确认文件，请重新选择。")?;
        let reviewed = pending.draft.review(&candidate_id, reviewed_text).map_err(|e| e.to_string())?;
        let encoded = serde_json::to_string(&reviewed).map_err(|_| "审阅内容编码失败。")?;
        let time = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| "本机时间无效。")?.as_millis().to_string();
        let (mut vault, _) = crate::persistent_probe::open_fixture(&app, true)?;
        let (stored, confirmed_at): (String, String) = vault.database().write(|tx| {
            tx.execute("INSERT OR IGNORE INTO file_probe_samples(candidate_id,document_json,original_file,confirmed_at) VALUES (?1,?2,?3,?4)", (&candidate_id, &encoded, pending.bytes.as_slice(), &time))?;
            tx.query_row("SELECT document_json,confirmed_at FROM file_probe_samples WHERE candidate_id=?1", [&candidate_id], |row| Ok((row.get(0)?, row.get(1)?)))
        }).map_err(|e| e.to_string())?;
        if stored != encoded { return Err("此候选已确认，不会覆盖；请重新选择生成新候选。".into()); }
        Ok(StoredFile { document: reviewed, confirmed_at })
    }).await.map_err(|_| "确认文件样本任务意外结束。")?
}

#[tauri::command]
pub async fn read_file_probe(app: tauri::AppHandle) -> Result<StoredFile, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (mut vault, _) = crate::persistent_probe::open_fixture(&app, false)?;
        let (encoded, bytes, confirmed_at): (String, Zeroizing<Vec<u8>>, String) = vault.database().read(|conn| {
            conn.query_row("SELECT document_json,original_file,confirmed_at FROM file_probe_samples ORDER BY seq DESC LIMIT 1", [], |row| Ok((row.get(0)?, Zeroizing::new(row.get(1)?), row.get(2)?)))
        }).map_err(|_| "尚无已确认文件样本，或样本无法读取。")?;
        let document: ReviewedFile = serde_json::from_str(&encoded).map_err(|_| "已保存的文件样本格式无效。")?;
        let verified = FileDraft::from_bytes(document.candidate_id.clone(), document.evidence.file_name.clone(), &bytes).map_err(|e| e.to_string())?;
        if verified.evidence() != &document.evidence { return Err("原始文件与保存的来源证据不一致。".into()); }
        verified.review(&document.candidate_id, document.reviewed_text.clone()).map_err(|e| e.to_string())?;
        Ok(StoredFile { document, confirmed_at })
    }).await.map_err(|_| "恢复文件样本任务意外结束。")?
}
