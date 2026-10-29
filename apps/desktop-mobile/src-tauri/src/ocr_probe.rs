//! Android engineering intake. Raw images stay native and enter SQLCipher only on review.
use nanfeng_core::ocr::{MAX_IMAGE_BYTES, OcrEvidence, ReviewDraft, ReviewedOcr};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{
    Manager,
    plugin::{PluginHandle, TauriPlugin},
};
use zeroize::Zeroizing;

struct Pending {
    draft: ReviewDraft,
    image: Zeroizing<Vec<u8>>,
    generation: String,
}
#[derive(Default)]
struct PendingState(Mutex<Option<Pending>>);
struct CaptureHandle(PluginHandle<tauri::Wry>);

pub fn init() -> TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("ocr-capture")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("com.nanzhufeng.zhitou.poc", "CapturePlugin")?;
            app.manage(CaptureHandle(handle));
            app.manage(PendingState::default());
            Ok(())
        })
        .build()
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureSource {
    Image,
    Camera,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NativeCapture {
    status: String,
    snapshot_name: Option<String>,
    evidence: Option<OcrEvidence>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureResult {
    status: String,
    candidate_id: Option<String>,
    evidence: Option<OcrEvidence>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredReview {
    document: ReviewedOcr,
    confirmed_at: String,
}

#[tauri::command]
pub async fn capture_ocr_probe(
    app: tauri::AppHandle,
    source: CaptureSource,
) -> Result<CaptureResult, String> {
    use crate::android_asset_access::{asset_access_action, Request};
    let context = asset_access_action(app.clone(), Request::Status).await?;
    *app.state::<PendingState>()
        .0
        .lock()
        .map_err(|_| "候选状态不可用。")? = None;
    let result: NativeCapture = app
        .state::<CaptureHandle>()
        .0
        .run_mobile_plugin_async("capture", serde_json::json!({"source": source}))
        .await
        .map_err(|_| "无法启动图片输入，请关闭未完成的选择窗口后重试。")?;
    if result.status != "ready" {
        if ![
            "cancelled",
            "unavailable",
            "permission_denied",
            "failed",
            "invalid_image",
            "too_large",
            "recognition_failed",
            "no_text",
            "timed_out",
        ]
        .contains(&result.status.as_str())
        {
            return Err("图片输入返回了未知状态。".into());
        }
        return Ok(CaptureResult {
            status: result.status,
            candidate_id: None,
            evidence: None,
        });
    }
    // The system picker returns only to native code. Authenticate using the
    // shared gate before sending any OCR text or candidate metadata to JS.
    let authorization = asset_access_action(app.clone(), Request::Unlock).await;
    if !authorization.as_ref().is_ok_and(|status| status.same_authorized_scope(&context)) {
        discard_native_snapshot(&app, result.snapshot_name.as_deref()).await;
        return Ok(CaptureResult { status: "cancelled".into(), candidate_id: None, evidence: None });
    }
    let generation = authorization?.generation().to_owned();
    let cleanup_app = app.clone();
    let cleanup_name = result.snapshot_name.clone();
    let output = crate::android_asset_access::guarded(app, move |app, lease| {
        if lease.generation() != generation { return Err("选图授权已失效，请重新选择。".into()); }
        let name = result.snapshot_name.ok_or("缺少图片快照。")?;
        let id = name.strip_suffix(".input").ok_or("图片快照标识无效。")?;
        if id.len() != 36
            || !id.bytes().enumerate().all(|(i, b)| {
                if [8, 13, 18, 23].contains(&i) {
                    b == b'-'
                } else {
                    b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
                }
            })
        {
            return Err("图片快照标识无效。".into());
        }
        let root = app
            .path()
            .app_cache_dir()
            .map_err(|_| "无法定位图片缓存。")?
            .join("ocr-capture")
            .canonicalize()
            .map_err(|_| "图片缓存不存在。")?;
        let path = root.join(&name);
        let canonical = path.canonicalize().map_err(|_| "图片快照不存在。")?;
        if canonical.parent() != Some(root.as_path()) {
            return Err("图片快照超出隔离目录。".into());
        }
        let read = (|| -> Result<Zeroizing<Vec<u8>>, String> {
            let file = std::fs::File::open(&canonical).map_err(|_| "无法读取图片快照。")?;
            let mut bytes = Zeroizing::new(Vec::new());
            file.take(MAX_IMAGE_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "读取图片失败。")?;
            if bytes.is_empty() || bytes.len() as u64 > MAX_IMAGE_BYTES {
                return Err("图片超过大小限制。".into());
            }
            Ok(bytes)
        })();
        // Native-only plaintext staging has served its purpose. Never return its path to JS.
        std::fs::remove_file(&path).map_err(|_| "无法清理图片临时快照。")?;
        let image = read?;
        let evidence = result.evidence.ok_or("缺少识别来源。")?;
        let hash = format!("{:x}", Sha256::digest(image.as_slice()));
        if hash != evidence.sha256 || image.len() as u64 != evidence.bytes {
            return Err("图片来源校验失败。".into());
        }
        let draft = ReviewDraft::new(id.to_owned(), evidence.clone()).map_err(|e| e.to_string())?;
        *app.state::<PendingState>()
            .0
            .lock()
            .map_err(|_| "候选状态不可用。")? = Some(Pending { draft, image, generation });
        Ok(CaptureResult {
            status: "ready".into(),
            candidate_id: Some(id.into()),
            evidence: Some(evidence),
        })
    })
    .await;
    if output.is_err() { discard_native_snapshot(&cleanup_app, cleanup_name.as_deref()).await; }
    output
}

async fn discard_native_snapshot(app: &tauri::AppHandle, name: Option<&str>) {
    let Some(name) = name else { return; };
    let Some(id) = name.strip_suffix(".input") else { return; };
    if uuid::Uuid::parse_str(id).is_err() || id.len() != 36 || name.contains('/') || name.contains('\\') { return; }
    let Ok(base) = app.path().app_cache_dir() else { return; };
    let path = base.join("ocr-capture").join(name);
    let _ = tauri::async_runtime::spawn_blocking(move || {
        // Exactly one adapter-owned UUID snapshot, never a source original.
        let _ = std::fs::remove_file(path);
    }).await;
}

#[tauri::command]
pub async fn confirm_ocr_probe(
    app: tauri::AppHandle,
    candidate_id: String,
    reviewed_text: String,
) -> Result<StoredReview, String> {
    crate::android_asset_access::guarded(app, move |app, lease| {
        let state = app.state::<PendingState>();
        let guard = state.0.lock().map_err(|_| "候选状态不可用。")?;
        let pending = guard.as_ref().ok_or("没有待确认候选；请重新选择图片。")?;
        if pending.generation != lease.generation() { return Err("识别候选授权已失效，请重新选择。".into()); }
        let reviewed = pending.draft.review(&candidate_id, reviewed_text).map_err(|e| e.to_string())?;
        let encoded = serde_json::to_string(&reviewed).map_err(|_| "候选编码失败。")?;
        let confirmed_at = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| "本机时间无效。")?.as_millis().to_string();
        let (mut vault, _) = crate::persistent_probe::open_fixture(&app, true)?;
        let (stored, time): (String, String) = vault.database().write(|tx| {
            tx.execute("INSERT OR IGNORE INTO ocr_probe_samples(candidate_id,document_json,original_image,confirmed_at) VALUES (?1,?2,?3,?4)",
                (&candidate_id, &encoded, pending.image.as_slice(), &confirmed_at))?;
            tx.query_row("SELECT document_json,confirmed_at FROM ocr_probe_samples WHERE candidate_id=?1", [&candidate_id], |row| Ok((row.get(0)?, row.get(1)?)))
        }).map_err(|e| e.to_string())?;
        if stored != encoded { return Err("此候选已确认，不会覆盖既有审阅版本；请重新导入生成新候选。".into()); }
        Ok(StoredReview { document: reviewed, confirmed_at: time })
    }).await
}

#[tauri::command]
pub async fn read_ocr_probe(app: tauri::AppHandle) -> Result<StoredReview, String> {
    crate::android_asset_access::guarded(app, move |app, _| {
        let (mut vault, _) = crate::persistent_probe::open_fixture(&app, false)?;
        let (encoded, image, confirmed_at): (String, Zeroizing<Vec<u8>>, String) = vault.database().read(|conn| {
            conn.query_row("SELECT document_json,original_image,confirmed_at FROM ocr_probe_samples ORDER BY seq DESC LIMIT 1", [], |row| {
                Ok((row.get(0)?, Zeroizing::new(row.get(1)?), row.get(2)?))
            })
        }).map_err(|_| "尚无已确认的 OCR 工程样本，或样本无法读取。")?;
        let document: ReviewedOcr = serde_json::from_str(&encoded).map_err(|_| "已保存的审阅格式无效。")?;
        ReviewDraft::new(document.candidate_id.clone(), document.evidence.clone())
            .and_then(|draft| draft.review(&document.candidate_id, document.reviewed_text.clone())).map_err(|e| e.to_string())?;
        if image.len() as u64 != document.evidence.bytes || format!("{:x}", Sha256::digest(image.as_slice())) != document.evidence.sha256 {
            return Err("已保存图片与识别来源不一致。".into());
        }
        Ok(StoredReview { document, confirmed_at })
    }).await
}
