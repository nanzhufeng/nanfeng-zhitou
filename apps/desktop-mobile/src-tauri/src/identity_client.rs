//! Native-only loopback adapter. No bearer token is returned to the renderer.
#[path = "identity_sync.rs"]
mod sync;
#[path = "identity_watch_scheduler.rs"]
mod watch_scheduler;
#[path = "identity_watch_notifications.rs"]
mod watch_notifications;
#[path = "identity_ai_send.rs"]
mod ai_send;
#[path = "identity_ai_connection.rs"]
mod ai_connection;
#[path = "identity_research_image.rs"]
mod research_image;
use nanfeng_core::auth::{
    AdapterState, AuthenticatedSession, AuthenticationAdapter, AuthenticationError,
};
use nanfeng_storage::{
    credentials::{KeyRepository, WindowsKeyStore},
    identity_workspace::{ADAPTER, IdentityCache, PrivateWorkspace, Profile},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::Manager;
use zeroize::Zeroizing;
const BASE: &str = "http://127.0.0.1:17365";
pub(crate) fn service_base() -> String {
    if let Some(candidate) = crate::candidate_runtime::active() {
        return format!("http://127.0.0.1:{}", candidate.port);
    }
    #[cfg(feature = "foundation-probe")]
    if crate::identity_workspace_root::configured_probe_root().is_some() {
        if let Ok(port) = std::env::var("NANFENG_IDENTITY_PROBE_PORT") {
            if port.parse::<u16>().is_ok_and(|value| value >= 1024) {
                return format!("http://127.0.0.1:{port}");
            }
        }
    }
    BASE.to_owned()
}
#[derive(Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    Ready,
    Offline,
    Incompatible,
}

#[tauri::command]
pub async fn identity_service_status(app: tauri::AppHandle) -> ServiceStatus {
    let host = app.state::<crate::identity_service_host::Host>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || host.ensure_started(&app))
        .await
        .unwrap_or(ServiceStatus::Offline)
}

pub(crate) fn probe_service_status() -> ServiceStatus {
    let base = service_base();
    let client = match reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(2))
        .build()
    {
        Ok(client) => client,
        Err(_) => return ServiceStatus::Offline,
    };
    let response = client
        .get(format!("{base}/health"))
        .header("Origin", &base)
        .header("x-nanfeng-native", "1")
        .send();
    let Ok(response) = response else {
        return ServiceStatus::Offline;
    };
    if !response.status().is_success() || response.content_length().is_some_and(|n| n > 256) {
        return ServiceStatus::Incompatible;
    }
    use std::io::Read;
    let mut bytes = Vec::new();
    if response.take(257).read_to_end(&mut bytes).is_err() || bytes.len() > 256 {
        return ServiceStatus::Incompatible;
    }
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(value)
            if value.get("service").and_then(Value::as_str) == Some("nanfeng-local-identity")
                && value.get("protocol").and_then(Value::as_u64) == Some(1) =>
        {
            ServiceStatus::Ready
        }
        _ => ServiceStatus::Incompatible,
    }
}

fn post(path: &str, body: Value, token: Option<&str>) -> Result<Value, String> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|_| "NETWORK_UNAVAILABLE")?;
    let mut request = client
        .post(format!("{}{path}", service_base()))
        .header("Origin", service_base())
        .header("x-nanfeng-native", "1")
        .header("Content-Type", "application/json")
        .body(serde_json::to_vec(&body).map_err(|_| "AUTH_PROTOCOL")?);
    if let Some(token) = token {
        let mut header = reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| "AUTH_PROTOCOL")?;
        header.set_sensitive(true);
        request = request.header(reqwest::header::AUTHORIZATION, header);
    }
    let response = request.send().map_err(|_| "NETWORK_UNAVAILABLE")?;
    let ok = response.status().is_success();
    if response.content_length().is_some_and(|n| n > 65536) {
        return Err("AUTH_PROTOCOL".into());
    }
    use std::io::Read;
    let mut bytes = Zeroizing::new(Vec::new());
    response
        .take(65537)
        .read_to_end(&mut bytes)
        .map_err(|_| "AUTH_PROTOCOL")?;
    if bytes.len() > 65536 {
        return Err("AUTH_PROTOCOL".into());
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| "AUTH_PROTOCOL")?;
    if !ok {
        return Err(value
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("AUTH_PROTOCOL")
            .into());
    }
    Ok(value)
}
struct BetterAuthAdapter<'a> {
    expected: &'a Profile,
    token: &'a str,
    result: RefCell<Option<Profile>>,
    failure: RefCell<Option<String>>,
}
impl AuthenticationAdapter for BetterAuthAdapter<'_> {
    type Proof = ();
    fn state(&self) -> AdapterState {
        AdapterState::Ready {
            adapter: ADAPTER.into(),
        }
    }
    fn authenticate(&self, _: (), _: i64) -> Result<AuthenticatedSession, AuthenticationError> {
        let attempt = (|| {
            let p: Profile = serde_json::from_value(post("/session", json!({}), Some(self.token))?)
                .map_err(|_| "AUTH_PROTOCOL")?;
            let (p, s) = crate::identity_auth::bind(self.expected, p)?;
            *self.result.borrow_mut() = Some(p);
            Ok(s)
        })();
        attempt.map_err(|e| {
            *self.failure.borrow_mut() = Some(e);
            AuthenticationError::Rejected
        })
    }
}
fn verify(p: &Profile, token: &str) -> Result<(Profile, AuthenticatedSession), String> {
    let adapter = BetterAuthAdapter {
        expected: p,
        token,
        result: RefCell::new(None),
        failure: RefCell::new(None),
    };
    let session = adapter.authenticate((), 0).map_err(|_| {
        adapter
            .failure
            .borrow_mut()
            .take()
            .unwrap_or("AUTH_PROTOCOL".into())
    })?;
    let profile = adapter.result.into_inner().ok_or("AUTH_PROTOCOL")?;
    Ok((profile, session))
}
pub use crate::identity_protocol::{Request, Response};
#[cfg(feature = "foundation-probe")]
type IdentityActionResponse = Value;
#[cfg(not(feature = "foundation-probe"))]
type IdentityActionResponse = Response;
struct Runtime<K: KeyRepository> {
    cache: IdentityCache<K>,
    workspace: Option<PrivateWorkspace<K>>,
    key: Option<String>,
    mode: String,
    root: PathBuf,
    keys: Arc<K>,
    devices: Vec<Value>,
    message: String,
    access_id: String,
    finance_root: PathBuf,
    recovery_pending: Option<nanfeng_storage::financial_recovery::Pending>,
    market_review_pending: Option<nanfeng_storage::market_review::Preview>,
    fund_pending: Option<(crate::ledger::FundPreview, i64)>,
    valuation_observation_pending:
        Option<Box<nanfeng_storage::identity_valuation::ObservationPreview>>,
    sync_pending: Option<Box<sync::Pending>>,
    watch_pending: Option<Box<nanfeng_storage::identity_watch::Preview>>,
    watch_scheduler: watch_scheduler::Session,
    ai_pending: Option<Box<nanfeng_storage::identity_ai::Preview>>,
    ai_send_pending: Option<nanfeng_storage::ai_provider_workflow::PreparedSend>,
    ai_connection_pending: Option<(String,String)>,
    valuation_pending: Option<Box<nanfeng_storage::identity_valuation::Preview>>,
    valuation_cancelled: Option<String>,
    research_pending: Option<nanfeng_storage::identity_research::Preview>,
    research_image_pending: Option<(String,research_image::Scope,String,nanfeng_core::research::ArchiveExtraction)>,
    research_image_job: Option<(String,research_image::Scope,String)>,
    fund_settlement_pending: Option<Box<nanfeng_storage::fund_settlements::Preview>>,
    fund_scope_pending: Option<Box<nanfeng_storage::fund_portfolio::Preview>>,
    portfolio_return_pending: Option<Box<nanfeng_storage::portfolio_returns::scoped::Preview>>,
    investment_review_pending: Option<Box<nanfeng_storage::research::reviews::Preview>>,
    meeting_pending: Option<Box<nanfeng_storage::research::meeting_calendar::Preview>>,
    corporate_source_pending: Option<Box<nanfeng_storage::corporate_return_sources::Preview>>,
    market_quote_pending: Option<Box<nanfeng_storage::market_quote::Preview>>,
    sealed_fx_commands: std::collections::HashSet<String>,
    sell_followup_pending: Option<Box<nanfeng_storage::research::sell_followup::Preview>>,
    typed_decision_pending: Option<Box<nanfeng_storage::research::decisions::Preview>>,
    execution_link_pending: Option<Box<nanfeng_storage::research::decisions::links::Preview>>,
    fund_execution_link_pending:
        Option<Box<nanfeng_storage::research::decisions::fund_links::Preview>>,
    fund_order_pending: Option<nanfeng_storage::identity_fund_orders::Preview>,
    finance_workspace: Option<String>,
    active_control: Option<nanfeng_storage::active_finance::ActiveControl<K>>,
    finance: Option<Box<nanfeng_storage::ledger_workflow::Ledger<K>>>,
    finance_result: Option<Box<crate::ledger::Response>>,
    configuration:crate::configuration_backup::Runtime,
    configuration_result:Option<Value>,
    private_task_draft_result:Option<nanfeng_storage::private_task_drafts::Receipt>,
    private_question_draft_result:Option<nanfeng_storage::private_task_drafts::QuestionReceipt>,
    private_valuation_draft_result:Option<nanfeng_storage::private_task_drafts::ValuationReceipt>,
    private_economic_pending_result:Option<nanfeng_storage::private_task_drafts::EconomicPendingReceipt>,
    private_task_draft_refs_result:Option<Vec<nanfeng_storage::private_task_drafts::DraftRef>>,
    denied: std::collections::HashSet<String>,
    #[cfg(test)]
    fault: Option<&'static str>,
}
#[derive(Default, Clone)]
pub struct IdentityState(Arc<Mutex<Option<Runtime<WindowsKeyStore>>>>);
pub(crate) fn start_watch_scheduler(state: &IdentityState, app:tauri::AppHandle) -> Result<(), String> {
    watch_scheduler::start(state,app)
}
impl<K: KeyRepository> Runtime<K> {
    fn denial_path(&self, key: &str) -> Result<PathBuf, String> {
        if key.len() != 65
            || !key.as_bytes().iter().enumerate().all(|(i, c)| {
                if i == 32 {
                    *c == b'-'
                } else {
                    c.is_ascii_hexdigit()
                }
            })
        {
            return Err("IDENTITY_MISMATCH".into());
        }
        Ok(self
            .root
            .parent()
            .ok_or("授权目录不可用")?
            .join(format!("denied-{key}")))
    }
    fn offline_denied(&self, key: &str) -> Result<bool, String> {
        Ok(self.denied.contains(key)
            || self
                .denial_path(key)?
                .try_exists()
                .map_err(|_| "无法核对本机授权拒绝记录")?)
    }
    fn authorize_private_workspace(&mut self, key: &str) -> Result<(), String> {
        if self.key.as_deref() != Some(key) {
            return Err("IDENTITY_MISMATCH".into());
        }
        if self.mode == "online" {
            self.check()?;
        } else if self.mode == "offline" {
            if self.offline_denied(key)? {
                return Err("NOT_SIGNED_IN".into());
            }
            self.cache.offline(key)?;
        } else {
            return Err("NOT_SIGNED_IN".into());
        }
        Ok(())
    }
    fn lock(&mut self) {
        self.configuration.clear();self.configuration_result=None;self.private_task_draft_result=None;self.private_task_draft_refs_result=None;self.private_economic_pending_result=None;self.private_valuation_draft_result=None;self.private_question_draft_result=None;
        self.watch_scheduler = Default::default();
        self.finance = None;
        self.active_control = None;
        self.recovery_pending = None;
        self.market_review_pending = None;
        self.fund_pending = None;
        self.fund_order_pending = None;
        self.fund_settlement_pending = None;
        self.fund_scope_pending = None;
        self.portfolio_return_pending = None;
        self.investment_review_pending = None;
        self.typed_decision_pending = None;
        self.execution_link_pending = None;
        self.fund_execution_link_pending = None;
        self.sell_followup_pending = None;
        self.market_quote_pending = None;
        self.corporate_source_pending = None;
        self.meeting_pending = None;
        self.research_pending = None;
        self.research_image_pending = None;
        self.research_image_job = None;
        self.valuation_pending = None;
        self.valuation_cancelled = None;
        self.ai_pending = None;
        self.ai_send_pending = None;
        self.watch_pending = None;
        self.sync_pending = None;
        self.valuation_observation_pending = None;
        self.finance_workspace = None;
        self.finance_result = None;
        self.access_id.clear();
        self.workspace = None;
        self.key = None;
        self.devices.clear();
        self.mode = "locked".into();
    }
    fn disable(&mut self, key: &str, reason: &str) -> Result<(), String> {
        // Close in-memory financial data and previews BEFORE any fallible persistence.
        self.lock();
        self.denied.insert(key.into());
        self.mode = "revoked".into();
        let path = self.denial_path(key)?;
        if !path.try_exists().map_err(|_| "无法读取授权拒绝记录")? {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|_| "授权拒绝记录写入失败；当前进程已锁定，重启前须恢复存储并联网核对")?;
            file.write_all(b"online password authentication required\n")
                .map_err(|_| "授权拒绝记录写入失败")?;
            file.sync_all().map_err(|_| "授权拒绝记录同步失败")?;
        }
        #[cfg(test)]
        if self.fault == Some("persist") {
            return Err("本机授权撤销保存失败；当前进程已锁定，重启前须恢复存储并联网核对".into());
        }
        self.cache
            .set_state(key, reason, false)
            .map_err(|_| "本机授权撤销保存失败；当前进程已锁定，重启前须恢复存储并联网核对".into())
    }
    fn check(&mut self) -> Result<(), String> {
        self.check_using(verify)
    }
    fn check_using(
        &mut self,
        provider: impl FnOnce(&Profile, &str) -> Result<(Profile, AuthenticatedSession), String>,
    ) -> Result<(), String> {
        let result = (|| {
            let key = self.key.clone().ok_or("NOT_SIGNED_IN")?;
            if self.offline_denied(&key)? {
                return Err("DEVICE_REVOKED".into());
            }
            let cached = self.cache.credential(&key)?;
            match provider(&cached.profile, &cached.token) {
                Ok((p, s)) => {
                    let grant = self.cache.save_verified(&p, &cached.token, &s)?;
                    self.workspace = None;
                    #[cfg(test)]
                    if self.fault == Some("open") {
                        return Err("本地库打开失败".into());
                    }
                    self.workspace = Some(PrivateWorkspace::open(
                        &self.root,
                        self.keys.clone(),
                        grant,
                    )?);
                    self.mode = "online".into();
                    Ok(())
                }
                Err(e) => {
                    if ["DEVICE_REVOKED", "SESSION_INVALID", "IDENTITY_MISMATCH"]
                        .contains(&e.as_str())
                    {
                        self.disable(&key, &e)?;
                    } else if e == "SESSION_EXPIRED" {
                        self.lock();
                        self.mode = "expired".into();
                        self.cache.set_state(&key, "expired", true)?;
                    } else {
                        self.lock();
                        self.mode = if e == "NETWORK_UNAVAILABLE" {
                            "offline_available"
                        } else {
                            "verification_failed"
                        }
                        .into();
                    }
                    Err(e)
                }
            }
        })();
        if result.is_err() {
            let mode = if ["online", "offline"].contains(&self.mode.as_str()) {
                "verification_failed".into()
            } else {
                self.mode.clone()
            };
            self.lock();
            self.mode = mode;
        }
        result
    }
    fn open_main_finance(
        &mut self,
        grant: &nanfeng_storage::identity_workspace::LocalGrant,
        create: bool,
    ) -> Result<nanfeng_storage::ledger_workflow::Ledger<K>, String> {
        if self.active_control.is_none() {
            self.active_control = Some(nanfeng_storage::active_finance::ActiveControl::open(
                &self.finance_root,
                self.keys.clone(),
                grant,
            )?);
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "系统时间无效")?
            .as_millis() as i64;
        self.active_control
            .as_mut()
            .ok_or("主库控制器不可用")?
            .open_main(grant, create, now)
    }
    fn finance_location(&self) -> String {
        if self.finance.is_none() {
            return String::new();
        }
        let Some(key) = self.key.as_ref() else {
            return String::new();
        };
        match self.finance_workspace.as_ref() {
            Some(id) => {
                let current = self.finance_root.join("r");
                let root = if current.join(id).is_dir() {
                    current
                } else {
                    self.finance_root.join("recovered").join(key)
                };
                root.join(id)
            }
            None => {
                return self
                    .active_control
                    .as_ref()
                    .map(|c| c.location())
                    .unwrap_or_default();
            }
        }
        .display()
        .to_string()
    }
    fn current_finance_response(&mut self, now: i64) -> Result<crate::ledger::Response, String> {
        let mut response = if let Some(ledger) = self.finance.as_mut() {
            {
                let mut r = crate::ledger::execute(ledger, crate::ledger::Request::Accounts, now)?;
                r.files = ledger.recent_files()?;
                r
            }
        } else {
            crate::ledger::Response::default()
        };
        response.readonly = self.finance_workspace.is_some();
        response.location = self.finance_location();
        Ok(response)
    }
    fn handle_watch_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<bool, String> {
        if matches!(operation, crate::ledger::Request::WatchlistView | crate::ledger::Request::WatchlistSet { .. }) {
            if self.workspace.as_mut().ok_or("私人工作区未打开")?.read_preferences()?.hide_financial_data {
                return Err("财务内容已隐藏，不能读取或修改自选。".into());
            }
            let mut response = self.current_finance_response(now)?;
            let ledger = self.finance.as_mut().ok_or("财务工作区未打开")?;
            let view = match operation {
                crate::ledger::Request::WatchlistSet { expected_revision, catalog, listing, followed } =>
                    ledger.watchlist_set(*expected_revision, catalog, listing, *followed, now)?,
                _ => ledger.watchlist_view()?,
            };
            response.watchlist_view = Some(view);
            self.finance_result = Some(Box::new(response));
            return Ok(true);
        }
        if matches!(operation, crate::ledger::Request::WatchSchedulerState | crate::ledger::Request::WatchSchedulerStopAll | crate::ledger::Request::WatchNotificationControl { .. }) {
            let credential = self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?;
            if !credential.offline_allowed {return Err("DEVICE_REVOKED".into())}
            if let crate::ledger::Request::WatchNotificationControl {enabled,confirmed,meeting_due,decision_due,review_due,sell_due} = operation {
                if self.finance_workspace.is_some() {return Err("恢复工作区只读，禁止启用通知".into())}
                self.watch_scheduler.notifications.control(&credential.profile.user_id,*enabled,*confirmed,now)?;
                if let Err(error)=self.watch_scheduler.notifications.set_meeting_due(*enabled && *meeting_due) {
                    self.watch_scheduler.notifications.fail(error.clone());return Err(error)
                }
                if let Err(error)=self.watch_scheduler.notifications.set_decision_due(*enabled && *decision_due) {
                    self.watch_scheduler.notifications.fail(error.clone());return Err(error)
                }
                if let Err(error)=self.watch_scheduler.notifications.set_review_due(*enabled && *review_due) {
                    self.watch_scheduler.notifications.fail(error.clone());return Err(error)
                }
                if let Err(error)=self.watch_scheduler.notifications.set_sell_due(*enabled && *sell_due) {
                    self.watch_scheduler.notifications.fail(error.clone());return Err(error)
                }
            }
            if matches!(operation, crate::ledger::Request::WatchSchedulerStopAll) {
                self.watch_scheduler.stop_all();
            }
            let mut response = self.current_finance_response(now)?;
            response.watch_scheduler = Some(self.watch_scheduler_receipt()?);
            self.finance_result = Some(Box::new(response));
            return Ok(true);
        }
        if let crate::ledger::Request::WatchScheduler { job_id, enabled, confirmed } = operation {
            let view = self.finance.as_mut().ok_or("财务工作区未打开")?.watch_view()?;
            let report = view.reports.iter().find(|r| r.job.id == *job_id).ok_or("观察任务不存在")?;
            if self.finance_workspace.is_some() { return Err("恢复工作区只读，禁止调度".into()); }
            self.watch_scheduler.control(report, *enabled, *confirmed, now)?;
            let mut response = self.current_finance_response(now)?;
            response.watch_view = Some(Box::new(view));
            response.watch_scheduler = Some(self.watch_scheduler_receipt()?);
            self.finance_result = Some(Box::new(response));
            return Ok(true);
        }
        if matches!(operation, crate::ledger::Request::WatchView) {
            let mut response = self.current_finance_response(now)?;
            response.watch_view = Some(Box::new(self.finance.as_mut().unwrap().watch_view()?));
            response.watch_scheduler = Some(self.watch_scheduler_receipt()?);
            self.finance_result = Some(Box::new(response));
            return Ok(true);
        }
        let preview = match operation {
            crate::ledger::Request::WatchPrepare { command } => {
                self.watch_pending = None;
                self.sync_pending = None;
                let p = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .watch_prepare((**command).clone(), now)?;
                self.watch_pending = Some(p.clone());
                Some(p)
            }
            crate::ledger::Request::WatchConfirm {
                token,
                publish,
                confirmed,
            } => {
                let p = self.watch_pending.take().ok_or("请重新预览观察任务动作")?;
                if &p.token != token {
                    return Err("观察预览标识不一致".into());
                }
                if *publish {
                    self.finance
                        .as_mut()
                        .unwrap()
                        .watch_confirm(&p, *confirmed, now)?;
                }
                None
            }
            _ => return Ok(false),
        };
        let mut response = self.current_finance_response(now)?;
        response.watch_preview = preview;
        response.watch_view = Some(Box::new(self.finance.as_mut().unwrap().watch_view()?));
        response.watch_scheduler = Some(self.watch_scheduler_receipt()?);
        self.finance_result = Some(Box::new(response));
        Ok(true)
    }
    fn handle_ai_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<bool, String> {
        if matches!(operation, crate::ledger::Request::AiPrepare { .. } | crate::ledger::Request::AiConfirm { publish:true, .. }
            | crate::ledger::Request::AiSendPrepare { .. } | crate::ledger::Request::AiSendConfirm { .. })
            && !self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_preferences()?.ai_execution_enabled {
            self.ai_pending = None;
            return Err("AI已关闭：可只读查看旧任务，新的本地合成动作须先在设置中明确启用。".into());
        }
        let mut send_preview = None;
        let preview = match operation {
            crate::ledger::Request::AiSendCancel { token } => {
                if token.as_ref().is_none_or(|t|self.ai_send_pending.as_ref().is_some_and(|p|p.summary().token==*t)) {self.ai_send_pending=None;}
                if token.as_ref().is_none_or(|t|self.ai_pending.as_ref().is_some_and(|p|p.token==*t)) {self.ai_pending=None;}
                None
            }
            crate::ledger::Request::AiSendPrepare { task_id } => {
                self.ai_send_pending = None;
                let pending = self.finance.as_mut().ok_or("缺账本")?.ai_prepare_send(task_id,now)?;
                let summary = pending.summary();
                if !crate::ai_provider_http::valid_binding(&summary.provider) {return Err("冻结服务配置无效，未发送".into())}
                send_preview = Some(summary);
                self.ai_send_pending = Some(pending);
                None
            }
            crate::ledger::Request::AiSendConfirm { .. } => return Err("实际发送须通过不持身份锁的单次调用入口".into()),
            crate::ledger::Request::AiPrepare { command } => {
                if let nanfeng_storage::identity_ai::Command::Create {external:Some(config),..} = command.as_ref() {
                    if config.stages.iter().any(|s|!crate::ai_provider_http::valid_binding(&s.provider)) {
                        return Err("新任务服务配置无效，禁止冻结".into());
                    }
                }
                self.ai_pending = None;
                self.ai_send_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                let p = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .ai_prepare((**command).clone(), now)?;
                self.ai_pending = Some(p.clone());
                Some(p)
            }
            crate::ledger::Request::AiConfirm {
                token,
                publish,
                confirmed,
            } => {
                let p = self.ai_pending.take().ok_or("请重新预览AI任务动作")?;
                if &p.token != token {
                    return Err("AI预览标识不一致".into());
                }
                if *publish {
                    self.finance
                        .as_mut()
                        .unwrap()
                        .ai_confirm(&p, *confirmed, now)?;
                }
                None
            }
            _ => return Ok(false),
        };
        let mut response = self.current_finance_response(now)?;
        response.ai_preview = preview;
        response.ai_send_preview = send_preview;
        response.ai_view = Some(Box::new(self.finance.as_mut().unwrap().ai_view()?));
        self.finance_result = Some(Box::new(response));
        Ok(true)
    }
    fn handle_research_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<bool, String> {
        if let crate::ledger::Request::ResearchView {selection}=operation {
            let different=|scope:&research_image::Scope|match scope{research_image::Scope::Research(s)=>s.catalog!=selection.catalog||s.entity!=selection.entity,research_image::Scope::Account(_)=>true};
            if self.research_image_job.as_ref().is_some_and(|(_,scope,_)|different(scope))
                ||self.research_image_pending.as_ref().is_some_and(|(_,scope,_,_)|different(scope)) {
                self.research_image_job=None;self.research_image_pending=None;
            }
        }
        if research_image::account_operation(self,operation,now)? {return Ok(true)}
        match operation {
            crate::ledger::Request::ResearchPdfChoose {scope,candidate_id,page_number,rotation_quarters} => {
                if self.finance_workspace.is_some()||self.research_image_job.is_some(){return Err("当前工作区不可选择扫描页方向".into())}
                let (lease,pending_scope,_,extraction)=self.research_image_pending.as_mut().ok_or("扫描方向候选已失效")?;
                if lease!=&self.access_id||&research_image::Scope::Research(scope.clone())!=pending_scope||extraction.pdf_scan.as_ref().is_none_or(|s|&s.candidate_id!=candidate_id){return Err("扫描方向范围或令牌已变化".into())}
                *extraction=nanfeng_core::research::select_pdf_orientation(extraction,*page_number,*rotation_quarters).ok_or("该页方向没有完整可定位候选")?;
                let extraction=extraction.clone();let mut response=self.current_finance_response(now)?;response.research_image_ocr=Some(extraction);self.finance_result=Some(Box::new(response));Ok(true)
            }
            crate::ledger::Request::ResearchImageChoose {scope,candidate_id,rotation_quarters} => {
                if self.finance_workspace.is_some()||self.research_image_job.is_some(){return Err("当前工作区不可选择方向候选".into())}
                let (lease,pending_scope,_,extraction)=self.research_image_pending.as_mut().ok_or("方向候选已失效")?;
                if lease!=&self.access_id||&research_image::Scope::Research(scope.clone())!=pending_scope||extraction.image_ocr.as_ref().is_none_or(|i|&i.candidate_id!=candidate_id){return Err("方向候选范围或令牌已变化".into())}
                *extraction=nanfeng_core::research::select_orientation(extraction,*rotation_quarters).ok_or("该方向没有完整且可定位的文字候选")?;
                let extraction=extraction.clone();let mut response=self.current_finance_response(now)?;
                response.research_image_ocr=Some(extraction);self.finance_result=Some(Box::new(response));Ok(true)
            }
            crate::ledger::Request::ResearchImageOcr {..} | crate::ledger::Request::ResearchPdfScan {..} => Err("OCR必须经锁外授权用例执行".into()),
            crate::ledger::Request::ResearchImageRead {scope,candidate_id} => {
                if self.finance_workspace.is_some(){return Err("恢复工作区只读，禁止读取未保存OCR候选".into())}
                let(lease,pending_scope,_,extraction)=self.research_image_pending.as_ref().ok_or("OCR候选已失效")?;
                let token=extraction.pdf_scan.as_ref().map(|s|&s.candidate_id).or_else(||extraction.image_ocr.as_ref().map(|s|&s.candidate_id));
                if lease!=&self.access_id||&research_image::Scope::Research(scope.clone())!=pending_scope||token!=Some(candidate_id){return Err("OCR候选范围或本次令牌已变化".into())}
                let extraction=extraction.clone();
                let mut response=self.current_finance_response(now)?;
                response.research_image_ocr=Some(extraction);self.finance_result=Some(Box::new(response));Ok(true)
            }
            crate::ledger::Request::ResearchSave {fact,authorized} => {
                if let nanfeng_core::research::ResearchFact::Original(original)=fact.as_ref() {
                    if original.archive_extraction.as_ref().is_some_and(|x|matches!(x.format.as_str(),"png"|"jpeg")||x.image_ocr.is_some()||x.pdf_scan.is_some()) {
                        let (lease,scope,hash,extraction)=self.research_image_pending.as_ref().ok_or("请重新识别并核对当前身份的图像候选")?;
                        let mut reviewed=extraction.clone();
                        if let Some(scan)=&mut reviewed.pdf_scan{scan.reviewed=true}else{reviewed.image_ocr.as_mut().ok_or("OCR候选无效")?.reviewed=true;}
                        if lease!=&self.access_id||scope!=&research_image::Scope::Research(original.scope.clone())||hash!=&original.document_sha256
                            ||original.archive_extraction.as_ref()!=Some(&reviewed) {return Err("图像OCR候选、原件或会话已变化；未保存".into())}
                    }
                }
                self.finance.as_mut().unwrap().research_save(fact,*authorized,now)?;
                self.finance_result=Some(Box::new(self.current_finance_response(now)?));Ok(true)
            }
            crate::ledger::Request::ResearchPrepare { .. }
            | crate::ledger::Request::ResearchFinish { .. } => {
                if matches!(operation, crate::ledger::Request::ResearchPrepare { .. }) {
                    self.valuation_pending = None;
                    self.ai_pending = None;
                    self.watch_pending = None;
                    self.sync_pending = None;
                    self.valuation_observation_pending = None;
                }
                let handled = crate::research_session::publication(
                    self.finance.as_mut().ok_or("请先打开当前身份研究库")?,
                    &mut self.research_pending, &mut self.finance_result, operation, now,
                )?;
                let location=self.finance_location();
                if let Some(response)=self.finance_result.as_mut() {
                    response.readonly=self.finance_workspace.is_some();
                    response.location=location;
                }
                Ok(handled)
            }
            _ => Ok(false),
        }
    }
    // Keep large valuation preview temporaries outside the shared financial dispatch frame.
    fn handle_valuation_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<bool, String> {
        match operation {
            crate::ledger::Request::ValuationObservationPrepare { observation } => {
                self.valuation_observation_pending = None;
                let preview = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .valuation_observation_prepare(observation, now)?;
                self.valuation_observation_pending = Some(Box::new(preview.clone()));
                let mut response = self.current_finance_response(now)?;
                response.valuation_observation_preview = Some(Box::new(preview));
                self.finance_result = Some(Box::new(response));
                return Ok(true);
            }
            crate::ledger::Request::ValuationPortfolioSource {
                summary_id,
                selection,
            } => {
                let source = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .valuation_portfolio_source(summary_id, selection)?;
                let mut response = self.current_finance_response(now)?;
                response.valuation_portfolio_source = Some(Box::new(source));
                self.finance_result = Some(Box::new(response));
                return Ok(true);
            }
            crate::ledger::Request::ValuationConcentrationInventory {
                summary_id,
                selection,
            } => {
                let inventory = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .valuation_concentration_inventory(summary_id, selection)?;
                let mut response = self.current_finance_response(now)?;
                response.valuation_concentration_inventory = Some(Box::new(inventory));
                self.finance_result = Some(Box::new(response));
                return Ok(true);
            }
            crate::ledger::Request::ValuationObservationFromSummaryPrepare {
                observation,
                summary_id,
            } => {
                self.valuation_observation_pending = None;
                let preview = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .valuation_observation_from_summary_prepare(observation, summary_id, now)?;
                self.valuation_observation_pending = Some(Box::new(preview.clone()));
                let mut response = self.current_finance_response(now)?;
                response.valuation_observation_preview = Some(Box::new(preview));
                self.finance_result = Some(Box::new(response));
                return Ok(true);
            }
            crate::ledger::Request::ValuationObservationFromSummaryConcentrationPrepare {
                observation,
                summary_id,
                mappings,
            } => {
                self.valuation_observation_pending = None;
                let preview = self
                    .finance
                    .as_mut()
                    .unwrap()
                    .valuation_observation_from_summary_concentration_prepare(
                        observation,
                        summary_id,
                        mappings.clone(),
                        now,
                    )?;
                self.valuation_observation_pending = Some(Box::new(preview.clone()));
                let mut response = self.current_finance_response(now)?;
                response.valuation_observation_preview = Some(Box::new(preview));
                self.finance_result = Some(Box::new(response));
                return Ok(true);
            }
            crate::ledger::Request::ValuationObservationFinish {
                token,
                publish,
                confirmed,
            } => {
                let preview = self
                    .valuation_observation_pending
                    .take()
                    .ok_or("请重新预览人工机会观察")?;
                if &preview.token != token {
                    return Err("机会观察预览标识不一致".into());
                }
                if *publish {
                    self.finance
                        .as_mut()
                        .unwrap()
                        .valuation_observation_confirm(&preview, *confirmed, now)?;
                }
                self.finance_result = Some(Box::new(self.current_finance_response(now)?));
                return Ok(true);
            }
            crate::ledger::Request::ValuationPrepare {
                candidate_id,
                reason,
            } => return self.prepare_valuation_publication(candidate_id, reason, now),
            crate::ledger::Request::ValuationFinish {
                token,
                publish,
                confirmed,
            } => {
                let publication = if !*publish && self.valuation_cancelled.as_ref() == Some(token) {
                    None
                } else {
                    let preview = self.valuation_pending.take().ok_or("请重新预览人工估值发布")?;
                    if &preview.token != token { return Err("估值预览标识不一致".into()); }
                    if *publish {
                        Some(self.finance.as_mut().unwrap().valuation_publish(&preview, *confirmed, now)?)
                    } else { None }
                };
                if !*publish { self.valuation_cancelled = Some(token.clone()); }
                let mut response = self.current_finance_response(now)?;
                response.valuation_publication = publication.map(Box::new);
                if !*publish {response.valuation_cancelled_token=Some(token.clone());}
                self.finance_result = Some(Box::new(response));
                return Ok(true);
            }
            _ => Ok(false),
        }
    }
    fn prepare_valuation_publication(
        &mut self,
        candidate_id: &str,
        reason: &str,
        now: i64,
    ) -> Result<bool, String> {
        self.valuation_pending = None;
        self.ai_pending = None;
        self.watch_pending = None;
        self.sync_pending = None;
        self.valuation_observation_pending = None;
        // Construct the full publication preview in its final heap home. On Windows the
        // preview is intentionally rich; keeping it out of the request-dispatch frame
        // avoids making the default native-test stack depend on its serialized payload.
        let preview = Box::new(self.finance.as_mut().unwrap().valuation_prepare(
            candidate_id,
            reason,
            now,
        )?);
        self.valuation_pending = Some(preview.clone());
        let mut response = self.current_finance_response(now)?;
        response.valuation_preview = Some(preview);
        self.finance_result = Some(Box::new(response));
        Ok(true)
    }
    // Settlement review cannot coexist with another writable workflow. Apply before
    // early recovery/switch and handle_* dispatches, including failed new requests.
    fn handle_meeting_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        use nanfeng_storage::research::meeting_calendar::Fact;
        // One response allocation after the narrow operation, rather than a large response temporary per arm.
        let mut saved = None;
        let mut selection = (None, None);
        let mut finished = false;
        let preview = match operation {
            F::MeetingPlanPrepare { draft } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_meeting_plan((**draft).clone(), now)?,
            )),
            F::MeetingPlanRevisionPrepare { parent, draft } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_meeting_plan_revision(parent, (**draft).clone(), now)?,
            )),
            F::MeetingPlanCancelPrepare { parent, reason } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_meeting_plan_cancel(parent, reason.clone(), now)?,
            )),
            F::MeetingArchivePrepare { draft } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_meeting_archive((**draft).clone(), now)?,
            )),
            F::MeetingFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self.meeting_pending.take().ok_or("会议预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("会议预览标识或复选无效".into());
                }
                saved = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_meeting(&p, *publish, now)?;
                selection = match &saved {
                    Some(Fact::Plan(p)) => (Some(p.id.clone()), None),
                    Some(Fact::Cancelled(c)) => (Some(c.plan_id.clone()), None),
                    Some(Fact::Archive(a)) => (Some(a.draft.plan_id.clone()), Some(a.draft.index)),
                    None => (None, None),
                };
                finished = true;
                None
            }
            _ => return Err("非会议请求".into()),
        };
        let mut response = self.current_finance_response(now)?;
        if let Some(preview) = preview {
            self.meeting_pending = Some(preview.clone());
            response.meeting_preview = Some(preview)
        }
        if finished {
            response.meeting_saved = saved.map(Box::new);
            response.meeting_view = Some(Box::new(self.finance.as_mut().unwrap().meeting_view(
                selection.0.as_deref(),
                selection.1,
                now,
            )?))
        }
        self.finance_result = Some(Box::new(response));
        Ok(())
    }
    fn handle_corporate_source_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        let mut saved = None;
        let preview = match operation {
            F::CorporateSourcePrepare { input } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_corporate_source((**input).clone(), now)?,
            )),
            F::CorporateSourceFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self
                    .corporate_source_pending
                    .take()
                    .ok_or("公司行动来源预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("公司行动来源标识或复选无效".into());
                }
                saved = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_corporate_source(&p, *publish, now)?;
                None
            }
            _ => return Err("非公司行动来源请求".into()),
        };
        let mut response = self.current_finance_response(now)?;
        if let Some(p) = preview {
            self.corporate_source_pending = Some(p.clone());
            response.corporate_source_preview = Some(p)
        }
        response.corporate_source_frozen = saved.map(Box::new);
        self.finance_result = Some(Box::new(response));
        Ok(())
    }
    fn handle_market_quote_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        let mut saved = None;
        let preview = match operation {
            F::MarketQuotePrepare { draft } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_market_quote((**draft).clone(), now)?,
            )),
            F::MarketQuoteFinish {
                token,
                publish,
                confirmed,
            } => {
                if !self.market_quote_pending.as_ref().is_some_and(|p| p.token == *token) {
                    return Err("行情快照预览已失效".into());
                }
                let p = self
                    .market_quote_pending
                    .take()
                    .ok_or("行情快照预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("行情快照标识或复选无效".into());
                }
                saved = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_market_quote(&p, *publish, now)?;
                None
            }
            _ => return Err("非行情快照请求".into()),
        };
        let mut response = self.current_finance_response(now)?;
        if let Some(p) = preview {
            self.market_quote_pending = Some(p.clone());
            response.market_quote_preview = Some(p)
        }
        response.market_quote_snapshot = saved.map(Box::new);
        self.finance_result = Some(Box::new(response));
        Ok(())
    }
    fn handle_market_review_operation(
        &mut self,
        operation: &crate::ledger::Request,
        grant: &nanfeng_storage::identity_workspace::LocalGrant,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        match operation {
            F::MarketReviewPrepare {
                input_id,
                raw_sha256,
                choice,
                reason,
            } => {
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                let preview = self.finance.as_mut().ok_or("缺账本")?.review_market_input(
                    input_id,
                    raw_sha256,
                    choice.clone(),
                    reason.clone(),
                    now,
                )?;
                self.market_review_pending = Some(preview.clone());
                let mut response = self.current_finance_response(now)?;
                response.market_review_preview = Some(preview);
                self.finance_result = Some(Box::new(response));
            }
            F::MarketReviewConfirm { token } => {
                let decision = if let Some(mut preview) = self.market_review_pending.take() {
                    if preview.decision.id != *token
                        || now < preview.decision.recorded_ms
                        || now - preview.decision.recorded_ms > 300000
                    {
                        return Err("审阅预览过期，请重新审阅".into());
                    }
                    preview.decision.recorded_ms = now;
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .confirm_market_review_granted(&preview.decision, grant)?
                } else {
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .market_decision(token)?
                };
                let mut response = self.current_finance_response(now)?;
                response.market_decision = Some(decision);
                self.finance_result = Some(Box::new(response));
            }
            F::MarketReviewCancel => {
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                self.finance_result = Some(Box::new(self.current_finance_response(now)?));
            }
            _ => return Err("非市场审阅请求".into()),
        }
        Ok(())
    }
    fn handle_recovery_operation(
        &mut self,
        operation: &crate::ledger::Request,
        grant: &nanfeng_storage::identity_workspace::LocalGrant,
        key: &str,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        let recovery_root = self.finance_root.join("r");
        let legacy_recovery_root = self.finance_root.join("recovered").join(key);
        let recovery_workspaces = || {
            let mut workspaces = nanfeng_storage::financial_recovery::list(&recovery_root)?;
            workspaces.extend(nanfeng_storage::financial_recovery::list(
                &legacy_recovery_root,
            )?);
            workspaces.sort_by(|left, right| left.id.cmp(&right.id));
            workspaces.dedup_by(|left, right| left.id == right.id);
            Ok::<_, String>(workspaces)
        };
        match operation {
            F::RecoveryPrepare { raw, recovery_code } => {
                self.recovery_pending = None;
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                let material = Zeroizing::new(recovery_code.clone());
                let (pending, preview) = nanfeng_storage::financial_recovery::prepare(
                    &recovery_root,
                    grant,
                    raw,
                    &material,
                    now,
                )?;
                self.recovery_pending = Some(pending);
                let mut response = self.current_finance_response(now)?;
                response.recovery_preview = Some(preview);
                response.recovery_workspaces = recovery_workspaces()?;
                self.finance_result = Some(Box::new(response));
            }
            F::RecoveryConfirm { token } => {
                let pending = self
                    .recovery_pending
                    .take()
                    .ok_or("恢复预览已失效，请重新选择文件与恢复码")?;
                let (mut ledger, workspace) = pending.confirm(token, grant, self.keys.clone(), now)?;
                let research = ledger.recovery_research_summary()?;
                self.finance = Some(Box::new(ledger));
                self.finance_workspace = Some(workspace.id);
                let mut response = self.current_finance_response(now)?;
                response.recovery_research = Some(research);
                response.recovery_workspaces = recovery_workspaces()?;
                self.finance_result = Some(Box::new(response));
            }
            F::RecoveryCancel => {
                self.recovery_pending = None;
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                self.finance_result = Some(Box::new(self.current_finance_response(now)?));
            }
            F::RecoveryList => {
                let mut response = self.current_finance_response(now)?;
                response.recovery_workspaces = recovery_workspaces()?;
                self.finance_result = Some(Box::new(response));
            }
            F::RecoveryOpen { workspace } => {
                self.watch_scheduler = Default::default();
                self.recovery_pending = None;
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                if self.finance_workspace.as_ref() != workspace.as_ref() || self.finance.is_none() {
                    let opened = match workspace.as_ref() {
                        Some(id) => {
                            let root = if recovery_root.join(id).is_dir() {
                                &recovery_root
                            } else {
                                &legacy_recovery_root
                            };
                            nanfeng_storage::financial_recovery::open(
                                root,
                                id,
                                grant,
                                self.keys.clone(),
                                now,
                            )?
                        }
                        None => self.open_main_finance(grant, false)?,
                    };
                    self.finance = Some(Box::new(opened));
                    self.finance_workspace = workspace.clone();
                }
                let mut response = self.current_finance_response(now)?;
                if self.finance_workspace.is_some() {
                    response.recovery_research = Some(self.finance.as_mut().ok_or("恢复库未打开")?.recovery_research_summary()?);
                }
                response.recovery_workspaces = recovery_workspaces()?;
                self.finance_result = Some(Box::new(response));
            }
            _ => return Err("非恢复工作区请求".into()),
        }
        Ok(())
    }
    fn handle_switch_operation(
        &mut self,
        operation: &crate::ledger::Request,
        grant: &nanfeng_storage::identity_workspace::LocalGrant,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        if !matches!(operation, F::SwitchStatus) {
            self.watch_scheduler = Default::default();
        }
        match operation {
            F::SwitchStatus => {
                let mut response = self.current_finance_response(now)?;
                response.switch_status = Some(
                    self.active_control
                        .as_mut()
                        .ok_or("主库控制器不可用")?
                        .status()?,
                );
                self.finance_result = Some(Box::new(response));
            }
            F::SwitchPreview {
                candidate,
                rollback,
                reason,
            } => {
                if candidate.is_some()
                    && (self.finance_workspace.as_ref() != candidate.as_ref()
                        || self.finance.is_none())
                {
                    return Err("请先打开并审阅该只读恢复工作区".into());
                }
                self.finance = None;
                self.recovery_pending = None;
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                let preview = self
                    .active_control
                    .as_mut()
                    .ok_or("主库控制器不可用")?
                    .preview(
                        grant,
                        candidate.clone(),
                        rollback.clone(),
                        reason.clone(),
                        now,
                    )?;
                let mut response = self.current_finance_response(now)?;
                response.switch_preview = Some(preview);
                response.switch_status = Some(
                    self.active_control
                        .as_mut()
                        .ok_or("主库控制器不可用")?
                        .status()?,
                );
                self.finance_result = Some(Box::new(response));
            }
            F::SwitchConfirm { token } => {
                self.finance = None;
                self.recovery_pending = None;
                self.market_review_pending = None;
                self.fund_pending = None;
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
                self.finance_workspace = None;
                self.active_control
                    .as_mut()
                    .ok_or("主库控制器不可用")?
                    .confirm(grant, token, now)?;
                self.finance = Some(Box::new(self.open_main_finance(grant, false)?));
                let mut response = self.current_finance_response(now)?;
                response.switch_status = Some(
                    self.active_control
                        .as_mut()
                        .ok_or("主库控制器不可用")?
                        .status()?,
                );
                self.finance_result = Some(Box::new(response));
            }
            F::SwitchCancel => {
                self.active_control
                    .as_mut()
                    .ok_or("主库控制器不可用")?
                    .invalidate();
                let mut response = self.current_finance_response(now)?;
                response.switch_status = Some(
                    self.active_control
                        .as_mut()
                        .ok_or("主库控制器不可用")?
                        .status()?,
                );
                self.finance_result = Some(Box::new(response));
            }
            _ => return Err("非主库切换请求".into()),
        }
        Ok(())
    }
    fn handle_sell_followup_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        let mut saved = None;
        let mut finished = false;
        let preview = match operation {
            F::SellPlanPrepare { draft } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_sell_plan((**draft).clone(), now)?,
            )),
            F::SellPlanRevisionPrepare {
                parent,
                body,
                reason,
            } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_sell_plan_revision(parent, (**body).clone(), reason.clone(), now)?,
            )),
            F::SellPlanCancelPrepare { parent, reason } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_sell_plan_cancel(parent, reason.clone(), now)?,
            )),
            F::SellReportPrepare { draft } => Some(Box::new(
                self.finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .prepare_sell_report((**draft).clone(), now)?,
            )),
            F::SellFollowupFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self.sell_followup_pending.take().ok_or("跟踪预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("跟踪预览标识或复选无效".into());
                }
                saved = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_sell_followup(&p, *publish, now)?;
                finished = true;
                None
            }
            _ => return Err("非卖后跟踪请求".into()),
        };
        let mut response = self.current_finance_response(now)?;
        if let Some(preview) = preview {
            self.sell_followup_pending = Some(preview.clone());
            response.sell_followup_preview = Some(preview)
        }
        if finished {
            response.sell_followup_saved = saved.map(Box::new);
            response.sell_followup_view = Some(Box::new(
                self.finance.as_mut().unwrap().sell_followup_view(now)?,
            ))
        }
        self.finance_result = Some(Box::new(response));
        Ok(())
    }
    fn handle_typed_decision_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        match operation {
            F::TypedDecisionPrepare { draft } => {
                let p = Box::new(
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .prepare_typed_decision((**draft).clone(), now)?,
                );
                let mut r = self.current_finance_response(now)?;
                r.typed_decision_preview = Some(p.clone());
                self.typed_decision_pending = Some(p);
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            F::TypedDecisionFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self.typed_decision_pending.take().ok_or("决定预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("决定预览标识或复选确认无效".into());
                }
                let f = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_typed_decision(&p, *publish, now)?;
                let mut r = self.current_finance_response(now)?;
                r.typed_decision_frozen = f.map(Box::new);
                r.typed_decision_view = Some(Box::new(
                    self.finance.as_mut().unwrap().typed_decision_view(now)?,
                ));
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            F::ExecutionLinkPrepare { draft } => {
                let p = Box::new(
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .prepare_execution_link((**draft).clone(), now)?,
                );
                let mut r = self.current_finance_response(now)?;
                r.execution_link_preview = Some(p.clone());
                self.execution_link_pending = Some(p);
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            F::ExecutionLinkFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self
                    .execution_link_pending
                    .take()
                    .ok_or("执行关联预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("执行关联预览标识或复选确认无效".into());
                }
                let f = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_execution_link(&p, *publish, now)?;
                let mut r = self.current_finance_response(now)?;
                r.execution_link_saved = f.map(Box::new);
                r.typed_decision_view = Some(Box::new(
                    self.finance.as_mut().unwrap().typed_decision_view(now)?,
                ));
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            F::FundExecutionLinkPrepare { draft } => {
                let p = Box::new(
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .prepare_fund_execution_link((**draft).clone(), now)?,
                );
                let mut r = self.current_finance_response(now)?;
                r.fund_execution_link_preview = Some(p.clone());
                self.fund_execution_link_pending = Some(p);
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            F::FundExecutionLinkFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self
                    .fund_execution_link_pending
                    .take()
                    .ok_or("基金执行关联预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("基金执行关联预览标识或复选确认无效".into());
                }
                let f = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_fund_execution_link(&p, *publish, now)?;
                let mut r = self.current_finance_response(now)?;
                r.fund_execution_link_saved = f.map(Box::new);
                r.typed_decision_view = Some(Box::new(
                    self.finance.as_mut().unwrap().typed_decision_view(now)?,
                ));
                r.fund_execution_link_view = Some(Box::new(
                    self.finance
                        .as_mut()
                        .unwrap()
                        .typed_decision_fund_execution_view(now)?,
                ));
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            _ => Err("非类型化决定或执行关联请求".into()),
        }
    }
    fn handle_investment_review_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        match operation {
            crate::ledger::Request::InvestmentReviewPrepare { draft } => {
                let p = Box::new(
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .prepare_investment_review((**draft).clone(), now)?,
                );
                let mut r = self.current_finance_response(now)?;
                r.investment_review_preview = Some(p.clone());
                self.investment_review_pending = Some(p);
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            crate::ledger::Request::InvestmentReviewFinish {
                token,
                publish,
                confirmed,
            } => {
                let p = self
                    .investment_review_pending
                    .take()
                    .ok_or("复盘预览已失效")?;
                if p.token != *token || *publish && !*confirmed {
                    return Err("复盘预览标识或复选确认无效".into());
                }
                let f = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_investment_review(&p, *publish, now)?;
                let mut r = self.current_finance_response(now)?;
                r.investment_review_frozen = f.map(Box::new);
                r.investment_review_view = Some(Box::new(
                    self.finance.as_mut().unwrap().investment_review_view()?,
                ));
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            _ => Err("非复盘确认请求".into()),
        }
    }
    fn handle_portfolio_return_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        match operation {
            crate::ledger::Request::PortfolioReturnPrepare { draft } => {
                let p = Box::new(
                    self.finance
                        .as_mut()
                        .ok_or("缺账本")?
                        .prepare_portfolio_return((**draft).clone(), now)?,
                );
                let mut r = self.current_finance_response(now)?;
                r.portfolio_return_preview = Some(p.clone());
                self.portfolio_return_pending = Some(p);
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            crate::ledger::Request::PortfolioReturnFinish {
                token,
                publish,
                confirmed,
                period_coverage,
            } => {
                let p = self
                    .portfolio_return_pending
                    .take()
                    .ok_or("收益预览已失效")?;
                if p.id != *token || *publish && !*confirmed {
                    return Err("收益预览标识或复选确认无效".into());
                }
                let f = self
                    .finance
                    .as_mut()
                    .ok_or("缺账本")?
                    .finish_portfolio_return_with_period_coverage(&p, *publish, period_coverage.clone(), now)?;
                let mut r = self.current_finance_response(now)?;
                r.portfolio_return_frozen = f.map(Box::new);
                r.portfolio_return_history =
                    Some(self.finance.as_mut().unwrap().portfolio_return_history()?);
                self.finance_result = Some(Box::new(r));
                Ok(())
            }
            _ => Err("非收益确认请求".into()),
        }
    }
    fn handle_fund_scope_operation(
        &mut self,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        match operation {
            crate::ledger::Request::SummaryScopePrepare { draft } => {
                let pending = Box::new(
                    self.finance
                        .as_mut()
                        .ok_or("缺少当前账本")?
                        .prepare_fund_portfolio_scope(draft.clone(), now)?,
                );
                let mut response = self.current_finance_response(now)?;
                response.summary_scope_preview = Some(pending.clone());
                self.fund_scope_pending = Some(pending);
                self.finance_result = Some(Box::new(response));
                return Ok(());
            }
            crate::ledger::Request::SummaryScopeFinish {
                token,
                publish,
                confirmed,
            } => {
                let pending = self.fund_scope_pending.take().ok_or("范围预览已失效")?;
                if pending.id != *token || *publish && !*confirmed {
                    return Err("范围预览标识无效或未明确复选确认".into());
                }
                let scope = self
                    .finance
                    .as_mut()
                    .ok_or("缺少当前账本")?
                    .finish_fund_portfolio_scope(&pending, *publish, now)?;
                let mut response = self.current_finance_response(now)?;
                response.summary_scope = scope.map(Box::new);
                response.summary_scope_inventory = Some(Box::new(
                    self.finance.as_mut().unwrap().fund_portfolio_inventory()?,
                ));
                self.finance_result = Some(Box::new(response));
                return Ok(());
            }
            _ => Err("非范围映射请求".into()),
        }
    }
    fn handle_fund_file_operation(&mut self, operation: &crate::ledger::Request, now: i64) -> Result<bool, String> {
        let handled=crate::fund_session::file(self.finance.as_mut().ok_or("缺账本")?, &mut self.fund_pending, &mut self.finance_result, operation, now)?;
        if let Some(mut response)=self.finance_result.take() { response.readonly=self.finance_workspace.is_some(); response.location=self.finance_location(); self.finance_result=Some(response); }
        Ok(handled)
    }
    fn handle_fund_order_operation(&mut self, operation: &crate::ledger::Request, now: i64) -> Result<bool, String> {
        let handled=crate::fund_session::order(self.finance.as_mut().ok_or("缺账本")?, &mut self.fund_order_pending, &mut self.finance_result, operation, now)?;
        if let Some(mut response)=self.finance_result.take() { response.readonly=self.finance_workspace.is_some(); response.location=self.finance_location(); self.finance_result=Some(response); }
        Ok(handled)
    }
    fn handle_fund_settlement_operation(&mut self, operation: &crate::ledger::Request, now: i64) -> Result<(), String> {
        if matches!(operation, crate::ledger::Request::FundSettlementPrepare {..}) {
                self.fund_order_pending = None;
                self.fund_settlement_pending = None;
                self.fund_scope_pending = None;
                self.portfolio_return_pending = None;
                self.investment_review_pending = None;
                self.typed_decision_pending = None;
                self.execution_link_pending = None;
                self.sell_followup_pending = None;
                self.market_quote_pending = None;
                self.corporate_source_pending = None;
                self.meeting_pending = None;
                self.research_pending = None;
                self.valuation_pending = None;
                self.ai_pending = None;
                self.watch_pending = None;
                self.sync_pending = None;
                self.valuation_observation_pending = None;
        }
        let handled=crate::fund_session::settlement(self.finance.as_mut().ok_or("缺账本")?, &mut self.fund_order_pending, &mut self.fund_settlement_pending, &mut self.finance_result, operation, now)?;
        if let Some(mut response)=self.finance_result.take() { response.readonly=self.finance_workspace.is_some(); response.location=self.finance_location(); self.finance_result=Some(response); }
        Ok(handled)
    }
    fn invalidate_settlement_context(&mut self, operation: &crate::ledger::Request) {
        use crate::ledger::Request as F;
        let read = crate::fund_session::preserves_settlement(operation);
        if !read && !matches!(operation, F::FundSettlementFinish { .. } | F::DividendReceiptFinish { .. } | F::CorporateApplicationFinish { .. }) {
            self.fund_settlement_pending = None;
        }
        if !read && !matches!(operation, F::SummaryScopeFinish { .. }) {
            self.fund_scope_pending = None;
        }
        if !read && !matches!(operation, F::PortfolioReturnFinish { .. }) {
            self.portfolio_return_pending = None;
        }
        if !read && !matches!(operation, F::InvestmentReviewFinish { .. }) {
            self.investment_review_pending = None;
        }
        if !read && !matches!(operation, F::TypedDecisionFinish { .. }) {
            self.typed_decision_pending = None;
        }
        if !read && !matches!(operation, F::MeetingFinish { .. }) {
            self.meeting_pending = None;
        }
        if !read && !matches!(operation, F::SellFollowupFinish { .. }) {
            self.sell_followup_pending = None;
        }
        if !read && !matches!(operation, F::MarketQuoteFinish { .. }) {
            self.market_quote_pending = None;
        }
        if !read && !matches!(operation, F::CorporateSourceFinish { .. }) {
            self.corporate_source_pending = None;
        }
        if !read && !matches!(operation, F::ExecutionLinkFinish { .. }) {
            self.execution_link_pending = None;
        }
        if !read && !matches!(operation, F::FundExecutionLinkFinish { .. }) {
            self.fund_execution_link_pending = None;
        }
        if matches!(
            operation,
            F::CorporateSourcePrepare { .. }
                | F::MarketQuotePrepare { .. }
                | F::FundSettlementPrepare { .. }
                | F::FundSettlementArchive { .. }
                | F::SummaryScopePrepare { .. }
                | F::PortfolioReturnPrepare { .. }
                | F::InvestmentReviewPrepare { .. }
                | F::TypedDecisionPrepare { .. }
                | F::ExecutionLinkPrepare { .. }
                | F::FundExecutionLinkPrepare { .. }
                | F::SellPlanPrepare { .. }
                | F::SellPlanRevisionPrepare { .. }
                | F::SellPlanCancelPrepare { .. }
                | F::SellReportPrepare { .. }
                | F::MeetingPlanPrepare { .. }
                | F::MeetingPlanRevisionPrepare { .. }
                | F::MeetingPlanCancelPrepare { .. }
                | F::MeetingArchivePrepare { .. }
        ) {
            self.recovery_pending = None;
            self.market_review_pending = None;
            self.fund_pending = None;
            self.fund_order_pending = None;
            self.research_pending = None;
            self.valuation_pending = None;
            self.valuation_observation_pending = None;
            self.ai_pending = None;
            self.watch_pending = None;
            self.sync_pending = None;
            if let Some(finance) = self.finance.as_mut() {
                finance.discard_review_previews();
            }
            if let Some(control) = self.active_control.as_mut() {
                control.invalidate();
            }
        }
    }
    fn act_offline(&mut self, key: String) -> Result<(), String> {
        self.message.clear();
        self.finance_result = None;
        self.lock();
        if self.offline_denied(&key)? {
            return Err("DEVICE_REVOKED".into());
        }
        let grant = self.cache.offline(&key)?;
        self.workspace = Some(PrivateWorkspace::open(
            &self.root,
            self.keys.clone(),
            grant,
        )?);
        self.key = Some(key);
        self.access_id = nanfeng_storage::credentials::KeyId::generate()
            .map_err(|_| "无法创建进入标识")?
            .to_string();
        self.mode = "offline".into();
        self.message = "离线使用：尚未检查远端撤销；本地解锁不代表在线认证。".into();
        Ok(())
    }
    fn act_login(
        &mut self,
        identifier: String,
        password: String,
        device_label: String,
    ) -> Result<(), String> {
        self.message.clear();
        self.finance_result = None;
        if let Some(old) = self.key.clone() {
            self.disable(&old, "switched_out")?;
        }
        self.lock();
        let password = Zeroizing::new(password);
        let mut response = post(
            "/login",
            json!({"identifier":identifier,"password":password.as_str(),"device_label":device_label}),
            None,
        )?;
        let token = Zeroizing::new(
            response
                .as_object_mut()
                .and_then(|value| value.remove("token"))
                .and_then(|value| value.as_str().map(str::to_owned))
                .ok_or("AUTH_PROTOCOL")?,
        );
        let expected: Profile = serde_json::from_value(response).map_err(|_| "AUTH_PROTOCOL")?;
        let (profile, session) = verify(&expected, &token)?;
        let grant = self.cache.save_verified(&profile, &token, &session)?;
        self.workspace = Some(PrivateWorkspace::open(
            &self.root,
            self.keys.clone(),
            grant,
        )?);
        self.denied.remove(&profile.key());
        let denial = self.denial_path(&profile.key())?;
        if denial.try_exists().map_err(|_| "无法核对本机授权")? {
            std::fs::remove_file(denial).map_err(|_| "无法完成本机重新授权")?;
        }
        self.key = Some(profile.key());
        self.access_id = nanfeng_storage::credentials::KeyId::generate()
            .map_err(|_| "无法创建进入标识")?
            .to_string();
        self.mode = "online".into();
        self.message = "身份服务已验证密码与会话，已打开该用户独立加密库。".into();
        Ok(())
    }
    fn act_logout(&mut self) -> Result<(), String> {
        self.message.clear();
        self.finance_result = None;
        let key = self.key.clone().ok_or("NOT_SIGNED_IN")?;
        self.lock();
        self.denied.insert(key.clone());
        let credential = self.cache.credential(&key)?;
        self.disable(&key, "signed_out")?;
        self.message = if post("/logout", json!({}), Some(&credential.token)).is_ok() {
            "已注销，本地身份不可再离线进入；数据保留。"
        } else {
            "本机已注销并清除会话；服务未确认退出。下次登录后请核对设备列表。"
        }
        .into();
        Ok(())
    }
    fn act_save_preferences(
        &mut self,
        key: String,
        expected_revision: u64,
        feature_review: std::collections::BTreeMap<
            String,
            nanfeng_storage::workspace_preferences::FeatureReviewChoice,
        >,
        hide_financial_data: bool,
        report_currency: Option<String>,
        ai_execution_enabled: bool,
    ) -> Result<(), String> {
        self.message.clear();
        self.finance_result = None;
        self.authorize_private_workspace(&key)?;
        self.workspace
            .as_mut()
            .ok_or("NOT_SIGNED_IN")?
            .save_preferences(expected_revision, &feature_review, hide_financial_data, report_currency.as_deref(), ai_execution_enabled)?;
        if !ai_execution_enabled { self.ai_pending = None; }
        self.message = "工作区设置已保存到当前身份的加密资料库；未改变金融记录。".into();
        Ok(())
    }
    fn act_save_sample(&mut self, key: String, value: String) -> Result<(), String> {
        self.message.clear();
        self.finance_result = None;
        self.authorize_private_workspace(&key)?;
        self.workspace
            .as_mut()
            .ok_or("NOT_SIGNED_IN")?
            .save_sample(&value)?;
        self.message = "隔离样本已保存到当前用户加密库。".into();
        Ok(())
    }
    fn act(&mut self, request: Request) -> Result<(), String> {
        let request = match request {
            Request::GoogleLogin => return Err("GOOGLE_ANDROID_ONLY".into()),
            Request::Offline { key } => return self.act_offline(key),
            Request::Login {
                identifier,
                password,
                device_label,
            } => return self.act_login(identifier, password, device_label),
            Request::Logout => return self.act_logout(),
            Request::SavePreferences { key, expected_revision, feature_review, hide_financial_data, report_currency, ai_execution_enabled } => {
                return self.act_save_preferences(key, expected_revision, feature_review, hide_financial_data, report_currency, ai_execution_enabled);
            }
            Request::ConfigurationBackup{key,access_id,operation}=>{
                self.configuration_result=None;self.finance_result=None;
                if self.key.as_deref()!=Some(&key)||self.access_id.is_empty()||self.access_id!=access_id{return Err("IDENTITY_MISMATCH".into())}
                self.authorize_private_workspace(&key)?;
                if matches!(operation.as_ref(),crate::configuration_backup::Request::ApplyConfirm{..}){
                    if self.ai_send_pending.is_some(){return Err("CONFIGURATION_AI_RESULT_UNKNOWN".into())}
                    self.watch_scheduler.notifications.stop()?;
                    self.watch_scheduler=Default::default();self.ai_pending=None;self.research_pending=None;self.recovery_pending=None;
                }
                self.configuration_result=Some(self.configuration.action(self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?,&self.root,self.keys.clone(),*operation)?);
                self.message="配置包与恢复状态已返回；请核对材料及当前状态。".into();return Ok(())
            }
            Request::PrivateTaskDraftRefs{key,access_id}=>{
                self.private_task_draft_refs_result=None;
                if self.key.as_deref()!=Some(&key)||self.access_id.is_empty()||self.access_id!=access_id{return Err("IDENTITY_MISMATCH".into())}
                self.authorize_private_workspace(&key)?;
                if self.finance_workspace.is_some(){return Err("PRIVATE_DRAFT_READONLY_WORKSPACE".into())}
                let profile=self.workspace.as_ref().ok_or("NOT_SIGNED_IN")?.profile();
                self.private_task_draft_refs_result=Some(nanfeng_storage::private_task_drafts::TaskDrafts::open(&self.root,self.keys.clone(),profile)?.draft_refs()?);
                self.message="当前身份未提交研究索引已读取；没有执行保存或AI调用。".into();return Ok(())
            }
            Request::PrivateTaskDraft{key,access_id,operation}=>{
                self.private_task_draft_result=None;
                self.private_economic_pending_result=None;self.private_valuation_draft_result=None;self.private_question_draft_result=None;
                if self.key.as_deref()!=Some(&key)||self.access_id.is_empty()||self.access_id!=access_id{return Err("IDENTITY_MISMATCH".into())}
                self.authorize_private_workspace(&key)?;
                if self.finance_workspace.is_some(){return Err("PRIVATE_DRAFT_READONLY_WORKSPACE".into())}
                let profile=self.workspace.as_ref().ok_or("NOT_SIGNED_IN")?.profile();
                let mut drafts=nanfeng_storage::private_task_drafts::TaskDrafts::open(&self.root,self.keys.clone(),profile)?;
                if matches!(&*operation,nanfeng_storage::private_task_drafts::Request::ReadQuestion{..}|nanfeng_storage::private_task_drafts::Request::SaveQuestion{..}){self.private_question_draft_result=Some(drafts.request_question(*operation)?)}else if matches!(&*operation,nanfeng_storage::private_task_drafts::Request::ReadValuation{..}|nanfeng_storage::private_task_drafts::Request::SaveValuation{..}){self.private_valuation_draft_result=Some(drafts.request_valuation(*operation)?)}else if matches!(&*operation,nanfeng_storage::private_task_drafts::Request::ReadEconomicPending|nanfeng_storage::private_task_drafts::Request::SaveEconomicPending{..}){self.private_economic_pending_result=Some(drafts.request_economic(*operation)?)}else{self.private_task_draft_result=Some(drafts.request(*operation)?)}
                self.message="本机加密编辑检查点已核对；未执行研究保存或AI调用。".into();return Ok(())
            }
            Request::SaveSample { key, value } => return self.act_save_sample(key, value),
            Request::Check => {
                self.message.clear();
                self.finance_result = None;
                self.check()?;
                self.message = "在线会话与设备仍有效。".into();
                return Ok(());
            }
            other => other,
        };
        let is_valuation = matches!(
            &request,
            Request::Finance { operation, .. }
                if matches!(
                    operation.as_ref(),
                    crate::ledger::Request::ValuationCandidate { .. }
                        | crate::ledger::Request::ValuationPrepare { .. }
                        | crate::ledger::Request::ValuationFinish { .. }
                        | crate::ledger::Request::ValuationView { .. }
                        | crate::ledger::Request::ValuationPortfolioSource { .. }
                        | crate::ledger::Request::ValuationConcentrationInventory { .. }
                        | crate::ledger::Request::ValuationObservationPrepare { .. }
                        | crate::ledger::Request::ValuationObservationFromSummaryPrepare { .. }
                        | crate::ledger::Request::ValuationObservationFromSummaryConcentrationPrepare { .. }
                        | crate::ledger::Request::ValuationObservationFinish { .. }
                        | crate::ledger::Request::SellPlanPrepare { .. }
                        | crate::ledger::Request::SellPlanRevisionPrepare { .. }
                        | crate::ledger::Request::SellPlanCancelPrepare { .. }
                        | crate::ledger::Request::SellReportPrepare { .. }
                        | crate::ledger::Request::SellFollowupFinish { .. }
                        | crate::ledger::Request::SellPriceObserve { .. }
                        | crate::ledger::Request::SellFollowupView
                        | crate::ledger::Request::TypedDecisionPrepare { .. }
                        | crate::ledger::Request::TypedDecisionFinish { .. }
                        | crate::ledger::Request::ExecutionLinkPrepare { .. }
                        | crate::ledger::Request::ExecutionLinkFinish { .. }
                        | crate::ledger::Request::FundExecutionLinkPrepare { .. }
                        | crate::ledger::Request::FundExecutionLinkFinish { .. }
                        | crate::ledger::Request::TypedDecisionView
                        | crate::ledger::Request::TypedDecisionListings { .. }
                        | crate::ledger::Request::ExecutionLinkChoices { .. }
                        | crate::ledger::Request::FundExecutionLinkChoices { .. }
                        | crate::ledger::Request::FundExecutionLinkView
                        | crate::ledger::Request::SyncView
                        | crate::ledger::Request::SyncPrepare { .. }
                        | crate::ledger::Request::SyncConfirm { .. }
                        | crate::ledger::Request::WatchView
                | crate::ledger::Request::WatchlistView
                        | crate::ledger::Request::WatchlistSet { .. }
                        | crate::ledger::Request::WatchPrepare { .. }
                        | crate::ledger::Request::WatchConfirm { .. }
                        | crate::ledger::Request::WatchScheduler { .. }
                        | crate::ledger::Request::WatchSchedulerState
                        | crate::ledger::Request::WatchSchedulerStopAll
                        | crate::ledger::Request::WatchNotificationControl { .. }
                        | crate::ledger::Request::AiView
                        | crate::ledger::Request::AiPrepare { .. }
                        | crate::ledger::Request::AiConfirm { .. }
                        | crate::ledger::Request::AiSendPrepare { .. }
                        | crate::ledger::Request::AiSendConfirm { .. }
                        | crate::ledger::Request::AiSendCancel { .. }
                        | crate::ledger::Request::FundOverlapView
                        | crate::ledger::Request::FundOverlapValue { .. }
                        | crate::ledger::Request::FundOverlapFactPrepare { .. }
                        | crate::ledger::Request::FundOverlapReportPrepare { .. }
                        | crate::ledger::Request::FundOverlapFinish { .. }
                        | crate::ledger::Request::SecurityRevisionPrepare { .. }
                        | crate::ledger::Request::FoundationRecover { .. }
                        | crate::ledger::Request::SecurityHistory { .. }
                        | crate::ledger::Request::FxArchiveHistory { .. }
                        | crate::ledger::Request::SecurityRevisionFinish { .. }
                        | crate::ledger::Request::TradeCashRead { .. }
                        | crate::ledger::Request::TradeCashPairPreview { .. }
                        | crate::ledger::Request::TradeCashFxPairPreview { .. }
                        | crate::ledger::Request::TradeCashRevokePreview { .. }
                        | crate::ledger::Request::TradeCashConfirm { .. }
                        | crate::ledger::Request::TradeCashCancel { .. }
                        | crate::ledger::Request::Open { .. }
                        | crate::ledger::Request::ResearchView { .. }
                        | crate::ledger::Request::ResearchCompare { .. }
                        | crate::ledger::Request::ResearchSave { .. }
                        | crate::ledger::Request::ResearchImageOcr { .. }
                        | crate::ledger::Request::FundAccountImageOcr { .. }
                        | crate::ledger::Request::FundAccountPdfScan { .. }
                        | crate::ledger::Request::FundAccountImageRead { .. }
                        | crate::ledger::Request::FundAccountImageChoose { .. }
                        | crate::ledger::Request::FundAccountPdfChoose { .. }
                        | crate::ledger::Request::ResearchPdfScan { .. }
                        | crate::ledger::Request::ResearchImageRead { .. }
                        | crate::ledger::Request::ResearchImageChoose { .. }
                        | crate::ledger::Request::ResearchPdfChoose { .. }
                        | crate::ledger::Request::ResearchDecision { .. }
                        | crate::ledger::Request::ResearchPrepare { .. }
                        | crate::ledger::Request::ResearchFinish { .. }
                        | crate::ledger::Request::CorporateSourceRead { .. }
                        | crate::ledger::Request::CorporateSourceView { .. }
                        | crate::ledger::Request::CorporateSourcePrepare { .. }
                        | crate::ledger::Request::CorporateSourceFinish { .. }
                        | crate::ledger::Request::MarketQuoteInputs { .. }
                        | crate::ledger::Request::MarketQuoteRead { .. }
                        | crate::ledger::Request::MarketQuotePrepare { .. }
                        | crate::ledger::Request::MarketQuoteFinish { .. }
                        | crate::ledger::Request::MarketReviewPrepare { .. }
                        | crate::ledger::Request::MarketReviewConfirm { .. }
                        | crate::ledger::Request::MarketReviewCancel
                        | crate::ledger::Request::MeetingView { .. }
                        | crate::ledger::Request::MeetingPlanPrepare { .. }
                        | crate::ledger::Request::MeetingPlanRevisionPrepare { .. }
                        | crate::ledger::Request::MeetingPlanCancelPrepare { .. }
                        | crate::ledger::Request::MeetingArchivePrepare { .. }
                        | crate::ledger::Request::MeetingFinish { .. }
                        | crate::ledger::Request::RecoveryPrepare { .. }
                        | crate::ledger::Request::RecoveryConfirm { .. }
                        | crate::ledger::Request::RecoveryCancel
                        | crate::ledger::Request::RecoveryList
                        | crate::ledger::Request::RecoveryOpen { .. }
                        | crate::ledger::Request::PortfolioReturnSources { .. }
                        | crate::ledger::Request::PortfolioReturnPrepare { .. }
                        | crate::ledger::Request::PortfolioReturnFinish { .. }
                        | crate::ledger::Request::PortfolioReturnHistory
                        | crate::ledger::Request::PortfolioReturnHistoryPage { .. }
                        | crate::ledger::Request::PortfolioReturnById { .. }
                        | crate::ledger::Request::PortfolioReturnContribution { .. }
                        | crate::ledger::Request::PortfolioReturnTransferFeeTaxCost { .. }
                        | crate::ledger::Request::FileArchive { .. }
                        | crate::ledger::Request::FileArchiveActivity { .. }
                        | crate::ledger::Request::DefineSecurity { .. }
                        | crate::ledger::Request::HoldingArchiveFromFile { .. }
                        | crate::ledger::Request::ActivityCashMapping { .. }
                        | crate::ledger::Request::HoldingArchive { .. }
                        | crate::ledger::Request::HoldingCompare { .. }
                        | crate::ledger::Request::HoldingSources { .. }
                        | crate::ledger::Request::HoldingSource { .. }
                        | crate::ledger::Request::HoldingReports
                        | crate::ledger::Request::HoldingReportsPage { .. }
                        | crate::ledger::Request::ArchiveTradeTablePreview { .. }
                        | crate::ledger::Request::ArchiveMappingTemplates
                        | crate::ledger::Request::ArchiveMappingTemplateSave { .. }
                        | crate::ledger::Request::ArchiveTradeTableReceipt { .. }
                        | crate::ledger::Request::ArchiveTradeTableConfirm { .. }
                        | crate::ledger::Request::FileSource { .. }
                        | crate::ledger::Request::FileReceipt { .. }
                        | crate::ledger::Request::ActivityCashImportPreview { .. }
                        | crate::ledger::Request::ActivityCashImportConfirm { .. }
                        | crate::ledger::Request::ActivityCashImportReceipt { .. }
                        | crate::ledger::Request::ActivityCashImportCancel { .. }
                        | crate::ledger::Request::TermDepositRead { .. }
                        | crate::ledger::Request::TermDepositOpen { .. }
                        | crate::ledger::Request::TermDepositSettle { .. }
                        | crate::ledger::Request::TermDepositImportedSettlementCorrectionPreview { .. }
                        | crate::ledger::Request::TermDepositImportedSettlementCorrectionConfirm { .. }
                        | crate::ledger::Request::TermDepositImportedSettlementCorrectionCancel { .. }
                        | crate::ledger::Request::FilePrepare { .. }
                        | crate::ledger::Request::FileConfirm { .. }
                        | crate::ledger::Request::FileCancel { .. }
                        | crate::ledger::Request::FundSettlementView
                        | crate::ledger::Request::FundSettlementArchive { .. }
                        | crate::ledger::Request::FundSettlementPrepare { .. }
                        | crate::ledger::Request::FundSettlementFinish { .. }
                        | crate::ledger::Request::FxFile { .. }
                        | crate::ledger::Request::MarketFile { .. }
                        | crate::ledger::Request::Terminal { .. }
                        | crate::ledger::Request::Backup
                        | crate::ledger::Request::RevealRecovery { .. }
                        | crate::ledger::Request::SwitchStatus
                        | crate::ledger::Request::SwitchPreview { .. }
                        | crate::ledger::Request::SwitchConfirm { .. }
                        | crate::ledger::Request::SwitchCancel
                        | crate::ledger::Request::FundCancel
                        | crate::ledger::Request::FundView
                        | crate::ledger::Request::FundHistoryPage { .. }
                        | crate::ledger::Request::FundFileById { .. }
                        | crate::ledger::Request::FundFileMatch { .. }
                        | crate::ledger::Request::FundOriginal { .. }
                        | crate::ledger::Request::FundOriginals { .. }
                        | crate::ledger::Request::FundOriginalCandidate { .. }
                        | crate::ledger::Request::FundOriginalScope { .. }
                        | crate::ledger::Request::FundAccountOriginalScope { .. }
                        | crate::ledger::Request::FundAccountCashPrepare { .. }
                        | crate::ledger::Request::FundAccountCashConfirm { .. }
                        | crate::ledger::Request::FundAccountCashPage { .. }
                        | crate::ledger::Request::FundAccountCashById { .. }
                        | crate::ledger::Request::FundPendingSourcePrepare { .. }
                        | crate::ledger::Request::FundDistributionPrepare { .. }
                        | crate::ledger::Request::FundDistributionConfirm { .. }
                        | crate::ledger::Request::FundDistributionHistory
                        | crate::ledger::Request::FundPendingSourceConfirm { .. }
                        | crate::ledger::Request::FundPendingSourcePage { .. }
                        | crate::ledger::Request::FundPendingSourceById { .. }
                        | crate::ledger::Request::FundPendingSourceProfiles { .. }
                        | crate::ledger::Request::FundPendingSourceOriginal { .. }
                        | crate::ledger::Request::FundPendingRedemptionSourcePrepare { .. }
                        | crate::ledger::Request::FundPendingRedemptionSourceConfirm { .. }
                        | crate::ledger::Request::FundPendingRedemptionSourcePage { .. }
                        | crate::ledger::Request::FundPendingRedemptionSourceById { .. }
                        | crate::ledger::Request::FundPendingRedemptionSourceOriginal { .. }
                        | crate::ledger::Request::FundPendingRedemptionSourceProfiles { .. }
                        | crate::ledger::Request::FundSettlementSourcePrepare { .. }
                        | crate::ledger::Request::FundSettlementSourceConfirm { .. }
                        | crate::ledger::Request::FundSettlementSourcePage { .. }
                        | crate::ledger::Request::FundSettlementSourceById { .. }
                        | crate::ledger::Request::FundSettlementSourceOriginal { .. }
                        | crate::ledger::Request::FundSettlementSourceProfiles { .. }
                        | crate::ledger::Request::FundPendingAdjudicationPrepare { .. }
                        | crate::ledger::Request::FundPendingAdjudicationConfirm { .. }
                        | crate::ledger::Request::FundPendingAdjudicationPage { .. }
                        | crate::ledger::Request::FundPendingAdjudicationById { .. }
                        | crate::ledger::Request::FundAccountOriginalArchive { .. }
                        | crate::ledger::Request::FundOriginalArchive { .. }
                        | crate::ledger::Request::FundAccountConfigure { .. }
                        | crate::ledger::Request::FundConfigure { .. }
                        | crate::ledger::Request::FundArchive { .. }
                        | crate::ledger::Request::FundPrepare { .. }
                        | crate::ledger::Request::FundConfirm { .. }
                        | crate::ledger::Request::SummaryScopeView
                        | crate::ledger::Request::SummaryScopePrepare { .. }
                        | crate::ledger::Request::SummaryScopeFinish { .. }
                        | crate::ledger::Request::SummaryRead { .. }
                        | crate::ledger::Request::FundProfitOrderSources { .. }
                        | crate::ledger::Request::SummaryHistory
                        | crate::ledger::Request::FxArchiveReceipt { .. }
                        | crate::ledger::Request::SummaryFreeze { .. }
                        | crate::ledger::Request::Accounts
                        | crate::ledger::Request::DatabaseHealth
                        | crate::ledger::Request::Read { .. }
                        | crate::ledger::Request::Receipt
                        | crate::ledger::Request::Preview { .. }
                        | crate::ledger::Request::Confirm { .. }
                        | crate::ledger::Request::InvestmentReviewView
                        | crate::ledger::Request::ReviewAlertView
                        | crate::ledger::Request::ReviewAlertHandle { .. }
                        | crate::ledger::Request::InvestmentReviewPrepare { .. }
                        | crate::ledger::Request::InvestmentReviewFinish { .. }
                        | crate::ledger::Request::FundOrdersView
                        | crate::ledger::Request::FundOrderPrepare { .. }
                        | crate::ledger::Request::FundTerminationPrepare { .. }
                        | crate::ledger::Request::FundConfirmationPrepare { .. }
                        | crate::ledger::Request::FundOrderFinish { .. }
                        | crate::ledger::Request::FundTerminationArchive { .. }
                        | crate::ledger::Request::FundConfirmationArchive { .. }
                )
        );
        if is_valuation || matches!(&request,Request::Finance{operation,..} if matches!(operation.as_ref(),crate::ledger::Request::DividendReceiptView{..}|crate::ledger::Request::DividendReceiptPrepare{..}|crate::ledger::Request::DividendReceiptFinish{..}|crate::ledger::Request::DividendReceiptRead{..}|crate::ledger::Request::CorporateApplicationPrepare{..}|crate::ledger::Request::CorporateApplicationFinish{..}|crate::ledger::Request::CorporateApplicationRead{..}|crate::ledger::Request::CorporateApplicationInspect{..}|crate::ledger::Request::CorporateSuccessorPrepare{..}|crate::ledger::Request::CorporateSuccessorFinish{..}|crate::ledger::Request::CorporateSuccessorRead{..})) {
            let Request::Finance {
                key,
                access_id,
                operation,
            } = request
            else {
                unreachable!("valuation dispatch was checked against a finance request")
            };
            self.message.clear();
            self.finance_result = None;
            return self.act_narrow_finance(key, access_id, *operation);
        }
        self.act_general(request)
    }
    // Evidence-rich valuation, sell follow-up, and typed-decision flows use dedicated
    // handlers. Keep their public identity routes out of the all-workflow dispatcher
    // so Windows native tests and production calls do not reserve stack for unrelated
    // recovery/fund branches.
    fn act_narrow_finance(
        &mut self,
        key: String,
        access_id: String,
        operation: crate::ledger::Request,
    ) -> Result<(), String> {
        if self.key.as_deref() != Some(&key)
            || self.access_id.is_empty()
            || self.access_id != access_id
        {
            return Err("IDENTITY_MISMATCH".into());
        }
        if self.mode == "online" {
            self.check()?;
        }
        if !["online", "offline"].contains(&self.mode.as_str()) {
            return Err("NOT_SIGNED_IN".into());
        }
        if self.offline_denied(&key)? {
            return Err("DEVICE_REVOKED".into());
        }
        let grant = self.cache.offline(&key)?;
        let now: i64 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "系统时间无效")?
            .as_millis()
            .try_into()
            .map_err(|_| "系统时间超限")?;
        // Foreground quote observations must not invalidate an open confirmation
        // or implicitly open the vault. They use the same checked identity grant.
        if matches!(&operation,
            crate::ledger::Request::BrokerHoldingCloseSources
            | crate::ledger::Request::BrokerHoldingDayRecord { .. }
        ) {
            if self.finance_workspace.is_some() {
                return Err("恢复审阅工作区为只读".into());
            }
            if self.workspace.as_mut().ok_or("私人工作区未打开")?.read_preferences()?.hide_financial_data {
                return Err("财务内容已隐藏".into());
            }
            let location = self.finance_location();
            let ledger = self.finance.as_mut().ok_or("请先解锁资产")?;
            let mut response = crate::ledger::execute_context(
                ledger, operation, now, Some(&self.finance_root), None,
            )?;
            response.location = location;
            self.finance_result = Some(Box::new(response));
            return Ok(());
        }
        self.invalidate_settlement_context(&operation);
        if self.active_control.is_none() {
            self.active_control = Some(nanfeng_storage::active_finance::ActiveControl::open(
                &self.finance_root,
                self.keys.clone(),
                &grant,
            )?);
        }
        if !matches!(
            &operation,
            crate::ledger::Request::SwitchPreview { .. }
                | crate::ledger::Request::SwitchConfirm { .. }
                | crate::ledger::Request::SwitchStatus
        ) {
            self.active_control.as_mut().unwrap().invalidate();
        }
        if matches!(
            &operation,
            crate::ledger::Request::SwitchStatus
                | crate::ledger::Request::SwitchPreview { .. }
                | crate::ledger::Request::SwitchConfirm { .. }
                | crate::ledger::Request::SwitchCancel
        ) {
            return self.handle_switch_operation(&operation, &grant, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::RecoveryPrepare { .. }
                | crate::ledger::Request::RecoveryConfirm { .. }
                | crate::ledger::Request::RecoveryCancel
                | crate::ledger::Request::RecoveryList
                | crate::ledger::Request::RecoveryOpen { .. }
        ) {
            return self.handle_recovery_operation(&operation, &grant, &key, now);
        }
        let readonly_read = matches!(
            &operation,
            crate::ledger::Request::ValuationView { .. }
                | crate::ledger::Request::DatabaseHealth
                | crate::ledger::Request::ValuationPortfolioSource { .. }
                | crate::ledger::Request::ValuationConcentrationInventory { .. }
                | crate::ledger::Request::SellPriceObserve { .. }
                | crate::ledger::Request::SellFollowupView
                | crate::ledger::Request::TypedDecisionView
                | crate::ledger::Request::TypedDecisionListings { .. }
                | crate::ledger::Request::ExecutionLinkChoices { .. }
                | crate::ledger::Request::FundExecutionLinkChoices { .. }
                | crate::ledger::Request::FundExecutionLinkView
                | crate::ledger::Request::LiabilityRead { .. }
                | crate::ledger::Request::LiabilityCashRead { .. }
                | crate::ledger::Request::TradeCashRead { .. }
                | crate::ledger::Request::FundOverlapView
                | crate::ledger::Request::FundOverlapValue { .. }
                | crate::ledger::Request::ResearchView { .. }
                | crate::ledger::Request::ResearchCompare { .. }
                | crate::ledger::Request::CorporateSourceRead { .. }
                | crate::ledger::Request::CorporateSourceView { .. }
                | crate::ledger::Request::DividendReceiptView { .. }
                | crate::ledger::Request::DividendReceiptRead { .. }
                | crate::ledger::Request::CorporateApplicationRead { .. }|crate::ledger::Request::CorporateApplicationInspect{..}|crate::ledger::Request::CorporateSuccessorRead{..}
                | crate::ledger::Request::MarketQuoteInputs { .. }
                | crate::ledger::Request::MarketQuoteRead { .. }
                | crate::ledger::Request::MeetingView { .. }
                | crate::ledger::Request::PortfolioReturnSources { .. }
                | crate::ledger::Request::PortfolioReturnHistory
                | crate::ledger::Request::PortfolioReturnHistoryPage { .. }
                | crate::ledger::Request::PortfolioReturnById { .. }
                | crate::ledger::Request::PortfolioReturnContribution { .. }
                | crate::ledger::Request::FundSettlementView
                | crate::ledger::Request::Terminal { .. }
                | crate::ledger::Request::SyncView
                | crate::ledger::Request::WatchView
                | crate::ledger::Request::WatchlistView
                | crate::ledger::Request::AiView
                | crate::ledger::Request::Open { .. }
                | crate::ledger::Request::FundView
                | crate::ledger::Request::FundHistoryPage { .. }
                | crate::ledger::Request::FundFileById { .. }
                | crate::ledger::Request::FundFileMatch { .. }
                | crate::ledger::Request::FundOriginal { .. }
                | crate::ledger::Request::FundOriginals { .. }
                | crate::ledger::Request::FundOriginalCandidate { .. }
                | crate::ledger::Request::FundOriginalScope { .. }
                | crate::ledger::Request::FundAccountOriginalScope { .. }
                | crate::ledger::Request::FundAccountCashPage { .. }
                | crate::ledger::Request::FundAccountCashById { .. }
                | crate::ledger::Request::FundPendingSourcePage { .. }
                | crate::ledger::Request::FundDistributionHistory
                | crate::ledger::Request::FundPendingSourceById { .. }
                | crate::ledger::Request::FundPendingSourceProfiles { .. }
                | crate::ledger::Request::FundPendingSourceOriginal { .. }
                | crate::ledger::Request::FundPendingRedemptionSourcePage { .. }
                | crate::ledger::Request::FundPendingRedemptionSourceById { .. }
                | crate::ledger::Request::FundPendingRedemptionSourceOriginal { .. }
                | crate::ledger::Request::FundPendingRedemptionSourceProfiles { .. }
                | crate::ledger::Request::FundSettlementSourcePage { .. }
                | crate::ledger::Request::FundSettlementSourceById { .. }
                | crate::ledger::Request::FundSettlementSourceOriginal { .. }
                | crate::ledger::Request::FundSettlementSourceProfiles { .. }
                | crate::ledger::Request::FundPendingAdjudicationPage { .. }
                | crate::ledger::Request::FundPendingAdjudicationById { .. }
                | crate::ledger::Request::SummaryScopeView
                | crate::ledger::Request::SummaryRead { .. }
                        | crate::ledger::Request::FundProfitOrderSources { .. }
                | crate::ledger::Request::SummaryHistory
                | crate::ledger::Request::FxArchiveReceipt { .. }
                | crate::ledger::Request::SecurityHistory { .. }
                | crate::ledger::Request::FxArchiveHistory { .. }
                | crate::ledger::Request::WatchSchedulerState
                | crate::ledger::Request::WatchSchedulerStopAll
                | crate::ledger::Request::Accounts
                | crate::ledger::Request::Read { .. }
                | crate::ledger::Request::Receipt
                | crate::ledger::Request::TermDepositRead { .. }
                | crate::ledger::Request::FileSource { .. }
                | crate::ledger::Request::FileReceipt { .. }
                | crate::ledger::Request::ActivityCashImportReceipt { .. }
                | crate::ledger::Request::ActivityCashMapping { .. }
                | crate::ledger::Request::InvestmentReviewView
                | crate::ledger::Request::HoldingSources { .. }
                | crate::ledger::Request::HoldingSource { .. }
                | crate::ledger::Request::HoldingReports
                | crate::ledger::Request::HoldingReportsPage { .. }
                | crate::ledger::Request::ReviewAlertView
                | crate::ledger::Request::FundOrdersView
        );
        if self.finance_workspace.is_some() && !readonly_read {
            return Err("恢复审阅工作区为只读，请返回当前账本后新增事实".into());
        }
        if matches!(&operation, crate::ledger::Request::DatabaseHealth) {
            // Checking health must never implicitly create/reopen a locked vault.
            let ledger = self.finance.as_mut().ok_or("资料库尚未打开，请先打开当前身份的已有资料库")?;
            let mut response = crate::ledger::Response::default();
            response.database_health = Some(ledger.database_health(now));
            response.readonly = self.finance_workspace.is_some();
            response.unlocked = true;
            self.finance_result = Some(Box::new(response));
            return Ok(());
        }
        if self.finance.is_none() {
            let create = matches!(&operation, crate::ledger::Request::Open { create: true });
            self.finance = Some(Box::new(self.open_main_finance(&grant, create)?));
        }
        if matches!(&operation, crate::ledger::Request::Open { .. }) {
            let mut response = self.current_finance_response(now)?;
            // This branch is behind the existing owner/grant gate. Read only the
            // last successful encrypted display; no network or archive scan.
            if self.finance_workspace.is_none() {
                response.broker_display_bootstrap = self.finance.as_mut().and_then(|ledger|ledger.broker_month_display_bootstrap().ok().flatten());
                if let Some(bootstrap)=&response.broker_display_bootstrap {response.ibkr_screenshot=self.finance.as_mut().and_then(|ledger|ledger.ibkr_screenshot_read(&bootstrap.raw.account).ok().flatten());}
                    response.fund_display_bootstrap=self.finance.as_mut().and_then(|ledger|ledger.fund_display_bootstrap().ok());
                response.broker_asset_snapshot=self.finance.as_mut().and_then(|ledger|ledger.broker_asset_snapshot_read().ok().flatten());
            }
            self.finance_result = Some(Box::new(response));
            return Ok(());
        }
        if let crate::ledger::Request::RevealRecovery { backup_id } = &operation {
            // Keep the authenticated in-memory material read out of the large
            // all-workflow dispatcher; the same identity/readonly gates apply.
            let code = self.finance.as_mut().ok_or("NOT_SIGNED_IN")?.reveal_recovery(backup_id)?;
            let mut response = self.current_finance_response(now)?;
            response.recovery_code = Some(code);
            self.finance_result = Some(Box::new(response));
            return Ok(());
        }
        if matches!(&operation,crate::ledger::Request::ArchiveTradeTablePreview{..}|crate::ledger::Request::ArchiveMappingTemplates|crate::ledger::Request::ArchiveMappingTemplateSave{..}|crate::ledger::Request::ArchiveTradeTableReceipt{..}|crate::ledger::Request::ArchiveTradeTableConfirm{..}) {
            let mut response=self.current_finance_response(now)?;
            crate::ledger::execute_archive_table(self.finance.as_mut().ok_or("缺账本")?,&operation,now,true,&mut response)?;
            self.finance_result=Some(Box::new(response));
            return Ok(());
        }
        if matches!(&operation,crate::ledger::Request::DividendReceiptView{..}|crate::ledger::Request::DividendReceiptPrepare{..}|crate::ledger::Request::DividendReceiptFinish{..}|crate::ledger::Request::DividendReceiptRead{..}|crate::ledger::Request::CorporateApplicationPrepare{..}|crate::ledger::Request::CorporateApplicationFinish{..}|crate::ledger::Request::CorporateApplicationRead{..}|crate::ledger::Request::CorporateApplicationInspect{..}|crate::ledger::Request::CorporateSuccessorPrepare{..}|crate::ledger::Request::CorporateSuccessorFinish{..}|crate::ledger::Request::CorporateSuccessorRead{..}) {
            let mut response=self.current_finance_response(now)?;
            crate::ledger::execute_dividend(self.finance.as_mut().ok_or("缺账本")?,&operation,now,&mut response)?;
            self.finance_result=Some(Box::new(response));
            return Ok(());
        }
        if let crate::ledger::Request::FoundationRecover { query } = &operation {
            // identity_action_inner holds IdentityState's Mutex through this whole operation.
            // If an old finish arrives after this read, its original token can no longer write.
            if let nanfeng_storage::foundation_recovery::Query::Quote { id } = query {
                if self.market_quote_pending.as_ref().is_some_and(|p| p.token == *id) {
                    self.market_quote_pending = None;
                }
            }
            let mut receipt = self.finance.as_mut().ok_or("缺账本")?
                .recover_foundation(query.clone())?;
            receipt.terminal = true;
            let mut response = self.current_finance_response(now)?;
            response.foundation_receipt = Some(receipt);
            self.finance_result = Some(Box::new(response));
            return Ok(());
        }
        match &operation {
            crate::ledger::Request::FxFile { command_id: Some(id), .. } => {
                if id.len()!=32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("FX命令标识无效".into());
                }
                if self.sealed_fx_commands.len()>=4096 && !self.sealed_fx_commands.contains(id) {
                    return Err("本次会话FX命令回执容量已满，请先核对原记录".into());
                }
                if !self.sealed_fx_commands.insert(id.clone()) {
                    return Err("原FX命令已执行或由恢复屏障失效；请核对回执后重新审阅".into());
                }
            }
            crate::ledger::Request::FxArchiveReceipt { command_id: Some(id), raw, reason, since_ms } => {
                if id.len()!=32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("FX恢复命令标识无效".into());
                }
                if self.sealed_fx_commands.len()>=4096 && !self.sealed_fx_commands.contains(id) {
                    return Err("本次会话FX命令回执容量已满，请先核对原记录".into());
                }
                // Same Mutex as FxFile; a late original request is rejected before writing.
                self.sealed_fx_commands.insert(id.clone());
                let mut receipt = self.finance.as_mut().ok_or("缺账本")?
                    .fx_archive_receipt(raw, reason.clone(), *since_ms, now)?;
                receipt.command_id=Some(id.clone());
                receipt.terminal=true;
                let mut response=self.current_finance_response(now)?;
                response.fx_archive_receipt=Some(receipt);
                self.finance_result=Some(Box::new(response));
                return Ok(());
            }
            _ => {}
        }
        if matches!(&operation, crate::ledger::Request::FundCancel) {
            self.fund_pending = None;
            self.fund_order_pending = None;
            self.fund_settlement_pending = None;
            self.fund_scope_pending = None;
            self.portfolio_return_pending = None;
            self.investment_review_pending = None;
            self.typed_decision_pending = None;
            self.execution_link_pending = None;
            self.fund_execution_link_pending = None;
            self.sell_followup_pending = None;
            self.market_quote_pending = None;
            self.corporate_source_pending = None;
            self.meeting_pending = None;
            self.research_pending = None;
            self.valuation_pending = None;
            self.ai_pending = None;
            self.watch_pending = None;
            self.sync_pending = None;
            self.valuation_observation_pending = None;
            self.finance.as_mut().unwrap().discard_review_previews();
            self.finance_result = Some(Box::new(self.current_finance_response(now)?));
            return Ok(());
        }
        if matches!(
            &operation,
            crate::ledger::Request::FundAccountConfigure { .. }
                | crate::ledger::Request::FundConfigure { .. }
                | crate::ledger::Request::FundArchive { .. }
        ) {
            self.fund_pending = None;
        }
        if self.handle_fund_file_operation(&operation, now)? {
            return Ok(());
        }
        if self.handle_fund_order_operation(&operation, now)? {
            return Ok(());
        }
        if matches!(
            &operation,
            crate::ledger::Request::FundSettlementPrepare { .. }
                | crate::ledger::Request::FundSettlementFinish { .. }
        ) {
            return self.handle_fund_settlement_operation(&operation, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::SummaryScopePrepare { .. }
                | crate::ledger::Request::SummaryScopeFinish { .. }
        ) {
            return self.handle_fund_scope_operation(&operation, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::PortfolioReturnPrepare { .. }
                | crate::ledger::Request::PortfolioReturnFinish { .. }
        ) {
            return self.handle_portfolio_return_operation(&operation, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::InvestmentReviewPrepare { .. }
                | crate::ledger::Request::InvestmentReviewFinish { .. }
        ) {
            return self.handle_investment_review_operation(&operation, now);
        }
        if self.handle_sync_operation(&operation, &grant, now)? {
            return Ok(());
        }
        if self.handle_watch_operation(&operation, now)? {
            return Ok(());
        }
        if self.handle_ai_operation(&operation, now)? {
            return Ok(());
        }
        if self.handle_research_operation(&operation, now)? {
            return Ok(());
        }
        if matches!(
            &operation,
            crate::ledger::Request::CorporateSourcePrepare { .. }
                | crate::ledger::Request::CorporateSourceFinish { .. }
        ) {
            return self.handle_corporate_source_operation(&operation, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::MarketQuotePrepare { .. }
                | crate::ledger::Request::MarketQuoteFinish { .. }
        ) {
            return self.handle_market_quote_operation(&operation, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::MarketReviewPrepare { .. }
                | crate::ledger::Request::MarketReviewConfirm { .. }
                | crate::ledger::Request::MarketReviewCancel
        ) {
            return self.handle_market_review_operation(&operation, &grant, now);
        }
        if matches!(
            &operation,
            crate::ledger::Request::MeetingPlanPrepare { .. }
                | crate::ledger::Request::MeetingPlanRevisionPrepare { .. }
                | crate::ledger::Request::MeetingPlanCancelPrepare { .. }
                | crate::ledger::Request::MeetingArchivePrepare { .. }
                | crate::ledger::Request::MeetingFinish { .. }
        ) {
            return self.handle_meeting_operation(&operation, now);
        }
        if self.handle_valuation_operation(&operation, now)? {
            return Ok(());
        }
        if matches!(
            operation,
            crate::ledger::Request::SellPlanPrepare { .. }
                | crate::ledger::Request::SellPlanRevisionPrepare { .. }
                | crate::ledger::Request::SellPlanCancelPrepare { .. }
                | crate::ledger::Request::SellReportPrepare { .. }
                | crate::ledger::Request::SellFollowupFinish { .. }
        ) {
            return self.handle_sell_followup_operation(&operation, now);
        }
        if matches!(
            operation,
            crate::ledger::Request::TypedDecisionPrepare { .. }
                | crate::ledger::Request::TypedDecisionFinish { .. }
                | crate::ledger::Request::ExecutionLinkPrepare { .. }
                | crate::ledger::Request::ExecutionLinkFinish { .. }
                | crate::ledger::Request::FundExecutionLinkPrepare { .. }
                | crate::ledger::Request::FundExecutionLinkFinish { .. }
        ) {
            return self.handle_typed_decision_operation(&operation, now);
        }
        let execution_now: i64 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "系统时间无效")?
            .as_millis()
            .try_into()
            .map_err(|_| "系统时间超限")?;
        let backup_root = self.finance_root.join("backups").join(&key);
        let mut response = crate::ledger::execute_context(
            self.finance.as_mut().ok_or("NOT_SIGNED_IN")?,
            operation,
            execution_now,
            Some(&backup_root),
            Some(self.keys.clone()),
        )?;
        response.readonly = self.finance_workspace.is_some();
        response.location = self.finance_location();
        self.finance_result = Some(Box::new(response));
        Ok(())
    }
    fn act_general(&mut self, request: Request) -> Result<(), String> {
        self.message.clear();
        self.finance_result = None;
        match request {
            Request::Finance {
                key,
                access_id,
                operation,
            } => {
                let operation = *operation;
                if self.key.as_deref() != Some(&key)
                    || self.access_id.is_empty()
                    || self.access_id != access_id
                {
                    return Err("IDENTITY_MISMATCH".into());
                }
                if self.mode == "online" {
                    self.check()?;
                }
                if !["online", "offline"].contains(&self.mode.as_str()) {
                    return Err("NOT_SIGNED_IN".into());
                }
                // Re-read the local grant even offline; no webview owner or path is accepted.
                if self.offline_denied(&key)? {
                    return Err("DEVICE_REVOKED".into());
                }
                let grant = self.cache.offline(&key)?;
                self.invalidate_settlement_context(&operation);
                let now: i64 = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|_| "系统时间无效")?
                    .as_millis()
                    .try_into()
                    .map_err(|_| "系统时间超限")?;
                // Keep restored vault paths below the Windows legacy path boundary.
                // The finance root is already bound to this authenticated identity, so
                // a short local workspace root does not weaken identity separation.
                let recovery_root = self.finance_root.join("r");
                let legacy_recovery_root = self.finance_root.join("recovered").join(&key);
                let recovery_workspaces =
                    || -> Result<Vec<nanfeng_storage::financial_recovery::Workspace>, String> {
                        let mut workspaces =
                            nanfeng_storage::financial_recovery::list(&recovery_root)?;
                        workspaces.extend(nanfeng_storage::financial_recovery::list(
                            &legacy_recovery_root,
                        )?);
                        workspaces.sort_by(|left, right| left.id.cmp(&right.id));
                        workspaces.dedup_by(|left, right| left.id == right.id);
                        Ok(workspaces)
                    };
                // The controller lease spans preview/publication; only financial connections close.
                if self.active_control.is_none() {
                    self.active_control =
                        Some(nanfeng_storage::active_finance::ActiveControl::open(
                            &self.finance_root,
                            self.keys.clone(),
                            &grant,
                        )?);
                }
                if !matches!(
                    &operation,
                    crate::ledger::Request::SwitchPreview { .. }
                        | crate::ledger::Request::SwitchConfirm { .. }
                        | crate::ledger::Request::SwitchStatus
                ) {
                    self.active_control.as_mut().unwrap().invalidate();
                }

                let operation = match operation {
                    crate::ledger::Request::SwitchStatus => {
                        let mut response = self.current_finance_response(now)?;
                        response.switch_status =
                            Some(self.active_control.as_mut().unwrap().status()?);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::SwitchPreview {
                        candidate,
                        rollback,
                        reason,
                    } => {
                        if candidate.is_some()
                            && (self.finance_workspace != candidate || self.finance.is_none())
                        {
                            return Err("请先打开并审阅该只读恢复工作区".into());
                        }
                        self.finance = None;
                        self.recovery_pending = None;
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self
                            .active_control
                            .as_mut()
                            .unwrap()
                            .preview(&grant, candidate, rollback, reason, now)?;
                        let mut response = self.current_finance_response(now)?;
                        response.switch_preview = Some(preview);
                        response.switch_status =
                            Some(self.active_control.as_mut().unwrap().status()?);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::SwitchConfirm { token } => {
                        self.finance = None;
                        self.recovery_pending = None;
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        self.finance_workspace = None;
                        self.active_control
                            .as_mut()
                            .unwrap()
                            .confirm(&grant, &token, now)?;
                        self.finance = Some(Box::new(self.open_main_finance(&grant, false)?));
                        let mut response = self.current_finance_response(now)?;
                        response.switch_status =
                            Some(self.active_control.as_mut().unwrap().status()?);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::SwitchCancel => {
                        self.active_control.as_mut().unwrap().invalidate();
                        let mut response = self.current_finance_response(now)?;
                        response.switch_status =
                            Some(self.active_control.as_mut().unwrap().status()?);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }

                    crate::ledger::Request::RecoveryPrepare { raw, recovery_code } => {
                        self.recovery_pending = None;
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let material = Zeroizing::new(recovery_code);
                        let (pending, preview) = nanfeng_storage::financial_recovery::prepare(
                            &recovery_root,
                            &grant,
                            &raw,
                            &material,
                            now,
                        )?;
                        self.recovery_pending = Some(pending);
                        let mut response = self.current_finance_response(now)?;
                        response.recovery_preview = Some(preview);
                        response.recovery_workspaces = recovery_workspaces()?;
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::RecoveryConfirm { token } => {
                        let pending = self
                            .recovery_pending
                            .take()
                            .ok_or("恢复预览已失效，请重新选择文件与恢复码")?;
                        let (mut ledger, workspace) =
                            pending.confirm(&token, &grant, self.keys.clone(), now)?;
                        let research = ledger.recovery_research_summary()?;
                        self.finance = Some(Box::new(ledger));
                        self.finance_workspace = Some(workspace.id);
                        let mut response = self.current_finance_response(now)?;
                        response.recovery_research = Some(research);
                        response.recovery_workspaces = recovery_workspaces()?;
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::RecoveryCancel => {
                        self.recovery_pending = None;
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        self.finance_result = Some(Box::new(self.current_finance_response(now)?));
                        return Ok(());
                    }
                    crate::ledger::Request::RecoveryList => {
                        let mut response = self.current_finance_response(now)?;
                        response.recovery_workspaces = recovery_workspaces()?;
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::RecoveryOpen { workspace } => {
                        self.recovery_pending = None;
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        if self.finance_workspace != workspace || self.finance.is_none() {
                            let opened = match workspace.as_ref() {
                                Some(id) => {
                                    let root = if recovery_root.join(id).is_dir() {
                                        &recovery_root
                                    } else {
                                        &legacy_recovery_root
                                    };
                                    nanfeng_storage::financial_recovery::open(
                                        root,
                                        id,
                                        &grant,
                                        self.keys.clone(),
                                        now,
                                    )?
                                }
                                None => self.open_main_finance(&grant, false)?,
                            };
                            self.finance = Some(Box::new(opened));
                            self.finance_workspace = workspace;
                        }
                        let mut response = self.current_finance_response(now)?;
                        if self.finance_workspace.is_some() {
                            response.recovery_research = Some(self.finance.as_mut().ok_or("恢复库未打开")?.recovery_research_summary()?);
                        }
                        response.recovery_workspaces = recovery_workspaces()?;
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    other => other,
                };
                if self.finance_workspace.is_some()
                    && !matches!(
                        &operation,
                        crate::ledger::Request::Open { .. }
                            | crate::ledger::Request::Close
                            | crate::ledger::Request::Accounts
                            | crate::ledger::Request::Read { .. }
                            | crate::ledger::Request::LiabilityRead { .. }
                            | crate::ledger::Request::LiabilityCashRead { .. }
                            | crate::ledger::Request::TradeCashRead { .. }
                            | crate::ledger::Request::Receipt
                            | crate::ledger::Request::FileReceipt { .. }
                            | crate::ledger::Request::CashReports
                            | crate::ledger::Request::FileSources { .. }
                            | crate::ledger::Request::HoldingSources { .. }
                            | crate::ledger::Request::HoldingSource { .. }
                            | crate::ledger::Request::HoldingReports
                            | crate::ledger::Request::HoldingReportsPage { .. }
                            | crate::ledger::Request::Terminal { .. }
                            | crate::ledger::Request::SummaryRead { .. }
                        | crate::ledger::Request::FundProfitOrderSources { .. }
                            | crate::ledger::Request::SummaryScopeView
                            | crate::ledger::Request::MeetingView { .. }
                            | crate::ledger::Request::MarketQuoteInputs { .. }
                            | crate::ledger::Request::MarketQuoteRead { .. }
                            | crate::ledger::Request::CorporateSourceRead { .. }
                            | crate::ledger::Request::CorporateSourceView { .. }
                            | crate::ledger::Request::DividendReceiptView { .. }
                            | crate::ledger::Request::DividendReceiptRead { .. }
                            | crate::ledger::Request::CorporateApplicationRead { .. }|crate::ledger::Request::CorporateApplicationInspect{..}|crate::ledger::Request::CorporateSuccessorRead{..}
                            | crate::ledger::Request::SellPriceObserve { .. }
                            | crate::ledger::Request::SellFollowupView
                            | crate::ledger::Request::TypedDecisionView
                            | crate::ledger::Request::TypedDecisionListings { .. }
                            | crate::ledger::Request::ExecutionLinkChoices { .. }
                            | crate::ledger::Request::InvestmentReviewView
                            | crate::ledger::Request::PortfolioReturnById { .. }
                            | crate::ledger::Request::PortfolioReturnContribution { .. }
                            | crate::ledger::Request::PortfolioReturnHistory
                            | crate::ledger::Request::PortfolioReturnHistoryPage { .. }
                            | crate::ledger::Request::PortfolioReturnSources { .. }
                            | crate::ledger::Request::SummaryHistory
                            | crate::ledger::Request::FxArchiveReceipt { .. }
                            | crate::ledger::Request::FundView
                            | crate::ledger::Request::FundHistoryPage { .. }
                            | crate::ledger::Request::FundFileById { .. }
                            | crate::ledger::Request::FundFileMatch { .. }
                            | crate::ledger::Request::TermDepositRead { .. }
                            | crate::ledger::Request::FundOverlapView
                            | crate::ledger::Request::FundSettlementView
                            | crate::ledger::Request::FundOrdersView
                            | crate::ledger::Request::ResearchView { .. }
                            | crate::ledger::Request::ResearchCompare { .. }
                            | crate::ledger::Request::ValuationView { .. }
                            | crate::ledger::Request::ValuationPortfolioSource { .. }
                            | crate::ledger::Request::ValuationConcentrationInventory { .. }
                            | crate::ledger::Request::SyncView
                            | crate::ledger::Request::WatchView
                | crate::ledger::Request::WatchlistView
                            | crate::ledger::Request::AiView
                    )
                {
                    return Err("恢复审阅工作区为只读，请返回当前账本后新增事实".into());
                }
                if matches!(operation, crate::ledger::Request::Close) {
                    self.finance = None;
                    self.recovery_pending = None;
                    self.market_review_pending = None;
                    self.fund_pending = None;
                    self.fund_order_pending = None;
                    self.fund_settlement_pending = None;
                    self.fund_scope_pending = None;
                    self.portfolio_return_pending = None;
                    self.investment_review_pending = None;
                    self.typed_decision_pending = None;
                    self.execution_link_pending = None;
                    self.sell_followup_pending = None;
                    self.market_quote_pending = None;
                    self.corporate_source_pending = None;
                    self.meeting_pending = None;
                    self.research_pending = None;
                    self.valuation_pending = None;
                    self.ai_pending = None;
                    self.watch_pending = None;
                    self.sync_pending = None;
                    self.valuation_observation_pending = None;
                    self.finance_workspace = None;
                    self.finance_result = Some(Box::new(crate::ledger::Response::default()));
                    return Ok(());
                }
                if self.finance.is_none() {
                    self.finance = Some(Box::new(self.open_main_finance(
                        &grant,
                        matches!(&operation, crate::ledger::Request::Open { create: true }),
                    )?));
                }
                if matches!(
                    operation,
                    crate::ledger::Request::MeetingPlanPrepare { .. }
                        | crate::ledger::Request::MeetingPlanRevisionPrepare { .. }
                        | crate::ledger::Request::MeetingPlanCancelPrepare { .. }
                        | crate::ledger::Request::MeetingArchivePrepare { .. }
                        | crate::ledger::Request::MeetingFinish { .. }
                ) {
                    return self.handle_meeting_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::CorporateSourcePrepare { .. }
                        | crate::ledger::Request::CorporateSourceFinish { .. }
                ) {
                    return self.handle_corporate_source_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::MarketQuotePrepare { .. }
                        | crate::ledger::Request::MarketQuoteFinish { .. }
                ) {
                    return self.handle_market_quote_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::SellPlanPrepare { .. }
                        | crate::ledger::Request::SellPlanRevisionPrepare { .. }
                        | crate::ledger::Request::SellPlanCancelPrepare { .. }
                        | crate::ledger::Request::SellReportPrepare { .. }
                        | crate::ledger::Request::SellFollowupFinish { .. }
                ) {
                    return self.handle_sell_followup_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::TypedDecisionPrepare { .. }
                        | crate::ledger::Request::TypedDecisionFinish { .. }
                        | crate::ledger::Request::ExecutionLinkPrepare { .. }
                        | crate::ledger::Request::ExecutionLinkFinish { .. }
                ) {
                    return self.handle_typed_decision_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::InvestmentReviewPrepare { .. }
                        | crate::ledger::Request::InvestmentReviewFinish { .. }
                ) {
                    return self.handle_investment_review_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::PortfolioReturnPrepare { .. }
                        | crate::ledger::Request::PortfolioReturnFinish { .. }
                ) {
                    return self.handle_portfolio_return_operation(&operation, now);
                }
                if matches!(
                    operation,
                    crate::ledger::Request::SummaryScopePrepare { .. }
                        | crate::ledger::Request::SummaryScopeFinish { .. }
                ) {
                    return self.handle_fund_scope_operation(&operation, now);
                }
                if self.handle_sync_operation(&operation, &grant, now)? {
                    return Ok(());
                }
                if self.handle_watch_operation(&operation, now)? {
                    return Ok(());
                }
                if self.handle_ai_operation(&operation, now)? {
                    return Ok(());
                }
                if self.handle_valuation_operation(&operation, now)? {
                    return Ok(());
                }
                match &operation {
                    crate::ledger::Request::ResearchPrepare {
                        candidate_id,
                        reason,
                    } => {
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self.finance.as_mut().unwrap().research_prepare(
                            candidate_id,
                            reason,
                            now,
                        )?;
                        self.research_pending = Some(preview.clone());
                        let mut response = self.current_finance_response(now)?;
                        response.research_preview = Some(Box::new(preview));
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::ResearchFinish {
                        token,
                        publish,
                        confirmed,
                    } => {
                        let preview = self.research_pending.take().ok_or("请重新预览人工发布")?;
                        if &preview.token != token {
                            return Err("研究预览标识不一致".into());
                        }
                        let publication = if *publish {
                            Some(
                                self.finance
                                    .as_mut()
                                    .unwrap()
                                    .research_publish(&preview, *confirmed, now)?,
                            )
                        } else {
                            None
                        };
                        let mut response = self.current_finance_response(now)?;
                        response.research_publication = publication.map(Box::new);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundSettlementPrepare { draft } => {
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self
                            .finance
                            .as_mut()
                            .unwrap()
                            .prepare_fund_settlement(draft.clone(), now)?;
                        self.fund_settlement_pending = Some(Box::new(preview.clone()));
                        let mut response = self.current_finance_response(now)?;
                        response.fund_settlement_preview = Some(Box::new(preview));
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundSettlementFinish {
                        token,
                        publish,
                        confirmed,
                    } => {
                        let preview = self
                            .fund_settlement_pending
                            .take()
                            .ok_or("请重新预览基金现金衔接")?;
                        if preview.id != *token || (*publish && !*confirmed) {
                            return Err("结算预览标识或复选确认无效".into());
                        }
                        self.finance
                            .as_mut()
                            .unwrap()
                            .finish_fund_settlement(&preview, *publish, now)?;
                        let mut response = self.current_finance_response(now)?;
                        response.fund_settlement_view =
                            Some(self.finance.as_mut().unwrap().fund_settlement_view()?);
                        response.snapshot = Some(
                            self.finance
                                .as_mut()
                                .unwrap()
                                .read(&preview.context.account, now)?,
                        );
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundTerminationPrepare { draft } => {
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self
                            .finance
                            .as_mut()
                            .unwrap()
                            .prepare_fund_termination(draft.clone(), now)?;
                        self.fund_order_pending = Some(preview.clone());
                        let mut response = self.current_finance_response(now)?;
                        response.fund_order_preview = Some(preview);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundOrderPrepare { draft } => {
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self
                            .finance
                            .as_mut()
                            .unwrap()
                            .prepare_fund_order(draft.clone(), now)?;
                        self.fund_order_pending = Some(preview.clone());
                        let mut response = self.current_finance_response(now)?;
                        response.fund_order_preview = Some(preview);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundConfirmationPrepare { file_id } => {
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self
                            .finance
                            .as_mut()
                            .unwrap()
                            .prepare_fund_confirmation(file_id, now)?;
                        self.fund_order_pending = Some(preview.clone());
                        let mut response = self.current_finance_response(now)?;
                        response.fund_order_preview = Some(preview);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundOrderFinish {
                        token,
                        publish,
                        confirmed,
                    } => {
                        let preview = self
                            .fund_order_pending
                            .take()
                            .ok_or("请重新预览本地候选或独立确认资料")?;
                        if preview.id() != token || (*publish && !*confirmed) {
                            return Err("基金预览标识或明确确认无效".into());
                        }
                        self.finance
                            .as_mut()
                            .unwrap()
                            .finish_fund_order_preview(&preview, *publish, now)?;
                        let mut response = self.current_finance_response(now)?;
                        response.fund_orders_view =
                            Some(self.finance.as_mut().unwrap().fund_order_view(now)?);
                        response.fund_view = Some(self.finance.as_mut().unwrap().fund_view()?);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundSettlementArchive { .. }
                    | crate::ledger::Request::FundTerminationArchive { .. }
                    | crate::ledger::Request::FundConfirmationArchive { .. } => {
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                    }
                    crate::ledger::Request::FundPrepare { file_id } => {
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let file = self.finance.as_mut().unwrap().fund_file_by_id(file_id)?
                            .item
                            .ok_or("基金文件不在当前身份审阅范围")?
                            .file;
                        if !file.issues.is_empty() {
                            return Err("基金文件解析失败，不能确认".into());
                        }
                        let preview = crate::ledger::FundPreview {
                            token: nanfeng_storage::credentials::KeyId::generate()
                                .map_err(|e| e.to_string())?
                                .to_string(),
                            file,
                        };
                        self.fund_pending = Some((preview.clone(), now));
                        let mut response = self.current_finance_response(now)?;
                        response.fund_preview = Some(preview);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundConfirm { token, confirmed } => {
                        let (preview, created) =
                            self.fund_pending.take().ok_or("请先重新预览基金原始资料")?;
                        if !confirmed
                            || preview.token != *token
                            || now < created
                            || now - created > 300000
                        {
                            return Err("基金确认预览无效或未明确确认".into());
                        }
                        let receipt = self.finance.as_mut().unwrap().confirm_fund(
                            &preview.file.id,
                            &preview.file.raw_sha256,
                            true,
                            now,
                        )?;
                        let mut response = self.current_finance_response(now)?;
                        response.fund_receipt = Some(receipt);
                        response.fund_view = Some(self.finance.as_mut().unwrap().fund_view()?);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::FundCancel => {
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        self.finance_result = Some(Box::new(self.current_finance_response(now)?));
                        return Ok(());
                    }
                    crate::ledger::Request::FundConfigure { .. }
                    | crate::ledger::Request::FundAccountConfigure { .. }
                    | crate::ledger::Request::FundArchive { .. } => {
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                    }
                    crate::ledger::Request::MarketReviewPrepare {
                        input_id,
                        raw_sha256,
                        choice,
                        reason,
                    } => {
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        let preview = self.finance.as_mut().unwrap().review_market_input(
                            input_id,
                            raw_sha256,
                            choice.clone(),
                            reason.clone(),
                            now,
                        )?;
                        self.market_review_pending = Some(preview.clone());
                        let mut response = self.current_finance_response(now)?;
                        response.market_review_preview = Some(preview);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::MarketReviewConfirm { token } => {
                        let decision = if let Some(mut preview) = self.market_review_pending.take()
                        {
                            if preview.decision.id != *token
                                || now < preview.decision.recorded_ms
                                || now - preview.decision.recorded_ms > 300000
                            {
                                return Err("审阅预览过期，请重新审阅".into());
                            }
                            preview.decision.recorded_ms = now;
                            self.finance
                                .as_mut()
                                .unwrap()
                                .confirm_market_review_granted(&preview.decision, &grant)?
                        } else {
                            self.finance.as_mut().unwrap().market_decision(token)?
                        };
                        let mut response = self.current_finance_response(now)?;
                        response.market_decision = Some(decision);
                        self.finance_result = Some(Box::new(response));
                        return Ok(());
                    }
                    crate::ledger::Request::MarketReviewCancel => {
                        self.market_review_pending = None;
                        self.fund_pending = None;
                        self.fund_order_pending = None;
                        self.fund_settlement_pending = None;
                        self.fund_scope_pending = None;
                        self.portfolio_return_pending = None;
                        self.investment_review_pending = None;
                        self.typed_decision_pending = None;
                        self.execution_link_pending = None;
                        self.sell_followup_pending = None;
                        self.market_quote_pending = None;
                        self.corporate_source_pending = None;
                        self.meeting_pending = None;
                        self.research_pending = None;
                        self.valuation_pending = None;
                        self.ai_pending = None;
                        self.watch_pending = None;
                        self.sync_pending = None;
                        self.valuation_observation_pending = None;
                        self.finance_result = Some(Box::new(self.current_finance_response(now)?));
                        return Ok(());
                    }
                    _ => {}
                }
                let operation = match operation {
                    crate::ledger::Request::Open { .. } => crate::ledger::Request::Accounts,
                    other => other,
                };
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|_| "系统时间无效")?
                    .as_millis()
                    .try_into()
                    .map_err(|_| "系统时间超限")?;
                let backup_root = self.finance_root.join("backups").join(&key);
                let mut response = crate::ledger::execute_context(
                    self.finance.as_mut().ok_or("NOT_SIGNED_IN")?,
                    operation,
                    now,
                    Some(&backup_root),
                    Some(self.keys.clone()),
                )?;
                response.readonly = self.finance_workspace.is_some();
                response.location = self.finance_location();
                self.finance_result = Some(Box::new(response));
            }
            Request::Boot => (),
            Request::GoogleLogin => return Err("GOOGLE_ANDROID_ONLY".into()),
            Request::BeginReset { email } => {
                post("/request-reset", json!({"email":email}), None)?;
                self.message =
                    "若身份存在，恢复材料已投递至本机受保护测试目录；没有发送真实邮件。".into();
            }
            Request::ResetPassword { token, password } => {
                let token = Zeroizing::new(token);
                let password = Zeroizing::new(password);
                post(
                    "/reset-password",
                    json!({"token":token.as_str(),"password":password.as_str()}),
                    None,
                )?;
                self.message =
                    "密码已重置，旧在线会话已撤销；本地资料库密钥不变，请重新登录。".into();
            }
            Request::Activate { invite, password } => {
                let invite = Zeroizing::new(invite);
                let password = Zeroizing::new(password);
                post(
                    "/activate",
                    json!({"invite":invite.as_str(),"password":password.as_str()}),
                    None,
                )?;
                self.message = "邀请已激活，请用邮箱或用户名登录。".into();
            }
            Request::Login {
                identifier,
                password,
                device_label,
            } => {
                if let Some(old) = self.key.clone() {
                    self.disable(&old, "switched_out")?;
                }
                self.lock();
                let password = Zeroizing::new(password);
                let mut response = post(
                    "/login",
                    json!({"identifier":identifier,"password":password.as_str(),"device_label":device_label}),
                    None,
                )?;
                let token = Zeroizing::new(
                    response
                        .as_object_mut()
                        .and_then(|v| v.remove("token"))
                        .and_then(|v| v.as_str().map(str::to_owned))
                        .ok_or("AUTH_PROTOCOL")?,
                );
                let expected: Profile =
                    serde_json::from_value(response).map_err(|_| "AUTH_PROTOCOL")?;
                let (p, s) = verify(&expected, &token)?;
                let grant = self.cache.save_verified(&p, &token, &s)?;
                self.workspace = Some(PrivateWorkspace::open(
                    &self.root,
                    self.keys.clone(),
                    grant,
                )?);
                self.denied.remove(&p.key());
                let denial = self.denial_path(&p.key())?;
                if denial.try_exists().map_err(|_| "无法核对本机授权")? {
                    std::fs::remove_file(denial).map_err(|_| "无法完成本机重新授权")?;
                }
                self.key = Some(p.key());
                self.access_id = nanfeng_storage::credentials::KeyId::generate()
                    .map_err(|_| "无法创建进入标识")?
                    .to_string();
                self.mode = "online".into();
                self.message = "身份服务已验证密码与会话，已打开该用户独立加密库。".into();
            }
            Request::Offline { key } => {
                self.lock();
                if self.offline_denied(&key)? {
                    return Err("DEVICE_REVOKED".into());
                }
                if self.offline_denied(&key)? {
                    return Err("DEVICE_REVOKED".into());
                }
                let grant = self.cache.offline(&key)?;
                self.workspace = Some(PrivateWorkspace::open(
                    &self.root,
                    self.keys.clone(),
                    grant,
                )?);
                self.key = Some(key);
                self.access_id = nanfeng_storage::credentials::KeyId::generate()
                    .map_err(|_| "无法创建进入标识")?
                    .to_string();
                self.mode = "offline".into();
                self.message = "离线使用：尚未检查远端撤销；本地解锁不代表在线认证。".into();
            }
            Request::Check => {
                self.check()?;
                self.message = "在线会话与设备仍有效。".into();
            }
            Request::Logout => {
                let key = self.key.clone().ok_or("NOT_SIGNED_IN")?;
                self.lock();
                self.denied.insert(key.clone());
                let c = self.cache.credential(&key)?;
                self.disable(&key, "signed_out")?;
                self.message = if post("/logout", json!({}), Some(&c.token)).is_ok() {
                    "已注销，本地身份不可再离线进入；数据保留。"
                } else {
                    "本机已注销并清除会话；服务未确认退出。下次登录后请核对设备列表。"
                }
                .into();
            }
            Request::Devices => {
                self.check()?;
                let c = self
                    .cache
                    .credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?;
                self.devices = post("/devices", json!({}), Some(&c.token))?
                    .get("devices")
                    .and_then(Value::as_array)
                    .cloned()
                    .ok_or("AUTH_PROTOCOL")?;
            }
            Request::Revoke { device_id } => {
                self.check()?;
                let key = self.key.clone().ok_or("NOT_SIGNED_IN")?;
                let current = self
                    .workspace
                    .as_ref()
                    .is_some_and(|w| w.profile().device_id == device_id);
                if current {
                    self.lock();
                    self.denied.insert(key.clone());
                }
                let c = self.cache.credential(&key)?;
                if current {
                    self.disable(&key, "revoked")?;
                }
                post("/revoke", json!({"device_id":device_id}), Some(&c.token))?;
                self.devices.clear();
                self.message = "设备已撤销。尚未联网的其他设备将在重新校验时获知。".into();
            }
            Request::SaveSample { .. } | Request::SavePreferences { .. } | Request::ConfigurationBackup{..} | Request::PrivateTaskDraft{..} | Request::PrivateTaskDraftRefs{..} => {
                unreachable!("handled before general request dispatch")
            }
        }
        Ok(())
    }
}
#[tauri::command]
pub async fn identity_provider_key_save(state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    provider:String,secret:String) -> Result<nanfeng_core::ai_workflow::ProviderCredentialRef,String> {
    let secret=Zeroizing::new(secret);
    let state=state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || std::thread::scope(|scope| {
        std::thread::Builder::new().name("identity-provider-key".into()).stack_size(8*1024*1024)
            .spawn_scoped(scope,move || ai_send::save_key(&state.0,key,access_id,provider,secret,|r,s| {
                nanfeng_storage::provider_credentials::WindowsProviderKeyStore::new()?.create(r,s)
            })).map_err(|_|"无法创建凭据工作线程".to_owned())?
            .join().map_err(|_|"凭据工作线程中断；请重新核对配置".to_owned())?
    })).await.map_err(|_|"凭据任务中断；请重新核对配置".to_owned())?
}
#[path="identity_broker_credentials.rs"]
mod broker_credentials;
#[tauri::command]
pub async fn identity_broker_credentials(state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    command:nanfeng_storage::broker_secret_bindings::Command)->Result<nanfeng_storage::broker_secret_bindings::Status,String>{
    let state=state.inner().clone();
    tauri::async_runtime::spawn_blocking(move||std::thread::scope(|scope|{
        std::thread::Builder::new().name("identity-broker-credentials".into()).stack_size(8*1024*1024).spawn_scoped(scope,move||{
            let backend=nanfeng_storage::broker_credentials::WindowsBrokerBackend::new().map_err(|e|e.to_string())?;
            broker_credentials::action(&state.0,key,access_id,command,&backend)
        }).map_err(|_|"BROKER_WORKER_UNAVAILABLE".to_owned())?.join().map_err(|_|"BROKER_RESULT_UNKNOWN".to_owned())?
    })).await.map_err(|_|"BROKER_RESULT_UNKNOWN".to_owned())?
}
#[tauri::command]
pub fn identity_ai_route(mode:nanfeng_core::ai_routing::Mode,risks:Vec<nanfeng_core::ai_routing::Risk>,
    include_preparation:bool) -> Result<Vec<nanfeng_core::ai_routing::Stage>,String> {
    let mut stages=nanfeng_core::ai_routing::route(mode,&risks).map_err(|_|"AI模式与风险不匹配")?;
    if include_preparation {stages.insert(0,nanfeng_core::ai_routing::preparation_stage());}
    Ok(stages)
}
#[tauri::command]
pub async fn identity_ai_service_settings(state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    save:Option<nanfeng_storage::ai_service_settings::Settings>) -> Result<nanfeng_storage::ai_service_settings::Settings,String> {
    let state=state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || std::thread::scope(|scope| {
        std::thread::Builder::new().name("identity-ai-settings".into()).stack_size(8*1024*1024)
            .spawn_scoped(scope,move || ai_send::service_settings(&state.0,key,access_id,save,
                &nanfeng_storage::provider_credentials::WindowsProviderKeyStore::new()?))
            .map_err(|_|"无法创建服务设置工作线程".to_owned())?
            .join().map_err(|_|"服务设置工作线程中断".to_owned())?
    })).await.map_err(|_|"服务设置任务中断".to_owned())?
}
#[tauri::command]
pub async fn identity_provider_key_reveal(
    state:tauri::State<'_,IdentityState>,key:String,access_id:String,revision:u64,
    reference:nanfeng_core::ai_workflow::ProviderCredentialRef,
)->Result<Zeroizing<String>,String>{
    let state=state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || std::thread::scope(|scope| {
        std::thread::Builder::new().name("identity-ai-key-reveal".into()).stack_size(8*1024*1024)
            .spawn_scoped(scope,move || ai_send::reveal_key(&state.0,key,access_id,revision,&reference,
                &nanfeng_storage::provider_credentials::WindowsProviderKeyStore::new()?))
            .map_err(|_|"AI_CREDENTIAL_UNAVAILABLE".to_owned())?
            .join().map_err(|_|"AI_CREDENTIAL_UNAVAILABLE".to_owned())?
    })).await.map_err(|_|"AI_CREDENTIAL_UNAVAILABLE".to_owned())?
}
#[tauri::command]
pub async fn identity_ai_connection_test(state:tauri::State<'_,IdentityState>,key:String,access_id:String,
    test:Option<ai_connection::TestRequest>)->Result<Vec<ai_connection::View>,String> {
    ai_connection::command(state.inner().clone(),key,access_id,test).await
}
#[tauri::command]
pub async fn identity_action(
    app: tauri::AppHandle,
    state: tauri::State<'_, IdentityState>,
    request: Request,
) -> Result<IdentityActionResponse, String> {
    use crate::local_diagnostics::Event;
    let event = match &request {
        Request::Boot => Event::Boot,
        Request::BeginReset { .. } | Request::ResetPassword { .. } | Request::Activate { .. }
            | Request::GoogleLogin | Request::Login { .. } | Request::Offline { .. } => Event::Authentication,
        Request::Check => Event::SessionCheck,
        Request::Logout => Event::Logout,
        Request::Devices | Request::Revoke { .. } => Event::Devices,
        Request::SavePreferences { .. } | Request::ConfigurationBackup{..} => Event::Preferences,
        Request::PrivateTaskDraft{..} | Request::PrivateTaskDraftRefs{..} => Event::PrivateSample,
        Request::SaveSample { .. } => Event::PrivateSample,
        Request::Finance { .. } => Event::Finance,
    };
    let result = async {
    let request = match request {
        Request::Finance {key,access_id,operation} if matches!(operation.as_ref(),crate::ledger::Request::ResearchPdfScan{..}) => {
            use tauri::Manager;
            let crate::ledger::Request::ResearchPdfScan {scope,document,language,processing,automatic,crop_pages,preview,rectification_pages}=*operation else {unreachable!()};
            let resources=app.path().resource_dir().map_err(|_|"扫描资源不可用".to_string())?;
            let candidate_id=research_image::scan_command(state.inner().clone(),resources,key.clone(),access_id.clone(),scope.clone().into(),document,language,processing,automatic,crop_pages,preview,rectification_pages).await?;
            Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::ResearchImageRead {scope,candidate_id})}
        },
        Request::Finance {key,access_id,operation} if matches!(operation.as_ref(),crate::ledger::Request::ResearchImageOcr{..}) => {
            let crate::ledger::Request::ResearchImageOcr {scope,document,language,processing,automatic,crop_bounds,rectification}=*operation else {unreachable!()};
            let candidate_id=research_image::command(state.inner().clone(),key.clone(),access_id.clone(),scope.clone().into(),document,language,processing,automatic,crop_bounds,rectification).await?;
            Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::ResearchImageRead {scope,candidate_id})}
        },
        Request::Finance {key,access_id,operation} if matches!(operation.as_ref(),crate::ledger::Request::FundAccountPdfScan{..}) => {
            use tauri::Manager;
            let crate::ledger::Request::FundAccountPdfScan {scope,document,language,processing,automatic,crop_pages,preview,rectification_pages}=*operation else {unreachable!()};
            let resources=app.path().resource_dir().map_err(|_|"扫描资源不可用".to_string())?;
            let candidate_id=research_image::scan_command(state.inner().clone(),resources,key.clone(),access_id.clone(),scope.clone().into(),document,language,processing,automatic,crop_pages,preview,rectification_pages).await?;
            Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::FundAccountImageRead {scope,candidate_id})}
        },
        Request::Finance {key,access_id,operation} if matches!(operation.as_ref(),crate::ledger::Request::FundAccountImageOcr{..}) => {
            let crate::ledger::Request::FundAccountImageOcr {scope,document,language,processing,automatic,crop_bounds,rectification}=*operation else {unreachable!()};
            let candidate_id=research_image::command(state.inner().clone(),key.clone(),access_id.clone(),scope.clone().into(),document,language,processing,automatic,crop_bounds,rectification).await?;
            Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::FundAccountImageRead {scope,candidate_id})}
        },
        Request::Finance {key,access_id,operation} if matches!(operation.as_ref(), crate::ledger::Request::AiSendConfirm{..}) => {
            let crate::ledger::Request::AiSendConfirm {token,confirmed} = *operation else {unreachable!()};
            ai_send::send(state.inner().clone(),key.clone(),access_id.clone(),token,confirmed).await?;
            Request::Finance {key,access_id,operation:Box::new(crate::ledger::Request::AiView)}
        },
        other=>other,
    };
    identity_action_inner(app, state, request).await
    }.await;
    #[cfg(feature = "foundation-probe")]
    let failed = result.as_ref().map(|r| r.get("error").is_some_and(|e| !e.is_null())).unwrap_or(true);
    #[cfg(not(feature = "foundation-probe"))]
    let failed = result.as_ref().map(|r| r.error.is_some()).unwrap_or(true);
    crate::local_diagnostics::record(event,
        if failed { crate::local_diagnostics::Outcome::Failed } else { crate::local_diagnostics::Outcome::Completed });
    result
}
async fn identity_action_inner(
    app: tauri::AppHandle,
    state: tauri::State<'_, IdentityState>,
    request: Request,
) -> Result<IdentityActionResponse, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .name("identity-action".into())
                .stack_size(8 * 1024 * 1024)
                .spawn_scoped(scope, move || {
                    let mut guard = state.0.lock().map_err(|_| "身份服务需要重启")?;
                    if guard.is_none() {
                        let default_base = app
                            .path()
                            .app_local_data_dir()
                            .map_err(|_| "无法定位本地目录")?
                            .join("identity-client-v1");
                        let base = crate::identity_workspace_root::resolve_identity_client_base(
                            default_base,
                            crate::identity_workspace_root::configured_probe_root(),
                        )?;
                        std::fs::create_dir_all(&base).map_err(|_| "无法创建工程隔离目录")?;
                        let root = base.join("private");
                        let finance_root = base
                            .parent()
                            .ok_or("无法定位财务目录")?
                            .join("identity-finance-v1");
                        std::fs::create_dir_all(&finance_root).map_err(|_| "无法创建财务工作区")?;
                        std::fs::create_dir_all(&root).map_err(|_| "无法创建身份工作区")?;
                        let keys = Arc::new(WindowsKeyStore::new().map_err(|e| e.to_string())?);
                        *guard = Some(Runtime {
                            cache: IdentityCache::open(&base.join("sessions"), keys.clone())?,
                            workspace: None,
                            key: None,
                            mode: "locked".into(),
                            root,
                            keys,
                            devices: vec![],
                            message: String::new(),
                            access_id: String::new(),
                            finance_root,
                            finance: None,
                            finance_result: None,
                            configuration:Default::default(),configuration_result:None,private_task_draft_result:None,private_task_draft_refs_result:None,private_economic_pending_result:None,private_valuation_draft_result:None,private_question_draft_result:None,
                            recovery_pending: None,
                            market_review_pending: None,
                            fund_pending: None,
                            fund_order_pending: None,
                            fund_settlement_pending: None,
                            fund_scope_pending: None,
                            portfolio_return_pending: None,
                            investment_review_pending: None,
                            typed_decision_pending: None,
                            execution_link_pending: None,
                            fund_execution_link_pending: None,
                            market_quote_pending: None,
                            sealed_fx_commands: Default::default(),
                            corporate_source_pending: None,
                            sell_followup_pending: None,
                            meeting_pending: None,
                            research_pending: None,
                            research_image_pending: None,
                            research_image_job: None,
                            valuation_pending: None,
                valuation_cancelled: None,
                            sync_pending: None,
                            watch_pending: None,
                            watch_scheduler: Default::default(),
                            ai_pending: None,
                            ai_send_pending: None,
                            ai_connection_pending: None,
                            valuation_observation_pending: None,
                            finance_workspace: None,
                            active_control: None,
                            denied: Default::default(),
                            #[cfg(test)]
                            fault: None,
                        });
                    }
                    let runtime = guard.as_mut().ok_or("身份服务不可用")?;
                    #[cfg(feature = "foundation-probe")]
                    let privacy_receipt_fault = {
                        static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        if matches!(&request, Request::SavePreferences { .. })
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_PRIVACY_RECEIPT_FAULT").as_deref() == Ok("1")
                        {
                            match CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                                0 => Some("same_revision"),
                                1 => Some("wrong_state"),
                                _ => None,
                            }
                        } else { None }
                    };
                    #[cfg(feature = "foundation-probe")]
                    let drop_archive_receipt = matches!(&request, Request::Finance { operation, .. } if matches!(operation.as_ref(), crate::ledger::Request::MeetingFinish { publish: true, .. }))
                        && crate::identity_workspace_root::configured_probe_root().is_some()
                        && std::env::var("NANFENG_NATIVE_DROP_MEETING_ARCHIVE_RECEIPT").as_deref() == Ok("1");
                    #[cfg(feature = "foundation-probe")]
                    let drop_meeting_alert_receipt = matches!(&request, Request::Finance { operation, .. }
                        if matches!(operation.as_ref(), crate::ledger::Request::MeetingAlertHandle { .. }))
                        && crate::identity_workspace_root::configured_probe_root().is_some()
                        && std::env::var("NANFENG_NATIVE_G17_MEETING_ALERT_RECEIPT_FAULT").as_deref() == Ok("1");
                    #[cfg(feature = "foundation-probe")]
                    let wrong_market_tool_receipt = {
                        static SAVES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        matches!(&request, Request::Finance { operation, .. }
                            if matches!(operation.as_ref(), crate::ledger::Request::MarketToolSave { .. }))
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_FAULT").as_deref() == Ok("1")
                            && SAVES.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
                    };
                    #[cfg(feature = "foundation-probe")]
                    let omit_file_receipt_field = matches!(&request, Request::Finance { operation, .. }
                        if matches!(operation.as_ref(), crate::ledger::Request::FileReceipt { .. }))
                        && std::env::var("NANFENG_NATIVE_G15_FILE_RECEIPT_FAULT").as_deref() == Ok("1");
                    #[cfg(feature = "foundation-probe")]
                    let wrong_confirm_receipt = {
                        static CONFIRMS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        matches!(&request, Request::Finance { operation, .. } if matches!(operation.as_ref(), crate::ledger::Request::Confirm { .. }))
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_G08_CONFIRM_RECEIPT_FAULT").as_deref() == Ok("1")
                            && CONFIRMS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1
                    };
                    #[cfg(feature = "foundation-probe")]
                    let wrong_read_snapshot = {
                        static READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        matches!(&request, Request::Finance { operation, .. } if matches!(operation.as_ref(), crate::ledger::Request::Read { .. }))
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_G08_READ_SNAPSHOT_FAULT").as_deref() == Ok("1")
                            && READS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
                    };
                    #[cfg(feature = "foundation-probe")]
                    let wrong_preview_account = {
                        static PREVIEWS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        matches!(&request, Request::Finance { operation, .. } if matches!(operation.as_ref(), crate::ledger::Request::Preview { .. }))
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_G08_PREVIEW_ACCOUNT_FAULT").as_deref() == Ok("1")
                            && PREVIEWS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1
                    };
                    #[cfg(feature = "foundation-probe")]
                    let wrong_preview_content = {
                        static PREVIEWS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        matches!(&request, Request::Finance { operation, .. } if matches!(operation.as_ref(), crate::ledger::Request::Preview { .. }))
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_G08_PREVIEW_CONTENT_FAULT").as_deref() == Ok("1")
                            && PREVIEWS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1
                    };
                    #[cfg(feature = "foundation-probe")]
                    let wrong_preview_trade_mapping = {
                        static TRADES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                        matches!(&request, Request::Finance { operation, .. }
                            if matches!(operation.as_ref(), crate::ledger::Request::Preview {
                                input: nanfeng_storage::ledger_workflow::Input::Trade { .. }, ..
                            }))
                            && crate::identity_workspace_root::configured_probe_root().is_some()
                            && std::env::var("NANFENG_NATIVE_G08_PREVIEW_TRADE_MAPPING_FAULT").as_deref() == Ok("1")
                            && TRADES.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
                    };
                    #[cfg(feature = "foundation-probe")]
                    let error = if privacy_receipt_fault.is_some() {
                        runtime.message.clear();
                        runtime.finance_result = None;
                        None
                    } else { runtime.act(request).err() };
                    #[cfg(not(feature = "foundation-probe"))]
                    let error = runtime.act(request).err();
                    #[cfg(feature = "foundation-probe")]
                    let omit_file_receipt_field = omit_file_receipt_field
                        && error.is_none()
                        && runtime.finance_result.as_ref().and_then(|result| result.file_receipt.as_ref()).is_some()
                        && crate::identity_workspace_root::configured_probe_root()
                            .map(PathBuf::from)
                            .filter(|root| root.is_absolute())
                            .is_some_and(|root| std::fs::remove_file(root.join("g15-file-receipt-fault.once")).is_ok());
                    #[cfg(feature = "foundation-probe")]
                    if wrong_market_tool_receipt && error.is_none() {
                        if let Some(note) = runtime.finance_result.as_mut()
                            .and_then(|result| result.market_tool_notes.as_mut())
                            .and_then(|notes| notes.iter_mut().find(|note| note.tool_id == "multi-asset")) {
                            note.status = nanfeng_storage::market_tools::ToolStatus::Unknown;
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if wrong_confirm_receipt && error.is_none() {
                        if let Some(receipt) = runtime.finance_result.as_mut().and_then(|result| result.receipt.as_mut()) {
                            receipt.token = "synthetic-unrelated-confirmation-token".into();
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if wrong_read_snapshot && error.is_none() {
                        if let Some(snapshot) = runtime.finance_result.as_mut().and_then(|result| result.snapshot.as_mut()) {
                            snapshot.account.id = "synthetic-unrelated-account".into();
                            snapshot.account.label = "Synthetic unrelated account".into();
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if wrong_preview_account && error.is_none() {
                        if let Some(preview) = runtime.finance_result.as_mut().and_then(|result| result.preview.as_mut()) {
                            preview.result.account.id = "synthetic-unrelated-account".into();
                            preview.result.account.label = "Synthetic unrelated account".into();
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if wrong_preview_content && error.is_none() {
                        if let Some(preview) = runtime.finance_result.as_mut().and_then(|result| result.preview.as_mut()) {
                            if let nanfeng_storage::ledger_workflow::Input::Cash { amount, evidence, .. } = &mut preview.input {
                                *amount = "900".parse().expect("synthetic decimal");
                                *evidence = "Synthetic unrelated cash source".into();
                            }
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if wrong_preview_trade_mapping && error.is_none() {
                        if let Some(preview) = runtime.finance_result.as_mut().and_then(|result| result.preview.as_mut()) {
                            let other = preview.result.trades.iter()
                                .find(|trade| trade.id == preview.token)
                                .and_then(|trade| preview.result.securities.iter().find(|security|
                                    security.listing != trade.listing && security.currency == trade.currency));
                            if let Some(other) = other {
                                if let Some(trade) = preview.result.trades.iter_mut().find(|trade| trade.id == preview.token) {
                                    trade.listing = other.listing.clone();
                                    trade.instrument = other.instrument.clone();
                                    trade.catalog = other.catalog.clone();
                                }
                            }
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if drop_meeting_alert_receipt && error.is_none() {
                        static DROPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                        if !DROPPED.swap(true, std::sync::atomic::Ordering::SeqCst) {
                            return Err("synthetic meeting alert handling receipt lost after commit".into());
                        }
                    }
                    #[cfg(feature = "foundation-probe")]
                    if drop_archive_receipt && error.is_none()
                        && matches!(runtime.finance_result.as_ref().and_then(|response| response.meeting_saved.as_deref()), Some(nanfeng_storage::research::meeting_calendar::Fact::Archive(_)))
                    {
                        static DROPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                        if !DROPPED.swap(true, std::sync::atomic::Ordering::SeqCst) {
                            return Err("synthetic meeting archive receipt lost after commit".into());
                        }
                    }
                    // Any failed online check locks financial state, including unknown/protocol failures.
                    if error.is_some() && !["online", "offline"].contains(&runtime.mode.as_str()) {
                        let mode = runtime.mode.clone();
                        runtime.lock();
                        runtime.mode = mode;
                    }
                    let profile = runtime.workspace.as_ref().map(|w| w.profile().clone());
                    let sample = runtime
                        .workspace
                        .as_mut()
                        .map(PrivateWorkspace::read_sample)
                        .transpose()?;
                    let mut preferences = runtime.workspace.as_mut()
                        .map(PrivateWorkspace::read_preferences).transpose()?;
                    #[cfg(feature = "foundation-probe")]
                    if let (Some(fault), Some(saved)) = (privacy_receipt_fault, preferences.as_mut()) {
                        if fault == "same_revision" { saved.hide_financial_data = true; }
                        else { saved.revision += 1; saved.hide_financial_data = false; }
                    }
                    let response = Response {
                        google_account: false,
                        google_avatar: None,
                        mode: runtime.mode.clone(),
                        profile,
                        profiles: runtime
                            .cache
                            .profiles()?
                            .into_iter()
                            .map(|mut p| {
                                if runtime.offline_denied(&p.key).unwrap_or(true) {
                                    p.offline_allowed = false;
                                }
                                p
                            })
                            .collect(),
                        sample,
                        preferences,
                        devices: runtime.devices.clone(),
                        message: runtime.message.clone(),
                        error,
                        access_id: runtime.access_id.clone(),
                        finance: runtime.finance_result.take(),
                        configuration:runtime.configuration_result.take(),
                        private_task_draft:runtime.private_task_draft_result.take(),
                        private_economic_pending:runtime.private_economic_pending_result.take(),
                        private_valuation_draft:runtime.private_valuation_draft_result.take(),private_question_draft:runtime.private_question_draft_result.take(),
                        private_task_draft_refs:runtime.private_task_draft_refs_result.take(),
                    };
                    #[cfg(feature = "foundation-probe")]
                    {
                        let mut value = serde_json::to_value(response).map_err(|_| "身份回包编码失败")?;
                        if omit_file_receipt_field {
                            if let Some(finance) = value.get_mut("finance").and_then(Value::as_object_mut) {
                                finance.remove("file_receipt");
                            }
                        }
                        Ok(value)
                    }
                    #[cfg(not(feature = "foundation-probe"))]
                    Ok(response)
                })
                .map_err(|_| "无法创建身份请求工作线程")?
                .join()
                .map_err(|_| "身份请求工作线程异常结束")?
        })
    })
    .await
    .map_err(|_| "身份任务中断，请重启核对会话")?
}

#[cfg(test)]
mod tests {
    include!("identity_cache_privacy_tests.rs");
    include!("identity_holding_normal_tests.rs");
    include!("identity_workspace_consistency_tests.rs");
    include!("identity_workspace_write_tests.rs");
    include!("identity_database_health_tests.rs");
    include!("identity_parser_privacy_tests.rs");
    include!("identity_readback_privacy_tests.rs");
    include!("identity_broker_readback_privacy_tests.rs");
    include!("identity_cash_readback_privacy_tests.rs");
    include!("identity_watch_inbox_tests.rs");
    include!("identity_watchlist_tests.rs");
    include!("identity_term_matured_tests.rs");
    include!("identity_ai_send_tests.rs");
    include!("identity_research_image_tests.rs");
    include!("identity_research_publication_tests.rs");
    include!("identity_research_readback_privacy_tests.rs");
    include!("identity_journal_readback_privacy_tests.rs");
    include!("identity_calendar_readback_privacy_tests.rs");
    include!("identity_fund_link_readback_privacy_tests.rs");
    include!("identity_summary_readback_privacy_tests.rs");
    include!("identity_dividend_readback_privacy_tests.rs");
    include!("identity_account_cash_readback_privacy_tests.rs");
    include!("identity_research_typed_decision_tests.rs");
    include!("identity_ready_opportunity_tests.rs");
    include!("identity_absent_recovery_tests.rs");
    include!("identity_fund_account_ocr_tests.rs");
    include!("identity_fund_pending_redemption_tests.rs");
    include!("identity_fund_settlement_source_tests.rs");
    include!("identity_single_sign_return_tests.rs");
    include!("identity_cross_currency_net_worth_tests.rs");
    include!("identity_frozen_net_worth_tests.rs");
    include!("identity_mixed_factors_tests.rs");
    include!("identity_transfer_component_tests.rs");
    include!("identity_general_mixed_tests.rs");
    use super::*;
    use nanfeng_storage::{
        credentials::{CredentialError, KeyId},
        ledger_workflow::Input,
        vault::DatabaseKey,
    };
    #[derive(Default)]
    struct Keys(Mutex<std::collections::HashMap<String, [u8; 32]>>);
    impl KeyRepository for Keys {
        fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            let mut map = self.0.lock().unwrap();
            if map.contains_key(&id.to_string()) {
                return Err(CredentialError::AlreadyExists);
            }
            let mut value = [0; 32];
            value[..16].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
            value[16..].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
            map.insert(id.to_string(), value);
            Ok(DatabaseKey::from_bytes(value))
        }
        fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            self.0
                .lock()
                .unwrap()
                .get(&id.to_string())
                .copied()
                .map(DatabaseKey::from_bytes)
                .ok_or(CredentialError::Missing)
        }
    }
    fn runtime() -> (tempfile::TempDir, Runtime<Keys>, Profile) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("private");
        let finance_root = temp.path().join("finance");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(&finance_root).unwrap();
        let keys = Arc::new(Keys::default());
        let p = Profile {
            authority: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            user_id: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
            device_id: "cccccccccccccccccccccccccccccccc".into(),
            username: "fixture".into(),
            email: "fixture@example.test".into(),
            device_label: "fixture".into(),
            verified_ms: 100,
            expires_ms: 1000,
        };
        let s = AuthenticatedSession::new(
            p.user_id.clone(),
            ADAPTER.into(),
            p.device_id.clone(),
            p.verified_ms,
        )
        .unwrap();
        let mut cache = IdentityCache::open(&temp.path().join("cache"), keys.clone()).unwrap();
        let grant = cache.save_verified(&p, "fixture-only", &s).unwrap();
        let workspace = Some(PrivateWorkspace::open(&root, keys.clone(), grant).unwrap());
        let grant = cache.offline(&p.key()).unwrap();
        let mut finance = nanfeng_storage::ledger_workflow::Ledger::open_identity(
            &finance_root,
            keys.clone(),
            &grant,
        )
        .unwrap();
        finance
            .preview(
                Input::Account {
                    label: "never commit".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 10,
                    evidence: "fixture".into(),
                },
                100,
            )
            .unwrap();
        (
            temp,
            Runtime {
                cache,
                workspace,
                key: Some(p.key()),
                mode: "online".into(),
                root,
                keys,
                devices: vec![],
                message: String::new(),
                access_id: "old-entry".into(),
                finance_root,
                finance: Some(Box::new(finance)),
                finance_result: None,
                configuration:Default::default(),configuration_result:None,private_task_draft_result:None,private_task_draft_refs_result:None,private_economic_pending_result:None,private_valuation_draft_result:None,private_question_draft_result:None,
                recovery_pending: None,
                market_review_pending: None,
                fund_pending: None,
                fund_order_pending: None,
                fund_settlement_pending: None,
                fund_scope_pending: None,
                portfolio_return_pending: None,
                investment_review_pending: None,
                typed_decision_pending: None,
                execution_link_pending: None,
                fund_execution_link_pending: None,
                market_quote_pending: None,
                sealed_fx_commands: Default::default(),
                corporate_source_pending: None,
                sell_followup_pending: None,
                meeting_pending: None,
                research_pending: None,
                research_image_pending: None,
                research_image_job: None,
                valuation_pending: None,
                valuation_cancelled: None,
                sync_pending: None,
                watch_pending: None,
                            watch_scheduler: Default::default(),
                ai_pending: None,
                ai_send_pending: None,
                ai_connection_pending: None,
                valuation_observation_pending: None,
                finance_workspace: None,
                active_control: None,
                denied: Default::default(),
                fault: None,
            },
            p,
        )
    }
    #[test]
    fn identity_finance_file_import_survives_close_and_reopen() {
        std::thread::Builder::new()
            .name("identity-finance-file-acceptance".into())
            .stack_size(32 * 1024 * 1024)
            .spawn(identity_finance_file_import_survives_close_and_reopen_body)
            .unwrap()
            .join()
            .unwrap();
    }
    fn identity_finance_file_import_survives_close_and_reopen_body() {
        use nanfeng_core::{import_batches::{RowChoice, RowDecision}, securities::InstrumentKind};
        use nanfeng_storage::{financial_files::{FileDecision, Mapping}, ledger_workflow::Input};
        let (_temp, mut runtime, profile) = runtime();
        runtime.mode = "offline".into();
        let send = |runtime: &mut Runtime<Keys>, operation| {
            runtime.act(Request::Finance {
                key: profile.key(),
                access_id: runtime.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(&mut runtime, crate::ledger::Request::Open { create: false }).unwrap();
        send(&mut runtime, crate::ledger::Request::Preview {
            input: Input::Account {
                label: "isolated USD".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1_735_689_600_000,
                evidence: "explicit fixture opening".into(),
            },
            currency: Some("USD".into()),
            listing: None,
        }).unwrap();
        let token = runtime.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
        send(&mut runtime, crate::ledger::Request::Confirm { token }).unwrap();
        let account = runtime.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account.id.clone();
        send(&mut runtime, crate::ledger::Request::DefineSecurity {
            symbol: "AAPL".into(), venue: "XNAS".into(), currency: "USD".into(),
            name: "fixture Apple".into(), evidence: "explicit fixture mapping".into(),
            kind: InstrumentKind::Stock, timezone: "America/New_York".into(),
            from_ms: 1_735_689_600_000,
        }).unwrap();
        let listing = runtime.finance_result.as_ref().unwrap().securities.iter()
            .find(|security| security.symbol == "AAPL").unwrap().listing.clone();
        let raw = format!("Trades,Header,{}\nTrades,Data,T1,AAPL,XNAS,USD,buy,2,100,1,0,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,fixture\nCashReport,Header,Currency,AsOfUTC,ClosingCash\nCashReport,Data,USD,2026-09-03T00:00:00Z,799\n", nanfeng_core::broker_csv::HEADER.join(","));
        let malformed = raw.replace("CashReport,Header,Currency,AsOfUTC,ClosingCash\n", "");
        let archived_raw = raw.clone();
        send(&mut runtime, crate::ledger::Request::FileArchive {
            name: "missing-cash-header.csv".into(), raw: malformed.into_bytes(),
            policy: crate::broker_adapter::Policy {
                date_format: "rfc3339".into(), offset_minutes: 0,
                negative_commission: false, settlement_clock: "00:00:00".into(),
            },
        }).unwrap();
        let rejected = runtime.finance_result.as_ref().unwrap().file.as_ref().unwrap();
        assert!(rejected.document.balances.is_empty());
        assert!(rejected.document.issues.iter().any(|issue| issue.contains("余额表头")));
        let rejected_id = rejected.id.clone();
        let rejected_mapping = Mapping {
            group: rejected.groups[0].id.clone(), account: account.clone(), listing: listing.clone(),
        };
        assert!(send(&mut runtime, crate::ledger::Request::FilePrepare {
            file_id: rejected_id, mappings: vec![rejected_mapping],
        }).is_err(), "untyped cash rows must not enter the confirmed import path");
        send(&mut runtime, crate::ledger::Request::FileArchive {
            name: "fixture.csv".into(), raw: raw.into_bytes(),
            policy: crate::broker_adapter::Policy {
                date_format: "rfc3339".into(), offset_minutes: 0,
                negative_commission: false, settlement_clock: "00:00:00".into(),
            },
        }).unwrap();
        let file = runtime.finance_result.as_ref().unwrap().file.as_ref().unwrap();
        let file_id = file.id.clone();
        assert_eq!(file.groups.len(), 1);
        assert_eq!(file.document.balances.len(), 1);
        let mapping = Mapping { group: file.groups[0].id.clone(), account: account.clone(), listing };
        send(&mut runtime, crate::ledger::Request::FilePrepare { file_id: file_id.clone(), mappings: vec![mapping] }).unwrap();
        let review = runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap();
        assert_eq!(review.groups[0].preview.rows.len(), 1);
        let review_id = review.id.clone();
        let decision = FileDecision { batch_id: review.groups[0].batch_id.clone(), decisions: vec![RowDecision {
            candidate_id: review.groups[0].preview.rows[0].row.id.clone(),
            choice: RowChoice::Import, reason: "reviewed fixture row".into(),
        }] };
        send(&mut runtime, crate::ledger::Request::FileConfirm { review_id: review_id.clone(), decisions: vec![decision.clone()] }).unwrap();
        let confirmed = runtime.finance_result.as_ref().unwrap();
        assert_eq!(confirmed.file_receipt.as_ref().unwrap().review_id, review_id);
        assert_eq!(confirmed.snapshot.as_ref().unwrap().view.positions[0].settled_quantity.to_string(), "2");
        send(&mut runtime, crate::ledger::Request::ReconcileFile {
            file_id: file_id.clone(), account: account.clone(), stated: None,
            cutoff: None, evidence: String::new(),
        }).unwrap();
        let checked = runtime.finance_result.as_ref().unwrap();
        let cash = checked.cash_check.as_ref().unwrap();
        assert_eq!(cash.cutoff_ms, 1_788_393_600_000);
        assert!(cash.source.contains("来源行 4"));
        assert_eq!(
            serde_json::to_value(&cash.status).unwrap(),
            serde_json::json!({"status":"matched","derived":"799"}),
        );
        assert_eq!(checked.snapshot.as_ref().unwrap().view.cash.to_string(), "799");
        send(&mut runtime, crate::ledger::Request::Close).unwrap();
        send(&mut runtime, crate::ledger::Request::Open { create: false }).unwrap();
        send(&mut runtime, crate::ledger::Request::FileReceipt { file_id: file_id.clone() }).unwrap();
        assert_eq!(runtime.finance_result.as_ref().unwrap().file_receipt.as_ref().unwrap().review_id, review_id);
        send(&mut runtime, crate::ledger::Request::FileArchive {
            name: "same-bytes-renamed.csv".into(), raw: archived_raw.into_bytes(),
            policy: crate::broker_adapter::Policy {
                date_format: "rfc3339".into(), offset_minutes: 0,
                negative_commission: false, settlement_clock: "00:00:00".into(),
            },
        }).unwrap();
        let repeated = runtime.finance_result.as_ref().unwrap();
        assert_eq!(repeated.file.as_ref().unwrap().id, file_id);
        assert_eq!(repeated.file_receipt.as_ref().unwrap().review_id, review_id);
        send(&mut runtime, crate::ledger::Request::CashReports).unwrap();
        let reports = &runtime.finance_result.as_ref().unwrap().cash_reports;
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].file_id, file_id);
        assert_eq!(serde_json::to_value(&reports[0].status).unwrap(),
            serde_json::json!({"status":"matched","derived":"799"}));
        send(&mut runtime, crate::ledger::Request::FileConfirm { review_id, decisions: vec![decision] }).unwrap();
        assert!(runtime.finance_result.as_ref().unwrap().file_receipt.is_some());
        send(&mut runtime, crate::ledger::Request::Read { account }).unwrap();
        let reopened = runtime.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap();
        assert_eq!(reopened.trades.len(), 1);
        assert_eq!(reopened.view.positions[0].settled_quantity.to_string(), "2");
    }
    #[test]
    fn feature_review_preferences_require_current_identity_and_valid_offline_grant() {
        use nanfeng_storage::workspace_preferences::FeatureReviewChoice;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let choices = std::collections::BTreeMap::from([("funds".to_string(), FeatureReviewChoice::Keep)]);
        let request = |key: String, revision| Request::SavePreferences {
            key, expected_revision: revision, feature_review: choices.clone(), hide_financial_data: true, report_currency: Some("HKD".into()), ai_execution_enabled: false,
        };
        assert!(r.act(request("another-identity".into(), 0)).is_err());
        assert!(r.workspace.as_mut().unwrap().read_preferences().unwrap().feature_review.is_empty());
        r.act(request(p.key(), 0)).unwrap();
        let saved = r.workspace.as_mut().unwrap().read_preferences().unwrap();
        assert_eq!(saved.revision, 1);
        assert_eq!(saved.feature_review, choices);
        assert!(saved.hide_financial_data);
        assert_eq!(saved.report_currency.as_deref(), Some("HKD"));
        assert!(!saved.ai_execution_enabled);
        assert!(r.act(request(p.key(), 0)).is_err());
        r.denied.insert(p.key());
        assert!(r.act(request(p.key(), 1)).is_err());
        assert!(r.act(Request::SaveSample { key: p.key(), value: "must not save after denial".into() }).is_err());
        assert_eq!(r.workspace.as_mut().unwrap().read_preferences().unwrap(), saved);
        r.denied.clear();
        r.cache.set_state(&p.key(), "revoked", false).unwrap();
        assert!(r.act(request(p.key(), 1)).is_err());
        assert_eq!(r.workspace.as_mut().unwrap().read_preferences().unwrap(), saved);
    }

    fn seed_published_thesis(
        r: &mut Runtime<Keys>,
        p: &Profile,
    ) -> (
        nanfeng_storage::identity_research::Selection,
        nanfeng_core::research::OriginalReport,
    ) {
        assert!(r.finance.is_some());
        let security = r.finance.as_mut().unwrap().securities().unwrap().remove(0);
        let selection = nanfeng_storage::identity_research::Selection {
            catalog: security.catalog.clone(),
            entity: security.instrument.clone(),
            thesis_id: "66666666666666666666666666666666".into(),
            branch: "main".into(),
        };
        let original = nanfeng_core::research::OriginalReport {
            archive_extraction: None,
            id: "77777777777777777777777777777777".into(),
            scope: nanfeng_core::research::ResearchScope {
                owner: p.user_id.clone(),
                catalog: security.catalog,
                entity: security.instrument,
            },
            canonical_source: nanfeng_core::research::SourceReference::Archive("synthetic".into()),
            published_ms: 1,
            collected_ms: 2,
            document: b"synthetic".to_vec(),
            document_sha256: nanfeng_core::research::bytes_hash(b"synthetic"),
        };
        use nanfeng_core::research::*;
        let evidence = ResearchEvidence {
            id: "88888888888888888888888888888888".into(),
            scope: original.scope.clone(),
            original_report_id: original.id.clone(),
            source: original.canonical_source.clone(),
            title: "synthetic".into(),
            author: "synthetic".into(),
            published_ms: 1,
            collected_ms: 3,
            applicable_from_ms: 1,
            applicable_to_ms: None,
            locator: EvidenceLocator {
                label: "whole".into(),
                byte_start: 0,
                byte_end: 9,
            },
            archive_text_reference: None,
            document: original.document.clone(),
            document_sha256: original.document_sha256.clone(),
            kind: EvidenceKind::PublicFact,
            extraction: ExtractionMethod::Manual,
            model: None,
            supersedes: None,
        };
        let candidate: ThesisCandidate = serde_json::from_value(serde_json::json!({"id":"99999999999999999999999999999999","scope":original.scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"synthetic","body":"synthetic","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"}],"author":{"kind":"human","user_id":p.user_id},"created_ms":4})).unwrap();
        let ledger = r.finance.as_mut().unwrap();
        ledger
            .research_save(&ResearchFact::Original(original.clone()), true, clock())
            .unwrap();
        ledger
            .research_save(&ResearchFact::Evidence(evidence), true, clock())
            .unwrap();
        ledger
            .research_save(&ResearchFact::Candidate(candidate.clone()), true, clock())
            .unwrap();
        let preview = r
            .finance
            .as_mut()
            .unwrap()
            .research_prepare(&candidate.id, "human", clock())
            .unwrap();
        r.finance
            .as_mut()
            .unwrap()
            .research_publish(&preview, true, clock())
            .unwrap();
        (selection, original)
    }
    fn clock() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }
    fn market_context(
        ledger: &mut nanfeng_storage::ledger_workflow::Ledger<Keys>,
        listing: &str,
        at: i64,
    ) -> (i16, String) {
        let timezone = ledger
            .securities()
            .unwrap()
            .into_iter()
            .find(|security| security.listing == listing)
            .unwrap()
            .timezone;
        let (date, offset) =
            nanfeng_core::market_sessions::iana_market_date_at(at, &timezone).unwrap();
        (offset, date)
    }
    fn freeze_current_market_quote(
        ledger: &mut nanfeng_storage::ledger_workflow::Ledger<Keys>,
        listing: &str,
        now: i64,
    ) -> i16 {
        use nanfeng_core::market_intake::{Coverage, DataKind, Permission, SourceContract};
        let (offset, market_date) = market_context(ledger, listing, now);
        let effective = now;
        for kind in [DataKind::Quote, DataKind::Session] {
            let raw = if kind == DataKind::Quote {
                serde_json::json!({"kind":"quote","effective_ms":effective,"price":"10","status":"official_realtime","interval":"tick"})
            } else {
                serde_json::json!({"kind":"session","effective_ms":effective,"status":"trading"})
            };
            ledger
                .archive_market_file(
                    listing,
                    offset,
                    market_date.clone(),
                    SourceContract {
                        name: format!("typed-decision fixture {kind:?}"),
                        version: "1".into(),
                        kind,
                        permission: Permission::LocalUseDeclared,
                        allows_cache: true,
                        allows_display: true,
                        coverage: Coverage::Complete,
                        from_ms: effective,
                        to_ms: effective,
                        delay_ms: Some(0),
                    },
                    serde_json::to_vec(&raw).unwrap(),
                    now,
                )
                .unwrap();
        }
        let input_ids = ledger
            .market_quote_inputs(listing, now, now)
            .unwrap()
            .items
            .into_iter()
            .filter(|item| item.source.starts_with("typed-decision fixture "))
            .map(|item| item.id)
            .collect::<Vec<_>>();
        assert_eq!(
            input_ids.len(),
            2,
            "fixture quote/session inputs must be selectable"
        );
        let preview = ledger
            .prepare_market_quote(
                nanfeng_storage::market_quote::Draft {
                    input_ids: Some(input_ids),
                    listing: listing.into(),
                    target_ms: now,
                    known_ms: now,
                    offset,
                    max_age_ms: 1000,
                    quote_action_basis:
                        nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions,
                    reason: "typed decision fixture quote".into(),
                },
                now,
            )
            .unwrap();
        ledger.finish_market_quote(&preview, true, now).unwrap();
        offset
    }
    fn valuation_candidate(
        r: &mut Runtime<Keys>,
        p: &Profile,
    ) -> (
        nanfeng_storage::identity_research::Selection,
        nanfeng_core::research::OriginalReport,
        nanfeng_core::valuation::ValuationCandidate,
    ) {
        use nanfeng_core::research::{ResearchFact, fingerprint};
        use nanfeng_core::valuation::ValuationCandidate;
        let (selection, original) = seed_published_thesis(r, p);
        let research = r
            .finance
            .as_mut()
            .unwrap()
            .research_view(&selection, clock())
            .unwrap();
        let thesis = &research.report.publications[0];
        let evidence = research
            .facts
            .iter()
            .find_map(|fact| match fact {
                ResearchFact::Evidence(evidence) => Some(evidence),
                _ => None,
            })
            .unwrap();
        let now = clock();
        let candidate: ValuationCandidate = serde_json::from_value(serde_json::json!({"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb1","scope":research.scope,"valuation_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb2","base_publication":null,"thesis":{"id":thesis.id,"fingerprint":fingerprint(thesis)},"financial_evidence":[{"evidence_id":evidence.id,"fingerprint":fingerprint(evidence)}],"applicability":"normalized_positive_non_financial","applicability_reason":"synthetic","currency":"USD","monetary_unit":"units","share_unit":"units","as_of_ms":now,"forecast_start_ms":now,"forecast_end_ms":now+31536000000_i64,"created_ms":now,"valid_until_ms":now+3600000,"scenarios":[{"fcff":"8","multiple":"8"},{"fcff":"10","multiple":"10"},{"fcff":"12","multiple":"12"}],"excess_cash":"20","interest_bearing_debt":"10","basic_shares":"10","incremental_dilution":"0","ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic"],"risks":["synthetic"],"author":{"kind":"human","user_id":p.user_id},"reason":"synthetic"})).unwrap();
        (selection, original, candidate)
    }
    fn send_finance(
        r: &mut Runtime<Keys>,
        p: &Profile,
        operation: crate::ledger::Request,
    ) -> Result<(), String> {
        r.act(Request::Finance {
            key: p.key(),
            access_id: r.access_id.clone(),
            operation: Box::new(operation),
        })
    }
    fn valuation_prepare_request(candidate_id: &str, reason: &str) -> crate::ledger::Request {
        crate::ledger::Request::ValuationPrepare {
            candidate_id: candidate_id.into(),
            reason: reason.into(),
        }
    }
    fn exercise_valuation_publication_tokens(
        r: &mut Runtime<Keys>,
        p: &Profile,
        candidate: &nanfeng_core::valuation::ValuationCandidate,
    ) {
        send_finance(
            r,
            p,
            crate::ledger::Request::ValuationCandidate {
                candidate: Box::new(candidate.clone()),
                confirmed: true,
            },
        )
        .unwrap();
        send_finance(r, p, valuation_prepare_request(&candidate.id, "human")).unwrap();
        let token = r.valuation_pending.as_ref().unwrap().token.clone();
        assert!(
            send_finance(
                r,
                p,
                crate::ledger::Request::ValuationFinish {
                    token,
                    publish: true,
                    confirmed: false,
                },
            )
            .is_err()
        );
        send_finance(r, p, valuation_prepare_request(&candidate.id, "human")).unwrap();
        assert!(
            send_finance(
                r,
                p,
                crate::ledger::Request::ValuationFinish {
                    token: "wrong".into(),
                    publish: true,
                    confirmed: true,
                },
            )
            .is_err()
        );
        send_finance(r, p, valuation_prepare_request(&candidate.id, "human")).unwrap();
        let token = r.valuation_pending.as_ref().unwrap().token.clone();
        send_finance(
            r,
            p,
            crate::ledger::Request::ValuationFinish {
                token: token.clone(),
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        send_finance(r, p, crate::ledger::Request::ValuationFinish {
            token: token.clone(), publish: false, confirmed: false,
        }).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().valuation_cancelled_token.as_deref(), Some(token.as_str()));
        send_finance(r, p, valuation_prepare_request(&candidate.id, "human")).unwrap();
        let token = r.valuation_pending.as_ref().unwrap().token.clone();
        send_finance(
            r,
            p,
            crate::ledger::Request::ValuationFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
    }
    #[test]
    fn failed_check_closes_every_financial_state_and_persist_failure_denies_offline() {
        for fault in ["persist", "open"] {
            let (_temp, mut r, p) = runtime();
            r.fault = Some(fault);
            let result = r.check_using(|_, _| {
                if fault == "persist" {
                    Err("DEVICE_REVOKED".into())
                } else {
                    Ok((
                        p.clone(),
                        AuthenticatedSession::new(
                            p.user_id.clone(),
                            ADAPTER.into(),
                            p.device_id.clone(),
                            p.verified_ms,
                        )
                        .unwrap(),
                    ))
                }
            });
            assert!(result.is_err());
            assert!(r.finance.is_none());
            assert!(r.workspace.is_none());
            assert!(r.access_id.is_empty());
            assert_ne!(r.mode, "online");
            assert!(
                r.act(Request::Finance {
                    key: p.key(),
                    access_id: "old-entry".into(),
                    operation: Box::new(crate::ledger::Request::Accounts)
                })
                .is_err()
            );
            if fault == "persist" {
                r.denied.clear();
                assert!(r.act(Request::Offline { key: p.key() }).is_err());
            }
        }
    }
    #[test]
    fn logout_and_switch_close_before_cache_write() {
        for switch in [false, true] {
            let (_temp, mut r, _) = runtime();
            r.fault = Some("persist");
            let request = if switch {
                Request::Login {
                    identifier: "other".into(),
                    password: "fixture-not-sent".into(),
                    device_label: "fixture".into(),
                }
            } else {
                Request::Logout
            };
            assert!(r.act(request).is_err());
            assert!(r.finance.is_none());
            assert!(r.workspace.is_none());
            assert!(r.access_id.is_empty());
        }
    }
    #[test]
    fn market_review_requires_live_preview_and_writable_authenticated_workspace() {
        use nanfeng_storage::market_review::Choice;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let listing = r.finance.as_mut().unwrap().securities().unwrap()[0]
            .listing
            .clone();
        let source = nanfeng_core::market_intake::SourceContract {
            name: "review fixture".into(),
            version: "1".into(),
            kind: nanfeng_core::market_intake::DataKind::Quote,
            permission: nanfeng_core::market_intake::Permission::LocalUseDeclared,
            allows_cache: true,
            allows_display: true,
            coverage: nanfeng_core::market_intake::Coverage::Partial,
            from_ms: 1,
            to_ms: now,
            delay_ms: None,
        };
        let input = r
            .finance
            .as_mut()
            .unwrap()
            .archive_market_file(
                &listing,
                0,
                "2026-09-09".into(),
                source,
                b"broken synthetic".to_vec(),
                now - 1000,
            )
            .unwrap();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let prepare = || crate::ledger::Request::MarketReviewPrepare {
            input_id: input.request.id.clone(),
            raw_sha256: input.raw_sha256.clone(),
            choice: Choice::Exclude,
            reason: "synthetic exact review".into(),
        };
        assert!(
            send(
                &mut r,
                crate::ledger::Request::MarketReviewPrepare {
                    input_id: "00000000000000000000000000000000".into(),
                    raw_sha256: input.raw_sha256.clone(),
                    choice: Choice::Exclude,
                    reason: "wrong ID".into()
                }
            )
            .is_err()
        );
        send(&mut r, prepare()).unwrap();
        let token = r
            .market_review_pending
            .as_ref()
            .unwrap()
            .decision
            .id
            .clone();
        r.market_review_pending
            .as_mut()
            .unwrap()
            .decision
            .recorded_ms -= 300001;
        assert!(
            send(
                &mut r,
                crate::ledger::Request::MarketReviewConfirm { token }
            )
            .unwrap_err()
            .contains("过期")
        );
        send(&mut r, prepare()).unwrap();
        let cancelled = r
            .market_review_pending
            .as_ref()
            .unwrap()
            .decision
            .id
            .clone();
        send(&mut r, crate::ledger::Request::MarketReviewCancel).unwrap();
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .market_decision(&cancelled)
                .is_err()
        );
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        assert!(send(&mut r, prepare()).unwrap_err().contains("只读"));
        r.finance_workspace = None;
        send(&mut r, prepare()).unwrap();
        let token = r
            .market_review_pending
            .as_ref()
            .unwrap()
            .decision
            .id
            .clone();
        send(
            &mut r,
            crate::ledger::Request::MarketReviewConfirm {
                token: token.clone(),
            },
        )
        .unwrap();
        send(
            &mut r,
            crate::ledger::Request::MarketReviewConfirm {
                token: token.clone(),
            },
        )
        .unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .market_decision
                .as_ref()
                .unwrap()
                .id,
            token
        );
        send(&mut r, prepare()).unwrap();
        r.lock();
        assert!(r.market_review_pending.is_none());
    }
    #[test]
    fn research_restored_workspace_rejects_every_write_entry() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(&mut r, crate::ledger::Request::Open { create: true }).unwrap();
        let security = r.finance.as_mut().unwrap().securities().unwrap().remove(0);
        let selection = nanfeng_storage::identity_research::Selection {
            catalog: security.catalog.clone(),
            entity: security.instrument.clone(),
            thesis_id: "66666666666666666666666666666666".into(),
            branch: "main".into(),
        };
        let original = nanfeng_core::research::OriginalReport {
            archive_extraction: None,
            id: "77777777777777777777777777777777".into(),
            scope: nanfeng_core::research::ResearchScope {
                owner: p.user_id.clone(),
                catalog: security.catalog,
                entity: security.instrument,
            },
            canonical_source: nanfeng_core::research::SourceReference::Archive("synthetic".into()),
            published_ms: 1,
            collected_ms: 2,
            document: b"synthetic".to_vec(),
            document_sha256: nanfeng_core::research::bytes_hash(b"synthetic"),
        };
        use nanfeng_core::research::*;
        let e = ResearchEvidence {
            id: "88888888888888888888888888888888".into(),
            scope: original.scope.clone(),
            original_report_id: original.id.clone(),
            source: original.canonical_source.clone(),
            title: "synthetic".into(),
            author: "synthetic".into(),
            published_ms: 1,
            collected_ms: 3,
            applicable_from_ms: 1,
            applicable_to_ms: None,
            locator: EvidenceLocator {
                label: "whole".into(),
                byte_start: 0,
                byte_end: 9,
            },
            archive_text_reference: None,
            document: original.document.clone(),
            document_sha256: original.document_sha256.clone(),
            kind: EvidenceKind::PublicFact,
            extraction: ExtractionMethod::Manual,
            model: None,
            supersedes: None,
        };
        let c:ThesisCandidate=serde_json::from_value(serde_json::json!({"id":"99999999999999999999999999999999","scope":original.scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"synthetic","body":"synthetic","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":e.id,"fingerprint":fingerprint(&e)},"stance":"support"}],"author":{"kind":"human","user_id":p.user_id},"created_ms":4})).unwrap();
        for fact in [
            ResearchFact::Original(original.clone()),
            ResearchFact::Evidence(e),
            ResearchFact::Candidate(c.clone()),
        ] {
            send(
                &mut r,
                crate::ledger::Request::ResearchSave {
                    fact: Box::new(fact),
                    authorized: true,
                },
            )
            .unwrap();
        }
        let prepare = || crate::ledger::Request::ResearchPrepare {
            candidate_id: c.id.clone(),
            reason: "human approval".into(),
        };
        send(&mut r, prepare()).unwrap();
        let token = r.research_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::ResearchFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        assert!(r.research_pending.is_none());
        send(&mut r, prepare()).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::ResearchFinish {
                    token: "wrong".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, prepare()).unwrap();
        let token = r.research_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ResearchFinish {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .research_view(&selection, 10)
                .unwrap()
                .report
                .publications
                .is_empty()
        );
        send(&mut r, prepare()).unwrap();
        let token = r.research_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ResearchFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let published_ms = r
            .finance_result
            .as_ref()
            .unwrap()
            .research_publication
            .as_ref()
            .unwrap()
            .confirmed_ms;
        let mut second = c;
        second.id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1".into();
        second.thesis_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa2".into();
        second.created_ms = published_ms;
        send(
            &mut r,
            crate::ledger::Request::ResearchSave {
                fact: Box::new(ResearchFact::Candidate(second.clone())),
                authorized: true,
            },
        )
        .unwrap();
        send(
            &mut r,
            crate::ledger::Request::ResearchPrepare {
                candidate_id: second.id,
                reason: "lock test".into(),
            },
        )
        .unwrap();
        assert!(r.research_pending.is_some());
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::ResearchView { selection }).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        for operation in [
            crate::ledger::Request::ResearchSave {
                fact: Box::new(nanfeng_core::research::ResearchFact::Original(original)),
                authorized: true,
            },
            crate::ledger::Request::ResearchPrepare {
                candidate_id: "deny".into(),
                reason: "deny".into(),
            },
            crate::ledger::Request::ResearchFinish {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::ResearchFinish {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
            crate::ledger::Request::ResearchDecision {
                publication_id: "deny".into(),
                stage: nanfeng_core::research::DecisionStage::Plan,
                rationale: "deny".into(),
                context: "deny".into(),
                confirmed: true,
            },
        ] {
            assert!(send(&mut r, operation).unwrap_err().contains("只读"));
        }
        r.lock();
        assert!(r.research_pending.is_none());
    }
    fn seeded_watch_runtime(interval_ms: i64) -> (tempfile::TempDir, Runtime<Keys>, Profile, String, nanfeng_storage::identity_watch::Command) {
        let (temp, mut r, p) = runtime();
        r.mode = "offline".into();
        use nanfeng_core::research::{ResearchFact, fingerprint};
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let (selection, _) = seed_published_thesis(&mut r, &p);
        use nanfeng_core::valuation::{
            CalculationStatus, DcfInputs, DcfScenario, FCFF_DCF_VERSION, Scenario,
            ValuationCandidate, ValuationModel,
        };
        let clock = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64
        };
        let research = r
            .finance
            .as_mut()
            .unwrap()
            .research_view(&selection, clock())
            .unwrap();
        let thesis = &research.report.publications[0];
        let e = research
            .facts
            .iter()
            .find_map(|f| {
                if let ResearchFact::Evidence(e) = f {
                    Some(e)
                } else {
                    None
                }
            })
            .unwrap();
        let now = clock();
        let mut vc:ValuationCandidate=serde_json::from_value(serde_json::json!({"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb1","scope":research.scope,"valuation_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb2","base_publication":null,"thesis":{"id":thesis.id,"fingerprint":fingerprint(thesis)},"financial_evidence":[{"evidence_id":e.id,"fingerprint":fingerprint(e)}],"applicability":"normalized_positive_non_financial","applicability_reason":"synthetic","currency":"USD","monetary_unit":"units","share_unit":"units","as_of_ms":now,"forecast_start_ms":now,"forecast_end_ms":now+31536000000_i64,"created_ms":now,"valid_until_ms":now+3600000,"scenarios":[{"fcff":"8","multiple":"8"},{"fcff":"10","multiple":"10"},{"fcff":"12","multiple":"12"}],"excess_cash":"20","interest_bearing_debt":"10","basic_shares":"10","incremental_dilution":"0","ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic"],"risks":["synthetic"],"author":{"kind":"human","user_id":p.user_id},"reason":"synthetic"})).unwrap();
        vc.model = ValuationModel::FcffDcf;
        vc.scenarios = std::array::from_fn(|_| Scenario {
            fcff: None,
            multiple: None,
        });
        vc.dcf = Some(DcfInputs {
            discount_rate: Some("0.10".parse().unwrap()),
            scenarios: [
                DcfScenario {
                    annual_fcff: vec!["8".parse().unwrap()],
                    terminal_growth: Some("0.02".parse().unwrap()),
                },
                DcfScenario {
                    annual_fcff: vec!["10".parse().unwrap()],
                    terminal_growth: Some("0.03".parse().unwrap()),
                },
                DcfScenario {
                    annual_fcff: vec!["12".parse().unwrap()],
                    terminal_growth: Some("0.04".parse().unwrap()),
                },
            ],
        });
        send(
            &mut r,
            crate::ledger::Request::ValuationCandidate {
                candidate: Box::new(vc.clone()),
                confirmed: true,
            },
        )
        .unwrap();
        let calculation = r
            .finance_result
            .as_ref()
            .unwrap()
            .valuation_calculation
            .as_ref()
            .unwrap();
        assert_eq!(calculation.formula_version, FCFF_DCF_VERSION);
        assert!(matches!(calculation.status, CalculationStatus::Computed(_)));

        send(
            &mut r,
            crate::ledger::Request::ValuationPrepare {
                candidate_id: vc.id.clone(),
                reason: "human".into(),
            },
        )
        .unwrap();
        let token = r.valuation_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ValuationFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let valuation_id = r
            .finance_result
            .as_ref()
            .unwrap()
            .valuation_publication
            .as_ref()
            .unwrap()
            .id
            .clone();

        use nanfeng_storage::identity_watch::Command as C;
        let timezone = r.finance.as_mut().unwrap().securities().unwrap()[0].timezone.clone();
        let command = C::Create {
            valuation_id,
            opportunity_observation: None,
            task_key: "native-watch".into(),
            interval_ms,
            utc_offset_minutes: nanfeng_core::market_sessions::iana_market_date_at(clock(), &timezone).unwrap().1,
            budget: "3".parse().unwrap(),
            reservation: "0.1".parse().unwrap(),
            allow_evaluation: true,
        };
        let prep = |c| crate::ledger::Request::WatchPrepare {
            command: Box::new(c),
        };
        send(&mut r, crate::ledger::Request::WatchView).unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .watch_view
                .as_ref()
                .unwrap()
                .facts
                .is_empty()
        );
        send(&mut r, prep(command.clone())).unwrap();
        let token = r.watch_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::WatchConfirm {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        assert!(r.watch_pending.is_none());
        send(&mut r, prep(command.clone())).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::WatchConfirm {
                    token: "wrong".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, prep(command.clone())).unwrap();
        let token = r.watch_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::WatchConfirm {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .watch_view()
                .unwrap()
                .facts
                .is_empty()
        );
        send(&mut r, prep(command.clone())).unwrap();
        let pv = r.watch_pending.as_ref().unwrap();
        let token = pv.token.clone();
        let jid = pv.job_id.clone();
        send(
            &mut r,
            crate::ledger::Request::WatchConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        (temp, r, p, jid, command)
    }
    #[test]
    fn watch_scheduler_clock_discontinuity_requires_explicit_resume() {
        std::thread::Builder::new().name("watch_scheduler_clock_discontinuity_requires_explicit_resume".into()).stack_size(8*1024*1024).spawn(|| {
        let (_temp, mut r, p, jid, _) = seeded_watch_runtime(60_000);
        let control = |r: &mut Runtime<Keys>, confirmed| r.act(Request::Finance {
            key: p.key(), access_id: r.access_id.clone(),
            operation: Box::new(crate::ledger::Request::WatchScheduler { job_id: jid.clone(), enabled: true, confirmed }),
        });
        control(&mut r, true).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        // A minute of missed ticks produces one persisted run, not twelve catch-up runs.
        r.watch_scheduler_tick(now + 60_000);
        let forward = r.finance.as_mut().unwrap().watch_view().unwrap();
        assert_eq!(forward.reports[0].runs.len(), 1);
        assert_eq!(forward.reports[0].runs[0].run.triggered_ms, now + 60_000);
        assert_eq!(forward.reports[0].runs[0].outcome, Some(nanfeng_core::watch_jobs::RunOutcome::UnknownCalendar));
        assert_eq!(forward.reports[0].known_cost.to_string(), "0");
        assert!(!forward.reports[0].network_allowed && !forward.reports[0].ai_dispatch_allowed && !forward.reports[0].financial_write_allowed);
        r.watch_scheduler_tick(now + 60_000);
        assert!(serde_json::to_value(r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap() == serde_json::to_value(&forward).unwrap(), "repeated instant must not create catch-up runs");
        for step in [65_000, 70_000, 115_000] {
            r.watch_scheduler_tick(now + step);
            assert!(serde_json::to_value(r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap() == serde_json::to_value(&forward).unwrap(), "ordinary polls must neither drain overdue runs nor reset the execution interval");
        }
        // A backwards wall clock must revoke session execution before any writes.
        r.watch_scheduler_tick(now);
        r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchSchedulerState) }).unwrap();
        let stopped = r.finance_result.as_ref().unwrap().watch_scheduler.as_ref().unwrap().clone();
        assert_eq!(stopped["jobs"][&jid]["enabled"], json!(false), "backwards clock must stop authorization");
        assert!(stopped["jobs"][&jid]["error"].as_str().unwrap().contains("回拨"));
        assert!(serde_json::to_value(r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap() == serde_json::to_value(&forward).unwrap(), "rollback must preserve all watch facts");
        r.watch_scheduler_tick(now + 65_000);
        assert!(serde_json::to_value(r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap() == serde_json::to_value(&forward).unwrap(), "clock catching up must not silently resume");
        assert!(control(&mut r, false).is_err());
        control(&mut r, true).unwrap();
        r.watch_scheduler_tick(now + 120_000);
        let resumed = r.finance.as_mut().unwrap().watch_view().unwrap();
        assert_eq!(resumed.reports[0].runs.len(), 2);
        assert_eq!(resumed.reports[0].runs[0].run, forward.reports[0].runs[0].run);
        assert_eq!(resumed.reports[0].notifications, forward.reports[0].notifications, "same unknown calendar must not spam");
        let resumed_bytes = serde_json::to_value(&resumed).unwrap();
        let resumed_receipt = r.watch_scheduler_receipt().unwrap();
        r.lock();
        r.act(Request::Offline { key: p.key() }).unwrap();
        r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchView) }).unwrap();
        assert_eq!(r.watch_scheduler.view()["jobs"], json!({}));
        assert!(serde_json::to_value(r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap() == resumed_bytes, "offline reopen must retain complete history");
        println!("G21_CLOCK_NATIVE={}", json!({"job_id":jid,"stopped":stopped,"resumed":resumed_receipt,"forward_runs":1,"resumed_runs":2,"unknown_calendar":true,"no_implicit_resume":true,"reopened_history_equal":true}));
        }).unwrap().join().unwrap();
    }
    #[test]
    fn watch_scheduler_clock_long_interval_survives_ordinary_polls() {
        std::thread::Builder::new().name("watch_scheduler_clock_long_interval_survives_ordinary_polls".into()).stack_size(8*1024*1024).spawn(|| {
        let (_temp, mut r, p, jid, _) = seeded_watch_runtime(60_000);
        r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchScheduler { job_id: jid, enabled: true, confirmed: true }) }).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        r.watch_scheduler_tick(now + 600_000);
        for delta in [0, 5_000, 10_000, 55_000] {
            r.watch_scheduler_tick(now + 600_000 + delta);
            assert_eq!(r.finance.as_mut().unwrap().watch_view().unwrap().reports[0].runs.len(), 1);
        }
        r.watch_scheduler_tick(now + 660_000);
        let view = r.finance.as_mut().unwrap().watch_view().unwrap();
        assert_eq!(view.reports[0].runs.len(), 2, "polling must not postpone execution indefinitely");
        assert_eq!(view.reports[0].runs[1].run.triggered_ms, now + 660_000);
        assert_eq!(view.reports[0].notifications.len(), 1, "unknown calendar remains one unchanged notice");
        }).unwrap().join().unwrap();
    }
    #[test]
    fn watch_scheduler_real_timer_stop_resume_lock_reopen() {
        std::thread::Builder::new().name("watch_scheduler_real_timer_stop_resume_lock_reopen".into()).stack_size(8*1024*1024).spawn(|| {
        let (_temp, mut r, p, jid, _) = seeded_watch_runtime(5000);
        let calendar = r.finance.as_mut().unwrap().watch_view().unwrap().reports[0].job.calendar.clone();
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        assert_eq!(nanfeng_core::market_sessions::iana_market_date_at(clock, &calendar.timezone).unwrap().1, calendar.utc_offset_minutes, "actual job calendar: {calendar:?}");
        let control = |r: &mut Runtime<Keys>, enabled, confirmed| r.act(Request::Finance {
            key: p.key(), access_id: r.access_id.clone(),
            operation: Box::new(crate::ledger::Request::WatchScheduler { job_id: jid.clone(), enabled, confirmed }),
        });
        assert!(control(&mut r, true, false).is_err());
        control(&mut r, true, true).unwrap();
        let state = Arc::new(Mutex::new(Some(r)));
        watch_scheduler::start_worker(&state).unwrap();
        let count = || {
            let mut guard = state.lock().unwrap();
            guard.as_mut().unwrap().finance.as_mut().unwrap().watch_view().unwrap().reports[0].runs.len()
        };
        let wait_for = |expected| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
            while count() < expected && std::time::Instant::now() < deadline {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            assert_eq!(count(), expected, "real background timer must commit one due run: {}", state.lock().unwrap().as_ref().unwrap().watch_scheduler.view());
        };
        wait_for(1);
        let notices = {
            let mut guard = state.lock().unwrap();
            let r = guard.as_mut().unwrap();
            let view = r.finance.as_mut().unwrap().watch_view().unwrap();
            let report = &view.reports[0];
            assert_eq!(report.known_cost.to_string(), "0");
            assert!(report.unknown_cost_attempts.is_empty());
            assert_eq!(report.runs[0].attempts.len(), 1);
            assert_eq!(report.runs[0].completions.len(), 1);
            assert_eq!(report.runs[0].outcome, Some(nanfeng_core::watch_jobs::RunOutcome::UnknownCalendar));
            assert!(!report.network_allowed && !report.financial_write_allowed && !report.ai_dispatch_allowed);
            r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchSchedulerState) }).unwrap();
            let receipt = r.finance_result.as_ref().unwrap().watch_scheduler.as_ref().unwrap();
            assert_eq!(receipt["owner"], json!(p.user_id));
            assert!(receipt["last_poll_ms"].as_i64().unwrap() > 0);
            assert_eq!(receipt["jobs"][&jid]["enabled"], json!(true));
            r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchSchedulerStopAll) }).unwrap();
            assert_eq!(r.finance_result.as_ref().unwrap().watch_scheduler.as_ref().unwrap()["jobs"][&jid]["enabled"], json!(false));
            report.notifications.len()
        };
        std::thread::sleep(std::time::Duration::from_secs(6));
        assert_eq!(count(), 1, "stopped scheduler must not append");
        {
            let mut guard = state.lock().unwrap();
            control(guard.as_mut().unwrap(), true, true).unwrap();
        }
        wait_for(2);
        {
            let mut guard = state.lock().unwrap();
            let r = guard.as_mut().unwrap();
            let report = &r.finance.as_mut().unwrap().watch_view().unwrap().reports[0];
            assert_eq!(report.notifications.len(), notices, "unchanged missing calendar must not spam");
            r.lock();
            assert_eq!(r.watch_scheduler.view()["jobs"], json!({}));
            r.act(Request::Offline { key: p.key() }).unwrap();
            r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchView) }).unwrap();
            assert_eq!(r.watch_scheduler.view()["jobs"], json!({}));
            r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(crate::ledger::Request::WatchSchedulerState) }).unwrap();
            let receipt = r.finance_result.as_ref().unwrap().watch_scheduler.as_ref().unwrap();
            assert_eq!(receipt["owner"], json!(p.user_id));
            assert_eq!(receipt["jobs"], json!({}));
        }
        std::thread::sleep(std::time::Duration::from_secs(6));
        assert_eq!(count(), 2, "reopen retains facts but does not reauthorize");
        drop(state);
        }).unwrap().join().unwrap();
    }
    #[test]
    fn watch_actions_require_tokens_checkbox_lock_readonly() {
        let (_temp, mut r, p, jid, command) = seeded_watch_runtime(1);
        use nanfeng_storage::identity_watch::Command as C;
        let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance {
            key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation),
        });
        let prep = |c| crate::ledger::Request::WatchPrepare { command: Box::new(c) };
        send(
            &mut r,
            prep(C::Open {
                job_id: jid.clone(),
            }),
        )
        .unwrap();
        let token = r.watch_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::WatchConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let view = r.finance.as_mut().unwrap().watch_view().unwrap();
        assert_eq!(view.reports[0].runs.len(), 1);
        assert!(
            !view.reports[0].network_allowed
                && !view.reports[0].ai_dispatch_allowed
                && !view.reports[0].financial_write_allowed
        );
        send(
            &mut r,
            prep(C::Cancel {
                job_id: jid,
                reason: "lock test".into(),
            }),
        )
        .unwrap();
        assert!(r.watch_pending.is_some());
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::WatchView).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        for op in [
            prep(command),
            crate::ledger::Request::WatchConfirm {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::WatchConfirm {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
        ] {
            assert!(send(&mut r, op).unwrap_err().contains("只读"));
        }
        r.lock();
        assert!(r.watch_pending.is_none());
    }
    #[test]
    fn sync_physical_peer_preview_lock_and_readonly() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(&mut r, crate::ledger::Request::Open { create: true }).unwrap();
        let security = r.finance.as_mut().unwrap().securities().unwrap().remove(0);
        let selection = nanfeng_storage::identity_research::Selection {
            catalog: security.catalog.clone(),
            entity: security.instrument.clone(),
            thesis_id: "66666666666666666666666666666666".into(),
            branch: "main".into(),
        };
        let original = nanfeng_core::research::OriginalReport {
            archive_extraction: None,
            id: "77777777777777777777777777777777".into(),
            scope: nanfeng_core::research::ResearchScope {
                owner: p.user_id.clone(),
                catalog: security.catalog,
                entity: security.instrument,
            },
            canonical_source: nanfeng_core::research::SourceReference::Archive("synthetic".into()),
            published_ms: 1,
            collected_ms: 2,
            document: b"synthetic".to_vec(),
            document_sha256: nanfeng_core::research::bytes_hash(b"synthetic"),
        };
        use nanfeng_core::research::*;
        let e = ResearchEvidence {
            id: "88888888888888888888888888888888".into(),
            scope: original.scope.clone(),
            original_report_id: original.id.clone(),
            source: original.canonical_source.clone(),
            title: "synthetic".into(),
            author: "synthetic".into(),
            published_ms: 1,
            collected_ms: 3,
            applicable_from_ms: 1,
            applicable_to_ms: None,
            locator: EvidenceLocator {
                label: "whole".into(),
                byte_start: 0,
                byte_end: 9,
            },
            archive_text_reference: None,
            document: original.document.clone(),
            document_sha256: original.document_sha256.clone(),
            kind: EvidenceKind::PublicFact,
            extraction: ExtractionMethod::Manual,
            model: None,
            supersedes: None,
        };
        let c:ThesisCandidate=serde_json::from_value(serde_json::json!({"id":"99999999999999999999999999999999","scope":original.scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"synthetic","body":"synthetic","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":e.id,"fingerprint":fingerprint(&e)},"stance":"support"}],"author":{"kind":"human","user_id":p.user_id},"created_ms":4})).unwrap();
        for fact in [
            ResearchFact::Original(original.clone()),
            ResearchFact::Evidence(e),
            ResearchFact::Candidate(c.clone()),
        ] {
            send(
                &mut r,
                crate::ledger::Request::ResearchSave {
                    fact: Box::new(fact),
                    authorized: true,
                },
            )
            .unwrap();
        }
        send(
            &mut r,
            crate::ledger::Request::ResearchPrepare {
                candidate_id: c.id.clone(),
                reason: "human".into(),
            },
        )
        .unwrap();
        let token = r.research_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ResearchFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        use nanfeng_core::valuation::{OpportunityObservation, ValuationCandidate};
        let clock = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64
        };
        let research = r
            .finance
            .as_mut()
            .unwrap()
            .research_view(&selection, clock())
            .unwrap();
        let thesis = &research.report.publications[0];
        let e = research
            .facts
            .iter()
            .find_map(|f| {
                if let ResearchFact::Evidence(e) = f {
                    Some(e)
                } else {
                    None
                }
            })
            .unwrap();
        let now = clock();
        let mut vc:ValuationCandidate=serde_json::from_value(serde_json::json!({"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb1","scope":research.scope,"valuation_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb2","base_publication":null,"thesis":{"id":thesis.id,"fingerprint":fingerprint(thesis)},"financial_evidence":[{"evidence_id":e.id,"fingerprint":fingerprint(e)}],"applicability":"normalized_positive_non_financial","applicability_reason":"synthetic","currency":"USD","monetary_unit":"units","share_unit":"units","as_of_ms":now,"forecast_start_ms":now,"forecast_end_ms":now+31536000000_i64,"created_ms":now,"valid_until_ms":now+3600000,"scenarios":[{"fcff":"8","multiple":"8"},{"fcff":"10","multiple":"10"},{"fcff":"12","multiple":"12"}],"excess_cash":"20","interest_bearing_debt":"10","basic_shares":"10","incremental_dilution":"0","ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic"],"risks":["synthetic"],"author":{"kind":"human","user_id":p.user_id},"reason":"synthetic"})).unwrap();
        send(
            &mut r,
            crate::ledger::Request::ValuationCandidate {
                candidate: Box::new(vc.clone()),
                confirmed: true,
            },
        )
        .unwrap();

        send(
            &mut r,
            crate::ledger::Request::ValuationPrepare {
                candidate_id: vc.id.clone(),
                reason: "human".into(),
            },
        )
        .unwrap();
        let token = r.valuation_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ValuationFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let valuation_id = r
            .finance_result
            .as_ref()
            .unwrap()
            .valuation_publication
            .as_ref()
            .unwrap()
            .id
            .clone();

        use nanfeng_storage::sync_notes::Command as C;
        let prep = |command| crate::ledger::Request::SyncPrepare {
            command: Box::new(command),
        };
        let pair = C::Pair { valuation_id };
        send(&mut r, crate::ledger::Request::SyncView).unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .sync_view
                .as_ref()
                .unwrap()["a"]["config"]
                .is_null()
        );
        send(&mut r, prep(pair.clone())).unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_preview
            .as_ref()
            .unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::SyncConfirm {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        assert!(r.sync_pending.is_none());
        send(&mut r, prep(pair.clone())).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::SyncConfirm {
                    token: "wrong".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, prep(pair.clone())).unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_preview
            .as_ref()
            .unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string();
        send(
            &mut r,
            crate::ledger::Request::SyncConfirm {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .sync_view()
                .unwrap()
                .config
                .is_none()
        );
        // Simulate interruption after A committed pairing but before B was created.
        let C::Pair {
            valuation_id: ref vid,
        } = pair
        else {
            unreachable!()
        };
        let staged = r.finance.as_mut().unwrap().sync_pair_prepare(vid).unwrap();
        r.finance
            .as_mut()
            .unwrap()
            .sync_initialize(&staged)
            .unwrap();

        send(&mut r, prep(pair.clone())).unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_preview
            .as_ref()
            .unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string();
        send(
            &mut r,
            crate::ledger::Request::SyncConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let v = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_view
            .as_ref()
            .unwrap();
        assert_ne!(v["a"]["config"]["device"], v["b"]["config"]["device"]);
        assert_eq!(v["a"]["config"]["group"], v["b"]["config"]["group"]);
        let unchanged = v.clone();
        send(&mut r, prep(pair.clone())).unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_preview
            .as_ref()
            .unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string();
        send(
            &mut r,
            crate::ledger::Request::SyncConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert_eq!(
            *r.finance_result
                .as_ref()
                .unwrap()
                .sync_view
                .as_ref()
                .unwrap(),
            unchanged
        );

        send(
            &mut r,
            prep(C::Edit {
                target: "b".into(),
                object: None,
                text: Some("private native peer review".into()),
                resolve_conflict: false,
            }),
        )
        .unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_preview
            .as_ref()
            .unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string();
        send(
            &mut r,
            crate::ledger::Request::SyncConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let v = r
            .finance_result
            .as_ref()
            .unwrap()
            .sync_view
            .as_ref()
            .unwrap();
        assert_eq!(v["b"]["notes"].as_array().unwrap().len(), 1);
        assert!(v["a"]["notes"].as_array().unwrap().is_empty());
        send(
            &mut r,
            prep(C::Edit {
                target: "a".into(),
                object: None,
                text: Some("locked pending".into()),
                resolve_conflict: false,
            }),
        )
        .unwrap();
        assert!(r.sync_pending.is_some());
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::SyncView).unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .sync_view
                .as_ref()
                .unwrap()["b"]
                .is_null()
        );
        for op in [
            prep(pair),
            crate::ledger::Request::SyncConfirm {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::SyncConfirm {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
        ] {
            assert!(send(&mut r, op).unwrap_err().contains("只读"));
        }
        r.lock();
        assert!(r.sync_pending.is_none());
    }
    #[test]
    fn ai_actions_require_preview_tokens_checkbox_lock_and_readonly() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(&mut r, crate::ledger::Request::Open { create: true }).unwrap();
        let security = r.finance.as_mut().unwrap().securities().unwrap().remove(0);
        let selection = nanfeng_storage::identity_research::Selection {
            catalog: security.catalog.clone(),
            entity: security.instrument.clone(),
            thesis_id: "66666666666666666666666666666666".into(),
            branch: "main".into(),
        };
        let original = nanfeng_core::research::OriginalReport {
            archive_extraction: None,
            id: "77777777777777777777777777777777".into(),
            scope: nanfeng_core::research::ResearchScope {
                owner: p.user_id.clone(),
                catalog: security.catalog,
                entity: security.instrument,
            },
            canonical_source: nanfeng_core::research::SourceReference::Archive("synthetic".into()),
            published_ms: 1,
            collected_ms: 2,
            document: b"synthetic".to_vec(),
            document_sha256: nanfeng_core::research::bytes_hash(b"synthetic"),
        };
        use nanfeng_core::research::*;
        let e = ResearchEvidence {
            id: "88888888888888888888888888888888".into(),
            scope: original.scope.clone(),
            original_report_id: original.id.clone(),
            source: original.canonical_source.clone(),
            title: "synthetic".into(),
            author: "synthetic".into(),
            published_ms: 1,
            collected_ms: 3,
            applicable_from_ms: 1,
            applicable_to_ms: None,
            locator: EvidenceLocator {
                label: "whole".into(),
                byte_start: 0,
                byte_end: 9,
            },
            archive_text_reference: None,
            document: original.document.clone(),
            document_sha256: original.document_sha256.clone(),
            kind: EvidenceKind::PublicFact,
            extraction: ExtractionMethod::Manual,
            model: None,
            supersedes: None,
        };
        let c:ThesisCandidate=serde_json::from_value(serde_json::json!({"id":"99999999999999999999999999999999","scope":original.scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"synthetic","body":"synthetic","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":e.id,"fingerprint":fingerprint(&e)},"stance":"support"}],"author":{"kind":"human","user_id":p.user_id},"created_ms":4})).unwrap();
        for fact in [
            ResearchFact::Original(original.clone()),
            ResearchFact::Evidence(e),
            ResearchFact::Candidate(c.clone()),
        ] {
            send(
                &mut r,
                crate::ledger::Request::ResearchSave {
                    fact: Box::new(fact),
                    authorized: true,
                },
            )
            .unwrap();
        }
        send(
            &mut r,
            crate::ledger::Request::ResearchPrepare {
                candidate_id: c.id.clone(),
                reason: "human".into(),
            },
        )
        .unwrap();
        let token = r.research_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ResearchFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        use nanfeng_core::valuation::{OpportunityObservation, ValuationCandidate};
        let clock = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64
        };
        let research = r
            .finance
            .as_mut()
            .unwrap()
            .research_view(&selection, clock())
            .unwrap();
        let thesis = &research.report.publications[0];
        let e = research
            .facts
            .iter()
            .find_map(|f| {
                if let ResearchFact::Evidence(e) = f {
                    Some(e)
                } else {
                    None
                }
            })
            .unwrap();
        let now = clock();
        let mut vc:ValuationCandidate=serde_json::from_value(serde_json::json!({"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb1","scope":research.scope,"valuation_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb2","base_publication":null,"thesis":{"id":thesis.id,"fingerprint":fingerprint(thesis)},"financial_evidence":[{"evidence_id":e.id,"fingerprint":fingerprint(e)}],"applicability":"normalized_positive_non_financial","applicability_reason":"synthetic","currency":"USD","monetary_unit":"units","share_unit":"units","as_of_ms":now,"forecast_start_ms":now,"forecast_end_ms":now+31536000000_i64,"created_ms":now,"valid_until_ms":now+3600000,"scenarios":[{"fcff":"8","multiple":"8"},{"fcff":"10","multiple":"10"},{"fcff":"12","multiple":"12"}],"excess_cash":"20","interest_bearing_debt":"10","basic_shares":"10","incremental_dilution":"0","ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic"],"risks":["synthetic"],"author":{"kind":"human","user_id":p.user_id},"reason":"synthetic"})).unwrap();
        send(
            &mut r,
            crate::ledger::Request::ValuationCandidate {
                candidate: Box::new(vc.clone()),
                confirmed: true,
            },
        )
        .unwrap();

        send(
            &mut r,
            crate::ledger::Request::ValuationPrepare {
                candidate_id: vc.id.clone(),
                reason: "human".into(),
            },
        )
        .unwrap();
        let token = r.valuation_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::ValuationFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let valuation_id = r
            .finance_result
            .as_ref()
            .unwrap()
            .valuation_publication
            .as_ref()
            .unwrap()
            .id
            .clone();
        use nanfeng_storage::identity_ai::Command as C;
        let command = C::Create {
            valuation_id,
            mode: nanfeng_core::ai_routing::Mode::AutoStandard,
            risks: vec![],
            include_preparation: false,
            purpose: "synthetic".into(),
            budget: "3".parse().unwrap(),
            reservation: "1".parse().unwrap(),
            allow_private: true,
            external: None,
        };
        let prep = |c: C| crate::ledger::Request::AiPrepare {
            command: Box::new(c),
        };
        send(&mut r, crate::ledger::Request::AiView).unwrap();
        assert!(!r.workspace.as_mut().unwrap().read_preferences().unwrap().ai_execution_enabled);
        assert!(send(&mut r, prep(command.clone())).unwrap_err().contains("AI已关闭"));
        r.act(Request::SavePreferences { key:p.key(), expected_revision:0, feature_review:Default::default(), hide_financial_data:false, report_currency:None, ai_execution_enabled:true }).unwrap();
        send(&mut r, crate::ledger::Request::AiView).unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .ai_view
                .as_ref()
                .unwrap()
                .tasks
                .is_empty()
        );
        send(&mut r, prep(command.clone())).unwrap();
        let token = r.ai_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::AiConfirm {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        assert!(r.ai_pending.is_none());
        send(&mut r, prep(command.clone())).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::AiConfirm {
                    token: "wrong".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, prep(command.clone())).unwrap();
        let token = r.ai_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::AiConfirm {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .ai_view()
                .unwrap()
                .tasks
                .is_empty()
        );
        send(&mut r, prep(command.clone())).unwrap();
        let token = r.ai_pending.as_ref().unwrap().token.clone();
        let task = r.ai_pending.as_ref().unwrap().task_id.clone();
        send(
            &mut r,
            crate::ledger::Request::AiConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        send(
            &mut r,
            prep(C::Begin {
                task_id: task.clone(),
            }),
        )
        .unwrap();
        let token = r.ai_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::AiConfirm {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let view = r.finance.as_mut().unwrap().ai_view().unwrap();
        assert_eq!(view.tasks[0].stages[0].attempts.len(), 1);
        assert!(!view.tasks[0].formal_write_allowed && !view.tasks[0].real_api_called);
        send(
            &mut r,
            prep(C::Cancel {
                task_id: task.clone(),
                reason: "lock test".into(),
            }),
        )
        .unwrap();
        assert!(r.ai_pending.is_some());
        r.act(Request::SavePreferences { key:p.key(), expected_revision:1, feature_review:Default::default(), hide_financial_data:false, report_currency:None, ai_execution_enabled:false }).unwrap();
        assert!(r.ai_pending.is_none(), "switching AI off invalidates an unconfirmed candidate");
        send(&mut r, crate::ledger::Request::AiView).unwrap();
        assert!(send(&mut r, prep(C::Begin { task_id:task.clone() })).unwrap_err().contains("AI已关闭"));
        r.act(Request::SavePreferences { key:p.key(), expected_revision:2, feature_review:Default::default(), hide_financial_data:false, report_currency:None, ai_execution_enabled:true }).unwrap();
        send(&mut r, prep(C::Cancel { task_id:task, reason:"lock test".into() })).unwrap();
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::AiView).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        for op in [
            prep(command),
            crate::ledger::Request::AiConfirm {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::AiConfirm {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
        ] {
            assert!(send(&mut r, op).unwrap_err().contains("只读"));
        }
        r.lock();
        assert!(r.ai_pending.is_none());
    }
    #[test]
    fn valuation_publication_and_observation_tokens_readonly_lock() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        use nanfeng_core::research::fingerprint;
        let (selection, original, mut vc) = valuation_candidate(&mut r, &p);
        use nanfeng_core::valuation::OpportunityObservation;
        exercise_valuation_publication_tokens(&mut r, &p, &vc);
        let send = |r: &mut Runtime<Keys>, operation| send_finance(r, &p, operation);
        let publication = r
            .finance_result
            .as_ref()
            .unwrap()
            .valuation_publication
            .as_ref()
            .unwrap();
        let now = clock();
        let mut obs:OpportunityObservation=serde_json::from_value(serde_json::json!({"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb3","scope":vc.scope.clone(),"valuation":{"id":publication.id,"fingerprint":fingerprint(publication)},"recorded_ms":now,"observed_ms":now,"valid_until_ms":now+3600000,"price":null,"currency":"USD","price_evidence":null,"thesis_health":"unknown","evidence_quality":"unknown","latest_financials_processed":null,"cooldown_elapsed":null,"order_budget":null,"investable_cash":null,"minimum_cash_reserve":null,"liquidity_capacity":null,"portfolio_value":null,"position_value":null,"concentration_value":null,"position_limit":null,"concentration_limit":null,"assessment_reason":"synthetic","recorded_by":p.user_id})).unwrap();
        let op = |o: &OpportunityObservation| crate::ledger::Request::ValuationObservationPrepare {
            observation: Box::new(o.clone()),
        };
        send(&mut r, op(&obs)).unwrap();
        let token = r
            .valuation_observation_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::ValuationObservationFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(&mut r, op(&obs)).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::ValuationObservationFinish {
                    token: "wrong".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, op(&obs)).unwrap();
        let token = r
            .valuation_observation_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        send(
            &mut r,
            crate::ledger::Request::ValuationObservationFinish {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        let vs = nanfeng_storage::identity_valuation::Selection {
            catalog: selection.catalog.clone(),
            entity: selection.entity.clone(),
        };
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .valuation_view(&vs, clock())
                .unwrap()
                .reports
                .is_empty()
        );
        send(&mut r, op(&obs)).unwrap();
        let token = r
            .valuation_observation_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        send(
            &mut r,
            crate::ledger::Request::ValuationObservationFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        vc.id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb4".into();
        vc.valuation_id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb5".into();
        vc.created_ms = clock();
        send(
            &mut r,
            crate::ledger::Request::ValuationCandidate {
                candidate: Box::new(vc.clone()),
                confirmed: true,
            },
        )
        .unwrap();
        send(
            &mut r,
            crate::ledger::Request::ValuationPrepare {
                candidate_id: vc.id.clone(),
                reason: "lock".into(),
            },
        )
        .unwrap();
        obs.id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb6".into();
        obs.recorded_ms = clock();
        obs.observed_ms = obs.recorded_ms;
        send(&mut r, op(&obs)).unwrap();
        assert!(r.valuation_pending.is_some() && r.valuation_observation_pending.is_some());
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::ResearchView { selection }).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        send(
            &mut r,
            crate::ledger::Request::ValuationView { selection: vs },
        )
        .unwrap();
        for operation in [
            crate::ledger::Request::ValuationCandidate {
                candidate: Box::new(vc),
                confirmed: true,
            },
            crate::ledger::Request::ValuationPrepare {
                candidate_id: "deny".into(),
                reason: "deny".into(),
            },
            crate::ledger::Request::ValuationFinish {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::ValuationFinish {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
            crate::ledger::Request::ValuationObservationPrepare {
                observation: Box::new(obs),
            },
            crate::ledger::Request::ValuationObservationFinish {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::ValuationObservationFinish {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
            crate::ledger::Request::ResearchSave {
                fact: Box::new(nanfeng_core::research::ResearchFact::Original(original)),
                authorized: true,
            },
            crate::ledger::Request::ResearchPrepare {
                candidate_id: "deny".into(),
                reason: "deny".into(),
            },
            crate::ledger::Request::ResearchFinish {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
            crate::ledger::Request::ResearchFinish {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
            crate::ledger::Request::ResearchDecision {
                publication_id: "deny".into(),
                stage: nanfeng_core::research::DecisionStage::Plan,
                rationale: "deny".into(),
                context: "deny".into(),
                confirmed: true,
            },
        ] {
            assert!(send(&mut r, operation).unwrap_err().contains("只读"));
        }
        r.lock();
        assert!(r.research_pending.is_none());
        assert!(r.valuation_pending.is_none() && r.valuation_observation_pending.is_none());
    }
    #[test]
    fn local_fund_order_preview_cancel_lock_and_readonly_deny_publication() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let ledger = r.finance.as_mut().unwrap();
        let profile = ledger
            .configure_fund(
                nanfeng_core::fund_platforms::FundPlatform::Southern,
                true,
                "fixture".into(),
                true,
                100,
            )
            .unwrap();
        let file=ledger.archive_fund(&profile.id,"fixture.json".into(),br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(),true,170).unwrap();
        ledger
            .confirm_fund(&file.id, &file.raw_sha256, true, 180)
            .unwrap();
        let draft = nanfeng_storage::identity_fund_orders::Draft {
            distribution_ref: None,
            corrects: None,
            statement_id: file.id,
            kind: nanfeng_core::fund_orders::FundOrderKind::Subscribe,
            currency: "CNY".into(),
            amount: Some("20".parse().unwrap()),
            shares: None,
            order_ms: 100,
            estimate: None,
            estimate_ms: None,
            reason: "explicit local only".into(),
        };
        send(
            &mut r,
            crate::ledger::Request::FundOrderPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_order_pending.as_ref().unwrap().id().to_string();
        send(
            &mut r,
            crate::ledger::Request::FundOrderFinish {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .fund_orders_view
                .as_ref()
                .unwrap()
                .rows
                .is_empty()
        );
        send(
            &mut r,
            crate::ledger::Request::FundOrderPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_order_pending.as_ref().unwrap().id().to_string();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FundOrderFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::FundOrderPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_order_pending.as_ref().unwrap().id().to_string();
        send(
            &mut r,
            crate::ledger::Request::FundOrderFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .fund_orders_view
                .as_ref()
                .unwrap()
                .rows
                .len(),
            1
        );
        send(
            &mut r,
            crate::ledger::Request::FundOrderPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let order_id = r
            .finance
            .as_mut()
            .unwrap()
            .fund_order_view(nanfeng_core::fund_orders::MAX_TIME_MS)
            .unwrap()
            .rows[0]
            .candidate
            .id
            .clone();
        let termination_draft = nanfeng_storage::identity_fund_orders::TerminationDraft {
            order_id,
            kind: nanfeng_core::fund_orders::TerminationKind::LocalWithdrawal,
            reason: "synthetic withdrawal".into(),
            effective_ms: 185,
            source_file: None,
        };
        send(
            &mut r,
            crate::ledger::Request::FundTerminationPrepare {
                draft: termination_draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_order_pending.as_ref().unwrap().id().to_string();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FundOrderFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::FundTerminationPrepare {
                draft: termination_draft.clone(),
            },
        )
        .unwrap();
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::FundOrdersView).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        let holdings = &r.finance_result.as_ref().unwrap().fund_orders_view.as_ref().unwrap().holdings;
        assert_eq!(holdings.len(), 1);
        assert_eq!(holdings[0].pending_orders, 1);
        assert!(matches!(holdings[0].projection, nanfeng_core::fund_position_projection::FundPositionProjectionResult::Unknown { .. }));
        if let Ok(path) = std::env::var("NANFENG_FUND_HOLDINGS_NATIVE_SNAPSHOT") {
            std::fs::write(path, serde_json::to_vec(r.finance_result.as_ref().unwrap()).unwrap()).unwrap();
        }
        for operation in [
            crate::ledger::Request::FundTerminationPrepare {
                draft: termination_draft,
            },
            crate::ledger::Request::FundTerminationArchive {
                order_id: "deny".into(),
                name: "deny".into(),
                raw: vec![],
                authorized: true,
            },
            crate::ledger::Request::FundOrderPrepare { draft },
            crate::ledger::Request::FundConfirmationArchive {
                order_id: "deny".into(),
                name: "deny".into(),
                raw: vec![],
                authorized: true,
            },
            crate::ledger::Request::FundConfirmationPrepare {
                file_id: "deny".into(),
            },
            crate::ledger::Request::FundOrderFinish {
                token: "deny".into(),
                publish: false,
                confirmed: false,
            },
        ] {
            assert!(send(&mut r, operation).is_err())
        }
        r.lock();
        assert!(r.fund_order_pending.is_none());
    }
    #[test]
    fn explicit_fund_account_configuration_invalidates_preview_and_recovery_is_readonly() {
        use crate::ledger::Request as F;
        use nanfeng_core::fund_platforms::FundPlatform as P;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let configure = |label: &str| F::FundAccountConfigure {
            platform: P::Southern,
            account_id: None,
            label: label.into(),
            enabled: true,
            reason: "explicit account".into(),
            confirmed: true,
        };
        send(&mut r, configure("A")).unwrap();
        let a = r
            .finance_result
            .as_ref()
            .unwrap()
            .fund_view
            .as_ref()
            .unwrap()
            .accounts[0]
            .profile
            .clone();
        send(&mut r,F::FundArchive{profile_id:a.id.clone(),name:"source.json".into(),raw:br#"{"version":1,"fund_code":"SAME","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic"}"#.to_vec(),authorized:true}).unwrap();
        let file = r
            .finance_result
            .as_ref()
            .unwrap()
            .fund_file
            .as_ref()
            .unwrap()
            .id
            .clone();
        send(
            &mut r,
            F::FundPrepare {
                file_id: file.clone(),
            },
        )
        .unwrap();
        let token = r.fund_pending.as_ref().unwrap().0.token.clone();
        send(&mut r, configure("B")).unwrap();
        assert!(r.fund_pending.is_none());
        assert!(
            send(
                &mut r,
                F::FundConfirm {
                    token,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, F::FundPrepare { file_id: file }).unwrap();
        let token = r.fund_pending.as_ref().unwrap().0.token.clone();
        send(
            &mut r,
            F::FundConfirm {
                token,
                confirmed: true,
            },
        )
        .unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .fund_receipt
                .as_ref()
                .unwrap()
                .report
                .snapshot
                .account,
            a.account_reference
        );
        let snapshot = r
            .finance_result
            .as_ref()
            .unwrap()
            .fund_receipt
            .as_ref()
            .unwrap()
            .report
            .snapshot
            .clone();
        let listing = r
            .finance
            .as_mut()
            .unwrap()
            .typed_decision_listings(&snapshot.catalog)
            .unwrap()
            .into_iter()
            .find(|listing| listing.instrument == snapshot.fund)
            .unwrap();
        assert_eq!(listing.venue, "FUND");
        assert_eq!(listing.currency, "CNY");
        assert_eq!(listing.timezone, "Asia/Shanghai");
        send(&mut r, F::SummaryScopeView).unwrap();
        let group = r
            .finance_result
            .as_ref()
            .unwrap()
            .summary_scope_inventory
            .as_ref()
            .unwrap()
            .groups[0]
            .group
            .id
            .clone();
        let draft = nanfeng_storage::fund_portfolio::Draft {
            label: "explicit A scope".into(),
            cash_accounts: vec![],
            groups: vec![group],
            reason: "account and share class checked".into(),
        };
        send(
            &mut r,
            F::SummaryScopePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let old = r.fund_scope_pending.as_ref().unwrap().id.clone();
        send(&mut r, F::FundCancel).unwrap();
        assert!(r.fund_scope_pending.is_none());
        assert!(
            send(
                &mut r,
                F::SummaryScopeFinish {
                    token: old,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::SummaryScopePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_scope_pending.as_ref().unwrap().id.clone();
        assert!(
            send(
                &mut r,
                F::SummaryScopeFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::SummaryScopePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_scope_pending.as_ref().unwrap().id.clone();
        send(
            &mut r,
            F::SummaryScopeFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let scope = r
            .finance_result
            .as_ref()
            .unwrap()
            .summary_scope
            .as_ref()
            .unwrap()
            .id
            .clone();
        send(
            &mut r,
            F::SummaryRead {
                query: nanfeng_storage::financial_summary::Query {
                    currency: "CNY".into(),
                    at_ms: 200,
                    known_ms: 0,
                    market_offset: 480,
                    market_max_age: 86400000,
                    fx_max_age: 86400000,
                    valuation_policy:
                        nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,
                    fund_scope: Some(nanfeng_storage::financial_summary::FundScopeQuery {
                        id: scope.clone(),
                        nav_max_age_ms: 86400000,
                    }),
                },
            },
        )
        .unwrap();
        let report = r
            .finance_result
            .as_ref()
            .unwrap()
            .summary
            .as_ref()
            .unwrap()
            .clone();
        assert_eq!(
            report.query.valuation_policy,
            nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3
        );
        assert_eq!(report.fund_portfolio.as_ref().unwrap().scope.id, scope);
        send(
            &mut r,
            F::SummaryFreeze {
                query: report.query,
                expected: report.fingerprint,
                expected_net_worth: None,
                confirmed: true,
            },
        )
        .unwrap();

        r.finance_workspace = Some("11111111111111111111111111111111".into());
        assert!(send(&mut r, configure("readonly")).is_err());
        assert!(
            send(
                &mut r,
                F::SummaryScopePrepare {
                    draft: draft.clone()
                }
            )
            .is_err()
        );
        assert!(
            send(
                &mut r,
                F::SummaryScopeFinish {
                    token: "deny".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, F::SummaryScopeView).unwrap();
        send(&mut r, F::FundView).unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .fund_view
                .as_ref()
                .unwrap()
                .accounts
                .len(),
            2
        );
        r.lock();
        assert!(send(&mut r, configure("after identity closed")).is_err());
    }
    #[test]
    fn fund_original_link_uses_authenticated_facade_and_reopens() {
        use nanfeng_core::research::*;
        use crate::ledger::Request as F;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation) });
        send(&mut r, F::FundView).unwrap();
        let security = r.finance.as_mut().unwrap().securities().unwrap().remove(0);
        let document = b"synthetic original fund statement; not official".to_vec();
        let original = OriginalReport { id: "00000000000000000000000000000099".into(), scope: ResearchScope { owner: p.user_id.clone(), catalog: security.catalog, entity: security.instrument }, canonical_source: SourceReference::Archive("synthetic-fund.txt".into()), published_ms: 10, collected_ms: 20, document_sha256: bytes_hash(&document), document, archive_extraction: None };
        send(&mut r, F::ResearchSave { fact: Box::new(ResearchFact::Original(original.clone())), authorized: true }).unwrap();
        send(&mut r, F::FundAccountConfigure { platform: nanfeng_core::fund_platforms::FundPlatform::Southern, account_id: None, label: "isolated native fund".into(), enabled: true, reason: "local review".into(), confirmed: true }).unwrap();
        let profile = r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        send(&mut r, F::FundOriginals { profile_id: profile.id.clone(), offset: 0 }).unwrap();
        let page = r.finance_result.as_ref().unwrap().fund_originals.as_ref().unwrap();
        assert_eq!(page.rows.len(), 1); assert_eq!(page.rows[0].id, original.id);
        send(&mut r, F::FundOriginalCandidate { profile_id: profile.id.clone(), original_id: original.id.clone() }).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref().unwrap(), &original);
        let raw = serde_json::to_vec(&serde_json::json!({"version":3,"source_method":"manual_transcription","fund_code":"NATIVE","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"本人抄录：synthetic", "original_reference":{"original_id":original.id,"original_sha256":original.document_sha256,"account_reference":profile.account_reference,"locator":"line 1","reviewed":true}})).unwrap();
        send(&mut r, F::FundArchive { profile_id: profile.id, name: "linked.json".into(), raw, authorized: true }).unwrap();
        let file = r.finance_result.as_ref().unwrap().fund_file.as_ref().unwrap().clone();
        send(&mut r, F::FundPrepare { file_id: file.id.clone() }).unwrap();
        let token = r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();
        send(&mut r, F::FundOriginal { file_id: file.id.clone() }).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref().unwrap(), &original);
        // A source read must preserve the existing preview token.
        send(&mut r, F::FundConfirm { token, confirmed: true }).unwrap();
        assert!(r.finance_result.as_ref().unwrap().fund_receipt.is_some());
        let view = serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap();
        r.lock();
        r.act(Request::Offline { key: p.key() }).unwrap();
        send(&mut r, F::FundView).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap(), view);
        send(&mut r, F::FundOriginal { file_id: file.id }).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref().unwrap(), &original);
        if let Ok(path) = std::env::var("NANFENG_FUND_ORIGINAL_SNAPSHOT") {
            std::fs::write(path, serde_json::to_vec_pretty(&serde_json::json!({"fund_view":view,"original":original})).unwrap()).unwrap();
        }
    }
    #[test]
    fn fund_history_native_over_thirty_exact_old_prepare_reopen_and_readonly() {
        use crate::ledger::Request as F;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key:p.key(), access_id:r.access_id.clone(), operation:Box::new(operation) });
        send(&mut r,F::FundAccountConfigure {platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,label:"isolated history".into(),enabled:true,reason:"synthetic source history".into(),confirmed:true}).unwrap();
        let profile=r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        let mut old=None;
        let mut unconfirmed=None;
        let mut receipt=None;
        for i in 0..65 {
            let raw=serde_json::to_vec(&serde_json::json!({"version":1,"fund_code":"NATIVEHISTORY","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":format!("isolated native source {i}")})).unwrap();
            send(&mut r,F::FundArchive {profile_id:profile.id.clone(),name:format!("native-history-{i}.json"),raw,authorized:true}).unwrap();
            if i==1 { unconfirmed=Some(r.finance_result.as_ref().unwrap().fund_file.as_ref().unwrap().clone()); }
            if i==0 {
                let file=r.finance_result.as_ref().unwrap().fund_file.as_ref().unwrap().clone();
                send(&mut r,F::FundPrepare {file_id:file.id.clone()}).unwrap();
                let token=r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();
                send(&mut r,F::FundConfirm {token,confirmed:true}).unwrap();
                receipt=Some(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_receipt.as_ref().unwrap()).unwrap());
                old=Some(file);
            }
        }
        let old=old.unwrap();
        send(&mut r,F::FundView).unwrap();
        let first=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap();
        let cursor=first["next_cursor"].as_str().unwrap().to_string();
        send(&mut r,F::FundHistoryPage {before:Some(cursor.clone())}).unwrap();
        let second=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap();
        send(&mut r,F::FundHistoryPage {before:Some(second["next_cursor"].as_str().unwrap().into())}).unwrap();
        let third=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap();
        assert_eq!(first["files"].as_array().unwrap().len(),30);
        assert_eq!(second["files"].as_array().unwrap().len(),30);
        assert_eq!(third["files"].as_array().unwrap().len(),5);
        assert!(third["next_cursor"].is_null());
        let unconfirmed=unconfirmed.unwrap();
        send(&mut r,F::FundArchive {profile_id:profile.id.clone(),name:"later-insert.json".into(),raw:b"late synthetic invalid source".to_vec(),authorized:true}).unwrap();
        send(&mut r,F::FundPrepare {file_id:unconfirmed.id.clone()}).unwrap();
        let token=r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();
        send(&mut r,F::FundConfirm {token,confirmed:true}).unwrap();
        send(&mut r,F::FundFileById {file_id:unconfirmed.id}).unwrap();
        assert!(r.finance_result.as_ref().unwrap().fund_lookup.as_ref().unwrap().item.as_ref().unwrap().receipt.is_some());
        send(&mut r,F::FundPrepare {file_id:old.id.clone()}).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().file.raw,old.raw);
        send(&mut r,F::FundCancel).unwrap();
        assert!(send(&mut r,F::FundHistoryPage {before:Some("foreign-cursor".into())}).is_err());
        r.lock();
        assert!(send(&mut r,F::FundFileById {file_id:old.id.clone()}).is_err());
        r.act(Request::Offline {key:p.key()}).unwrap();
        send(&mut r,F::FundFileMatch {profile_id:profile.id.clone(),raw:old.raw.clone()}).unwrap();
        let lookup=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_lookup.as_ref().unwrap()).unwrap();
        assert_eq!(lookup["item"]["receipt"],receipt.unwrap());
        assert!(send(&mut r,F::FundFileMatch {profile_id:"foreign-profile".into(),raw:old.raw.clone()}).is_err());
        r.finance_workspace=Some("11111111111111111111111111111111".into());
        send(&mut r,F::FundHistoryPage {before:Some(cursor)}).unwrap();
        send(&mut r,F::FundFileById {file_id:old.id.clone()}).unwrap();
        assert!(send(&mut r,F::FundPrepare {file_id:old.id.clone()}).is_err());
        assert!(send(&mut r,F::FundArchive {profile_id:profile.id,raw:old.raw,name:"readonly.json".into(),authorized:true}).is_err());
        if let Ok(path)=std::env::var("NANFENG_FUND_HISTORY_SNAPSHOT") {
            std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({"first":first,"second":second,"third":third,"lookup":lookup})).unwrap()).unwrap();
        }
    }
    #[test]
    fn fund_source_cost_native_confirm_lock_and_exact_reopen() {
        use crate::ledger::Request as F;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance {key:p.key(),access_id:r.access_id.clone(),operation:Box::new(operation)});
        send(&mut r,F::FundAccountConfigure {platform:nanfeng_core::fund_platforms::FundPlatform::Southern,
            account_id:None,label:"isolated source cost".into(),enabled:true,reason:"synthetic cost evidence".into(),confirmed:true}).unwrap();
        let profile = r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        let raw = serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription",
            "fund_code":"NATIVECOST","currency":"CNY","scope":"single_fund_position",
            "shares":"10","nav":"2","book_cost":"17.5","cost_basis":"remaining_book_cost",
            "as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed",
            "source":"synthetic page 1 remaining cost column"})).unwrap();
        send(&mut r,F::FundArchive {profile_id:profile.id,name:"source-cost.json".into(),raw:raw.clone(),authorized:true}).unwrap();
        let file = r.finance_result.as_ref().unwrap().fund_file.as_ref().unwrap().clone();
        assert!(file.issues.is_empty());
        send(&mut r,F::FundPrepare {file_id:file.id.clone()}).unwrap();
        let token = r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();
        send(&mut r,F::FundConfirm {token,confirmed:true}).unwrap();
        let receipt = serde_json::to_vec(r.finance_result.as_ref().unwrap().fund_receipt.as_ref().unwrap()).unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&receipt).unwrap()["report"]["snapshot"]["book_cost"],"17.5");
        r.lock();
        assert!(send(&mut r,F::FundFileById {file_id:file.id.clone()}).is_err());
        r.act(Request::Offline {key:p.key()}).unwrap();
        send(&mut r,F::FundFileById {file_id:file.id}).unwrap();
        let item = r.finance_result.as_ref().unwrap().fund_lookup.as_ref().unwrap().item.as_ref().unwrap();
        assert_eq!(item.file.raw,raw);
        assert_eq!(serde_json::to_vec(item.receipt.as_ref().unwrap()).unwrap(),receipt);
        let view = serde_json::to_value(r.finance_result.as_ref().unwrap().fund_lookup.as_ref().unwrap()).unwrap();
        if let Ok(path) = std::env::var("NANFENG_FUND_COST_SNAPSHOT") {
            std::fs::write(path,serde_json::to_vec_pretty(&view).unwrap()).unwrap();
        }
    }

    #[test]
    fn fund_original_upload_is_scoped_to_confirmed_identity_and_preserves_finance() {
        use nanfeng_core::research::*;
        use crate::ledger::Request as F;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation) });
        send(&mut r, F::FundAccountConfigure { platform: nanfeng_core::fund_platforms::FundPlatform::Southern, account_id: None, label: "isolated original upload".into(), enabled: true, reason: "local review".into(), confirmed: true }).unwrap();
        let profile = r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        assert!(send(&mut r, F::FundOriginalScope { profile_id: profile.id.clone(), file_id: "missing".into() }).is_err());
        let raw = br#"{"version":2,"source_method":"manual_transcription","fund_code":"UPLOAD","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic local statement"}"#.to_vec();
        send(&mut r, F::FundArchive { profile_id: profile.id.clone(), name: "upload-source.json".into(), raw, authorized: true }).unwrap();
        let file = r.finance_result.as_ref().unwrap().fund_file.as_ref().unwrap().clone();
        assert!(send(&mut r, F::FundOriginalScope { profile_id: profile.id.clone(), file_id: file.id.clone() }).is_err());
        send(&mut r, F::FundPrepare { file_id: file.id.clone() }).unwrap();
        let token = r.finance_result.as_ref().unwrap().fund_preview.as_ref().unwrap().token.clone();
        send(&mut r, F::FundConfirm { token, confirmed: true }).unwrap();
        let view = serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap();
        send(&mut r, F::FundOriginalScope { profile_id: profile.id.clone(), file_id: file.id.clone() }).unwrap();
        let scope = r.finance_result.as_ref().unwrap().fund_original_scope.as_ref().unwrap().clone();
        let document = b"synthetic uploaded original; no official claim".to_vec();
        let original = OriginalReport { id: "00000000000000000000000000000098".into(), scope, canonical_source: SourceReference::Archive("upload.txt".into()), published_ms: 10, collected_ms: 20, document_sha256: bytes_hash(&document), document, archive_extraction: None };
        let upload = |original: OriginalReport, authorized| F::FundOriginalArchive { profile_id: profile.id.clone(), file_id: file.id.clone(), original: Box::new(original), authorized };
        assert!(send(&mut r, upload(original.clone(), false)).is_err());
        let mut wrong = original.clone(); wrong.scope.owner = "00000000000000000000000000000097".into();
        assert!(send(&mut r, upload(wrong, true)).is_err());
        send(&mut r, upload(original.clone(), true)).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref().unwrap(), &original);
        send(&mut r, upload(original.clone(), true)).unwrap();
        let mut changed = original.clone(); changed.document[0] = b'X'; changed.document_sha256 = bytes_hash(&changed.document);
        assert!(send(&mut r, upload(changed, true)).is_err());
        send(&mut r, F::FundView).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap(), view);
        r.lock(); r.act(Request::Offline { key: p.key() }).unwrap();
        send(&mut r, F::FundOriginalCandidate { profile_id: profile.id.clone(), original_id: original.id.clone() }).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_original.as_ref().unwrap(), &original);
        if let Ok(path) = std::env::var("NANFENG_FUND_UPLOAD_SNAPSHOT") {
            std::fs::write(path, serde_json::to_vec_pretty(&serde_json::json!({"fund_view":view,"original":original})).unwrap()).unwrap();
        }
    }

    #[test]
    fn fresh_fund_account_original_uses_authenticated_facade_without_a_fund_identity() {
        use crate::ledger::Request as F;
        use nanfeng_core::research::{bytes_hash,SourceReference};
        use nanfeng_storage::fund_account_originals::Original;
        let (_temp,mut r,p)=runtime();r.mode="offline".into();
        let send=|r:&mut Runtime<Keys>,operation:F|r.act(Request::Finance{key:p.key(),access_id:r.access_id.clone(),operation:Box::new(operation)});
        send(&mut r,F::FundAccountConfigure{platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,label:"brand new original account".into(),enabled:true,reason:"local reviewed".into(),confirmed:true}).unwrap();
        let profile=r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        assert!(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().files.is_empty());
        let view=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap();
        send(&mut r,F::FundAccountOriginalScope{profile_id:profile.id.clone()}).unwrap();
        let scope=r.finance_result.as_ref().unwrap().fund_account_original_scope.as_ref().unwrap().clone();
        let document=b"first original from a genuinely new synthetic account".to_vec();
        let original=Original{id:"00000000000000000000000000000094".into(),scope,canonical_source:SourceReference::Archive("fresh.txt".into()),published_ms:10,collected_ms:20,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        let upload=|o:Original,authorized|F::FundAccountOriginalArchive{profile_id:profile.id.clone(),original:Box::new(o),authorized};
        assert!(send(&mut r,upload(original.clone(),false)).is_err());
        send(&mut r,upload(original.clone(),true)).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_account_original.as_ref().unwrap(),&original);
        send(&mut r,upload(original.clone(),true)).unwrap();
        let mut changed=original.clone();changed.document.push(b'!');changed.document_sha256=bytes_hash(&changed.document);
        assert!(send(&mut r,upload(changed,true)).is_err());
        send(&mut r,F::FundView).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap()).unwrap(),view);
        r.lock();r.act(Request::Offline{key:p.key()}).unwrap();
        send(&mut r,F::FundOriginalCandidate{profile_id:profile.id.clone(),original_id:original.id.clone()}).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().fund_account_original.as_ref().unwrap(),&original);
        send(&mut r,F::FundOriginals{profile_id:profile.id.clone(),offset:0}).unwrap();
        let page=r.finance_result.as_ref().unwrap().fund_originals.as_ref().unwrap();
        if let Ok(path)=std::env::var("NANFENG_FUND_ACCOUNT_ORIGINAL_SNAPSHOT"){std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({"fund_view":view,"original":original,"page":page})).unwrap()).unwrap();}
    }
    #[test]
    fn account_cash_native_confirmation_history_and_lock_are_enforced() {
        eprintln!("cash contract sizes: identity Request={} finance Request={} Runtime={} finance Response={}",std::mem::size_of::<Request>(),std::mem::size_of::<crate::ledger::Request>(),std::mem::size_of::<Runtime<Keys>>(),std::mem::size_of::<crate::ledger::Response>());
        std::thread::Builder::new().name("account-cash-native-contract".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(account_cash_native_confirmation_history_and_lock_body).unwrap().join().unwrap();
    }
    #[test]
    fn pending_source_native_identity_integer_text_and_recovery_contract() {
        std::thread::Builder::new().name("pending-source-native-contract".into()).stack_size(8*1024*1024)
            .spawn(pending_source_native_contract_body).unwrap().join().unwrap();
    }
    fn pending_source_native_contract_body() {
        use crate::ledger::Request as F;
        use nanfeng_storage::{fund_account_originals::Original,fund_pending_source::Draft,identity_fund_orders::{Draft as OrderDraft,Preview as OrderPreview}};
        use nanfeng_core::{research::{bytes_hash,SourceReference},cash_reconciliation::Reconciliation,fund_orders::FundOrderKind};
        let (temp,mut r,p)=runtime();r.mode="offline".into();
        let send=|r:&mut Runtime<Keys>,operation:F|r.act(Request::Finance{key:p.key(),access_id:r.access_id.clone(),operation:Box::new(operation)});
        send(&mut r,F::FundAccountConfigure{platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,label:"synthetic pending source".into(),enabled:true,reason:"person reviewed".into(),confirmed:true}).unwrap();
        let profile=r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"PEND001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","book_cost":"17.5","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"synthetic native statement"})).unwrap();
        let ledger=r.finance.as_mut().unwrap();
        let file=ledger.archive_fund(&profile.id,"synthetic.json".into(),raw,true,clock()).unwrap();assert!(file.issues.is_empty());
        ledger.confirm_fund(&file.id,&file.raw_sha256,true,clock()).unwrap();
        let order=ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:file.id,kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("100".parse().unwrap()),shares:None,order_ms:160,estimate:Some("999".parse().unwrap()),estimate_ms:Some(165),reason:"person entered request".into()},clock()).unwrap();
        let OrderPreview::Candidate(candidate)=&order else{panic!("candidate")};let order_id=candidate.order.id.clone();
        ledger.finish_fund_order_preview(&order,true,clock()).unwrap();
        let document=b"synthetic pending subscription REQUEST CNY 99.5 at 180".to_vec();
        let original=Original{id:"00000000000000000000000000000092".into(),scope:ledger.fund_account_original_scope(&profile.id).unwrap(),canonical_source:SourceReference::Archive("pending-native.txt".into()),published_ms:180,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        send(&mut r,F::FundAccountOriginalArchive{profile_id:profile.id.clone(),original:Box::new(original.clone()),authorized:true}).unwrap();
        let draft=Draft{profile_id:profile.id.clone(),account:profile.account_reference.clone(),account_reference:profile.account_reference.clone(),original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),currency:"CNY".into(),amount:Some("99.5".parse().unwrap()),cutoff_ms:Some(180),basis:"pending_subscribe_requested_amount".into(),locator:"page 1 pending requests".into(),mapping_reason:"person mapped exact source to request account".into()};
        send(&mut r,F::FundPendingSourcePrepare{draft}).unwrap();
        let preview=r.finance_result.as_ref().unwrap().fund_pending_source_preview.as_ref().unwrap().clone();
        assert_eq!(preview.comparison.comparison,Reconciliation::Difference{derived:"100".parse().unwrap(),stated:"99.5".parse().unwrap(),difference:"0.5".parse().unwrap()});
        let value=serde_json::to_value(&preview).unwrap();assert!(value["boundary"]["facts"].is_string());assert!(value["comparison"]["knowledge_end"].is_string());assert!(value["reviewed_ms"].is_string());
        let mut extreme=value.clone();extreme["boundary"]["facts"]="9223372036854775807".into();extreme["comparison"]["knowledge_end"]="9007199254740993".into();
        let request_json=serde_json::json!({"action":"fund_pending_source_confirm","preview":extreme,"confirmed":true});
        let parsed: F=serde_json::from_value(request_json.clone()).unwrap();assert!(send(&mut r,parsed).is_err());
        let mut numeric=request_json;numeric["preview"]["boundary"]["facts"]=9007199254740993_u64.into();assert!(serde_json::from_value::<F>(numeric).is_err());
        assert!(send(&mut r,F::FundPendingSourceConfirm{preview:Box::new(preview.clone()),confirmed:false}).is_err());
        send(&mut r,F::FundPendingSourceConfirm{preview:Box::new(preview.clone()),confirmed:true}).unwrap();
        let receipt=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_receipt.as_ref().unwrap()).unwrap();
        send(&mut r,F::FundPendingSourceById{profile_id:profile.id.clone(),account:profile.account_reference.clone(),id:preview.id.clone()}).unwrap();
        assert_eq!(serde_json::to_value(&r.finance_result.as_ref().unwrap().fund_pending_source_lookup.as_ref().unwrap().item.as_ref().unwrap().receipt).unwrap(),receipt);
        let lookup=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_lookup.as_ref().unwrap()).unwrap();
        send(&mut r,F::FundPendingSourceById{profile_id:profile.id.clone(),account:profile.account_reference.clone(),id:"0".repeat(32)}).unwrap();
        let absent=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_lookup.as_ref().unwrap()).unwrap();assert_eq!(absent,serde_json::json!({"complete":true,"item":null}));
        let foreign=F::FundPendingSourcePage{profile_id:profile.id.clone(),account:profile.account_reference.clone(),before:None};
        assert!(r.act(Request::Finance{key:p.key(),access_id:"foreign-session".into(),operation:Box::new(foreign)}).is_err());
        assert!(r.act(Request::Finance{key:"foreign-profile".into(),access_id:r.access_id.clone(),operation:Box::new(F::FundPendingSourceById{profile_id:profile.id.clone(),account:profile.account_reference.clone(),id:preview.id.clone()})}).is_err());
        r.lock();assert!(send(&mut r,F::FundPendingSourcePage{profile_id:profile.id.clone(),account:profile.account_reference.clone(),before:None}).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
        send(&mut r,F::FundPendingSourcePage{profile_id:profile.id.clone(),account:profile.account_reference.clone(),before:None}).unwrap();
        let ledger=r.finance.as_mut().unwrap();
        let raw=serde_json::to_vec(&serde_json::json!({"order_id":order_id,"shares":"50","value":"100","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
        let file=ledger.archive_fund_confirmation(&order_id,"late.json".into(),raw,true,clock()).unwrap();let cp=ledger.prepare_fund_confirmation(&file.id,clock()).unwrap();ledger.finish_fund_order_preview(&cp,true,clock()).unwrap();
        send(&mut r,F::FundPendingSourcePage{profile_id:profile.id.clone(),account:profile.account_reference.clone(),before:None}).unwrap();
        let item=&r.finance_result.as_ref().unwrap().fund_pending_source_page.as_ref().unwrap().rows[0];assert_eq!(serde_json::to_value(&item.receipt).unwrap(),receipt);assert_eq!(item.current.comparison,Reconciliation::Difference{derived:"0".parse().unwrap(),stated:"99.5".parse().unwrap(),difference:"-99.5".parse().unwrap()});
        let page=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_page.as_ref().unwrap()).unwrap();
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.runtime/g09-pending-native-dto.json"),serde_json::to_vec_pretty(&serde_json::json!({"preview":value,"receipt":receipt,"lookup":lookup,"absent":absent,"page":page,"original":original,"profile":profile})).unwrap()).unwrap();
        send(&mut r,F::FundAccountConfigure{platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:Some(profile.account_reference.clone()),label:"synthetic pending source".into(),enabled:true,reason:"independent new profile for history discovery".into(),confirmed:true}).unwrap();
        let current_profile=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_profile.as_ref().unwrap()).unwrap();
        assert_ne!(current_profile["id"],profile.id);
        let discovery=||F::FundPendingSourceProfiles{account:profile.account_reference.clone(),before:None};
        assert!(r.act(Request::Finance{key:p.key(),access_id:"foreign-session".into(),operation:Box::new(discovery())}).is_err());
        assert!(r.act(Request::Finance{key:"foreign-profile".into(),access_id:r.access_id.clone(),operation:Box::new(discovery())}).is_err());
        assert!(send(&mut r,F::FundPendingSourceProfiles{account:"0".repeat(32),before:None}).is_err());
        r.lock();assert!(send(&mut r,discovery()).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
        send(&mut r,discovery()).unwrap();
        let versions=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_profiles.as_ref().unwrap()).unwrap();
        assert_eq!(versions["rows"].as_array().unwrap().len(),1);assert_eq!(versions["rows"][0]["profile_id"],profile.id);
        assert!(versions["rows"][0]["configured_ms"].is_string());assert!(versions["rows"][0]["last_reviewed_ms"].is_string());
        assert!(send(&mut r,F::FundOriginalCandidate{profile_id:profile.id.clone(),original_id:preview.draft.original_id.clone()}).is_err());
        let history_original=||F::FundPendingSourceOriginal{profile_id:profile.id.clone(),account:profile.account_reference.clone(),id:preview.id.clone()};
        assert!(r.act(Request::Finance{key:p.key(),access_id:"foreign-session".into(),operation:Box::new(history_original())}).is_err());
        assert!(send(&mut r,F::FundPendingSourceOriginal{profile_id:current_profile["id"].as_str().unwrap().into(),account:profile.account_reference.clone(),id:preview.id.clone()}).is_err());
        send(&mut r,history_original()).unwrap();
        let old_original=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_account_original.as_ref().unwrap()).unwrap();assert_eq!(old_original,serde_json::to_value(&original).unwrap());
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.runtime/g09-pending-history-native-dto.json"),serde_json::to_vec_pretty(&serde_json::json!({"profiles":versions,"current_profile":current_profile,"old_profile":profile,"page":page,"lookup":lookup,"original":old_original})).unwrap()).unwrap();
        // Same FundAccount across configuration versions: declarations conflict independently of order projection.
        let new_profile=current_profile["id"].as_str().unwrap().to_string();
        let document=b"Independent pending subscription REQUEST CNY 101 at business cutoff 180".to_vec();
        let opposing=Original{id:"00000000000000000000000000000089".into(),scope:r.finance.as_mut().unwrap().fund_account_original_scope(&new_profile).unwrap(),canonical_source:SourceReference::Archive("pending-opposing-native.txt".into()),published_ms:180,collected_ms:210,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        send(&mut r,F::FundAccountOriginalArchive{profile_id:new_profile.clone(),original:Box::new(opposing.clone()),authorized:true}).unwrap();
        let mut opposing_draft=preview.draft.clone();opposing_draft.profile_id=new_profile;opposing_draft.original_id=opposing.id.clone();opposing_draft.original_sha256=opposing.document_sha256.clone();opposing_draft.amount=Some("101".parse().unwrap());
        send(&mut r,F::FundPendingSourcePrepare{draft:opposing_draft}).unwrap();
        let opposing_preview=r.finance_result.as_ref().unwrap().fund_pending_source_preview.as_ref().unwrap().clone();
        send(&mut r,F::FundPendingSourceConfirm{preview:Box::new(opposing_preview.clone()),confirmed:true}).unwrap();
        send(&mut r,F::FundPendingSourcePage{profile_id:profile.id.clone(),account:profile.account_reference.clone(),before:None}).unwrap();
        let conflict_page=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_page.as_ref().unwrap()).unwrap();
        let agreement=&conflict_page["rows"][0]["current_agreement"];assert_eq!(agreement["status"],"conflict");assert_eq!(agreement["source_count"],2);assert_eq!(agreement["amount_count"],2);assert!(agreement["known_ms"].is_string());assert_eq!(conflict_page["rows"][0]["receipt"],receipt);
        let conflict_fingerprint=agreement["input_fingerprint"].clone();
        send(&mut r,F::FundPendingSourceById{profile_id:profile.id.clone(),account:profile.account_reference.clone(),id:preview.id.clone()}).unwrap();
        let conflict_lookup=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_lookup.as_ref().unwrap()).unwrap();assert_eq!(conflict_lookup["item"]["current_agreement"]["input_fingerprint"],conflict_fingerprint);
        send(&mut r,discovery()).unwrap();let conflict_versions=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_profiles.as_ref().unwrap()).unwrap();
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.runtime/g09-pending-conflict-native-dto.json"),serde_json::to_vec_pretty(&serde_json::json!({"profiles":conflict_versions,"current_profile":current_profile,"old_profile":profile,"page":conflict_page,"lookup":conflict_lookup,"original":old_original,"opposing_original":opposing})).unwrap()).unwrap();
        // Explicit historical choices coexist. Evidence-current is never unique authority.
        use nanfeng_storage::fund_pending_source::adjudication::Draft as Choice;
        let choice=Choice{profile_id:profile.id.clone(),account:profile.account_reference.clone(),source_receipt_id:preview.id.clone(),reason:"本人核对旧配置精确原件，采用99.5声明；不写订单或现金".into()};
        send(&mut r,F::FundPendingAdjudicationPrepare{draft:choice.clone()}).unwrap();
        let choice_preview=r.finance_result.as_ref().unwrap().fund_pending_adjudication_preview.as_ref().unwrap().clone();
        assert_eq!(choice_preview.sources.len(),2);assert_eq!(choice_preview.original_id,original.id);
        let choice_value=serde_json::to_value(&choice_preview).unwrap();assert!(choice_value["prefix"]["sources"].is_string());assert!(choice_value["prefix"]["profiles"].is_string());assert!(choice_value["cutoff_ms"].is_string());
        let mut numeric=serde_json::json!({"action":"fund_pending_adjudication_confirm","preview":choice_value,"confirmed":true});numeric["preview"]["prefix"]["sources"]=9007199254740993_u64.into();assert!(serde_json::from_value::<F>(numeric).is_err());
        assert!(send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(choice_preview.clone()),confirmed:false}).is_err());
        let mut altered=choice_preview.clone();altered.amount="888".parse().unwrap();assert!(send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(altered),confirmed:true}).is_err());
        send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(choice_preview.clone()),confirmed:true}).unwrap();
        let choice_receipt=r.finance_result.as_ref().unwrap().fund_pending_adjudication_receipt.as_ref().unwrap().clone();
        send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(choice_preview.clone()),confirmed:true}).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_pending_adjudication_receipt.as_ref().unwrap(),&choice_receipt);
        let choice_read=||F::FundPendingAdjudicationById{account:profile.account_reference.clone(),id:choice_preview.id.clone()};
        assert!(r.act(Request::Finance{key:p.key(),access_id:"foreign-session".into(),operation:Box::new(choice_read())}).is_err());
        assert!(r.act(Request::Finance{key:"foreign-profile".into(),access_id:r.access_id.clone(),operation:Box::new(choice_read())}).is_err());
        r.lock();assert!(send(&mut r,choice_read()).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
        send(&mut r,choice_read()).unwrap();let choice_lookup=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_adjudication_lookup.as_ref().unwrap()).unwrap();assert_eq!(choice_lookup["item"]["current"]["status"],"evidence_current");assert_eq!(choice_lookup["item"]["current"]["agreement"]["status"],"conflict");
        send(&mut r,F::FundPendingAdjudicationById{account:profile.account_reference.clone(),id:"0".repeat(32)}).unwrap();let choice_absent=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_adjudication_lookup.as_ref().unwrap()).unwrap();assert_eq!(choice_absent,serde_json::json!({"complete":true,"item":null}));
        let opposing_choice=Choice{profile_id:opposing_preview.draft.profile_id.clone(),account:profile.account_reference.clone(),source_receipt_id:opposing_preview.id.clone(),reason:"本人另一独立选择101，不自动取代旧选择，不指定唯一权威".into()};
        send(&mut r,F::FundPendingAdjudicationPrepare{draft:opposing_choice}).unwrap();let cp=r.finance_result.as_ref().unwrap().fund_pending_adjudication_preview.as_ref().unwrap().clone();send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(cp),confirmed:true}).unwrap();
        let choice_page_request=||F::FundPendingAdjudicationPage{account:profile.account_reference.clone(),before:None};
        send(&mut r,choice_page_request()).unwrap();let choice_page=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_adjudication_page.as_ref().unwrap()).unwrap();assert_eq!(choice_page["rows"].as_array().unwrap().len(),2);for row in choice_page["rows"].as_array().unwrap(){assert_eq!(row["current"]["status"],"evidence_current");assert_eq!(row["current"]["agreement"]["status"],"conflict");}
        // A new equal declaration must stale both choices through this authenticated API too.
        let mut retry_choice=choice.clone();retry_choice.reason="unconfirmed review must reject new same-ms evidence".into();
        send(&mut r,F::FundPendingAdjudicationPrepare{draft:retry_choice}).unwrap();let stale_preview=r.finance_result.as_ref().unwrap().fund_pending_adjudication_preview.as_ref().unwrap().clone();
        let mut extra=opposing_preview.draft.clone();extra.locator="independent equal declaration new receipt".into();
        send(&mut r,F::FundPendingSourcePrepare{draft:extra}).unwrap();let extra_preview=r.finance_result.as_ref().unwrap().fund_pending_source_preview.as_ref().unwrap().clone();send(&mut r,F::FundPendingSourceConfirm{preview:Box::new(extra_preview),confirmed:true}).unwrap();
        assert!(send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(stale_preview.clone()),confirmed:true}).is_err());
        send(&mut r,F::FundPendingAdjudicationById{account:profile.account_reference.clone(),id:stale_preview.id}).unwrap();assert!(r.finance_result.as_ref().unwrap().fund_pending_adjudication_lookup.as_ref().unwrap().item.is_none());
        send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(choice_preview.clone()),confirmed:true}).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_pending_adjudication_receipt.as_ref().unwrap(),&choice_receipt);
        send(&mut r,choice_read()).unwrap();let stale_lookup=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_adjudication_lookup.as_ref().unwrap()).unwrap();assert_eq!(stale_lookup["item"]["current"]["status"],"stale");assert_eq!(stale_lookup["item"]["current"]["agreement"]["source_count"],3);assert_eq!(stale_lookup["item"]["receipt"],serde_json::to_value(&choice_receipt).unwrap());
        let restored_conflict_fingerprint=stale_lookup["item"]["current"]["agreement"]["input_fingerprint"].clone();assert_ne!(restored_conflict_fingerprint,conflict_fingerprint);
        send(&mut r,choice_page_request()).unwrap();let stale_page=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_adjudication_page.as_ref().unwrap()).unwrap();for row in stale_page["rows"].as_array().unwrap(){assert_eq!(row["current"]["status"],"stale");assert_eq!(row["current"]["agreement"]["status"],"conflict");}
        send(&mut r,discovery()).unwrap();let restored_conflict_versions=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_profiles.as_ref().unwrap()).unwrap();
        send(&mut r,F::FundPendingSourcePage{profile_id:profile.id.clone(),account:profile.account_reference.clone(),before:None}).unwrap();let stale_source_page=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_page.as_ref().unwrap()).unwrap();
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.runtime/g09-adjudication-native-dto.json"),serde_json::to_vec_pretty(&serde_json::json!({"preview":choice_preview,"receipt":choice_receipt,"lookup":choice_lookup,"absent":choice_absent,"page":choice_page,"stale_lookup":stale_lookup,"stale_page":stale_page,"stale_source_page":stale_source_page,"old_profile":profile,"current_profile":current_profile,"original":old_original,"opposing_original":opposing,"source_page":conflict_page,"source_lookup":conflict_lookup,"source_profiles":conflict_versions})).unwrap()).unwrap();
        let grant=r.cache.offline(&p.key()).unwrap();let backup=r.finance.as_mut().unwrap().backup_finance(&temp.path().join("pending-backup")).unwrap();let code=r.finance.as_mut().unwrap().reveal_recovery(&backup.id).unwrap();let recovered_root=r.finance_root.join("r");let now=clock();
        let (pending,review)=nanfeng_storage::financial_recovery::prepare(&recovered_root,&grant,&std::fs::read(backup.package_path).unwrap(),&code,now+1).unwrap();let (copy,workspace)=pending.confirm(&review.token,&grant,r.keys.clone(),now+2).unwrap();r.finance=Some(Box::new(copy));r.finance_workspace=Some(workspace.id.clone());
        send(&mut r,F::FundPendingSourceById{profile_id:profile.id.clone(),account:profile.account_reference.clone(),id:preview.id.clone()}).unwrap();assert!(r.finance_result.as_ref().unwrap().readonly);
        assert_eq!(serde_json::to_value(&r.finance_result.as_ref().unwrap().fund_pending_source_lookup.as_ref().unwrap().item.as_ref().unwrap().receipt).unwrap(),receipt);
        assert!(send(&mut r,F::FundPendingSourcePrepare{draft:preview.draft.clone()}).is_err());assert!(send(&mut r,F::FundPendingSourceConfirm{preview:Box::new(preview.clone()),confirmed:true}).is_err());
        r.finance=None;let copy=nanfeng_storage::financial_recovery::open(&recovered_root,&workspace.id,&grant,r.keys.clone(),clock()).unwrap();r.finance=Some(Box::new(copy));
        send(&mut r,choice_read()).unwrap();assert!(r.finance_result.as_ref().unwrap().readonly);let restored_choice=r.finance_result.as_ref().unwrap().fund_pending_adjudication_lookup.as_ref().unwrap().item.as_ref().unwrap();assert_eq!(restored_choice.receipt,choice_receipt);assert_eq!(restored_choice.current.status,"stale");assert_eq!(serde_json::to_value(&restored_choice.current.agreement.input_fingerprint).unwrap(),restored_conflict_fingerprint);
        send(&mut r,choice_page_request()).unwrap();assert_eq!(r.finance_result.as_ref().unwrap().fund_pending_adjudication_page.as_ref().unwrap().rows.len(),2);
        assert!(send(&mut r,F::FundPendingAdjudicationPrepare{draft:choice}).is_err());assert!(send(&mut r,F::FundPendingAdjudicationConfirm{preview:Box::new(choice_preview),confirmed:true}).is_err());
        send(&mut r,discovery()).unwrap();assert!(r.finance_result.as_ref().unwrap().readonly);
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_pending_source_profiles.as_ref().unwrap()).unwrap(),restored_conflict_versions);
        send(&mut r,history_original()).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_account_original.as_ref().unwrap()).unwrap(),old_original);
        send(&mut r,F::FundPendingSourcePage{profile_id:profile.id,account:profile.account_reference,before:None}).unwrap();assert!(r.finance_result.as_ref().unwrap().readonly);assert_eq!(serde_json::to_value(&r.finance_result.as_ref().unwrap().fund_pending_source_page.as_ref().unwrap().rows[0].receipt).unwrap(),receipt);
        let restored=serde_json::to_value(&r.finance_result.as_ref().unwrap().fund_pending_source_page.as_ref().unwrap().rows[0].current_agreement).unwrap();assert_eq!(restored["status"],"conflict");assert_eq!(restored["input_fingerprint"],restored_conflict_fingerprint);
    }
    fn account_cash_native_confirmation_history_and_lock_body() {
        use crate::ledger::Request as F;
        use nanfeng_storage::{ledger_workflow::Input,fund_account_originals::Original,fund_account_cash::Draft};
        use nanfeng_core::{research::{bytes_hash,SourceReference},cash_reconciliation::Reconciliation};
        let (_temp,mut r,p)=runtime();r.mode="offline".into();
        let step=std::cell::Cell::new(0);
        let send=|r:&mut Runtime<Keys>,operation:F|{let next=step.get()+1;step.set(next);eprintln!("cash native stage {next} enter");let result=r.act(Request::Finance{key:p.key(),access_id:r.access_id.clone(),operation:Box::new(operation)});eprintln!("cash native stage {next} exit ok={}",result.is_ok());result};
        send(&mut r,F::FundAccountConfigure{platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,label:"synthetic cash source".into(),enabled:true,reason:"local reviewed".into(),confirmed:true}).unwrap();
        let profile=r.finance_result.as_ref().unwrap().fund_view.as_ref().unwrap().accounts[0].profile.clone();
        send(&mut r,F::Preview{input:Input::Account{label:"synthetic CNY cash".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic opening source".into()},currency:Some("CNY".into()),listing:None}).unwrap();
        let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
        send(&mut r,F::Confirm{token}).unwrap();
        send(&mut r,F::Accounts).unwrap();
        let matches:Vec<_>=r.finance_result.as_ref().unwrap().accounts.iter()
            .filter(|a|a.label=="synthetic CNY cash" && a.currency=="CNY").collect();
        assert_eq!(matches.len(),1);
        let account=matches[0].id.clone();
        send(&mut r,F::FundAccountOriginalScope{profile_id:profile.id.clone()}).unwrap();
        let scope=r.finance_result.as_ref().unwrap().fund_account_original_scope.as_ref().unwrap().clone();
        let document=b"synthetic original settled cash CNY 999.75, not fund market value".to_vec();
        let original=Original{id:"00000000000000000000000000000093".into(),scope,canonical_source:SourceReference::Archive("cash-native.txt".into()),published_ms:10,collected_ms:20,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        send(&mut r,F::FundAccountOriginalArchive{profile_id:profile.id.clone(),original:Box::new(original.clone()),authorized:true}).unwrap();
        let cutoff=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64-1000;
        let draft=Draft{profile_id:profile.id,original_id:original.id.clone(),original_sha256:original.document_sha256.clone(),account_reference:profile.account_reference,cash_account:account.clone(),currency:"CNY".into(),amount:"999.75".parse().unwrap(),cutoff_ms:cutoff,basis:"settled_cash".into(),locator:"page 1 cash column".into(),mapping_reason:"person explicitly reviewed exact source to local cash account".into()};
        send(&mut r,F::FundAccountCashPrepare{draft}).unwrap();
        let preview=r.finance_result.as_ref().unwrap().fund_account_cash_preview.as_ref().unwrap().clone();
        assert_eq!(preview.comparison,Reconciliation::Difference{derived:"1000.25".parse().unwrap(),stated:"999.75".parse().unwrap(),difference:"0.5".parse().unwrap()});
        assert!(send(&mut r,F::FundAccountCashConfirm{preview:Box::new(preview.clone()),confirmed:false}).is_err());
        send(&mut r,F::FundAccountCashConfirm{preview:Box::new(preview.clone()),confirmed:true}).unwrap();
        let receipt=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_account_cash_receipt.as_ref().unwrap()).unwrap();
        send(&mut r,F::FundAccountCashPage{account:account.clone(),before:None}).unwrap();
        let page=serde_json::to_value(r.finance_result.as_ref().unwrap().fund_account_cash_page.as_ref().unwrap()).unwrap();
        assert_eq!(page["rows"][0]["receipt"],receipt);
        send(&mut r,F::FundAccountCashById{account:account.clone(),id:preview.id.clone()}).unwrap();
        let found=r.finance_result.as_ref().unwrap().fund_account_cash_lookup.as_ref().unwrap();
        assert!(found.complete);assert_eq!(serde_json::to_value(&found.item.as_ref().unwrap().receipt).unwrap(),receipt);
        send(&mut r,F::FundAccountCashById{account:account.clone(),id:"missing-cash-source".into()}).unwrap();
        let absent=r.finance_result.as_ref().unwrap().fund_account_cash_lookup.as_ref().unwrap();assert!(absent.complete&&absent.item.is_none());
        r.lock();assert!(send(&mut r,F::FundAccountCashPage{account:account.clone(),before:None}).is_err());
        r.act(Request::Offline{key:p.key()}).unwrap();
        send(&mut r,F::FundAccountCashPage{account,before:None}).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().fund_account_cash_page.as_ref().unwrap()).unwrap(),page);
        send(&mut r,F::Read{account:preview.draft.cash_account.clone()}).unwrap();
        if let Ok(path)=std::env::var("NANFENG_ACCOUNT_CASH_NATIVE_SNAPSHOT"){std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({"preview":preview,"receipt":receipt,"page":page,"original":original,"finance":r.finance_result})).unwrap()).unwrap()}
        assert!(r.act(Request::Finance{key:p.key(),access_id:"foreign-session".into(),operation:Box::new(F::FundAccountCashById{account:preview.draft.cash_account.clone(),id:preview.id.clone()})}).is_err());
        assert!(r.act(Request::Finance{key:"foreign-profile".into(),access_id:r.access_id.clone(),operation:Box::new(F::FundAccountCashPage{account:preview.draft.cash_account.clone(),before:None})}).is_err());
        send(&mut r,F::Preview{input:Input::Cash{account:preview.draft.cash_account.clone(),amount:"-0.5".parse().unwrap(),effective_ms:cutoff,order:1,evidence:"independent person reviewed omitted cash fact; synthetic".into()},currency:None,listing:None}).unwrap();
        let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
        send(&mut r,F::Confirm{token}).unwrap();
        send(&mut r,F::FundAccountCashById{account:preview.draft.cash_account.clone(),id:preview.id.clone()}).unwrap();
        let calibrated=r.finance_result.as_ref().unwrap().fund_account_cash_lookup.as_ref().unwrap().item.as_ref().unwrap();
        assert_eq!(serde_json::to_value(&calibrated.receipt).unwrap(),receipt);
        assert_eq!(calibrated.frozen.comparison,preview.comparison);
        assert_eq!(calibrated.current,Reconciliation::Matched{derived:"999.75".parse().unwrap()});
        let grant=r.cache.offline(&p.key()).unwrap();
        let backup=r.finance.as_mut().unwrap().backup_finance(&_temp.path().join("cash-backup")).unwrap();
        let code=r.finance.as_mut().unwrap().reveal_recovery(&backup.id).unwrap();
        let recovery_root=r.finance_root.join("r");let now=clock();
        let (pending,recovery_preview)=nanfeng_storage::financial_recovery::prepare(&recovery_root,&grant,&std::fs::read(backup.package_path).unwrap(),&code,now+1).unwrap();
        let (recovered,workspace)=pending.confirm(&recovery_preview.token,&grant,r.keys.clone(),now+2).unwrap();
        r.finance=Some(Box::new(recovered));r.finance_workspace=Some(workspace.id.clone());
        send(&mut r,F::FundAccountCashById{account:preview.draft.cash_account.clone(),id:preview.id.clone()}).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        assert_eq!(serde_json::to_value(&r.finance_result.as_ref().unwrap().fund_account_cash_lookup.as_ref().unwrap().item.as_ref().unwrap().receipt).unwrap(),receipt);
        assert!(send(&mut r,F::FundAccountCashPrepare{draft:preview.draft.clone()}).is_err());
        assert!(send(&mut r,F::FundAccountCashConfirm{preview:Box::new(preview.clone()),confirmed:true}).is_err());
        assert!(send(&mut r,F::Confirm{token:"readonly-cash-token".into()}).is_err());
        assert!(send(&mut r,F::Preview{input:Input::Cash{account:preview.draft.cash_account.clone(),amount:"1".parse().unwrap(),effective_ms:cutoff,order:2,evidence:"readonly must reject independent cash too".into()},currency:None,listing:None}).is_err());
        r.finance=None;
        let reopened=nanfeng_storage::financial_recovery::open(&recovery_root,&workspace.id,&grant,r.keys.clone(),clock()).unwrap();
        r.finance=Some(Box::new(reopened));
        send(&mut r,F::FundAccountCashPage{account:preview.draft.cash_account.clone(),before:None}).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        assert_eq!(serde_json::to_value(&r.finance_result.as_ref().unwrap().fund_account_cash_page.as_ref().unwrap().rows[0].receipt).unwrap(),receipt);
    }
    #[test]
    fn fund_identity_confirmation_lifecycle_and_readonly_are_enforced() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(&mut r, crate::ledger::Request::FundView).unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .fund_view
                .as_ref()
                .unwrap()
                .platforms
                .iter()
                .all(|p| !p.configured && !p.enabled)
        );
        send(
            &mut r,
            crate::ledger::Request::FundConfigure {
                platform: nanfeng_core::fund_platforms::FundPlatform::Southern,
                enabled: true,
                reason: "synthetic".into(),
                confirmed: true,
            },
        )
        .unwrap();
        let profile = r
            .finance_result
            .as_ref()
            .unwrap()
            .fund_view
            .as_ref()
            .unwrap()
            .platforms[0]
            .profile
            .as_ref()
            .unwrap()
            .id
            .clone();
        send(&mut r,crate::ledger::Request::FundArchive{profile_id:profile.clone(),name:"synthetic.json".into(),authorized:true,raw:br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec()}).unwrap();
        let file_id = r
            .finance_result
            .as_ref()
            .unwrap()
            .fund_file
            .as_ref()
            .unwrap()
            .id
            .clone();
        send(
            &mut r,
            crate::ledger::Request::FundPrepare {
                file_id: file_id.clone(),
            },
        )
        .unwrap();
        let token = r.fund_pending.as_ref().unwrap().0.token.clone();
        send(&mut r, crate::ledger::Request::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FundConfirm {
                    token,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::FundPrepare {
                file_id: file_id.clone(),
            },
        )
        .unwrap();
        let token = r.fund_pending.as_ref().unwrap().0.token.clone();
        send(
            &mut r,
            crate::ledger::Request::FundConfirm {
                token,
                confirmed: true,
            },
        )
        .unwrap();
        assert!(r.finance_result.as_ref().unwrap().fund_receipt.is_some());
        send(
            &mut r,
            crate::ledger::Request::FundPrepare {
                file_id: file_id.clone(),
            },
        )
        .unwrap();
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::FundView).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        for op in [
            crate::ledger::Request::FundConfigure {
                platform: nanfeng_core::fund_platforms::FundPlatform::Southern,
                enabled: false,
                reason: "deny".into(),
                confirmed: true,
            },
            crate::ledger::Request::FundArchive {
                profile_id: profile,
                name: "deny.json".into(),
                raw: vec![],
                authorized: true,
            },
            crate::ledger::Request::FundPrepare { file_id },
            crate::ledger::Request::FundConfirm {
                token: "deny".into(),
                confirmed: true,
            },
        ] {
            assert!(send(&mut r, op).is_err());
        }
        r.lock();
        assert!(r.fund_pending.is_none());
    }
    #[inline(never)]
    fn meeting_correct_fixture(
        r: &mut Runtime<Keys>,
        send: &impl Fn(&mut Runtime<Keys>, crate::ledger::Request) -> Result<(), String>,
        plan: Box<nanfeng_storage::research::meeting_calendar::PlanDraft>,
        parent: &str,
    ) -> (
        String,
        Box<nanfeng_storage::research::meeting_calendar::PlanDraft>,
    ) {
        use crate::ledger::Request as F;
        let mut correction = plan.clone();
        correction.label = "native corrected plan".into();
        correction.reason = "versioned correction".into();
        send(
            r,
            F::MeetingPlanRevisionPrepare {
                parent: parent.to_string(),
                draft: correction.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                r,
                F::MeetingFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            r,
            F::MeetingPlanRevisionPrepare {
                parent: parent.to_string(),
                draft: correction.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(r, F::FundCancel).unwrap();
        assert!(
            send(
                r,
                F::MeetingFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            r,
            F::MeetingPlanRevisionPrepare {
                parent: parent.to_string(),
                draft: correction.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::MeetingFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let changed = r
            .finance_result
            .as_ref()
            .unwrap()
            .meeting_view
            .as_ref()
            .unwrap()
            .selection
            .as_ref()
            .unwrap()
            .plan_id
            .clone();
        assert!(
            send(
                r,
                F::MeetingFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        (changed, correction)
    }
    #[inline(never)]
    fn meeting_cancel_restore_fixture(
        r: &mut Runtime<Keys>,
        send: &impl Fn(&mut Runtime<Keys>, crate::ledger::Request) -> Result<(), String>,
        changed: String,
        correction: Box<nanfeng_storage::research::meeting_calendar::PlanDraft>,
    ) -> String {
        use crate::ledger::Request as F;
        send(
            r,
            F::MeetingPlanCancelPrepare {
                parent: changed.clone(),
                reason: "cancel current plan".into(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::MeetingFinish {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        send(
            r,
            F::MeetingPlanCancelPrepare {
                parent: changed.clone(),
                reason: "recorded cancellation".into(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::MeetingFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let state = r
            .finance_result
            .as_ref()
            .unwrap()
            .meeting_view
            .as_ref()
            .unwrap()
            .plan_states
            .iter()
            .find(|s| s.plan_id == changed)
            .unwrap();
        assert_eq!(state.status, "cancelled");
        let cancelled = state.head.clone();
        send(
            r,
            F::MeetingPlanRevisionPrepare {
                parent: cancelled,
                draft: correction.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::MeetingFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let v = r
            .finance_result
            .as_ref()
            .unwrap()
            .meeting_view
            .as_ref()
            .unwrap();
        let restored = v.selection.as_ref().unwrap().plan_id.clone();
        assert_eq!(
            v.plan_states
                .iter()
                .find(|s| s.plan_id == restored)
                .unwrap()
                .version,
            4
        );
        restored
    }
    #[inline(never)]
    fn meeting_lifecycle_readonly_fixture(
        r: &mut Runtime<Keys>,
        send: &impl Fn(&mut Runtime<Keys>, crate::ledger::Request) -> Result<(), String>,
        restored: String,
        correction: Box<nanfeng_storage::research::meeting_calendar::PlanDraft>,
    ) {
        use crate::ledger::Request as F;
        assert!(
            send(
                r,
                F::MeetingPlanRevisionPrepare {
                    parent: restored.clone(),
                    draft: correction
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        assert!(
            send(
                r,
                F::MeetingPlanCancelPrepare {
                    parent: restored,
                    reason: "readonly".into()
                }
            )
            .unwrap_err()
            .contains("只读")
        );
    }
    #[test]
    fn meeting_native_deep_sources_tokens_context_and_readonly() {
        use crate::ledger::Request as F;
        use nanfeng_core::research::meeting_calendar as c;
        use nanfeng_storage::{
            financial_summary as sum, fund_portfolio as scope,
            portfolio_returns::scoped as ret,
            research::{decisions, meeting_calendar as m, reviews},
        };
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let l = r.finance.as_mut().unwrap();
        let ap = l
            .preview(
                Input::Account {
                    label: "meeting account".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 1,
                    evidence: "isolated source".into(),
                },
                now,
            )
            .unwrap();
        let account = l.confirm(&ap.token, now).unwrap().result.account.id;
        let sp = l
            .prepare_fund_portfolio_scope(
                scope::Draft {
                    label: "meeting scope".into(),
                    cash_accounts: vec![account.clone()],
                    groups: vec![],
                    reason: "explicit".into(),
                },
                now,
            )
            .unwrap();
        let scope = l
            .finish_fund_portfolio_scope(&sp, true, now)
            .unwrap()
            .unwrap();
        let sec = l.securities().unwrap().remove(0);
        let listing = l
            .typed_decision_listings(&sec.catalog)
            .unwrap()
            .into_iter()
            .find(|x| x.instrument == sec.instrument && x.currency == "USD")
            .unwrap();
        let body=serde_json::from_value(serde_json::json!({"currency":"USD","listing":listing.id,"listing_revision":listing.revision,"title":"meeting watch source","stage":"decision","action":"watch","planned_price":null,"planned_quantity":null,"planned_amount":null,"target_weight":null,"missing_values":"watch only","reason":"human rationale","assumptions":"review source","risks":"missing information","invalidation":"new evidence","alternatives":"wait","opportunity_cost":"cash","validation_ms":now+86400000,"validation_metric":"next review","confidence":50,"revision_reason":"initial"})).unwrap();
        let dp = l
            .prepare_typed_decision(
                decisions::Draft {
                    parent: None,
                    opportunity_id: None,
                    account,
                    catalog: sec.catalog,
                    instrument: sec.instrument,
                    decision_ms: None,
                    research_ids: vec![],
                    valuation_ids: vec![],
                    snapshot_policy: decisions::SnapshotPolicy {
                        market_offset: 0,
                        market_max_age: 1000,
                        fx_max_age: 1000,
                    },
                    body,
                },
                now,
            )
            .unwrap();
        let decision = l.finish_typed_decision(&dp, true, now).unwrap().unwrap();
        let spec = c::Spec {
            frequency: c::Frequency::Monthly,
            start_month: "2024-01".into(),
            offset_minutes: 0,
        };
        let period = c::period(&spec, 0).unwrap();
        let rp = l
            .prepare_portfolio_return(
                ret::Draft {
                    query: ret::Query {
                        from_ms: period.from_ms,
                        summary: sum::Query {
                            currency: "USD".into(),
                            at_ms: period.to_ms,
                            known_ms: now,
                            market_offset: 0,
                            market_max_age: 1000,
                            fx_max_age: 1000,
                            valuation_policy: sum::ValuationPolicy::FundAssetsV3,
                            fund_scope: Some(sum::FundScopeQuery {
                                id: scope.id.clone(),
                                nav_max_age_ms: 1000,
                            }),
                        },
                    },
                    choices: vec![],
                    points: vec![],
                    reviewed: true,
                    approximate_requested: false,
                    reason: "exact calendar boundaries".into(),
                },
                now,
            )
            .unwrap();
        let returns = l.finish_portfolio_return(&rp, true, now).unwrap().unwrap();
        let draft:reviews::Draft=serde_json::from_value(serde_json::json!({"parent":null,"return_id":returns.id,"research_ids":[],"valuation_ids":[],"decision_ids":[decision.id],"body":{"title":"native calendar review","original_judgment":"original watch","observed_result":"source only","discipline_and_risks":"retrospective","alternative_explanation":"not attribution","data_gaps":"no market coverage","revision_reason":"first","actions":[{"id":"11111111111111111111111111111117","text":"check next","due_ms":now+86400000,"state":"planned","outcome":""}]}})).unwrap();
        let pp = l.prepare_investment_review(draft, now).unwrap();
        let review = l.finish_investment_review(&pp, true, now).unwrap().unwrap();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let plan = Box::new(m::PlanDraft {
            label: "native monthly meeting".into(),
            scope_id: scope.id,
            currency: "USD".into(),
            calendar: spec,
            reason: "backfill explicitly".into(),
        });
        send(
            &mut r,
            F::MeetingPlanPrepare {
                draft: plan.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                F::MeetingFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::MeetingPlanPrepare {
                draft: plan.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(&mut r, F::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                F::MeetingFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::MeetingPlanPrepare {
                draft: plan.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::MeetingFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let id = r
            .finance_result
            .as_ref()
            .unwrap()
            .meeting_view
            .as_ref()
            .unwrap()
            .plans[0]
            .id
            .clone();
        assert!(
            send(
                &mut r,
                F::MeetingFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        let archive = Box::new(m::ArchiveDraft {
            plan_id: id,
            index: 0,
            parent: None,
            review_id: review.id,
            summary: "human archive with explicit gaps".into(),
        });
        send(
            &mut r,
            F::MeetingArchivePrepare {
                draft: archive.clone(),
            },
        )
        .unwrap();
        let token = r.meeting_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::MeetingFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let saved = &r
            .finance_result
            .as_ref()
            .unwrap()
            .meeting_view
            .as_ref()
            .unwrap()
            .archives[0];
        assert_eq!(saved.review.sources.decisions.len(), 1);
        let mut revision = (*archive).clone();
        revision.parent = Some(saved.id.clone());
        revision.summary = "append only".into();
        let (changed, correction) =
            meeting_correct_fixture(&mut r, &send, plan.clone(), &archive.plan_id);
        let restored = meeting_cancel_restore_fixture(&mut r, &send, changed, correction.clone());
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(
            &mut r,
            F::MeetingView {
                plan_id: None,
                start: None,
            },
        )
        .unwrap();
        meeting_lifecycle_readonly_fixture(&mut r, &send, restored, correction);
        assert!(
            send(&mut r, F::MeetingPlanPrepare { draft: plan })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(&mut r, F::MeetingArchivePrepare { draft: archive })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(
                &mut r,
                F::MeetingFinish {
                    token: "deny".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        r.finance_workspace = None;
        send(
            &mut r,
            F::MeetingArchivePrepare {
                draft: Box::new(revision),
            },
        )
        .unwrap();
        assert!(r.meeting_pending.is_some());
        r.lock();
        assert!(r.meeting_pending.is_none());
        assert!(
            send(
                &mut r,
                F::MeetingView {
                    plan_id: None,
                    start: None
                }
            )
            .is_err()
        );
    }
    #[test]
    fn dividend_receipt_native_identity_two_phase_recovery_and_readonly() {
        use crate::ledger::Request as F;
        let (_temp, mut r, p) = runtime(); r.mode = "offline".into();
        let now = clock();
        let l = r.finance.as_mut().unwrap();
        let opening = l.preview_mapped(Input::Account { label: "native dividend".into(), opening: "20000".parse().unwrap(), opening_ms: 10, evidence: "synthetic".into() }, 100, Some("USD".into()), None).unwrap();
        let account = l.confirm(&opening.token, 101).unwrap().result.account.id;
        let sec = l.securities().unwrap().into_iter().find(|s| s.symbol == "SYN").unwrap();
        let buy = l.preview_mapped(Input::Trade { account: account.clone(), side: nanfeng_core::trade_executions::TradeSide::Buy, quantity: "100".parse().unwrap(), price: "100".parse().unwrap(), fee: "10".parse().unwrap(), tax: "0".parse().unwrap(), trade_ms: 110, settlement_ms: 110, evidence: "synthetic".into() }, 111, None, Some(sec.listing.clone())).unwrap();
        l.confirm(&buy.token, 112).unwrap();
        let archive_preview = l.prepare_corporate_source(nanfeng_core::corporate_action_sources::Input {
            listing: sec.listing, source: "native synthetic dividend".into(), source_namespace: "native-dividend".into(), version: "1".into(), from_ms: 104, to_ms: now,
            coverage: nanfeng_core::corporate_action_sources::Coverage::Complete,
            raw: br#"{"events":[{"event_key":"cash-dividend-one","kind":"cash_dividend","state":"pending","terms":{"ratio_numerator":null,"ratio_denominator":null,"cash_per_unit":"1","cash_in_lieu_per_fractional_successor_unit":null,"successor_instrument":null,"successors":[]},"effective_ms":130,"order":1,"date_basis":"ex_entitlement","payment_ms":140,"cash_currency":"USD"}]}"#.to_vec(), reason: "synthetic source archive".into(),
        }, now).unwrap();
        let archive = l.finish_corporate_source(&archive_preview, true, now).unwrap().unwrap();
        let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation) });
        send(&mut r, F::CorporateApplicationPrepare { draft: nanfeng_storage::corporate_application_workflow::Draft {
            spin_off:None,
            source_id: archive.body.context.id, event_key: "cash-dividend-one".into(), account: account.clone(), flat_at_ms: 104, history_through_ms: now,
            history_evidence: "synthetic complete source history".into(), withholding_tax: Some("0".parse().unwrap()), reason: "native explicit action review".into(),
        } }).unwrap();
        let action_preview = r.finance_result.as_ref().unwrap().corporate_application_preview.clone().unwrap();
        assert_eq!(action_preview.candidate.cash_net.as_ref().unwrap().to_string(), "100");
        send(&mut r, F::CorporateApplicationFinish { token: action_preview.token.clone(), confirmed: false }).unwrap();
        assert!(r.finance_result.as_ref().unwrap().corporate_application_saved.is_none());
        send(&mut r, F::CorporateApplicationFinish { token: action_preview.token.clone(), confirmed: true }).unwrap();
        let action_saved = r.finance_result.as_ref().unwrap().corporate_application_saved.clone().unwrap();
        let application_id = action_saved.record.id.clone();
        send(&mut r, F::CorporateApplicationFinish { token: action_preview.token.clone(), confirmed: true }).unwrap();
        assert_eq!(r.finance_result.as_ref().unwrap().corporate_application_saved.as_ref().unwrap(), &action_saved);
        let l = r.finance.as_mut().unwrap();
        let cash = l.preview(Input::Cash { account: account.clone(), amount: "100".parse().unwrap(), effective_ms: 140, order: 1, evidence: "synthetic dividend cash".into() }, 253).unwrap();
        let cash_root = l.confirm(&cash.token, 254).unwrap().result.cash_events.last().unwrap().root.clone();
        send(&mut r, F::DividendReceiptView { account: account.clone(), business_ms: now }).unwrap();
        let view = r.finance_result.as_ref().unwrap().dividend_receipt_view.as_ref().unwrap(); assert_eq!(view.choices[0].cash[0].root, cash_root);
        send(&mut r, F::DividendReceiptPrepare { draft: nanfeng_storage::dividend_cash_receipts::Draft { account, business_ms: now, application_id, cash_root, evidence: "native explicit source review".into() } }).unwrap();
        let preview = r.finance_result.as_ref().unwrap().dividend_receipt_preview.clone().unwrap();
        send(&mut r, F::DividendReceiptRead { token: preview.token.clone() }).unwrap(); assert!(r.finance_result.as_ref().unwrap().dividend_receipt_saved.is_none());
        send(&mut r, F::DividendReceiptFinish { token: preview.token.clone(), confirmed: false }).unwrap(); assert!(r.finance_result.as_ref().unwrap().dividend_receipt_saved.is_none());
        assert!(send(&mut r, F::DividendReceiptFinish { token: "0".repeat(64), confirmed: true }).is_err());
        send(&mut r, F::DividendReceiptFinish { token: preview.token.clone(), confirmed: true }).unwrap();
        let saved = r.finance_result.as_ref().unwrap().dividend_receipt_saved.clone().unwrap();
        send(&mut r, F::DividendReceiptFinish { token: preview.token.clone(), confirmed: true }).unwrap(); assert_eq!(r.finance_result.as_ref().unwrap().dividend_receipt_saved.as_ref().unwrap(), &saved);
        r.lock(); r.act_offline(p.key()).unwrap();
        send(&mut r, F::CorporateApplicationRead { token: action_preview.token.clone() }).unwrap(); assert_eq!(r.finance_result.as_ref().unwrap().corporate_application_saved.as_ref().unwrap(), &action_saved);
        send(&mut r, F::DividendReceiptRead { token: preview.token.clone() }).unwrap(); assert_eq!(r.finance_result.as_ref().unwrap().dividend_receipt_saved.as_ref().unwrap(), &saved);
        r.finance_workspace = Some("synthetic-readonly".into());
        send(&mut r, F::CorporateApplicationRead { token: action_preview.token.clone() }).unwrap();
        assert!(send(&mut r, F::CorporateApplicationFinish { token: action_preview.token, confirmed: true }).unwrap_err().contains("只读"));
        send(&mut r, F::DividendReceiptRead { token: preview.token.clone() }).unwrap();
        assert!(send(&mut r, F::DividendReceiptFinish { token: preview.token, confirmed: true }).unwrap_err().contains("只读"));
    }
    #[test]
    fn corporate_source_native_cancel_consumes_token_and_readonly_keeps_exact_archive() {
        use crate::ledger::Request as F;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let sec = r
            .finance
            .as_mut()
            .unwrap()
            .securities()
            .unwrap()
            .into_iter()
            .find(|s| s.symbol == "SYN")
            .unwrap();
        let input = Box::new(nanfeng_core::corporate_action_sources::Input {
            listing: sec.listing,
            source: "Native synthetic source".into(),
            source_namespace: "native-events".into(),
            version: "1".into(),
            from_ms: now - 1000,
            to_ms: now - 1,
            coverage: nanfeng_core::corporate_action_sources::Coverage::Unknown,
            raw: br#"{"events":[]}"#.to_vec(),
            reason: "explicit unknown coverage".into(),
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            &mut r,
            F::CorporateSourcePrepare {
                input: input.clone(),
            },
        )
        .unwrap();
        let token = r.corporate_source_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::CorporateSourceFinish {
                token: token.clone(),
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(r.corporate_source_pending.is_none());
        assert!(
            send(
                &mut r,
                F::CorporateSourceFinish {
                    token: token.clone(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        assert!(send(&mut r, F::CorporateSourceRead { id: token }).is_err());
        send(
            &mut r,
            F::CorporateSourceView {
                known_ms: now,
                before: None,
            },
        )
        .unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .corporate_source_view
                .as_ref()
                .unwrap()
                .prefix,
            [0, 0]
        );
        send(
            &mut r,
            F::CorporateSourcePrepare {
                input: input.clone(),
            },
        )
        .unwrap();
        let token = r.corporate_source_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                F::CorporateSourceFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::CorporateSourcePrepare {
                input: input.clone(),
            },
        )
        .unwrap();
        let token = r.corporate_source_pending.as_ref().unwrap().token.clone();
        send(&mut r, F::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                F::CorporateSourceFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::CorporateSourcePrepare {
                input: input.clone(),
            },
        )
        .unwrap();
        let token = r.corporate_source_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::CorporateSourceFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let bytes = serde_json::to_vec(
            r.finance_result
                .as_ref()
                .unwrap()
                .corporate_source_frozen
                .as_ref()
                .unwrap(),
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                F::CorporateSourceFinish {
                    token: token.clone(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, F::CorporateSourceRead { id: token.clone() }).unwrap();
        assert_eq!(
            serde_json::to_vec(
                r.finance_result
                    .as_ref()
                    .unwrap()
                    .corporate_source_frozen
                    .as_ref()
                    .unwrap()
            )
            .unwrap(),
            bytes
        );
        assert!(
            send(
                &mut r,
                F::CorporateSourcePrepare {
                    input: input.clone()
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        assert!(
            send(
                &mut r,
                F::CorporateSourceFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        r.finance_workspace = None;
        send(&mut r, F::CorporateSourcePrepare { input }).unwrap();
        r.lock();
        assert!(r.corporate_source_pending.is_none());
    }
    #[test]
    fn market_quote_native_preview_exact_read_and_readonly() {
        use crate::ledger::Request as F;
        use nanfeng_core::{
            market_intake::{Coverage, DataKind, Permission, SourceContract},
            securities::InstrumentKind,
        };
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let l = r.finance.as_mut().unwrap();
        let s = l
            .define_security(
                "QTEST",
                "XNAS",
                "USD",
                "Synthetic quote",
                "fixture",
                InstrumentKind::Stock,
                "UTC",
                1,
                now - 900,
            )
            .unwrap();
        let source = SourceContract {
            name: "local synthetic quote".into(),
            version: "1".into(),
            kind: DataKind::Quote,
            permission: Permission::LocalUseDeclared,
            allows_cache: true,
            allows_display: true,
            coverage: Coverage::Complete,
            from_ms: now - 1000,
            to_ms: now + 1000,
            delay_ms: Some(0),
        };
        let date = nanfeng_core::market_sessions::market_date_at(now, 0).unwrap();
        let quote=serde_json::to_vec(&serde_json::json!({"kind":"quote","effective_ms":now-300,"price":"120","status":"official_realtime","interval":"tick"})).unwrap();
        l.archive_market_file(
            &s.listing,
            0,
            date.clone(),
            source.clone(),
            quote,
            now - 200,
        )
        .unwrap();
        let mut source = source;
        source.kind = DataKind::Session;
        let session = serde_json::to_vec(
            &serde_json::json!({"kind":"session","effective_ms":now-300,"status":"trading"}),
        )
        .unwrap();
        l.archive_market_file(&s.listing, 0, date, source, session, now - 100)
            .unwrap();
        let mut draft = Box::new(nanfeng_storage::market_quote::Draft {
            input_ids: None,
            listing: s.listing,
            target_ms: now - 50,
            known_ms: now,
            offset: 0,
            max_age_ms: 1000,
            quote_action_basis: nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions,
            reason: "Freeze later knowledge historical price".into(),
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            &mut r,
            F::MarketQuoteInputs {
                listing: draft.listing.clone(),
                known_ms: now,
                after: None,
            },
        )
        .unwrap();
        let inventory = r
            .finance_result
            .as_ref()
            .unwrap()
            .market_quote_inventory
            .as_ref()
            .unwrap();
        assert_eq!(inventory.total, 2);
        assert!(inventory.next_after.is_none());
        draft.input_ids = Some(inventory.items.iter().map(|r| r.id.clone()).rev().collect());
        send(
            &mut r,
            F::MarketQuotePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.market_quote_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                F::MarketQuoteFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::MarketQuotePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.market_quote_pending.as_ref().unwrap().token.clone();
        send(&mut r, F::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                F::MarketQuoteFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::MarketQuotePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.market_quote_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::MarketQuoteFinish {
                token: token.clone(),
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(send(&mut r, F::MarketQuoteRead { id: token }).is_err());
        send(&mut r, F::MarketQuotePrepare { draft: draft.clone() }).unwrap();
        let fenced = r.market_quote_pending.as_ref().unwrap().token.clone();
        send(&mut r, F::FoundationRecover {
            query: nanfeng_storage::foundation_recovery::Query::Quote { id: fenced.clone() },
        }).unwrap();
        let receipt = r.finance_result.as_ref().unwrap().foundation_receipt.as_ref().unwrap();
        assert!(receipt.terminal && receipt.record.is_none());
        // Simulate a write delivered after the recovery barrier rather than before it.
        assert!(send(&mut r, F::MarketQuoteFinish {
            token: fenced.clone(), publish: true, confirmed: true,
        }).is_err());
        assert!(r.finance.as_mut().unwrap().find_market_quote_snapshot(&fenced).unwrap().is_none());
        send(
            &mut r,
            F::MarketQuotePrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.market_quote_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::MarketQuoteFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .market_quote_snapshot
                .as_ref()
                .unwrap()
                .command
                .quote_action_basis,
            nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions
        );
        let original = serde_json::to_vec(
            r.finance_result
                .as_ref()
                .unwrap()
                .market_quote_snapshot
                .as_ref()
                .unwrap(),
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                F::MarketQuoteFinish {
                    token: token.clone(),
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, F::FoundationRecover {
            query: nanfeng_storage::foundation_recovery::Query::Quote {id:token.clone()},
        }).unwrap();
        let receipt=r.finance_result.as_ref().unwrap().foundation_receipt.as_ref().unwrap();
        assert!(receipt.terminal);
        match receipt.record.as_ref().unwrap() {
            nanfeng_storage::foundation_recovery::Record::Quote {snapshot} => assert_eq!(serde_json::to_vec(snapshot).unwrap(),original),
            _ => panic!("wrong recovery record"),
        }
        send(&mut r, F::MarketQuoteRead { id: token.clone() }).unwrap();
        assert_eq!(
            serde_json::to_vec(
                r.finance_result
                    .as_ref()
                    .unwrap()
                    .market_quote_snapshot
                    .as_ref()
                    .unwrap()
            )
            .unwrap(),
            original
        );
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, F::MarketQuoteRead { id: token.clone() }).unwrap();
        assert!(
            send(&mut r, F::MarketQuotePrepare { draft })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(
                &mut r,
                F::MarketQuoteFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        r.lock();
        assert!(r.market_quote_pending.is_none());
    }
    fn native_price_selection(
        l: &mut nanfeng_storage::ledger_workflow::Ledger<Keys>,
        plan: &nanfeng_storage::research::sell_followup::Plan,
    ) -> nanfeng_storage::research::sell_followup::price::Selection {
        use nanfeng_core::market_intake::{Coverage, DataKind, Permission, SourceContract};
        use nanfeng_storage::research::sell_followup as sf;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let due = plan.dues[0].due_ms;
        let trade = plan
            .source
            .links
            .iter()
            .flat_map(|l| &l.trades)
            .find(|t| t.source.trade.id == plan.draft.trade_id)
            .unwrap()
            .source
            .trade
            .clone();
        let benchmark = l
            .define_security(
                "PBENCH",
                "XNAS",
                "USD",
                "Synthetic price benchmark",
                "fixture",
                nanfeng_core::securities::InstrumentKind::Stock,
                "UTC",
                1,
                now,
            )
            .unwrap();
        let ends = [
            (&trade.listing, "13.2", due),
            (&benchmark.listing, "100", trade.trade_ms),
            (&benchmark.listing, "105", due),
        ];
        for (i, (listing, price, effective)) in ends.iter().enumerate() {
            let (offset, market_date) = market_context(l, listing, *effective);
            for (j, kind) in [DataKind::Quote, DataKind::Session].iter().enumerate() {
                let raw = if *kind == DataKind::Quote {
                    serde_json::json!({"kind":"quote","effective_ms":effective,"price":price,"status":"official_realtime","interval":"tick"})
                } else {
                    serde_json::json!({"kind":"session","effective_ms":effective,"status":"trading"})
                };
                let source = SourceContract {
                    name: format!("synthetic price {i} {j}"),
                    version: "1".into(),
                    kind: *kind,
                    permission: Permission::LocalUseDeclared,
                    allows_cache: true,
                    allows_display: true,
                    coverage: Coverage::Complete,
                    from_ms: *effective,
                    to_ms: *effective,
                    delay_ms: Some(0),
                };
                l.archive_market_file(
                    listing,
                    offset,
                    market_date.clone(),
                    source,
                    serde_json::to_vec(&raw).unwrap(),
                    now + 1 + (i * 2 + j) as i64,
                )
                .unwrap();
            }
        }
        let mut ids = vec![];
        for (i, (listing, _, effective)) in ends.iter().enumerate() {
            let (offset, _) = market_context(l, listing, *effective);
            let inv = l.market_quote_inputs(listing, now + 10, now + 10).unwrap();
            let chosen = inv
                .items
                .iter()
                .filter(|r| r.source.starts_with(&format!("synthetic price {i} ")))
                .map(|r| r.id.clone())
                .collect();
            let p = l
                .prepare_market_quote(
                    nanfeng_storage::market_quote::Draft {
                        input_ids: Some(chosen),
                        listing: (*listing).clone(),
                        target_ms: *effective,
                        known_ms: now + 10,
                        offset,
                        max_age_ms: 100,
                        quote_action_basis: nanfeng_core::market_intake::QuoteActionBasis::Unknown,
                        reason: "Synthetic canonical comparison".into(),
                    },
                    now + 10,
                )
                .unwrap();
            let q = l
                .finish_market_quote(&p, true, now + 11 + i as i64)
                .unwrap()
                .unwrap();
            ids.push(q.command.id);
        }
        let selection = sf::price::Selection {
            asset_end_id: ids[0].clone(),
            benchmark_start_id: ids[1].clone(),
            benchmark_end_id: ids[2].clone(),
            spec: nanfeng_core::research::sell_price::Spec {
                end_ms: due,
                known_ms: now + 20,
                max_gap_ms: 100,
            },
        };
        let mut selection = selection;
        selection.spec.known_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        selection
    }
    #[inline(never)]
    fn native_total_return_selection(
        l: &mut nanfeng_storage::ledger_workflow::Ledger<Keys>,
        plan: &nanfeng_storage::research::sell_followup::Plan,
    ) -> nanfeng_storage::research::sell_followup::total_return::Selection {
        use nanfeng_core::{
            corporate_action_sources::{Coverage as CorporateCoverage, Input as CorporateInput},
            market_intake::{Coverage, DataKind, Permission, QuoteActionBasis, SourceContract},
            research::sell_total_return::Mode,
        };
        let trade = plan
            .source
            .links
            .iter()
            .flat_map(|link| &link.trades)
            .find(|trade| trade.source.trade.id == plan.draft.trade_id)
            .unwrap()
            .source
            .trade
            .clone();
        let due = plan.dues[0].due_ms;
        let corporate = l
            .prepare_corporate_source(
                CorporateInput {
                    listing: trade.listing.clone(),
                    source: "Native complete fund-event total-return source".into(),
                    source_namespace: "native-total-return".into(),
                    version: "1".into(),
                    from_ms: trade.trade_ms,
                    to_ms: due,
                    coverage: CorporateCoverage::Complete,
                    raw: br#"{"events":[{"event_key":"distribution","kind":"fund_distribution","state":"pending","terms":{"ratio_numerator":null,"ratio_denominator":null,"cash_per_unit":"10","successor_instrument":null},"effective_ms":160,"order":1,"date_basis":"ex_entitlement","payment_ms":170,"cash_currency":"USD"},{"event_key":"fund-split","kind":"fund_split","state":"pending","terms":{"ratio_numerator":"2","ratio_denominator":"1","cash_per_unit":null,"successor_instrument":null},"effective_ms":190,"order":1,"date_basis":"corporate_effective"}]}"#.to_vec(),
                    reason: "Synthetic complete fund distribution and fund split coverage".into(),
                },
                due + 1,
            )
            .unwrap();
        let corporate = l
            .finish_corporate_source(&corporate, true, due + 2)
            .unwrap()
            .unwrap();
        let (offset, market_date) = market_context(l, &trade.listing, due);
        for (kind, raw) in [
            (
                DataKind::Quote,
                serde_json::json!({"kind":"quote","effective_ms":due,"price":"1.6","status":"official_realtime","interval":"tick"}),
            ),
            (
                DataKind::Session,
                serde_json::json!({"kind":"session","effective_ms":due,"status":"trading"}),
            ),
        ] {
            let source = SourceContract {
                name: format!("Native total-return endpoint {kind:?}"),
                version: "1".into(),
                kind,
                permission: Permission::LocalUseDeclared,
                allows_cache: true,
                allows_display: true,
                coverage: Coverage::Complete,
                from_ms: due,
                to_ms: due,
                delay_ms: Some(0),
            };
            l.archive_market_file(
                &trade.listing,
                offset,
                market_date.clone(),
                source,
                serde_json::to_vec(&raw).unwrap(),
                due + 3,
            )
            .unwrap();
        }
        let inputs = l
            .market_quote_inputs(&trade.listing, due + 10, due + 10)
            .unwrap()
            .items
            .into_iter()
            .filter(|item| item.source.starts_with("Native total-return endpoint "))
            .map(|item| item.id)
            .collect();
        let quote = l
            .prepare_market_quote(
                nanfeng_storage::market_quote::Draft {
                    input_ids: Some(inputs),
                    listing: trade.listing,
                    target_ms: due,
                    known_ms: due + 10,
                    offset,
                    max_age_ms: 100,
                    quote_action_basis: QuoteActionBasis::PostCorporateActions,
                    reason: "Native total-return endpoint".into(),
                },
                due + 10,
            )
            .unwrap();
        let quote = l
            .finish_market_quote(&quote, true, due + 11)
            .unwrap()
            .unwrap();
        return nanfeng_storage::research::sell_followup::total_return::Selection {
            corporate_source_id: corporate.body.context.id,
            end_quote_id: quote.command.id,
            known_ms: due + 20,
            report_currency: "USD".into(),
            mode: Mode::CashHeld,
            reinvestments: vec![],
            fx_choices: vec![],
            max_fx_age_ms: 0,
            benchmark: None,
        };
    }
    fn native_total_return_benchmark_selection(
        l: &mut nanfeng_storage::ledger_workflow::Ledger<Keys>,
        plan: &nanfeng_storage::research::sell_followup::Plan,
    ) -> nanfeng_storage::research::sell_followup::total_return::BenchmarkSelection {
        use nanfeng_core::{
            corporate_action_sources::{Coverage as CorporateCoverage, Input as CorporateInput},
            market_intake::{Coverage, DataKind, Permission, QuoteActionBasis, SourceContract},
            research::sell_total_return::Mode,
            securities::InstrumentKind,
        };
        let trade = plan
            .source
            .links
            .iter()
            .flat_map(|link| &link.trades)
            .find(|trade| trade.source.trade.id == plan.draft.trade_id)
            .unwrap()
            .source
            .trade
            .clone();
        let due = plan.dues[0].due_ms;
        let clock = due + 100;
        let benchmark = l
            .define_security(
                "TRBENCH",
                "XNAS",
                "USD",
                "Native total-return benchmark",
                "fixture",
                InstrumentKind::Stock,
                "UTC",
                1,
                due,
            )
            .unwrap();
        let corporate = l
            .prepare_corporate_source(
                CorporateInput {
                    listing: benchmark.listing.clone(),
                    source: "Native complete benchmark total-return source".into(),
                    source_namespace: "native-benchmark-total-return".into(),
                    version: "1".into(),
                    from_ms: trade.trade_ms,
                    to_ms: due,
                    coverage: CorporateCoverage::Complete,
                    raw: br#"{"events":[]}"#.to_vec(),
                    reason: "Synthetic complete no-action benchmark coverage".into(),
                },
                clock + 1,
            )
            .unwrap();
        let corporate = l
            .finish_corporate_source(&corporate, true, clock + 2)
            .unwrap()
            .unwrap();
        let endpoints = [("start", trade.trade_ms, "100"), ("end", due, "100")];
        let mut ids = Vec::new();
        for (index, (role, effective, price)) in endpoints.iter().enumerate() {
            for kind in [DataKind::Quote, DataKind::Session] {
                let raw = if kind == DataKind::Quote {
                    serde_json::json!({"kind":"quote","effective_ms":effective,"price":price,"status":"official_realtime","interval":"tick"})
                } else {
                    serde_json::json!({"kind":"session","effective_ms":effective,"status":"trading"})
                };
                let source = SourceContract {
                    name: format!("Native benchmark total-return {role} {kind:?}"),
                    version: "1".into(),
                    kind,
                    permission: Permission::LocalUseDeclared,
                    allows_cache: true,
                    allows_display: true,
                    coverage: Coverage::Complete,
                    from_ms: *effective,
                    to_ms: *effective,
                    delay_ms: Some(0),
                };
                l.archive_market_file(
                    &benchmark.listing,
                    0,
                    nanfeng_core::market_sessions::market_date_at(*effective, 0).unwrap(),
                    source,
                    serde_json::to_vec(&raw).unwrap(),
                    clock + 3 + index as i64,
                )
                .unwrap();
            }
            let inputs = l
                .market_quote_inputs(&benchmark.listing, clock + 10, clock + 10)
                .unwrap()
                .items
                .into_iter()
                .filter(|item| {
                    item.source
                        .starts_with(&format!("Native benchmark total-return {role} "))
                })
                .map(|item| item.id)
                .collect();
            let quote = l
                .prepare_market_quote(
                    nanfeng_storage::market_quote::Draft {
                        input_ids: Some(inputs),
                        listing: benchmark.listing.clone(),
                        target_ms: *effective,
                        known_ms: clock + 10,
                        offset: 0,
                        max_age_ms: 100,
                        quote_action_basis: QuoteActionBasis::PostCorporateActions,
                        reason: format!("Native benchmark total-return {role} endpoint"),
                    },
                    clock + 10,
                )
                .unwrap();
            ids.push(
                l.finish_market_quote(&quote, true, clock + 11 + index as i64)
                    .unwrap()
                    .unwrap()
                    .command
                    .id,
            );
        }
        nanfeng_storage::research::sell_followup::total_return::BenchmarkSelection {
            corporate_source_id: corporate.body.context.id,
            start_quote_id: ids.remove(0),
            end_quote_id: ids.remove(0),
            mode: Mode::CashHeld,
            reinvestments: vec![],
            fx_choices: vec![],
        }
    }
    fn native_total_return_plan(
        r: &mut Runtime<Keys>,
        p: &Profile,
    ) -> (String, nanfeng_storage::research::sell_followup::Plan) {
        use crate::ledger::Request as F;
        use nanfeng_core::research::sell_followup as c;
        use nanfeng_storage::research::{
            decisions::{self as d, links as e},
            sell_followup as sf,
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let l = r.finance.as_mut().unwrap();
        let account_preview = l
            .preview(
                Input::Account {
                    label: "native total-return account".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 1,
                    evidence: "synthetic".into(),
                },
                100,
            )
            .unwrap();
        let account = l
            .confirm(&account_preview.token, 101)
            .unwrap()
            .result
            .account
            .id;
        let buy_preview = l
            .preview(
                Input::Trade {
                    account: account.clone(),
                    side: nanfeng_core::trade_executions::TradeSide::Buy,
                    quantity: "2".parse().unwrap(),
                    price: "10".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 110,
                    settlement_ms: 110,
                    evidence: "native total-return buy".into(),
                },
                120,
            )
            .unwrap();
        l.confirm(&buy_preview.token, 121).unwrap();
        let sale_preview = l
            .preview(
                Input::Trade {
                    account: account.clone(),
                    side: nanfeng_core::trade_executions::TradeSide::Sell,
                    quantity: "1".parse().unwrap(),
                    price: "12".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 150,
                    settlement_ms: 150,
                    evidence: "native total-return sale".into(),
                },
                151,
            )
            .unwrap();
        let sale = l
            .confirm(&sale_preview.token, 152)
            .unwrap()
            .result
            .trades
            .into_iter()
            .find(|trade| trade.id == sale_preview.token)
            .unwrap();
        let market_offset =
            freeze_current_market_quote(r.finance.as_mut().unwrap(), &sale.listing, now);
        let body=serde_json::from_value(serde_json::json!({"currency":"USD","listing":sale.listing,"listing_revision":sale.listing_revision,"title":"native total-return decision","stage":"decision","action":"sell","planned_price":"10","planned_quantity":"10","planned_amount":"100","target_weight":"0.1","missing_values":"","reason":"synthetic rationale","assumptions":"growth","risks":"cost","invalidation":"decline","alternatives":"wait","opportunity_cost":"cash","validation_ms":now+86400000,"validation_metric":"next report","confidence":60,"revision_reason":"synthetic first record"})).unwrap();
        let decision_draft = Box::new(d::Draft {
            parent: None,
            opportunity_id: None,
            account,
            catalog: sale.catalog,
            instrument: sale.instrument,
            decision_ms: None,
            research_ids: vec![],
            valuation_ids: vec![],
            snapshot_policy: d::SnapshotPolicy {
                market_offset,
                market_max_age: 1000,
                fx_max_age: 1000,
            },
            body,
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            r,
            F::TypedDecisionPrepare {
                draft: decision_draft,
            },
        )
        .unwrap();
        let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::TypedDecisionFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let decision = r
            .finance_result
            .as_ref()
            .unwrap()
            .typed_decision_frozen
            .as_ref()
            .unwrap()
            .id
            .clone();
        send(
            r,
            F::ExecutionLinkPrepare {
                draft: Box::new(e::Draft {
                    decision_id: decision.clone(),
                    kind: e::Kind::Attach {
                        trade_ids: vec![sale.id.clone()],
                    },
                    retrospective: true,
                    purchase_tranche: None,
                    reason: "native total-return sale".into(),
                }),
            },
        )
        .unwrap();
        let token = r.execution_link_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::ExecutionLinkFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let draft = Box::new(sf::PlanDraft {
            decision_id: decision,
            trade_id: sale.id,
            body: c::PlanBody {
                reason: c::Reason::CashNeed,
                extent: c::Extent::Partial,
                rationale: "Synthetic cash need".into(),
                known_information: "Synthetic known facts".into(),
                after_sale_plan: "Review at natural months".into(),
                offset_minutes: 0,
            },
        });
        send(r, F::SellPlanPrepare { draft }).unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::SellFollowupFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        send(r, F::SellFollowupView).unwrap();
        let plan = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .plans[0]
            .clone();
        (plan.id.clone(), plan)
    }
    #[test]
    fn sell_followup_native_benchmark_total_return_is_frozen_by_one_time_token() {
        use crate::ledger::Request as F;
        use nanfeng_core::research::{sell_followup as c, sell_total_return::ComparisonOutcome};
        use nanfeng_storage::research::sell_followup as sf;
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let (plan_id, plan) = native_total_return_plan(&mut r, &p);
        let mut total_return = native_total_return_selection(r.finance.as_mut().unwrap(), &plan);
        total_return.benchmark = Some(native_total_return_benchmark_selection(
            r.finance.as_mut().unwrap(),
            &plan,
        ));
        total_return.known_ms = plan.dues[0].due_ms + 120;
        let report = Box::new(sf::ReportDraft {
            price: None,
            total_return: Some(total_return),
            plan_id: plan_id.clone(),
            months: 1,
            parent: None,
            review_id: None,
            body: c::ReportBody {
                reason_assessment: "Synthetic report".into(),
                information_vs_outcome: "Synthetic report".into(),
                short_term_volatility: "Synthetic report".into(),
                rule_review: "Synthetic report".into(),
                absolute_performance_gap: "Synthetic report".into(),
                benchmark_performance_gap: "Synthetic report".into(),
                data_gaps: "Synthetic report".into(),
                revision_reason: "Synthetic first report".into(),
            },
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            &mut r,
            F::SellReportPrepare {
                draft: report.clone(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::SellFollowupFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                F::SellFollowupFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, F::SellFollowupView).unwrap();
        let total = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .reports[0]
            .sources
            .total_return
            .as_ref()
            .unwrap();
        let nanfeng_core::research::sell_total_return::Outcome::Exact {
            end_units, steps, ..
        } = &total.calculation.result
        else {
            panic!("native fund-event total return must be exact")
        };
        assert_eq!(
            (end_units.numerator.as_str(), end_units.denominator.as_str()),
            ("2", "1")
        );
        assert_eq!(
            steps
                .iter()
                .map(|step| step.kind.as_str())
                .collect::<Vec<_>>(),
            vec!["fund_distribution", "fund_split"]
        );
        let comparison = total.comparison.as_ref().unwrap();
        let ComparisonOutcome::Exact {
            rate_difference,
            relative_wealth_ratio,
        } = &comparison.result
        else {
            panic!("native benchmark comparison must be exact")
        };
        assert_eq!(
            (
                rate_difference.numerator.as_str(),
                rate_difference.denominator.as_str()
            ),
            ("1", "10")
        );
        assert_eq!(
            (
                relative_wealth_ratio.numerator.as_str(),
                relative_wealth_ratio.denominator.as_str()
            ),
            ("11", "10")
        );
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, F::SellFollowupView).unwrap();
        assert!(
            send(&mut r, F::SellReportPrepare { draft: report })
                .unwrap_err()
                .contains("只读")
        );
    }
    #[test]
    fn sell_followup_native_tokens_reports_and_readonly() {
        use crate::ledger::Request as F;
        use nanfeng_storage::research::decisions::{self as d, links as e};
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let l = r.finance.as_mut().unwrap();
        let pv = l
            .preview(
                Input::Account {
                    label: "decision account".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 1,
                    evidence: "synthetic".into(),
                },
                100,
            )
            .unwrap();
        let a = l.confirm(&pv.token, 101).unwrap().result.account.id;
        let pv = l
            .preview(
                Input::Trade {
                    account: a.clone(),
                    side: nanfeng_core::trade_executions::TradeSide::Buy,
                    quantity: "2".parse().unwrap(),
                    price: "10".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 110,
                    settlement_ms: 110,
                    evidence: "canonical existing buy".into(),
                },
                120,
            )
            .unwrap();
        let _buy = l.confirm(&pv.token, 121).unwrap().result.trades[0].clone();
        let pv = l
            .preview(
                Input::Trade {
                    account: a.clone(),
                    side: nanfeng_core::trade_executions::TradeSide::Sell,
                    quantity: "1".parse().unwrap(),
                    price: "12".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 150,
                    settlement_ms: 150,
                    evidence: "canonical old sale".into(),
                },
                151,
            )
            .unwrap();
        let t = l
            .confirm(&pv.token, 152)
            .unwrap()
            .result
            .trades
            .into_iter()
            .find(|t| t.id == pv.token)
            .unwrap();
        let market_offset = freeze_current_market_quote(l, &t.listing, now);
        let body=serde_json::from_value(serde_json::json!({"currency":"USD","listing":t.listing,"listing_revision":t.listing_revision,"title":"human decision","stage":"decision","action":"sell","planned_price":"10","planned_quantity":"10","planned_amount":"100","target_weight":"0.1","missing_values":"","reason":"original rationale","assumptions":"growth","risks":"cost","invalidation":"decline","alternatives":"wait","opportunity_cost":"cash","validation_ms":now+86400000,"validation_metric":"next report","confidence":60,"revision_reason":"human first record"})).unwrap();
        let draft = Box::new(d::Draft {
            parent: None,
            opportunity_id: None,
            account: a,
            catalog: t.catalog,
            instrument: t.instrument,
            decision_ms: None,
            research_ids: vec![],
            valuation_ids: vec![],
            snapshot_policy: d::SnapshotPolicy {
                market_offset,
                market_max_age: 1000,
                fx_max_age: 1000,
            },
            body,
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(&mut r, F::TypedDecisionPrepare { draft }).unwrap();
        let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::TypedDecisionFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let decision = r
            .finance_result
            .as_ref()
            .unwrap()
            .typed_decision_frozen
            .as_ref()
            .unwrap()
            .id
            .clone();
        send(
            &mut r,
            F::ExecutionLinkPrepare {
                draft: Box::new(e::Draft {
                    decision_id: decision.clone(),
                    kind: e::Kind::Attach {
                        trade_ids: vec![t.id.clone()],
                    },
                    retrospective: true,
                    purchase_tranche: None,
                    reason: "explicit sale".into(),
                }),
            },
        )
        .unwrap();
        let token = r.execution_link_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::ExecutionLinkFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        use nanfeng_core::research::sell_followup as c;
        use nanfeng_storage::research::sell_followup as sf;
        let plan = Box::new(sf::PlanDraft {
            decision_id: decision,
            trade_id: t.id,
            body: c::PlanBody {
                reason: c::Reason::CashNeed,
                extent: c::Extent::Partial,
                rationale: "Cash need".into(),
                known_information: "Original known facts".into(),
                after_sale_plan: "Review at natural months".into(),
                offset_minutes: 0,
            },
        });
        send(
            &mut r,
            F::SellPlanPrepare {
                draft: plan.clone(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                F::SellFollowupFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::SellPlanPrepare {
                draft: plan.clone(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(&mut r, F::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                F::SellFollowupFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::SellPlanPrepare {
                draft: plan.clone(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::SellFollowupFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                F::SellFollowupFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(&mut r, F::SellFollowupView).unwrap();
        let id = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .plans[0]
            .id
            .clone();
        let frozen_plan = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .plans[0]
            .clone();
        let price = native_price_selection(r.finance.as_mut().unwrap(), &frozen_plan);
        let mut total_return =
            native_total_return_selection(r.finance.as_mut().unwrap(), &frozen_plan);
        total_return.known_ms = price.spec.known_ms;
        send(
            &mut r,
            F::SellPriceObserve {
                plan_id: id.clone(),
                selection: Box::new(price.clone()),
            },
        )
        .unwrap();
        let price_read = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_price_observation
            .as_ref()
            .unwrap();
        assert!(price_read.interim && price_read.anchor_active);
        assert!(matches!(
            price_read.source.calculation.asset_change,
            nanfeng_core::research::sell_price::Rate::Exact { .. }
        ));
        // Cover the deepest supported source shape on the default stack: sell report -> period review -> typed decision.
        let related_review = {
            use nanfeng_storage::{
                financial_summary as sum, fund_portfolio as scope,
                portfolio_returns::scoped as ret, research::reviews,
            };
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64;
            let l = r.finance.as_mut().unwrap();
            let d = l
                .typed_decision_history()
                .unwrap()
                .into_iter()
                .find(|d| d.id == plan.decision_id)
                .unwrap();
            let sp = l
                .prepare_fund_portfolio_scope(
                    scope::Draft {
                        label: "sell supplemental review".into(),
                        cash_accounts: vec![d.draft.account],
                        groups: vec![],
                        reason: "explicit account boundary".into(),
                    },
                    now,
                )
                .unwrap();
            let sc = l
                .finish_fund_portfolio_scope(&sp, true, now)
                .unwrap()
                .unwrap();
            let rp = l
                .prepare_portfolio_return(
                    ret::Draft {
                        query: ret::Query {
                            from_ms: 100,
                            summary: sum::Query {
                                currency: "USD".into(),
                                at_ms: 200,
                                known_ms: now,
                                market_offset,
                                market_max_age: 1000,
                                fx_max_age: 1000,
                                valuation_policy: sum::ValuationPolicy::FundAssetsV3,
                                fund_scope: Some(sum::FundScopeQuery {
                                    id: sc.id,
                                    nav_max_age_ms: 1000,
                                }),
                            },
                        },
                        choices: vec![],
                        points: vec![],
                        reviewed: true,
                        approximate_requested: false,
                        reason: "not sell price performance".into(),
                    },
                    now,
                )
                .unwrap();
            let rf = l.finish_portfolio_return(&rp, true, now).unwrap().unwrap();
            let rd:reviews::Draft=serde_json::from_value(serde_json::json!({"parent":null,"return_id":rf.id,"research_ids":[],"valuation_ids":[],"decision_ids":[plan.decision_id],"body":{"title":"supplement only","original_judgment":"original sale","observed_result":"read source","discipline_and_risks":"retrospective","alternative_explanation":"not attribution","data_gaps":"no later price","revision_reason":"first","actions":[{"id":"11111111111111111111111111111118","text":"verify sources","due_ms":now+86400000,"state":"planned","outcome":""}]}})).unwrap();
            let pp = l.prepare_investment_review(rd, now).unwrap();
            l.finish_investment_review(&pp, true, now)
                .unwrap()
                .unwrap()
                .id
        };
        let report = Box::new(sf::ReportDraft {
            price: Some(price.clone()),
            total_return: Some(total_return),
            plan_id: id.clone(),
            months: 1,
            parent: None,
            review_id: Some(related_review),
            body: c::ReportBody {
                reason_assessment: "Review reason".into(),
                information_vs_outcome: "Then versus now".into(),
                short_term_volatility: "Not outcome alone".into(),
                rule_review: "Proposal only".into(),
                absolute_performance_gap: "No price source".into(),
                benchmark_performance_gap: "No benchmark source".into(),
                data_gaps: "Explicit gaps".into(),
                revision_reason: "First human report".into(),
            },
        });
        send(
            &mut r,
            F::SellReportPrepare {
                draft: report.clone(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::SellFollowupFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        send(&mut r, F::SellFollowupView).unwrap();
        let saved = &r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .reports;
        assert_eq!(saved.len(), 1);
        let total = saved[0].sources.total_return.as_ref().unwrap();
        let nanfeng_core::research::sell_total_return::Outcome::Exact {
            initial_value,
            terminal_value,
            ..
        } = &total.calculation.result
        else {
            panic!("native total return must be exact")
        };
        assert_eq!(
            (
                initial_value.numerator.as_str(),
                initial_value.denominator.as_str()
            ),
            ("12", "1")
        );
        assert_eq!(
            (
                terminal_value.numerator.as_str(),
                terminal_value.denominator.as_str()
            ),
            ("66", "5")
        );
        assert!(total.comparison.is_none());
        check_sell_lifecycle_native(&mut r, &p.key(), &id, &plan.body);
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(
            &mut r,
            F::SellPriceObserve {
                plan_id: id.clone(),
                selection: Box::new(price),
            },
        )
        .unwrap();
        send(&mut r, F::SellFollowupView).unwrap();
        assert!(
            send(
                &mut r,
                F::SellPlanRevisionPrepare {
                    parent: id.clone(),
                    body: Box::new(plan.body.clone()),
                    reason: "readonly".into()
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        assert!(
            send(
                &mut r,
                F::SellPlanCancelPrepare {
                    parent: id.clone(),
                    reason: "readonly".into()
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        assert!(
            send(&mut r, F::SellPlanPrepare { draft: plan })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(&mut r, F::SellReportPrepare { draft: report })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(
                &mut r,
                F::SellFollowupFinish {
                    token: "deny".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        r.lock();
        assert!(r.sell_followup_pending.is_none());
        assert!(send(&mut r, F::SellFollowupView).is_err());
    }
    #[inline(never)]
    fn check_sell_lifecycle_native(
        r: &mut Runtime<Keys>,
        key: &str,
        id: &str,
        body: &nanfeng_core::research::sell_followup::PlanBody,
    ) {
        use crate::ledger::Request as F;
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: key.into(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        for context in [false, true] {
            send(
                r,
                F::SellPlanRevisionPrepare {
                    parent: id.into(),
                    body: Box::new(body.clone()),
                    reason: "correct plan".into(),
                },
            )
            .unwrap();
            let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
            if context {
                send(r, F::FundCancel).unwrap();
                assert!(
                    send(
                        r,
                        F::SellFollowupFinish {
                            token,
                            publish: true,
                            confirmed: true
                        }
                    )
                    .is_err()
                )
            } else {
                assert!(
                    send(
                        r,
                        F::SellFollowupFinish {
                            token,
                            publish: true,
                            confirmed: false
                        }
                    )
                    .is_err()
                )
            }
        }
        send(
            r,
            F::SellPlanRevisionPrepare {
                parent: id.into(),
                body: Box::new(body.clone()),
                reason: "correct plan".into(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::SellFollowupFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert!(
            send(
                r,
                F::SellFollowupFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        assert!(r.finance_result.is_none());
        send(r, F::SellFollowupView).unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .sell_followup_view
                .as_ref()
                .unwrap()
                .plans
                .len(),
            2
        );
        let corrected = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .plans
            .last()
            .unwrap()
            .id
            .clone();
        send(
            r,
            F::SellPlanCancelPrepare {
                parent: corrected.clone(),
                reason: "preview only".into(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::SellFollowupFinish {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .sell_followup_view
                .as_ref()
                .unwrap()
                .cancellations
                .is_empty()
        );
        send(
            r,
            F::SellPlanCancelPrepare {
                parent: corrected,
                reason: "record cancellation".into(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::SellFollowupFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let cancelled = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap()
            .cancellations
            .last()
            .unwrap()
            .id
            .clone();
        send(
            r,
            F::SellPlanRevisionPrepare {
                parent: cancelled,
                body: Box::new(body.clone()),
                reason: "explicit restoration".into(),
            },
        )
        .unwrap();
        let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
        send(
            r,
            F::SellFollowupFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let view = r
            .finance_result
            .as_ref()
            .unwrap()
            .sell_followup_view
            .as_ref()
            .unwrap();
        assert_eq!(
            view.plans
                .last()
                .unwrap()
                .revision
                .as_ref()
                .unwrap()
                .version,
            4
        );
        assert_eq!(view.reports.len(), 1);
    }
    #[test]
    fn typed_decision_and_execution_preview_identity_gates() {
        use crate::ledger::Request as F;
        use nanfeng_storage::research::decisions::{self as d, links as e};
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let l = r.finance.as_mut().unwrap();
        let pv = l
            .preview(
                Input::Account {
                    label: "decision account".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 1,
                    evidence: "synthetic".into(),
                },
                100,
            )
            .unwrap();
        let a = l.confirm(&pv.token, 101).unwrap().result.account.id;
        let pv = l
            .preview(
                Input::Trade {
                    account: a.clone(),
                    side: nanfeng_core::trade_executions::TradeSide::Buy,
                    quantity: "2".parse().unwrap(),
                    price: "10".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 110,
                    settlement_ms: 110,
                    evidence: "canonical existing buy".into(),
                },
                120,
            )
            .unwrap();
        let t = l.confirm(&pv.token, 121).unwrap().result.trades[0].clone();
        let market_offset = freeze_current_market_quote(l, &t.listing, now);
        let body=serde_json::from_value(serde_json::json!({"currency":"USD","listing":t.listing,"listing_revision":t.listing_revision,"title":"human decision","stage":"decision","action":"buy","planned_price":"10","planned_quantity":"10","planned_amount":"100","target_weight":"0.1","missing_values":"","reason":"original rationale","assumptions":"growth","risks":"cost","invalidation":"decline","alternatives":"wait","opportunity_cost":"cash","validation_ms":now+86400000,"validation_metric":"next report","confidence":60,"revision_reason":"human first record"})).unwrap();
        let draft = Box::new(d::Draft {
            parent: None,
            opportunity_id: None,
            account: a,
            catalog: t.catalog,
            instrument: t.instrument,
            decision_ms: None,
            research_ids: vec![],
            valuation_ids: vec![],
            snapshot_policy: d::SnapshotPolicy {
                market_offset,
                market_max_age: 1000,
                fx_max_age: 1000,
            },
            body,
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            &mut r,
            F::TypedDecisionPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                F::TypedDecisionFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::TypedDecisionPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
        send(&mut r, F::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                F::TypedDecisionFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::TypedDecisionPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::TypedDecisionFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let decision = r
            .finance_result
            .as_ref()
            .unwrap()
            .typed_decision_frozen
            .as_ref()
            .unwrap()
            .id
            .clone();
        assert!(
            send(
                &mut r,
                F::TypedDecisionFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::ExecutionLinkChoices {
                decision_id: decision.clone(),
            },
        )
        .unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .execution_link_choices
                .as_ref()
                .unwrap()
                .len(),
            1
        );
        let link = Box::new(e::Draft {
            decision_id: decision,
            kind: e::Kind::Attach {
                trade_ids: vec![t.id],
            },
            retrospective: true,
            purchase_tranche: None,
            reason: "explicit retrospective only".into(),
        });
        send(
            &mut r,
            F::ExecutionLinkPrepare {
                draft: link.clone(),
            },
        )
        .unwrap();
        let token = r.execution_link_pending.as_ref().unwrap().token.clone();
        assert!(
            send(
                &mut r,
                F::ExecutionLinkFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::ExecutionLinkPrepare {
                draft: link.clone(),
            },
        )
        .unwrap();
        let token = r.execution_link_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::TypedDecisionPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                F::ExecutionLinkFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            F::ExecutionLinkPrepare {
                draft: link.clone(),
            },
        )
        .unwrap();
        let token = r.execution_link_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            F::ExecutionLinkFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                F::ExecutionLinkFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        // Exercise the nested typed-source review through the real Runtime dispatch, including post-save replay.
        {
            use nanfeng_storage::{
                financial_summary as sum, fund_portfolio as scope,
                portfolio_returns::scoped as ret, research::reviews as review,
            };
            let l = r.finance.as_mut().unwrap();
            let sp = l
                .prepare_fund_portfolio_scope(
                    scope::Draft {
                        label: "review execution scope".into(),
                        cash_accounts: vec![draft.account.clone()],
                        groups: vec![],
                        reason: "explicit".into(),
                    },
                    now,
                )
                .unwrap();
            let sc = l
                .finish_fund_portfolio_scope(&sp, true, now)
                .unwrap()
                .unwrap();
            let rp = l
                .prepare_portfolio_return(
                    ret::Draft {
                        query: ret::Query {
                            from_ms: 100,
                            summary: sum::Query {
                                currency: "USD".into(),
                                at_ms: 200,
                                known_ms: now,
                                market_offset,
                                market_max_age: 1000,
                                fx_max_age: 1000,
                                valuation_policy: sum::ValuationPolicy::FundAssetsV3,
                                fund_scope: Some(sum::FundScopeQuery {
                                    id: sc.id,
                                    nav_max_age_ms: 1000,
                                }),
                            },
                        },
                        choices: vec![],
                        points: vec![],
                        reviewed: true,
                        approximate_requested: false,
                        reason: "native nested source".into(),
                    },
                    now,
                )
                .unwrap();
            let rf = l.finish_portfolio_return(&rp, true, now).unwrap().unwrap();
            let rd:Box<review::Draft>=serde_json::from_value(serde_json::json!({"parent":null,"return_id":rf.id,"research_ids":[],"valuation_ids":[],"decision_ids":[link.decision_id],"body":{"title":"native typed execution review","original_judgment":"original","observed_result":"partial execution","discipline_and_risks":"retrospective","alternative_explanation":"not attribution","data_gaps":"missing market","revision_reason":"first","actions":[{"id":"11111111111111111111111111111119","text":"verify","due_ms":now+86400000,"state":"planned","outcome":""}]}})).unwrap();
            send(&mut r, F::InvestmentReviewPrepare { draft: rd }).unwrap();
            let token = r.investment_review_pending.as_ref().unwrap().token.clone();
            send(
                &mut r,
                F::InvestmentReviewFinish {
                    token,
                    publish: true,
                    confirmed: true,
                },
            )
            .unwrap();
            let frozen = r
                .finance_result
                .as_ref()
                .unwrap()
                .investment_review_frozen
                .as_ref()
                .unwrap();
            assert_eq!(
                frozen.sources.decisions[0]
                    .execution
                    .current
                    .as_ref()
                    .unwrap()
                    .quantity
                    .to_string(),
                "2"
            );
            let old = serde_json::to_vec(frozen).unwrap();
            send(&mut r, F::InvestmentReviewView).unwrap();
            assert_eq!(
                serde_json::to_vec(
                    &r.finance_result
                        .as_ref()
                        .unwrap()
                        .investment_review_view
                        .as_ref()
                        .unwrap()
                        .history[0]
                )
                .unwrap(),
                old
            );
        }
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, F::TypedDecisionView).unwrap();
        assert!(
            send(&mut r, F::TypedDecisionPrepare { draft })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(&mut r, F::ExecutionLinkPrepare { draft: link })
                .unwrap_err()
                .contains("只读")
        );
        assert!(
            send(
                &mut r,
                F::ExecutionLinkFinish {
                    token: "deny".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        r.lock();
        assert!(r.execution_link_pending.is_none());
        assert!(r.typed_decision_pending.is_none());
        assert!(send(&mut r, F::TypedDecisionView).is_err());
    }
    #[test]
    fn investment_review_native_single_use_checkbox_context_and_readonly() {
        use nanfeng_core::research::reviews::{Action, Body, State};
        use nanfeng_storage::{
            financial_summary as sum, fund_portfolio as scope, portfolio_returns::scoped as ret,
            research::reviews as review,
        };
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let l = r.finance.as_mut().unwrap();
        let pv = l
            .preview(
                Input::Account {
                    label: "review source".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 50,
                    evidence: "synthetic opening".into(),
                },
                101,
            )
            .unwrap();
        let a = l.confirm(&pv.token, 102).unwrap().result.account.id;
        let pv = l
            .prepare_fund_portfolio_scope(
                scope::Draft {
                    label: "review range".into(),
                    cash_accounts: vec![a],
                    groups: vec![],
                    reason: "explicit source".into(),
                },
                103,
            )
            .unwrap();
        let s = l
            .finish_fund_portfolio_scope(&pv, true, 104)
            .unwrap()
            .unwrap();
        let q = ret::Query {
            from_ms: 100,
            summary: sum::Query {
                currency: "USD".into(),
                at_ms: 86400100,
                known_ms: 86400200,
                market_offset: 0,
                market_max_age: 1000,
                fx_max_age: 1000,
                valuation_policy: sum::ValuationPolicy::FundAssetsV3,
                fund_scope: Some(sum::FundScopeQuery {
                    id: s.id,
                    nav_max_age_ms: 1000,
                }),
            },
        };
        let pv = l
            .prepare_portfolio_return(
                ret::Draft {
                    query: q,
                    choices: vec![],
                    points: vec![],
                    reviewed: true,
                    approximate_requested: false,
                    reason: "source review".into(),
                },
                86400300,
            )
            .unwrap();
        let f = l
            .finish_portfolio_return(&pv, true, 86400301)
            .unwrap()
            .unwrap();
        let draft = Box::new(review::Draft {
            decision_ids: vec![],
            parent: None,
            return_id: f.id,
            research_ids: vec![],
            valuation_ids: vec![],
            body: Body {
                title: "human review".into(),
                original_judgment: "original".into(),
                observed_result: "frozen result".into(),
                discipline_and_risks: "no execution".into(),
                alternative_explanation: "other causes".into(),
                data_gaps: "no attribution".into(),
                revision_reason: "initial human review".into(),
                actions: vec![Action {
                    id: "11111111111111111111111111111111".into(),
                    text: "check source".into(),
                    due_ms: 99999999,
                    state: State::Planned,
                    outcome: String::new(),
                }],
            },
        });
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        for (token_override, confirmed) in [(true, true), (false, false)] {
            send(
                &mut r,
                crate::ledger::Request::InvestmentReviewPrepare {
                    draft: draft.clone(),
                },
            )
            .unwrap();
            let token = if token_override {
                "wrong".into()
            } else {
                r.investment_review_pending.as_ref().unwrap().token.clone()
            };
            assert!(
                send(
                    &mut r,
                    crate::ledger::Request::InvestmentReviewFinish {
                        token,
                        publish: true,
                        confirmed
                    }
                )
                .is_err()
            );
            assert!(r.investment_review_pending.is_none());
        }
        send(
            &mut r,
            crate::ledger::Request::InvestmentReviewPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.investment_review_pending.as_ref().unwrap().token.clone();
        send(&mut r, crate::ledger::Request::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::InvestmentReviewFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::InvestmentReviewPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.investment_review_pending.as_ref().unwrap().token.clone();
        send(&mut r, crate::ledger::Request::InvestmentReviewView).unwrap();
        assert!(r.investment_review_pending.is_some());
        send(
            &mut r,
            crate::ledger::Request::InvestmentReviewFinish {
                token,
                publish: false,
                confirmed: false,
            },
        )
        .unwrap();
        assert!(
            r.finance
                .as_mut()
                .unwrap()
                .investment_review_view()
                .unwrap()
                .history
                .is_empty()
        );
        send(
            &mut r,
            crate::ledger::Request::InvestmentReviewPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.investment_review_pending.as_ref().unwrap().token.clone();
        send(
            &mut r,
            crate::ledger::Request::InvestmentReviewFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::InvestmentReviewFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err()
        );
        assert_eq!(
            r.finance
                .as_mut()
                .unwrap()
                .investment_review_view()
                .unwrap()
                .history
                .len(),
            1
        );
        send(
            &mut r,
            crate::ledger::Request::InvestmentReviewPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::InvestmentReviewView).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::InvestmentReviewPrepare { draft }
            )
            .unwrap_err()
            .contains("只读")
        );
        assert!(
            send(
                &mut r,
                crate::ledger::Request::InvestmentReviewFinish {
                    token: "deny".into(),
                    publish: true,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("只读")
        );
        r.lock();
        assert!(r.investment_review_pending.is_none());
        assert!(send(&mut r, crate::ledger::Request::InvestmentReviewView).is_err());
    }
    #[test]
    fn portfolio_return_preview_invalidation_checkbox_lock_and_readonly() {
        use nanfeng_storage::{
            financial_summary as sum, fund_portfolio as scope, portfolio_returns::scoped as ret,
        };
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let l = r.finance.as_mut().unwrap();
        let pv = l
            .preview(
                Input::Account {
                    label: "return source".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 50,
                    evidence: "synthetic opening".into(),
                },
                101,
            )
            .unwrap();
        let a = l.confirm(&pv.token, 102).unwrap().result.account.id;
        let pv = l
            .prepare_fund_portfolio_scope(
                scope::Draft {
                    label: "return range".into(),
                    cash_accounts: vec![a],
                    groups: vec![],
                    reason: "explicit source".into(),
                },
                103,
            )
            .unwrap();
        let s = l
            .finish_fund_portfolio_scope(&pv, true, 104)
            .unwrap()
            .unwrap();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let q = ret::Query {
            from_ms: 100,
            summary: sum::Query {
                currency: "USD".into(),
                at_ms: 86400100,
                known_ms: 0,
                market_offset: 0,
                market_max_age: 1000,
                fx_max_age: 1000,
                valuation_policy: sum::ValuationPolicy::FundAssetsV3,
                fund_scope: Some(sum::FundScopeQuery {
                    id: s.id,
                    nav_max_age_ms: 1000,
                }),
            },
        };
        send(
            &mut r,
            crate::ledger::Request::PortfolioReturnSources { query: q.clone() },
        )
        .unwrap();
        let sources = r
            .finance_result
            .as_ref()
            .unwrap()
            .portfolio_return_sources
            .as_ref()
            .unwrap();
        let draft = Box::new(ret::Draft {
            query: ret::Query {
                summary: sources.closing.query.clone(),
                from_ms: q.from_ms,
            },
            choices: vec![],
            points: vec![],
            reviewed: true,
            approximate_requested: true,
            reason: "all values and fees reviewed".into(),
        });
        send(
            &mut r,
            crate::ledger::Request::PortfolioReturnPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.portfolio_return_pending.as_ref().unwrap().id.clone();
        assert_eq!(
            r.portfolio_return_pending
                .as_ref()
                .unwrap()
                .report
                .result
                .money_pnl
                .unwrap()
                .to_string(),
            "0"
        );
        send(&mut r, crate::ledger::Request::FundCancel).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::PortfolioReturnFinish {
                    token,
                    publish: true,
                    confirmed: true,
                    period_coverage: None,
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::PortfolioReturnPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.portfolio_return_pending.as_ref().unwrap().id.clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::PortfolioReturnFinish {
                    token,
                    publish: true,
                    confirmed: false,
                    period_coverage: None,
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::PortfolioReturnPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.portfolio_return_pending.as_ref().unwrap().id.clone();
        send(
            &mut r,
            crate::ledger::Request::PortfolioReturnFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
                period_coverage: None,
            },
        )
        .unwrap();
        assert!(
            r.finance_result
                .as_ref()
                .unwrap()
                .portfolio_return_frozen
                .is_some()
        );
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::PortfolioReturnHistory).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::PortfolioReturnPrepare { draft }
            )
            .is_err()
        );
        assert!(
            send(
                &mut r,
                crate::ledger::Request::PortfolioReturnFinish {
                    token,
                    publish: true,
                    confirmed: true,
                    period_coverage: None,
                }
            )
            .is_err()
        );
        r.lock();
        assert!(send(&mut r, crate::ledger::Request::PortfolioReturnHistory).is_err());
    }
    #[test]
    fn summary_requires_identity_and_explicit_freeze_and_readonly_blocks_writes() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let q = nanfeng_storage::financial_summary::Query {
            currency: "USD".into(),
            at_ms: 100,
            known_ms: 0,
            market_offset: 0,
            market_max_age: 1000,
            fx_max_age: 1000,
            valuation_policy: Default::default(),
            fund_scope: None,
        };
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            &mut r,
            crate::ledger::Request::SummaryRead { query: q.clone() },
        )
        .unwrap();
        let report = r
            .finance_result
            .as_ref()
            .unwrap()
            .summary
            .as_ref()
            .unwrap()
            .clone();
        assert!(report.total.is_none());
        assert_eq!(
            report.query.valuation_policy,
            nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2
        );
        let mut legacy = report.query.clone();
        legacy.valuation_policy = Default::default();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::SummaryFreeze {
                    query: legacy,
                    expected: report.fingerprint.clone(),
                    expected_net_worth: None,
                    confirmed: true
                }
            )
            .unwrap_err()
            .contains("旧口径")
        );

        assert!(
            send(
                &mut r,
                crate::ledger::Request::SummaryFreeze {
                    query: report.query.clone(),
                    expected: report.fingerprint.clone(),
                    expected_net_worth: None,
                    confirmed: false
                }
            )
            .is_err()
        );
        assert!(
            r.act(Request::Finance {
                key: "foreign".into(),
                access_id: r.access_id.clone(),
                operation: Box::new(crate::ledger::Request::SummaryRead { query: q.clone() })
            })
            .is_err()
        );
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(&mut r, crate::ledger::Request::SummaryRead { query: q }).unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        send(&mut r, crate::ledger::Request::SummaryHistory).unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::SummaryFreeze {
                    query: report.query,
                    expected: report.fingerprint,
                    expected_net_worth: None,
                    confirmed: true
                }
            )
            .is_err()
        );
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FxFile {
                    command_id: None,
                    raw: vec![],
                    reason: "fixture".into(),
                    authorized_local: true
                }
            )
            .is_err()
        );
    }
    #[test]
    fn terminal_requests_read_identity_ledger_and_recovery_rejects_market_archival() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let pv = r
            .finance
            .as_mut()
            .unwrap()
            .preview(
                Input::Account {
                    label: "terminal synthetic".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 10,
                    evidence: "fixture".into(),
                },
                100,
            )
            .unwrap();
        let account = r
            .finance
            .as_mut()
            .unwrap()
            .confirm(&pv.token, 101)
            .unwrap()
            .result
            .account
            .id;
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        send(
            &mut r,
            crate::ledger::Request::Terminal {
                account: account.clone(),
                offset: 0,
                max_age: 300000,
            },
        )
        .unwrap();
        let view = r
            .finance_result
            .as_ref()
            .unwrap()
            .terminal
            .as_ref()
            .unwrap();
        assert_eq!(view.ledger.view.cash.to_string(), "100");
        assert!(view.official_account_value.is_none());
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        send(
            &mut r,
            crate::ledger::Request::Terminal {
                account,
                offset: 0,
                max_age: 300000,
            },
        )
        .unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        let source = nanfeng_core::market_intake::SourceContract {
            name: "synthetic".into(),
            version: "1".into(),
            kind: nanfeng_core::market_intake::DataKind::Quote,
            permission: nanfeng_core::market_intake::Permission::LocalUseDeclared,
            allows_cache: true,
            allows_display: true,
            coverage: nanfeng_core::market_intake::Coverage::Partial,
            from_ms: 1,
            to_ms: 2,
            delay_ms: None,
        };
        assert!(
            send(
                &mut r,
                crate::ledger::Request::MarketFile {
                    listing: "11111111111111111111111111111111".into(),
                    offset: 0,
                    market_date: "1970-01-01".into(),
                    source,
                    raw: vec![]
                }
            )
            .unwrap_err()
            .contains("只读")
        );
    }
    #[test]
    fn switching_requests_close_review_reopen_active_and_lock_discards_preview() {
        let (temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let grant = r.cache.offline(&p.key()).unwrap();
        let main = r.finance.as_mut().unwrap();
        let backup = main.backup_finance(&temp.path().join("backups")).unwrap();
        let code = main.reveal_recovery(&backup.id).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let (pending, view) = nanfeng_storage::financial_recovery::prepare(
            &r.finance_root.join("recovered").join(p.key()),
            &grant,
            &std::fs::read(backup.package_path).unwrap(),
            &code,
            now,
        )
        .unwrap();
        let (candidate, workspace) = pending
            .confirm(&view.token, &grant, r.keys.clone(), now)
            .unwrap();
        drop(candidate);
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        assert!(
            send(
                &mut r,
                crate::ledger::Request::SwitchPreview {
                    candidate: Some(workspace.id.clone()),
                    rollback: None,
                    reason: "not reviewed".into()
                }
            )
            .is_err()
        );
        send(
            &mut r,
            crate::ledger::Request::RecoveryOpen {
                workspace: Some(workspace.id.clone()),
            },
        )
        .unwrap();
        assert!(r.finance_result.as_ref().unwrap().readonly);
        assert!(send(&mut r, crate::ledger::Request::Backup).is_err());
        assert!(send(&mut r, crate::ledger::Request::BackupMaterials).is_err());
        send(
            &mut r,
            crate::ledger::Request::SwitchPreview {
                candidate: Some(workspace.id.clone()),
                rollback: None,
                reason: "synthetic cancel".into(),
            },
        )
        .unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .switch_preview
            .as_ref()
            .unwrap()
            .token
            .clone();
        assert!(r.finance.is_none());
        send(&mut r, crate::ledger::Request::SwitchCancel).unwrap();
        assert_eq!(
            r.finance_result
                .as_ref()
                .unwrap()
                .switch_status
                .as_ref()
                .unwrap()
                .revision,
            0
        );
        assert!(send(&mut r, crate::ledger::Request::SwitchConfirm { token }).is_err());
        send(
            &mut r,
            crate::ledger::Request::RecoveryOpen {
                workspace: Some(workspace.id.clone()),
            },
        )
        .unwrap();
        send(
            &mut r,
            crate::ledger::Request::SwitchPreview {
                candidate: Some(workspace.id),
                rollback: None,
                reason: "synthetic activate".into(),
            },
        )
        .unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .switch_preview
            .as_ref()
            .unwrap()
            .token
            .clone();
        send(
            &mut r,
            crate::ledger::Request::SwitchConfirm {
                token: token.clone(),
            },
        )
        .unwrap();
        assert!(!r.finance_result.as_ref().unwrap().readonly);
        assert!(r.finance_workspace.is_none());
        assert!(r.finance_location().contains("main-generations"));
        send(
            &mut r,
            crate::ledger::Request::SwitchPreview {
                candidate: None,
                rollback: Some(token),
                reason: "pending rollback".into(),
            },
        )
        .unwrap();
        let token = r
            .finance_result
            .as_ref()
            .unwrap()
            .switch_preview
            .as_ref()
            .unwrap()
            .token
            .clone();
        r.lock();
        assert!(r.finance.is_none() && r.active_control.is_none());
        let mut control = nanfeng_storage::active_finance::ActiveControl::open(
            &r.finance_root,
            r.keys.clone(),
            &grant,
        )
        .unwrap();
        assert!(control.confirm(&grant, &token, now).is_err());
        assert_eq!(control.status().unwrap().revision, 1);
    }
    #[test]
    fn active_resolver_preserves_legacy_and_fails_closed_without_control_key() {
        let (_temp, mut r, p) = runtime();
        let fixture = r.finance.as_mut().unwrap();
        let preview = fixture
            .preview(
                Input::Account {
                    label: "retained legacy".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 10,
                    evidence: "synthetic resolver fixture".into(),
                },
                100,
            )
            .unwrap();
        fixture.confirm(&preview.token, 101).unwrap();
        r.finance = None;
        let grant = r.cache.offline(&p.key()).unwrap();
        let legacy = r.finance_root.join(p.key());
        let mut main = r.open_main_finance(&grant, false).unwrap();
        assert_eq!(main.accounts().unwrap().len(), 1);
        assert_eq!(
            r.active_control.as_ref().unwrap().location(),
            legacy.display().to_string()
        );
        assert!(
            nanfeng_storage::active_finance::ActiveControl::open(
                &r.finance_root,
                r.keys.clone(),
                &grant
            )
            .is_err()
        );
        drop(main);
        r.active_control = None;
        let mut reopened = r.open_main_finance(&grant, false).unwrap();
        assert_eq!(reopened.accounts().unwrap().len(), 1);
        drop(reopened);
        r.active_control = None;
        r.keys = Arc::new(Keys::default());
        assert!(r.open_main_finance(&grant, false).is_err());
        assert!(legacy.exists());
        assert!(r.active_control.is_none());
    }
    #[test]
    fn missing_main_finance_never_initializes_without_explicit_first_create() {
        let (temp, mut r, p) = runtime();
        r.finance = None;
        r.mode = "offline".into();
        r.finance_root = temp.path().join("fresh-finance");
        std::fs::create_dir(&r.finance_root).unwrap();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        for operation in [
            crate::ledger::Request::Open { create: false },
            crate::ledger::Request::Accounts,
            crate::ledger::Request::RecoveryOpen { workspace: None },
        ] {
            assert!(send(&mut r, operation).is_err());
            assert!(!r.finance_root.join(p.key()).exists());
        }
        send(&mut r, crate::ledger::Request::Open { create: true }).unwrap();
        assert!(r.finance.as_mut().unwrap().accounts().unwrap().is_empty());
        r.finance = None;
        send(&mut r, crate::ledger::Request::Open { create: false }).unwrap();
        r.finance = None;
        let original = r.finance_root.join(p.key());
        let preserved = temp.path().join("missing-original-preserved");
        std::fs::rename(&original, &preserved).unwrap();
        assert!(send(&mut r, crate::ledger::Request::Accounts).is_err());
        assert!(send(&mut r, crate::ledger::Request::Open { create: true }).is_err());
        assert!(!original.exists());
        std::fs::rename(preserved, &original).unwrap();
        r.active_control = None;
        r.keys = Arc::new(Keys::default());
        assert!(send(&mut r, crate::ledger::Request::Open { create: true }).is_err());
        assert!(original.exists());
    }
    #[test]
    fn settlement_preview_checkbox_and_cross_domain_invalidation() {
        let (_temp, mut r, p) = runtime();
        r.mode = "offline".into();
        let send = |r: &mut Runtime<Keys>, operation| {
            r.act(Request::Finance {
                key: p.key(),
                access_id: r.access_id.clone(),
                operation: Box::new(operation),
            })
        };
        let ledger = r.finance.as_mut().unwrap();
        let profile = ledger
            .configure_fund(
                nanfeng_core::fund_platforms::FundPlatform::Southern,
                true,
                "fixture".into(),
                true,
                100,
            )
            .unwrap();
        let file=ledger.archive_fund(&profile.id,"fixture.json".into(),br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(),true,170).unwrap();
        ledger
            .confirm_fund(&file.id, &file.raw_sha256, true, 180)
            .unwrap();
        let draft = nanfeng_storage::identity_fund_orders::Draft {
            distribution_ref: None,
            corrects: None,
            statement_id: file.id,
            kind: nanfeng_core::fund_orders::FundOrderKind::Subscribe,
            currency: "CNY".into(),
            amount: Some("20".parse().unwrap()),
            shares: None,
            order_ms: 100,
            estimate: None,
            estimate_ms: None,
            reason: "explicit local only".into(),
        };

        let fid = draft.statement_id.clone();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let l = r.finance.as_mut().unwrap();
        let ap = l
            .preview_mapped(
                nanfeng_storage::ledger_workflow::Input::Account {
                    label: "settlement cash".into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: 50,
                    evidence: "synthetic".into(),
                },
                now,
                Some("CNY".into()),
                None,
            )
            .unwrap();
        let account = l.confirm(&ap.token, now).unwrap().result.account.id;
        let pv = l.prepare_fund_order(draft, now).unwrap();
        let o = match &pv {
            nanfeng_storage::identity_fund_orders::Preview::Candidate(x) => x.order.clone(),
            _ => panic!(),
        };
        l.finish_fund_order_preview(&pv, true, now).unwrap();
        let cf=l.archive_fund_confirmation(&o.id,"confirm.json".into(),serde_json::to_vec(&json!({"order_id":o.id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap(),true,now).unwrap();
        let cp = l.prepare_fund_confirmation(&cf.id, now).unwrap();
        l.finish_fund_order_preview(&cp, true, now).unwrap();
        let sf=l.archive_fund_settlement(&o.id,"settled.json".into(),serde_json::to_vec(&json!({"order_id":o.id,"confirmation_id":cf.id,"order_source_fingerprint":o.source_fingerprint,"confirmation_evidence_fingerprint":cf.raw_sha256,"currency":"CNY","source":"bank","source_ref":"one","status":"settled","settlement_ms":140,"actual_amount":"22","fee_amount":"2"})).unwrap(),true,now).unwrap();
        let draft = nanfeng_storage::fund_settlements::Draft {
            file_id: sf.id,
            cash_account: account.clone(),
            choice: nanfeng_storage::fund_settlements::Choice::Create {
                business_order: 1,
                order_domain: "explicit bank order".into(),
            },
            reason: "review".into(),
        };
        send(&mut r, crate::ledger::Request::FundPrepare { file_id: fid }).unwrap();
        let old = r.fund_pending.as_ref().unwrap().0.token.clone();
        send(
            &mut r,
            crate::ledger::Request::FundSettlementPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FundConfirm {
                    token: old,
                    confirmed: true
                }
            )
            .is_err(),
            "entering settlement must invalidate an older fund preview"
        );
        send(
            &mut r,
            crate::ledger::Request::FundSettlementPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_settlement_pending.as_ref().unwrap().id.clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::ResearchPrepare {
                    candidate_id: "missing".into(),
                    reason: "new preview".into()
                }
            )
            .is_err()
        );
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FundSettlementFinish {
                    token,
                    publish: true,
                    confirmed: true
                }
            )
            .is_err(),
            "other prepare attempts must invalidate settlement"
        );
        send(
            &mut r,
            crate::ledger::Request::FundSettlementPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = r.fund_settlement_pending.as_ref().unwrap().id.clone();
        assert!(
            send(
                &mut r,
                crate::ledger::Request::FundSettlementFinish {
                    token,
                    publish: true,
                    confirmed: false
                }
            )
            .is_err()
        );
        assert_eq!(
            r.finance
                .as_mut()
                .unwrap()
                .read(&account, now)
                .unwrap()
                .view
                .cash
                .to_string(),
            "100"
        );
        send(
            &mut r,
            crate::ledger::Request::FundSettlementPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        r.finance_workspace = Some("11111111111111111111111111111111".into());
        for op in [
            crate::ledger::Request::FundSettlementPrepare {
                draft: draft.clone(),
            },
            crate::ledger::Request::FundSettlementArchive {
                order_id: o.id,
                name: "deny".into(),
                raw: vec![1],
                authorized: true,
            },
            crate::ledger::Request::FundSettlementFinish {
                token: "deny".into(),
                publish: true,
                confirmed: true,
            },
        ] {
            assert!(send(&mut r, op).unwrap_err().contains("只读"))
        }
        r.lock();
        assert!(r.fund_settlement_pending.is_none());
    }

    #[test]
    fn security_revision_native_preview_confirmation_and_lock_cleanup() {
        use nanfeng_core::securities::InstrumentKind;
        use nanfeng_storage::security_revision::Draft;

        let (_temp, mut runtime, profile) = runtime();
        runtime.mode = "offline".into();
        let now = clock();
        let security = runtime
            .finance
            .as_mut()
            .unwrap()
            .define_security(
                "OLD",
                "XNAS",
                "USD",
                "Synthetic issuer",
                "explicit synthetic identity",
                InstrumentKind::Stock,
                "UTC",
                now - 10_000,
                now - 9_000,
            )
            .unwrap();
        let draft = Draft {
            listing: security.listing.clone(),
            expected_revision: 1,
            symbol: "NEW".into(),
            venue: "XNAS".into(),
            currency: "USD".into(),
            timezone: "UTC".into(),
            effective_ms: now - 5_000,
            evidence: "synthetic issuer notice".into(),
            reason: "native route contract".into(),
        };
        send_finance(
            &mut runtime,
            &profile,
            crate::ledger::Request::SecurityRevisionPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let preview = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .security_revision_preview
            .as_ref()
            .unwrap();
        assert_eq!(preview.before.instrument, preview.after.instrument);
        assert_eq!(preview.before.symbol, "OLD");
        assert_eq!(preview.after.symbol, "NEW");
        let token = preview.token.clone();
        assert!(
            send_finance(
                &mut runtime,
                &profile,
                crate::ledger::Request::SecurityRevisionFinish {
                    token,
                    publish: true,
                    confirmed: false,
                },
            )
            .unwrap_err()
            .contains("确认")
        );

        send_finance(
            &mut runtime,
            &profile,
            crate::ledger::Request::SecurityRevisionPrepare {
                draft: draft.clone(),
            },
        )
        .unwrap();
        let token = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .security_revision_preview
            .as_ref()
            .unwrap()
            .token
            .clone();
        // Ordinary history reads preserve the active publication preview.
        send_finance(&mut runtime, &profile, crate::ledger::Request::SecurityHistory {
            listing: security.listing.clone(),
        }).unwrap();
        let history = runtime.finance_result.as_ref().unwrap().security_history.as_ref().unwrap();
        assert_eq!(history.versions.len(), 1);
        assert_eq!(history.owner, profile.user_id);
        send_finance(
            &mut runtime,
            &profile,
            crate::ledger::Request::SecurityRevisionFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let current = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .securities
            .iter()
            .find(|value| value.instrument == security.instrument)
            .unwrap();
        assert_eq!(current.symbol, "NEW");
        assert_eq!(current.revision, 2);

        send_finance(&mut runtime, &profile, crate::ledger::Request::SecurityHistory {
            listing: security.listing.clone(),
        }).unwrap();
        let history = runtime.finance_result.as_ref().unwrap().security_history.as_ref().unwrap();
        assert_eq!(history.versions.len(), 2);
        assert!(history.evidence.iter().any(|v| v.raw == b"synthetic issuer notice"));
        let saved_history = serde_json::to_value(history).unwrap();
        runtime.finance = None;
        send_finance(&mut runtime, &profile, crate::ledger::Request::SecurityHistory {
            listing: security.listing.clone(),
        }).unwrap();
        assert_eq!(serde_json::to_value(runtime.finance_result.as_ref().unwrap().security_history.as_ref().unwrap()).unwrap(), saved_history);

        let book=runtime.finance.as_mut().unwrap().securities().unwrap();
        let saved=book.iter().find(|s|s.instrument==security.instrument).unwrap();
        let saved_listing=saved.listing.clone();
        // An unrelated publication proof must not turn a present historical version into absent.
        assert!(send_finance(&mut runtime,&profile,crate::ledger::Request::FoundationRecover {
            query:nanfeng_storage::foundation_recovery::Query::Security {
                token:"wrong-token".into(),listing:saved_listing,revision:2,proof:"wrong-proof".into(),
            },
        }).is_err());

        let mut next = draft;
        next.expected_revision = 2;
        next.symbol = "NEXT".into();
        next.effective_ms = now - 1_000;
        send_finance(
            &mut runtime,
            &profile,
            crate::ledger::Request::SecurityRevisionPrepare { draft: next },
        )
        .unwrap();
        assert!(
            runtime
                .finance_result
                .as_ref()
                .unwrap()
                .security_revision_preview
                .is_some()
        );
        let p = runtime.finance_result.as_ref().unwrap().security_revision_preview.as_ref().unwrap();
        let (fenced, listing, revision, proof) = (p.token.clone(), p.after.listing.clone(), p.after.revision, p.proof.clone());
        send_finance(&mut runtime, &profile, crate::ledger::Request::FoundationRecover {
            query: nanfeng_storage::foundation_recovery::Query::Security {
                token: fenced.clone(), listing, revision, proof,
            },
        }).unwrap();
        let receipt = runtime.finance_result.as_ref().unwrap().foundation_receipt.as_ref().unwrap();
        assert!(receipt.terminal && receipt.record.is_none());
        assert!(send_finance(&mut runtime, &profile, crate::ledger::Request::SecurityRevisionFinish {
            token: fenced, publish: true, confirmed: true,
        }).is_err());
        let securities = runtime.finance.as_mut().unwrap().securities().unwrap();
        assert_eq!(securities.iter().find(|s| s.instrument == security.instrument).unwrap().revision, 2);
        runtime.lock();
        assert!(runtime.finance.is_none());
        assert!(runtime.finance_result.is_none());
    }

    #[test]
    fn foundation_recovery_liability_and_fx_fence_late_original_writes() {
        use crate::ledger::Request as F;
        use nanfeng_storage::foundation_recovery::Query;
        let (_temp, mut runtime, profile) = runtime();
        runtime.mode="offline".into();
        let now=clock();
        let ledger=runtime.finance.as_mut().unwrap();
        let account=ledger.preview(Input::Account {
            label:"synthetic recovery account".into(), opening:"0".parse().unwrap(),
            opening_ms:now-10_000, evidence:"synthetic source".into(),
        },now).unwrap();
        ledger.confirm(&account.token,now).unwrap();
        let account=ledger.accounts().unwrap()[0].id.clone();
        let preview=ledger.preview_liability_history(nanfeng_storage::ledger_workflow::LiabilityHistoryDraft {
            account:account.clone(), effective_ms:now-5_000, order:1,
            evidence:"synthetic zero liability history".into(), target:None, reason:None,
        },now).unwrap();
        let id=preview.event.id.clone();
        send_finance(&mut runtime,&profile,F::FoundationRecover {
            query:Query::Liability {id:id.clone(),account:account.clone(),history:true},
        }).unwrap();
        let receipt=runtime.finance_result.as_ref().unwrap().foundation_receipt.as_ref().unwrap();
        assert!(receipt.terminal&&receipt.record.is_none());
        assert!(send_finance(&mut runtime,&profile,F::LiabilityHistoryConfirm {token:id.clone()}).is_err());
        assert!(runtime.finance.as_mut().unwrap().liability_view(&account,None,now).unwrap().history_events.is_empty());
        let ledger=runtime.finance.as_mut().unwrap();
        let saved=ledger.preview_liability_history(nanfeng_storage::ledger_workflow::LiabilityHistoryDraft {
            account:account.clone(),effective_ms:now-5_000,order:1,
            evidence:"synthetic persisted history".into(),target:None,reason:None,
        },now).unwrap();
        ledger.confirm_liability_history(&saved.token,now).unwrap();
        send_finance(&mut runtime,&profile,F::FoundationRecover {
            query:Query::Liability {id:saved.event.id.clone(),account:account.clone(),history:true},
        }).unwrap();
        let receipt=runtime.finance_result.as_ref().unwrap().foundation_receipt.as_ref().unwrap();
        match receipt.record.as_ref().unwrap() {
            nanfeng_storage::foundation_recovery::Record::LiabilityHistory {event} => assert_eq!(event,&saved.event),
            _ => panic!("wrong recovery record"),
        }

        let id="f".repeat(32);
        let raw=b"{\"synthetic\":\"fenced FX\"}".to_vec();
        send_finance(&mut runtime,&profile,F::FxArchiveReceipt {
            command_id:Some(id.clone()),raw:raw.clone(),reason:"synthetic fence".into(),since_ms:now-1,
        }).unwrap();
        let receipt=runtime.finance_result.as_ref().unwrap().fx_archive_receipt.as_ref().unwrap();
        assert!(receipt.terminal&&receipt.absent);
        assert_eq!(receipt.command_id.as_ref(),Some(&id));
        let error=send_finance(&mut runtime,&profile,F::FxFile {
            command_id:Some(id),raw,reason:"synthetic fence".into(),authorized_local:true,
        }).unwrap_err();
        assert!(error.contains("失效"));
    }

    #[test]
    fn foundation_fx_history_reads_full_source_after_reopen_and_rejects_foreign_identity() {
        use crate::ledger::Request as F;
        let (_temp, mut runtime, profile) = runtime();
        runtime.mode = "offline".into();
        let raw = br#"{"base":"USD","quote":"EUR","rate":"0.91","effective_ms":1790726400000,"source":"synthetic history source","status":"last_known","timezone":"UTC","offset":0,"market_date":"2026-09-30","session":"trading"}"#.to_vec();
        send_finance(&mut runtime, &profile, F::FxFile {
            command_id: Some("e".repeat(32)), raw: raw.clone(), reason: "synthetic archived source".into(), authorized_local: true,
        }).unwrap();
        send_finance(&mut runtime, &profile, F::FxArchiveHistory { since_ms: 0 }).unwrap();
        let history = runtime.finance_result.as_ref().unwrap().fx_archive_history.as_ref().unwrap();
        assert_eq!(history.owner, profile.user_id);
        assert_eq!(history.records.len(), 1);
        let record = &history.records[0];
        assert_eq!(record.raw.as_bytes(), raw);
        assert_eq!(record.raw_sha256, nanfeng_core::research::bytes_hash(&raw));
        assert_eq!(record.reason, "synthetic archived source");
        assert_eq!(record.context.owner, profile.user_id);
        assert_eq!(record.context.confirmed_by, profile.user_id);
        assert!(record.local_use_declared);
        let saved = serde_json::to_value(history).unwrap();
        runtime.finance = None;
        send_finance(&mut runtime, &profile, F::FxArchiveHistory { since_ms: 0 }).unwrap();
        assert_eq!(serde_json::to_value(runtime.finance_result.as_ref().unwrap().fx_archive_history.as_ref().unwrap()).unwrap(), saved);
        runtime.finance_workspace = Some("1".repeat(32));
        send_finance(&mut runtime, &profile, F::FxArchiveHistory { since_ms: 0 }).unwrap();
        assert!(runtime.finance_result.as_ref().unwrap().readonly);
        assert!(runtime.act(Request::Finance { key: "foreign".into(), access_id: runtime.access_id.clone(), operation: Box::new(F::FxArchiveHistory { since_ms: 0 }) }).is_err());
        runtime.lock();
        assert!(send_finance(&mut runtime, &profile, F::FxArchiveHistory { since_ms: 0 }).is_err());
    }

    #[test]
    fn cross_currency_trade_cash_request_uses_the_narrow_identity_route_and_cleans_up() {
        let (_temp, mut runtime, profile) = runtime();
        runtime.mode = "offline".into();
        let error = send_finance(
            &mut runtime,
            &profile,
            crate::ledger::Request::TradeCashFxPairPreview {
                account: "a".repeat(32),
                trade_event: "b".repeat(32),
                cash_root: "c".repeat(32),
                max_age_ms: 86_400_000,
                currency_path: vec!["EUR".into(), "USD".into()],
                evidence: "synthetic confirmed FX route".into(),
            },
        )
        .unwrap_err();
        assert!(error.contains("账户不属于当前隔离库"));
        runtime.lock();
        assert!(runtime.finance.is_none());
        assert!(runtime.finance_result.is_none());
    }

    #[test]
    fn native_fund_execution_link_uses_confirmed_fund_units_and_one_time_tokens() {
        use crate::ledger::Request as F;
        use nanfeng_core::{
            fund_orders::FundOrderKind,
            fund_platforms::FundPlatform,
            research::{
                DecisionStage,
                decisions::{Action, Body},
            },
        };
        use nanfeng_storage::research::decisions::{self as decisions, fund_links};

        let (_temp, mut runtime, profile) = runtime();
        runtime.mode = "offline".into();
        let now = clock();
        let account = {
            let ledger = runtime.finance.as_mut().unwrap();
            let profile = ledger
                .configure_fund_account(
                    FundPlatform::Southern,
                    None,
                    "fund decision account".into(),
                    true,
                    "isolated native fund execution fixture".into(),
                    true,
                    now - 1_700,
                )
                .unwrap();
            (profile.account_reference, profile.id)
        };
        let (catalog, fund, listing, confirmation_id) = {
            let ledger = runtime.finance.as_mut().unwrap();
            let statement = ledger
                .archive_fund(
                    &account.1,
                    "fund-statement.json".into(),
                    br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(),
                    true,
                    now - 1_600,
                )
                .unwrap();
            let receipt = ledger
                .confirm_fund(&statement.id, &statement.raw_sha256, true, now - 1_500)
                .unwrap();
            let snapshot = receipt.report.snapshot;
            let listing = ledger
                .typed_decision_listings(&snapshot.catalog)
                .unwrap()
                .into_iter()
                .find(|listing| listing.instrument == snapshot.fund)
                .unwrap();
            let order_preview = ledger
                .prepare_fund_order(
                    nanfeng_storage::identity_fund_orders::Draft {
                        distribution_ref: None,
                        corrects: None,
                        statement_id: statement.id,
                        kind: FundOrderKind::Subscribe,
                        currency: "CNY".into(),
                        amount: Some("20".parse().unwrap()),
                        shares: None,
                        order_ms: now - 1_400,
                        estimate: None,
                        estimate_ms: None,
                        reason: "isolated confirmed fund order".into(),
                    },
                    now - 1_300,
                )
                .unwrap();
            let order_id = match &order_preview {
                nanfeng_storage::identity_fund_orders::Preview::Candidate(candidate) => {
                    candidate.order.id.clone()
                }
                _ => unreachable!(),
            };
            ledger
                .finish_fund_order_preview(&order_preview, true, now - 1_250)
                .unwrap();
            let confirmation_file = ledger
                .archive_fund_confirmation(
                    &order_id,
                    "fund-confirmation.json".into(),
                    format!(
                        r#"{{"order_id":"{order_id}","shares":"10","value":"20","nav":"2","confirmation_ms":{},"nav_ms":{},"disclosure_ms":{},"status":"confirmed"}}"#,
                        now - 1_200,
                        now - 1_200,
                        now - 1_150,
                    )
                    .into_bytes(),
                    true,
                    now - 1_100,
                )
                .unwrap();
            let confirmation_preview = ledger
                .prepare_fund_confirmation(&confirmation_file.id, now - 1_050)
                .unwrap();
            let confirmation_id = match &confirmation_preview {
                nanfeng_storage::identity_fund_orders::Preview::Confirmation(confirmation) => {
                    confirmation.confirmation.id.clone()
                }
                _ => unreachable!(),
            };
            ledger
                .finish_fund_order_preview(&confirmation_preview, true, now - 1_000)
                .unwrap();
            (snapshot.catalog, snapshot.fund, listing.id, confirmation_id)
        };

        let draft = decisions::Draft {
            parent: None,
            opportunity_id: None,
            account: account.0.clone(),
            catalog,
            instrument: fund,
            decision_ms: None,
            research_ids: vec![],
            valuation_ids: vec![],
            snapshot_policy: decisions::SnapshotPolicy {
                market_offset: 480,
                market_max_age: 1_000,
                fx_max_age: 1_000,
            },
            body: Body {
                currency: "CNY".into(),
                listing,
                listing_revision: 1,
                title: "native confirmed fund decision".into(),
                stage: DecisionStage::Decision,
                action: Action::Buy,
                planned_price: Some("2".parse().unwrap()),
                staged_purchase: Some(nanfeng_core::research::decisions::staged_purchase::Rule {
                    version: "price-budget-tranches-v1".into(),
                    tranches: vec![
                        nanfeng_core::research::decisions::staged_purchase::Tranche {
                            allocation: "0.5".parse().unwrap(),
                            max_price: "2".parse().unwrap(),
                            condition: "first synthetic tranche".into(),
                        },
                        nanfeng_core::research::decisions::staged_purchase::Tranche {
                            allocation: "0.5".parse().unwrap(),
                            max_price: "2".parse().unwrap(),
                            condition: "second synthetic tranche".into(),
                        },
                    ],
                }),
                planned_quantity: Some("10".parse().unwrap()),
                planned_amount: Some("20".parse().unwrap()),
                target_weight: None,
                missing_values: "目标权重不适用；只关联已确认基金执行".into(),
                reason: "human fund decision".into(),
                assumptions: "confirmed fund unit".into(),
                risks: "isolated fixture".into(),
                invalidation: "confirmed source revoked".into(),
                alternatives: "wait".into(),
                opportunity_cost: "cash".into(),
                validation_ms: now + 1_000,
                validation_metric: "confirmed units".into(),
                confidence: 50,
                revision_reason: "initial".into(),
            },
        };
        send_finance(
            &mut runtime,
            &profile,
            F::TypedDecisionPrepare {
                draft: Box::new(draft),
            },
        )
        .unwrap();
        let token = runtime
            .typed_decision_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        send_finance(
            &mut runtime,
            &profile,
            F::TypedDecisionFinish {
                token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let decision_id = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .typed_decision_frozen
            .as_ref()
            .unwrap()
            .id
            .clone();
        // A confirmed FundUnit order that has not been manually associated is
        // a review candidate, never an inferred execution.  Coverage must
        // expose that exact ID before a human chooses whether to link it.
        let pre_link_view = runtime
            .finance
            .as_mut()
            .unwrap()
            .typed_decision_view(clock())
            .unwrap();
        let pre_link_coverage = serde_json::to_value(&pre_link_view).unwrap();
        assert_eq!(
            pre_link_coverage["fund_coverage"][0]["unallocated_active_confirmation_ids"],
            serde_json::json!([confirmation_id.clone()])
        );
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkChoices {
                decision_id: decision_id.clone(),
            },
        )
        .unwrap();
        assert_eq!(
            runtime
                .finance_result
                .as_ref()
                .unwrap()
                .fund_execution_link_choices
                .as_ref()
                .unwrap()[0]
                .confirmation
                .id,
            confirmation_id
        );
        let invalid_tranche = send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkPrepare {
                draft: Box::new(fund_links::Draft {
                    decision_id: decision_id.clone(),
                    kind: fund_links::Kind::Attach {
                        confirmation_ids: vec![confirmation_id.clone()],
                    },
                    retrospective: true,
                    reason: "batch cannot be inferred without a declared rule".into(),
                    purchase_tranche: Some(3),
                }),
            },
        );
        assert!(
            invalid_tranche
                .unwrap_err()
                .contains("基金批次仅可用于关联")
        );
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkPrepare {
                draft: Box::new(fund_links::Draft {
                    decision_id: decision_id.clone(),
                    kind: fund_links::Kind::Attach {
                        confirmation_ids: vec![confirmation_id.clone()],
                    },
                    retrospective: true,
                    reason: "human leaves the independently confirmed fund order unassigned".into(),
                    purchase_tranche: None,
                }),
            },
        )
        .unwrap();
        let token = runtime
            .fund_execution_link_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkFinish {
                token: token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let view = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .fund_execution_link_view
            .as_ref()
            .unwrap();
        assert_eq!(
            view.links[0].current.as_ref().unwrap().shares.to_string(),
            "10"
        );
        assert_eq!(
            view.links[0].current.as_ref().unwrap().value.to_string(),
            "20"
        );
        let link_id = view.links[0].saved.id.clone();
        use nanfeng_storage::{
            financial_summary as sum, fund_portfolio as scope, portfolio_returns::scoped as ret,
            research::reviews,
        };
        let active_now = clock();
        let (active_view, review_id, review_bytes) = {
            let ledger = runtime.finance.as_mut().unwrap();
            let active = ledger.typed_decision_view(active_now).unwrap();
            assert!(
                active
                    .fund_coverage
                    .iter()
                    .find(|coverage| coverage.decision_id == decision_id)
                    .unwrap()
                    .unallocated_active_confirmation_ids
                    .is_empty(),
                "an attached confirmation must not remain an unallocated coverage candidate"
            );
            let staged = active
                .staged_purchases
                .iter()
                .find(|staged| staged.decision_id == decision_id)
                .unwrap();
            let unassigned = staged.unassigned_fund_execution.as_ref().unwrap();
            assert_eq!(
                unassigned.current.as_ref().unwrap().shares.to_string(),
                "10"
            );
            assert_eq!(unassigned.current.as_ref().unwrap().value.to_string(), "20");
            assert_eq!(
                unassigned.current_confirmation_ids,
                vec![confirmation_id.clone()]
            );
            assert!(
                staged
                    .fund_execution
                    .iter()
                    .all(|tranche| tranche.current.is_none())
            );
            let fund_group = ledger
                .fund_portfolio_inventory()
                .unwrap()
                .groups
                .into_iter()
                .find(|entry| entry.group.account == account.0)
                .unwrap()
                .group
                .id;
            let scope_preview = ledger
                .prepare_fund_portfolio_scope(
                    scope::Draft {
                        label: "native fund decision review scope".into(),
                        cash_accounts: vec![],
                        groups: vec![fund_group],
                        reason: "explicit synthetic fund decision scope".into(),
                    },
                    active_now + 1,
                )
                .unwrap();
            let fund_scope = ledger
                .finish_fund_portfolio_scope(&scope_preview, true, active_now + 1)
                .unwrap()
                .unwrap();
            let return_preview = ledger
                .prepare_portfolio_return(
                    ret::Draft {
                        query: ret::Query {
                            from_ms: now - 2_000,
                            summary: sum::Query {
                                currency: "CNY".into(),
                                at_ms: now - 900,
                                known_ms: active_now + 1,
                                market_offset: 480,
                                market_max_age: 1_000,
                                fx_max_age: 1_000,
                                valuation_policy: sum::ValuationPolicy::FundAssetsV3,
                                fund_scope: Some(sum::FundScopeQuery {
                                    id: fund_scope.id,
                                    nav_max_age_ms: 86_400_000,
                                }),
                            },
                        },
                        choices: vec![],
                        points: vec![],
                        reviewed: true,
                        approximate_requested: false,
                        reason: "synthetic fund decision review period".into(),
                    },
                    active_now + 1,
                )
                .unwrap();
            let returns = ledger
                .finish_portfolio_return(&return_preview, true, active_now + 1)
                .unwrap()
                .unwrap();
            let review_preview = ledger
                .prepare_investment_review(
                    reviews::Draft {
                        parent: None,
                        return_id: returns.id,
                        research_ids: vec![],
                        valuation_ids: vec![],
                        decision_ids: vec![decision_id.clone()],
                        body: nanfeng_core::research::reviews::Body {
                            title: "Native staged fund execution review".into(),
                            original_judgment: "Review the declared fund decision".into(),
                            observed_result: "Read the frozen confirmed fund execution".into(),
                            discipline_and_risks: "Fund confirmations remain outside tranches"
                                .into(),
                            alternative_explanation: "No market performance attribution".into(),
                            data_gaps: "No external market claim".into(),
                            revision_reason: "initial synthetic review".into(),
                            actions: vec![nanfeng_core::research::reviews::Action {
                                id: "11111111111111111111111111111119".into(),
                                text: "Recheck the confirmed fund execution".into(),
                                due_ms: now + 86_400_000,
                                state: nanfeng_core::research::reviews::State::Planned,
                                outcome: String::new(),
                            }],
                        },
                    },
                    active_now + 1,
                )
                .unwrap();
            let review = ledger
                .finish_investment_review(&review_preview, true, active_now + 1)
                .unwrap()
                .unwrap();
            let snapshot = &review.sources.decisions[0];
            assert_eq!(
                snapshot.algorithm,
                "decision-execution-review-v5-fund-coverage"
            );
            assert_eq!(
                snapshot
                    .fund_execution
                    .as_ref()
                    .unwrap()
                    .current
                    .as_ref()
                    .unwrap()
                    .shares
                    .to_string(),
                "10"
            );
            assert_eq!(
                snapshot
                    .fund_coverage
                    .as_ref()
                    .unwrap()
                    .value
                    .actual
                    .as_ref()
                    .unwrap()
                    .to_string(),
                "20"
            );
            (
                serde_json::to_value(active).unwrap(),
                review.id.clone(),
                serde_json::to_vec(&review).unwrap(),
            )
        };
        let active_grant = runtime.cache.offline(&profile.key()).unwrap();
        let active_backup = runtime
            .finance
            .as_mut()
            .unwrap()
            .backup_finance(&_temp.path().join("fund-staged-active-backup"))
            .unwrap();
        let active_code = runtime
            .finance
            .as_mut()
            .unwrap()
            .reveal_recovery(&active_backup.id)
            .unwrap();
        let active_root = _temp.path().join("fund-staged-active-recovered");
        let (pending_active, active_preview) = nanfeng_storage::financial_recovery::prepare(
            &active_root,
            &active_grant,
            &std::fs::read(active_backup.package_path).unwrap(),
            &active_code,
            active_now + 2,
        )
        .unwrap();
        let (mut active_recovered, active_workspace) = pending_active
            .confirm(
                &active_preview.token,
                &active_grant,
                runtime.keys.clone(),
                active_now + 3,
            )
            .unwrap();
        assert_eq!(
            serde_json::to_value(
                active_recovered
                    .typed_decision_view(active_now + 4)
                    .unwrap()
            )
            .unwrap(),
            active_view
        );
        assert_eq!(
            serde_json::to_vec(
                active_recovered
                    .investment_review_view()
                    .unwrap()
                    .history
                    .iter()
                    .find(|review| review.id == review_id)
                    .unwrap(),
            )
            .unwrap(),
            review_bytes
        );
        assert!(
            active_recovered
                .prepare_fund_execution_link(
                    fund_links::Draft {
                        decision_id: decision_id.clone(),
                        kind: fund_links::Kind::Withdraw {
                            target: link_id.clone()
                        },
                        retrospective: false,
                        reason: "active recovered workspace must remain read only".into(),
                        purchase_tranche: None,
                    },
                    active_now + 4,
                )
                .is_err()
        );
        drop(active_recovered);
        let mut active_reopened = nanfeng_storage::financial_recovery::open(
            &active_root,
            &active_workspace.id,
            &active_grant,
            runtime.keys.clone(),
            active_now + 5,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(active_reopened.typed_decision_view(active_now + 6).unwrap())
                .unwrap(),
            active_view
        );
        assert!(
            active_reopened
                .prepare_fund_execution_link(
                    fund_links::Draft {
                        decision_id: decision_id.clone(),
                        kind: fund_links::Kind::Withdraw {
                            target: link_id.clone()
                        },
                        retrospective: false,
                        reason: "reopened workspace must remain read only".into(),
                        purchase_tranche: None,
                    },
                    active_now + 6,
                )
                .is_err()
        );
        assert!(
            send_finance(
                &mut runtime,
                &profile,
                F::FundExecutionLinkFinish {
                    token,
                    publish: true,
                    confirmed: true
                },
            )
            .is_err()
        );
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkPrepare {
                draft: Box::new(fund_links::Draft {
                    decision_id: decision_id.clone(),
                    kind: fund_links::Kind::Withdraw {
                        target: link_id.clone(),
                    },
                    retrospective: false,
                    reason: "human withdraws the mistaken fund association".into(),
                    purchase_tranche: None,
                }),
            },
        )
        .unwrap();
        let withdrawal_token = runtime
            .fund_execution_link_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkFinish {
                token: withdrawal_token.clone(),
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let withdrawn = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .fund_execution_link_view
            .as_ref()
            .unwrap();
        assert!(withdrawn.links[0].withdrawn);
        assert!(withdrawn.links[0].current.is_none());
        assert!(
            send_finance(
                &mut runtime,
                &profile,
                F::FundExecutionLinkFinish {
                    token: withdrawal_token,
                    publish: true,
                    confirmed: true,
                },
            )
            .is_err()
        );
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkChoices {
                decision_id: decision_id.clone(),
            },
        )
        .unwrap();
        assert_eq!(
            runtime
                .finance_result
                .as_ref()
                .unwrap()
                .fund_execution_link_choices
                .as_ref()
                .unwrap()[0]
                .confirmation
                .id,
            confirmation_id
        );
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkPrepare {
                draft: Box::new(fund_links::Draft {
                    decision_id: decision_id.clone(),
                    kind: fund_links::Kind::Attach {
                        confirmation_ids: vec![confirmation_id.clone()],
                    },
                    retrospective: true,
                    reason: "human assigns the released confirmation to the first tranche".into(),
                    purchase_tranche: Some(1),
                }),
            },
        )
        .unwrap();
        let assigned_token = runtime
            .fund_execution_link_pending
            .as_ref()
            .unwrap()
            .token
            .clone();
        send_finance(
            &mut runtime,
            &profile,
            F::FundExecutionLinkFinish {
                token: assigned_token,
                publish: true,
                confirmed: true,
            },
        )
        .unwrap();
        let assigned_link_id = runtime
            .finance_result
            .as_ref()
            .unwrap()
            .fund_execution_link_view
            .as_ref()
            .unwrap()
            .links
            .iter()
            .find(|link| !link.withdrawn)
            .unwrap()
            .saved
            .id
            .clone();
        let expected = {
            let view = runtime
                .finance
                .as_mut()
                .unwrap()
                .typed_decision_view(clock())
                .unwrap();
            let staged = view
                .staged_purchases
                .iter()
                .find(|staged| staged.decision_id == decision_id)
                .unwrap();
            assert!(staged.unassigned_fund_execution.is_none());
            assert_eq!(staged.fund_execution[0].tranche, 1);
            assert_eq!(
                staged.fund_execution[0]
                    .current
                    .as_ref()
                    .unwrap()
                    .shares
                    .to_string(),
                "10"
            );
            assert_eq!(
                staged.fund_execution[0].current_confirmation_ids,
                vec![confirmation_id.clone()]
            );
            assert!(staged.fund_execution[1].current.is_none());
            serde_json::to_value(view).unwrap()
        };
        let grant = runtime.cache.offline(&profile.key()).unwrap();
        let backup = runtime
            .finance
            .as_mut()
            .unwrap()
            .backup_finance(&_temp.path().join("fund-link-backup"))
            .unwrap();
        let recovery_code = runtime
            .finance
            .as_mut()
            .unwrap()
            .reveal_recovery(&backup.id)
            .unwrap();
        let recovery_root = _temp.path().join("fund-link-recovered");
        let recovery_now = clock();
        let (pending, preview) = nanfeng_storage::financial_recovery::prepare(
            &recovery_root,
            &grant,
            &std::fs::read(backup.package_path).unwrap(),
            &recovery_code,
            recovery_now + 1,
        )
        .unwrap();
        let (mut recovered, workspace) = pending
            .confirm(
                &preview.token,
                &grant,
                runtime.keys.clone(),
                recovery_now + 2,
            )
            .unwrap();
        assert_eq!(
            serde_json::to_value(recovered.typed_decision_view(recovery_now + 3).unwrap(),)
                .unwrap(),
            expected
        );
        assert!(
            recovered
                .prepare_fund_execution_link(
                    fund_links::Draft {
                        decision_id: decision_id.clone(),
                        kind: fund_links::Kind::Withdraw {
                            target: assigned_link_id.clone(),
                        },
                        retrospective: false,
                        reason: "recovery must remain read only".into(),
                        purchase_tranche: None,
                    },
                    recovery_now + 3,
                )
                .is_err()
        );
        drop(recovered);
        let mut reopened = nanfeng_storage::financial_recovery::open(
            &recovery_root,
            &workspace.id,
            &grant,
            runtime.keys.clone(),
            recovery_now + 4,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(reopened.typed_decision_view(recovery_now + 5).unwrap(),).unwrap(),
            expected
        );
        assert!(
            reopened
                .prepare_fund_execution_link(
                    fund_links::Draft {
                        decision_id,
                        kind: fund_links::Kind::Withdraw {
                            target: assigned_link_id,
                        },
                        retrospective: false,
                        reason: "reopened recovery must remain read only".into(),
                        purchase_tranche: None,
                    },
                    recovery_now + 5,
                )
                .is_err()
        );
    }
}
