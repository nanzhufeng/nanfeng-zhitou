//! One tagged development toast. Submission, own history and activation differ.
use crate::notification_identity::APP_ID;
use std::sync::{Arc, Mutex};
use tauri::Manager;
use windows::{
    Data::Xml::Dom::XmlDocument,
    Foundation::TypedEventHandler,
    UI::Notifications::{
        NotificationSetting, ToastFailedEventArgs, ToastNotification, ToastNotificationManager,
    },
    core::{HSTRING, Ref},
};

const TAG: &str = "v00-notification";
const GROUP: &str = "v00-engineering";
#[derive(Default)]
struct Events {
    failed: Option<String>,
    activated: bool,
}
struct ActiveToast {
    _toast: ToastNotification,
    request_id: String,
    settings_known: bool,
    events: Arc<Mutex<Events>>,
}
static LAST: Mutex<Option<ActiveToast>> = Mutex::new(None);

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationProbeReport {
    status: &'static str,
    request_id: String,
    history: &'static str,
    history_error: Option<String>,
    failed_code: Option<String>,
    activated: bool,
}
fn failure(stage: &str, error: windows::core::Error) -> String {
    format!("{stage}失败（Windows {:08X}）。", error.code().0 as u32)
}

fn own_history(request: Option<&str>) -> Result<bool, String> {
    let history = ToastNotificationManager::History()
        .map_err(|e| failure("读取通知历史入口", e))?
        .GetHistoryWithId(&HSTRING::from(APP_ID))
        .map_err(|e| failure("读取本应用通知历史", e))?;
    let count = history
        .Size()
        .map_err(|e| failure("读取本应用通知数量", e))?;
    if count > 100 {
        return Err("本应用工程通知历史超过检查上限。".into());
    }
    for i in 0..count {
        let toast = history
            .GetAt(i)
            .map_err(|e| failure("读取本应用通知项", e))?;
        if toast.Tag().map_err(|e| failure("读取通知标识", e))? == TAG
            && toast.Group().map_err(|e| failure("读取通知分组", e))? == GROUP
        {
            if let Some(request) = request {
                let content = toast
                    .Content()
                    .and_then(|doc| doc.GetXml())
                    .map_err(|e| failure("核对工程通知标识", e))?;
                if !content.to_string().contains(request) {
                    continue;
                }
            }
            return Ok(true);
        }
    }
    Ok(false)
}

fn report(active: &ActiveToast) -> Result<NotificationProbeReport, String> {
    let (history, history_error) = match own_history(Some(&active.request_id)) {
        Ok(true) => ("present", None),
        Ok(false) => ("absent", None),
        Err(e) => ("unavailable", Some(e)),
    };
    let events = active.events.lock().map_err(|_| "通知回调状态不可用。")?;
    Ok(NotificationProbeReport {
        status: if events.failed.is_some() {
            "failed"
        } else if active.settings_known {
            "submitted"
        } else {
            "submittedSettingsUnavailable"
        },
        request_id: active.request_id.clone(),
        history,
        history_error,
        failed_code: events.failed.clone(),
        activated: events.activated,
    })
}

pub fn submit_and_observe(
    app: Option<tauri::AppHandle>,
) -> Result<NotificationProbeReport, String> {
    let mut last = LAST.try_lock().map_err(|_| "通知验证正在进行。")?;
    *last = None;
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))
        .map_err(|e| failure("创建通知来源", e))?;
    let settings_known = match notifier.Setting() {
        Ok(NotificationSetting::Enabled) => true,
        Ok(_) => {
            return Ok(NotificationProbeReport {
                status: "disabled",
                request_id: String::new(),
                history: "notChecked",
                history_error: None,
                failed_code: None,
                activated: false,
            });
        }
        Err(e) if e.code().0 == 0x8007_0490_u32 as i32 => false,
        Err(e) => return Err(failure("读取通知设置", e)),
    };
    let request_id = uuid::Uuid::new_v4().simple().to_string();
    crate::notification_activation::store()?.issue(&request_id, std::process::id())?;
    let document = XmlDocument::new().map_err(|e| failure("创建通知内容", e))?;
    document.LoadXml(&HSTRING::from(format!("<toast launch=\"v00-notification:{request_id}\"><visual><binding template=\"ToastGeneric\"><text>南枫智投 · 通知验证</text><text>V00 合成提醒，不包含账户或持仓信息。</text><text>工程标识：{request_id}</text></binding></visual><audio silent=\"true\"/></toast>"))).map_err(|e| failure("填入通知内容",e))?;
    let toast = ToastNotification::CreateToastNotification(&document)
        .map_err(|e| failure("创建系统通知", e))?;
    toast
        .SetTag(&HSTRING::from(TAG))
        .map_err(|e| failure("设置工程通知标识", e))?;
    toast
        .SetGroup(&HSTRING::from(GROUP))
        .map_err(|e| failure("设置工程通知分组", e))?;
    let events = Arc::new(Mutex::new(Events::default()));
    let failed_events = events.clone();
    toast
        .Failed(&TypedEventHandler::new(
            move |_, args: Ref<ToastFailedEventArgs>| {
                if let Some(args) = args.as_ref()
                    && let Ok(mut events) = failed_events.lock()
                {
                    events.failed = Some(format!("{:08X}", args.ErrorCode()?.0 as u32));
                }
                Ok(())
            },
        ))
        .map_err(|e| failure("监听通知失败", e))?;
    let activated_events = events.clone();
    toast
        .Activated(&TypedEventHandler::new(move |_, _| {
            if let Ok(mut events) = activated_events.lock() {
                events.activated = true;
            }
            if let Some(app) = &app
                && let Some(window) = app.get_webview_window("main")
            {
                let _ = window.show();
                let _ = window.set_focus();
            }
            Ok(())
        }))
        .map_err(|e| failure("监听通知点击", e))?;
    notifier
        .Show(&toast)
        .map_err(|e| failure("提交系统通知", e))?;
    *last = Some(ActiveToast {
        _toast: toast,
        request_id,
        settings_known,
        events,
    });
    let active = last.as_ref().ok_or("本次通知状态丢失。")?;
    // Observe only this exact request. A timeout never proves delivery.
    for _ in 0..12 {
        let result = report(active)?;
        if result.history == "present" || result.status == "failed" {
            return Ok(result);
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    report(active)
}

pub fn cleanup_sample() -> Result<bool, String> {
    ToastNotificationManager::History()
        .map_err(|e| failure("读取通知历史入口", e))?
        .RemoveGroupedTagWithId(
            &HSTRING::from(TAG),
            &HSTRING::from(GROUP),
            &HSTRING::from(APP_ID),
        )
        .map_err(|e| failure("清理本应用工程通知", e))?;
    Ok(!own_history(None)?)
}

#[tauri::command]
pub async fn run_notification_probe(
    app: tauri::AppHandle,
) -> Result<NotificationProbeReport, String> {
    tauri::async_runtime::spawn_blocking(move || submit_and_observe(Some(app)))
        .await
        .map_err(|_| "通知验证任务未完成，请重试。".to_owned())?
}
#[tauri::command]
pub async fn read_notification_probe() -> Result<NotificationProbeReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let last = LAST.try_lock().map_err(|_| "通知验证正在进行。")?;
        report(last.as_ref().ok_or("请先发送本次工程通知。")?)
    })
    .await
    .map_err(|_| "通知核对任务未完成。".to_owned())?
}
