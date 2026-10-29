use chrono::{SecondsFormat, Utc};
use nanfeng_market_data::repository::{self, ReferenceView};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::Manager;

#[derive(Default)]
pub struct FxState(Mutex<Option<Instant>>);

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

#[tauri::command]
pub async fn fetch_fx_probe(app: tauri::AppHandle) -> Result<Option<ReferenceView>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<FxState>();
        let mut last = state.0.try_lock().map_err(|_| "参考汇率请求正在进行。")?;
        if last.is_some_and(|last| last.elapsed() < Duration::from_secs(60)) {
            return Err("手动抓取至少间隔 60 秒；可以读取本地记录。".into());
        }
        *last = Some(Instant::now());
        let raw = crate::ecb_http::fetch()?;
        let fetched_at = now();
        // Validate before opening or migrating the persistent fixture.
        nanfeng_market_data::parse_ecb(&raw, &fetched_at)?;
        let (mut vault, _) = crate::persistent_probe::open_fixture(&app, true)?;
        repository::append(vault.database(), &raw, &fetched_at)?;
        repository::latest(vault.database(), &now())
    })
    .await
    .map_err(|_| "参考汇率任务意外结束，旧记录保留。".to_owned())?
}

#[tauri::command]
pub async fn read_fx_probe(app: tauri::AppHandle) -> Result<Option<ReferenceView>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (mut vault, _) = crate::persistent_probe::open_fixture(&app, false)?;
        repository::latest(vault.database(), &now())
    })
    .await
    .map_err(|_| "本地参考汇率读取任务未完成。".to_owned())?
}
