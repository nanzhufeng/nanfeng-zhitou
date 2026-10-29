//! Session authorization only; persisted watch facts remain the sole business truth.
use super::*;
use nanfeng_core::watch_jobs::WatchReport;
use crate::local_watch_session::Entry;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Session { entries: BTreeMap<String, Entry>, last_poll_ms: i64, pub(super) notifications: super::watch_notifications::Session }
impl Session {
    pub(super) fn control(&mut self, report: &WatchReport, enabled: bool, confirmed: bool, now: i64) -> Result<(), String> {
        crate::local_watch_session::control(&mut self.entries,report,enabled,confirmed,now)
    }
    pub(super) fn stop_all(&mut self) {
        let _ = self.notifications.stop();
        for entry in self.entries.values_mut() { entry.enabled = false; }
    }
    pub(super) fn view(&self) -> Value { json!({"jobs":self.entries,"poll_ms":5000,"maximum_jobs":32,"session_only":true,"last_poll_ms":self.last_poll_ms,"notifications":self.notifications.view()}) }
}
impl<K: KeyRepository> Runtime<K> {
    pub(super) fn watch_scheduler_receipt(&mut self) -> Result<Value, String> {
        let credential = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?;
        if !credential.offline_allowed { return Err("DEVICE_REVOKED".into()); }
        let owner = credential.profile.user_id;
        let mut receipt = self.watch_scheduler.view();
        receipt["owner"] = json!(owner);
        Ok(receipt)
    }
    pub(super) fn watch_scheduler_tick(&mut self, now: i64) {
        let previous_poll = self.watch_scheduler.last_poll_ms;
        self.watch_scheduler.last_poll_ms = now;
        if now < previous_poll {
            let error = "系统时钟回拨，本次会话调度与通知已停止；核对时钟和原运行后须本人重新授权".to_string();
            for entry in self.watch_scheduler.entries.values_mut().filter(|e| e.enabled) {
                entry.enabled = false;
                entry.error = Some(error.clone());
            }
            let cleanup = self.watch_scheduler.notifications.stop();
            self.watch_scheduler.notifications.fail(match cleanup {
                Ok(()) => error,
                Err(cleanup_error) => format!("{error}；{cleanup_error}"),
            });
            return;
        }
        if !self.watch_scheduler.entries.values().any(|e| e.enabled)
            && !self.watch_scheduler.notifications.meeting_due_enabled()
            && !self.watch_scheduler.notifications.decision_due_enabled()
            && !self.watch_scheduler.notifications.review_due_enabled()
            && !self.watch_scheduler.notifications.sell_due_enabled() { return; }
        // Never make a provider or identity HTTP call from this local worker.
        let key = self.key.clone();
        let allowed = key.as_deref().is_some_and(|key| {
            ["online", "offline"].contains(&self.mode.as_str()) && !self.access_id.is_empty()
                && self.offline_denied(key).is_ok_and(|denied| !denied)
                && self.cache.offline(key).is_ok()
        }) && self.finance_workspace.is_none() && self.finance.is_some();
        if !allowed {
            let _ = self.watch_scheduler.notifications.stop();
            for entry in self.watch_scheduler.entries.values_mut() {
                entry.enabled = false;
                entry.error = Some("身份授权失效或工作区只读；重新核验后须本人再次开启".into());
            }
            return;
        }
        // Business due items do not require an unrelated watch job. Read existing
        // calendar/handling facts only, behind the same local identity gate.
        let mut notified = false;
        if self.watch_scheduler.notifications.meeting_due_enabled() {
            let result = (|| {
                let owner = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?.profile.user_id;
                let cues = self.finance.as_mut().ok_or("财务工作区未打开")?.meeting_due_cues(now)?;
                self.watch_scheduler.notifications.poll_meetings(&owner, &cues)
            })();
            match result { Ok(sent) => notified = sent, Err(error) => {
                let _ = self.watch_scheduler.notifications.stop();
                self.watch_scheduler.notifications.fail(error);
            } }
        }
        if self.watch_scheduler.notifications.decision_due_enabled() {
            let result = (|| {
                let owner = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?.profile.user_id;
                let cues = self.finance.as_mut().ok_or("财务工作区未打开")?.decision_due_cues(now)?;
                self.watch_scheduler.notifications.poll_decisions(&owner, &cues, !notified)
            })();
            match result { Ok(sent) => notified |= sent, Err(error) => {
                let _ = self.watch_scheduler.notifications.stop();
                self.watch_scheduler.notifications.fail(error);
            } }
        }
        if self.watch_scheduler.notifications.review_due_enabled() {
            let result = (|| {
                let owner = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?.profile.user_id;
                let cues = self.finance.as_mut().ok_or("财务工作区未打开")?.review_due_cues(now)?;
                self.watch_scheduler.notifications.poll_reviews(&owner, &cues, !notified)
            })();
            match result { Ok(sent) => notified |= sent, Err(error) => {
                let _ = self.watch_scheduler.notifications.stop();
                self.watch_scheduler.notifications.fail(error);
            } }
        }
        if self.watch_scheduler.notifications.sell_due_enabled() {
            let result = (|| {
                let owner = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?.profile.user_id;
                let cues = self.finance.as_mut().ok_or("财务工作区未打开")?.sell_due_cues(now)?;
                self.watch_scheduler.notifications.poll_sells(&owner, &cues, !notified)
            })();
            match result { Ok(sent) => notified |= sent, Err(error) => {
                let _ = self.watch_scheduler.notifications.stop();
                self.watch_scheduler.notifications.fail(error);
            } }
        }
        // Fair single-job dispatch. Persisted due dates retain their replay semantics;
        // the session never drains missed intervals faster than the job's own interval.
        let Some(job_id)=crate::local_watch_session::poll_one(&mut self.watch_scheduler.entries,self.finance.as_mut().unwrap(),now) else{return};
        if !notified {
            let result = (|| {
                let credential = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?;
                if !credential.offline_allowed { return Err("DEVICE_REVOKED".to_string()); }
                let view = self.finance.as_mut().unwrap().watch_view()?;
                if let Some(report) = view.reports.iter().find(|r| r.job.id == job_id) {
                    for notice in &report.notifications {
                        if self.watch_scheduler.notifications.eligible(&credential.profile.user_id, notice) {
                            self.watch_scheduler.notifications.submit(&credential.profile.user_id, notice)?;
                            break;
                        }
                    }
                }
                Ok::<_, String>(())
            })();
            if result.is_err() { let _ = self.watch_scheduler.notifications.stop(); }
        }
    }
}
pub(crate) fn start(state: &IdentityState, app:tauri::AppHandle) -> Result<(), String> {
    start_worker_with_app(&state.0,Some(app))
}
pub(super) fn start_worker<K: KeyRepository + Send + Sync + 'static>(state: &Arc<Mutex<Option<Runtime<K>>>>) -> Result<(), String> {
    start_worker_with_app(state,None)
}
fn start_worker_with_app<K: KeyRepository + Send + Sync + 'static>(state: &Arc<Mutex<Option<Runtime<K>>>>,app:Option<tauri::AppHandle>) -> Result<(), String> {
    let weak = Arc::downgrade(state);
    // Native identity/valuation snapshots need more than the Windows default 2 MiB stack.
    // One fixed worker reserves 8 MiB; it never spawns per-job threads.
    std::thread::Builder::new().name("local-watch-scheduler".into()).stack_size(8 * 1024 * 1024).spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let Some(state) = weak.upgrade() else { break };
        // Busy UI work skips a tick; never queue competing workers or hold credentials outside runtime.
        if let Ok(mut guard) = state.try_lock() {
            if let Some(runtime) = guard.as_mut() {
                if let Ok(elapsed) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                    if let Ok(now) = i64::try_from(elapsed.as_millis()) { runtime.watch_scheduler_tick(now); }
                    if let Some(app)=&app {
                        let credential=runtime.key.as_deref().and_then(|key|runtime.cache.credential(key).ok());
                        if let Some(credential)=credential.filter(|c|c.offline_allowed) {
                            if runtime.finance_workspace.is_none()&&runtime.finance.is_some() {
                                runtime.watch_scheduler.notifications.forward_activations(&credential.profile.user_id,app);
                            }
                        }
                    }
                }
            }
        }
    }).map(|_| ()).map_err(|_| "无法启动本地观察调度".into())
}
