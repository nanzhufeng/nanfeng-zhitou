//! This application's COM notification activator, with a revocable MTA lifetime.
use crate::notification_receipt::{ActivationReceipt, ReceiptStore};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread::JoinHandle,
};
use tauri::{Emitter, Manager};
use windows::{
    Win32::{
        Foundation::{CLASS_E_NOAGGREGATION, E_FAIL, E_INVALIDARG, E_POINTER},
        System::Com::*,
        UI::{
            Notifications::*,
            Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
        },
    },
    core::{BOOL, GUID, IUnknown, Interface, PCWSTR, Ref, implement},
};

pub const ACTIVATOR_ID: GUID = GUID::from_u128(0x8f9360a8_76a8_4d77_944c_99381b77e3d0);
pub const ACTIVATOR_ID_TEXT: &str = "{8F9360A8-76A8-4D77-944C-99381B77E3D0}";

pub fn store() -> Result<ReceiptStore, String> {
    let value = unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None) }
        .map_err(|_| "无法定位工程通知目录。")?;
    let path = unsafe { value.to_string() };
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    Ok(ReceiptStore::new(
        &PathBuf::from(path.map_err(|_| "工程通知路径编码无效。")?)
            .join("com.nanzhufeng.zhitou.poc")
            .join("notification-receipts-v1"),
    ))
}

#[derive(Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationSnapshot {
    registered: bool,
    receipt: Option<ActivationReceipt>,
    error: Option<String>,
}
#[derive(Default)]
pub struct ActivationState(Mutex<ActivationSnapshot>);
type ActivationSink = Arc<dyn Fn(&ActivationSnapshot) + Send + Sync>;

#[implement(INotificationActivationCallback)]
struct Activator {
    store: Arc<ReceiptStore>,
    state: Arc<ActivationState>,
    sink: ActivationSink,
}

// COM supplies NUL-terminated strings. Bound the scan and never read user-input data.
unsafe fn bounded_string(value: PCWSTR, limit: usize) -> windows::core::Result<String> {
    if value.is_null() {
        return Err(E_INVALIDARG.into());
    }
    let mut wide = Vec::new();
    for i in 0..=limit {
        let unit = unsafe { *value.0.add(i) };
        if unit == 0 {
            return String::from_utf16(&wide).map_err(|_| E_INVALIDARG.into());
        }
        if i == limit {
            break;
        }
        wide.push(unit);
    }
    Err(E_INVALIDARG.into())
}

impl INotificationActivationCallback_Impl for Activator_Impl {
    fn Activate(
        &self,
        app_id: &PCWSTR,
        arguments: &PCWSTR,
        _data: *const NOTIFICATION_USER_INPUT_DATA,
        count: u32,
    ) -> windows::core::Result<()> {
        let result = (|| {
            if count != 0 {
                return Err("工程通知不接受外部输入字段。".into());
            }
            let app_id =
                unsafe { bounded_string(*app_id, 128) }.map_err(|_| "激活来源字段无效。")?;
            let arguments =
                unsafe { bounded_string(*arguments, 64) }.map_err(|_| "激活参数字段无效。")?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "接收时间不可用。")?
                .as_millis()
                .try_into()
                .map_err(|_| "接收时间超限。")?;
            self.store
                .accept(&app_id, &arguments, std::process::id(), now)
        })();
        let (outcome, published) = match result {
            Ok(receipt) => {
                let mut snapshot = self.state.0.lock().map_err(|_| E_FAIL)?;
                snapshot.receipt = Some(receipt);
                snapshot.error = None;
                (Ok(()), snapshot.clone())
            }
            Err(error) => {
                let mut snapshot = self.state.0.lock().map_err(|_| E_FAIL)?;
                snapshot.error = Some(error);
                (Err(E_INVALIDARG.into()), snapshot.clone())
            }
        };
        (self.sink)(&published);
        outcome
    }
}

#[implement(IClassFactory)]
struct ActivatorFactory {
    store: Arc<ReceiptStore>,
    state: Arc<ActivationState>,
    sink: ActivationSink,
}
impl IClassFactory_Impl for ActivatorFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        output: *mut *mut std::ffi::c_void,
    ) -> windows::core::Result<()> {
        if output.is_null() || iid.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            *output = std::ptr::null_mut();
        }
        if outer.as_ref().is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let callback: INotificationActivationCallback = Activator {
            store: self.store.clone(),
            state: self.state.clone(),
            sink: self.sink.clone(),
        }
        .into();
        unsafe { callback.query(iid, output).ok() }
    }
    fn LockServer(&self, _lock: BOOL) -> windows::core::Result<()> {
        Ok(())
    }
}

pub struct ActivationService {
    stop: Mutex<Option<mpsc::Sender<()>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

fn restore_latest_receipt(state: &ActivationState, store: &ReceiptStore) -> Result<(), String> {
    let receipt = store.latest_accepted()?;
    let mut snapshot = state.0.lock().map_err(|_| "通知激活状态不可用。")?;
    snapshot.receipt = receipt;
    Ok(())
}
impl ActivationService {
    pub fn stop(&self) {
        if let Ok(mut stop) = self.stop.lock()
            && let Some(stop) = stop.take()
        {
            let _ = stop.send(());
        }
        if let Ok(mut worker) = self.worker.lock()
            && let Some(worker) = worker.take()
        {
            let _ = worker.join();
        }
    }
}

pub fn start(
    app: tauri::AppHandle,
    state: Arc<ActivationState>,
) -> Result<ActivationService, String> {
    let store = Arc::new(store()?);
    let (stop, stopped) = mpsc::channel();
    let (ready, registered) = mpsc::channel();
    let worker = std::thread::Builder::new()
        .name("notification-activation".into())
        .spawn(move || unsafe {
            let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).ok();
            if let Err(error) = initialized {
                let _ = ready.send(Err(error.code().0));
                return;
            }
            let sink: ActivationSink = Arc::new(move |snapshot| {
                let _ = app.emit("notification-probe-activation", snapshot);
                if snapshot.error.is_none()
                    && snapshot.receipt.is_some()
                    && let Some(window) = app.get_webview_window("main")
                {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            });
            let factory: IClassFactory = ActivatorFactory { store, state, sink }.into();
            match CoRegisterClassObject(
                &ACTIVATOR_ID,
                &factory,
                CLSCTX_LOCAL_SERVER,
                REGCLS_MULTIPLEUSE,
            ) {
                Ok(cookie) => {
                    let _ = ready.send(Ok(()));
                    let _ = stopped.recv();
                    let _ = CoRevokeClassObject(cookie);
                }
                Err(error) => {
                    let _ = ready.send(Err(error.code().0));
                }
            }
            drop(factory);
            CoUninitialize();
        })
        .map_err(|_| "无法启动通知激活接收器。")?;
    let service = ActivationService {
        stop: Mutex::new(Some(stop)),
        worker: Mutex::new(Some(worker)),
    };
    match registered.recv_timeout(std::time::Duration::from_secs(10)) {
        Ok(Ok(())) => Ok(service),
        _ => {
            service.stop();
            Err("通知 COM 激活注册失败。".into())
        }
    }
}

pub fn setup(app: &mut tauri::App) {
    let state = Arc::new(ActivationState::default());
    if let Err(error) = store().and_then(|store| restore_latest_receipt(&state, &store)) {
        state.0.lock().unwrap().error = Some(error);
    }
    match start(app.handle().clone(), state.clone()) {
        Ok(service) => {
            state.0.lock().unwrap().registered = true;
            app.manage(service);
        }
        Err(error) => {
            state.0.lock().unwrap().error = Some(error);
        }
    }
    app.manage(state);
}

#[tauri::command]
pub fn read_notification_activation(
    state: tauri::State<'_, Arc<ActivationState>>,
) -> Result<ActivationSnapshot, String> {
    state
        .inner()
        .as_ref()
        .0
        .lock()
        .map(|value| value.clone())
        .map_err(|_| "通知激活状态不可用。".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notification_identity::APP_ID;
    use windows::core::HSTRING;
    #[test]
    fn com_callback_accepts_only_issued_request_and_preserves_receipt_on_rejection() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(ReceiptStore::new(dir.path()));
        let request = "0123456789abcdef0123456789abcdef";
        store.issue(request, 123).unwrap();
        let state = Arc::new(ActivationState::default());
        let published = Arc::new(Mutex::new(Vec::new()));
        let observer = published.clone();
        let callback: INotificationActivationCallback = Activator {
            store,
            state: state.clone(),
            sink: Arc::new(move |snapshot| observer.lock().unwrap().push(snapshot.clone())),
        }
        .into();
        unsafe {
            callback
                .Activate(
                    &HSTRING::from(APP_ID),
                    &HSTRING::from(format!("v00-notification:{request}")),
                    &[],
                )
                .unwrap();
        }
        let accepted = state.0.lock().unwrap().receipt.clone().unwrap();
        assert_eq!(accepted.sender_pid, 123);
        assert_eq!(accepted.receiver_pid, std::process::id());
        assert!(
            unsafe {
                callback.Activate(
                    &HSTRING::from("other.app"),
                    &HSTRING::from("v00-notification:0123456789abcdef0123456789abcdef"),
                    &[],
                )
            }
            .is_err()
        );
        assert_eq!(state.0.lock().unwrap().receipt.as_ref(), Some(&accepted));
        let published = published.lock().unwrap();
        assert_eq!(published.len(), 2);
        assert!(published[0].error.is_none());
        assert!(published[1].error.is_some());
        assert_eq!(published[1].receipt.as_ref(), Some(&accepted));
    }
    #[test]
    fn temporary_com_class_resolves_factory_and_delivers_receipt() {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        }
        struct Registration(Option<u32>);
        impl Drop for Registration {
            fn drop(&mut self) {
                unsafe {
                    if let Some(cookie) = self.0 {
                        let _ = CoRevokeClassObject(cookie);
                    }
                    CoUninitialize();
                }
            }
        }
        let mut registration = Registration(None);
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(ReceiptStore::new(dir.path()));
        let request = "abcdef0123456789abcdef0123456789";
        store.issue(request, 321).unwrap();
        let state = Arc::new(ActivationState::default());
        let deliveries = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = deliveries.clone();
        let factory: IClassFactory = ActivatorFactory {
            store,
            state: state.clone(),
            sink: Arc::new(move |_| {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }),
        }
        .into();
        let class_id = GUID::from_u128(uuid::Uuid::new_v4().as_u128());
        registration.0 = Some(unsafe {
            CoRegisterClassObject(&class_id, &factory, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)
                .unwrap()
        });
        let callback: INotificationActivationCallback =
            unsafe { CoCreateInstance(&class_id, None, CLSCTX_LOCAL_SERVER).unwrap() };
        unsafe {
            callback
                .Activate(
                    &HSTRING::from(APP_ID),
                    &HSTRING::from(format!("v00-notification:{request}")),
                    &[],
                )
                .unwrap();
        }
        assert_eq!(deliveries.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(
            state.0.lock().unwrap().receipt.as_ref().unwrap().sender_pid,
            321
        );
    }
    #[test]
    fn startup_state_restores_the_latest_persisted_receipt() {
        let dir = tempfile::tempdir().unwrap();
        let store = ReceiptStore::new(dir.path());
        for (request, received_at_ms) in [
            ("0123456789abcdef0123456789abcdef", 1000),
            ("abcdef0123456789abcdef0123456789", 2000),
        ] {
            store.issue(request, 123).unwrap();
            store
                .accept(
                    APP_ID,
                    &format!("v00-notification:{request}"),
                    456,
                    received_at_ms,
                )
                .unwrap();
        }
        let state = ActivationState::default();

        restore_latest_receipt(&state, &store).unwrap();

        assert_eq!(
            state.0.lock().unwrap().receipt.as_ref().unwrap().request_id,
            "abcdef0123456789abcdef0123456789"
        );
    }
}
