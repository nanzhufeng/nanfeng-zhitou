//! Android native session adapter. IdentityCache and Ledger remain the data owners.
use crate::identity_protocol::{Request, Response};
use nanfeng_storage::{credentials::{KeyRepository, KeyId},
    identity_workspace::{IdentityCache, PrivateWorkspace, Profile}, ledger_workflow::Ledger};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc};
use zeroize::Zeroizing;
use serde::Deserialize;

pub(crate) trait Transport {
    fn post(&mut self, path: &str, body: Value, token: Option<&str>) -> Result<Value, String>;
}

#[cfg(test)]
#[path = "mobile_identity_contract.rs"]
mod contract;
#[path = "mobile_automation.rs"]
pub(crate) mod automation;
#[path="mobile_broker_month.rs"]
pub(crate) mod broker_month;
#[path="mobile_ai.rs"]
pub(crate) mod ai;

pub(crate) struct Runtime<K: KeyRepository> {
    cache: IdentityCache<K>, keys: Arc<K>, root: PathBuf, finance_root: PathBuf,
    workspace: Option<PrivateWorkspace<K>>, finance: Option<Ledger<K>>,
    finance_workspace: Option<String>,
    key: Option<String>, access_id: String, mode: String, google_avatar:Option<String>,
    fund_pending: Option<(crate::ledger::FundPreview, i64)>,
    fund_order_pending: Option<nanfeng_storage::identity_fund_orders::Preview>,
    fund_settlement_pending: Option<Box<nanfeng_storage::fund_settlements::Preview>>,
    research_pending: Option<nanfeng_storage::identity_research::Preview>,
    investment: crate::research_session::InvestmentSession,
    recovery_pending: Option<nanfeng_storage::financial_recovery::Pending>,
    automation:automation::Session,
    configuration:crate::configuration_backup::Runtime,
    broker_generation:String,broker_epoch:u64,
    ai:ai::Session,
}
impl<K: KeyRepository> Runtime<K> {
    pub(crate) fn suspend_automation(&mut self)->automation::Session{
        self.automation.suspend();std::mem::take(&mut self.automation)
    }
    pub(crate) fn restore_automation(&mut self,key:&str,mut receipt:automation::Session)->Result<(),String>{
        if self.key.as_deref()!=Some(key)||self.workspace.is_none(){return Err("IDENTITY_MISMATCH".into())}
        receipt.suspend();self.automation=receipt;Ok(())
    }
    pub(crate) fn attach_notifications(&mut self,platform:Arc<dyn automation::NotificationPlatform>){self.automation.attach(platform);}
    pub(crate) fn automation_tick(&mut self,now:i64,lease:impl Fn(&K)->bool){
        let key=self.key.clone();
        let allowed=lease(&self.keys)&&key.as_deref().is_some_and(|key|
            self.require_local_grant(key).is_ok()&&self.cache.offline(key).is_ok())
            && ["online","offline"].contains(&self.mode.as_str())&&!self.access_id.is_empty();
        if !allowed{self.automation.fail("身份或资产授权已失效；不会继续本地调度。".into());return}
        if let Some(ledger)=self.finance.as_mut(){if let Err(error)=self.automation.tick(ledger,now){self.automation.fail(error);}}
    }
    pub(crate) fn automation_forward(&mut self,lease:impl Fn(&K)->bool,dispatch:impl FnMut(Value)->Result<(),String>){
        if !lease(&self.keys)||self.access_id.is_empty(){return}
        if let Some(workspace)=self.workspace.as_ref(){self.automation.forward(&workspace.profile().user_id,dispatch);}
    }
    pub(crate) fn resume_identity(&self) -> Option<(String, String, String)> {
        self.key.as_ref().map(|key|(key.clone(),self.access_id.clone(),self.mode.clone()))
    }
    pub(crate) fn restore_native_identity(&mut self, resume: (String,String,String),
        transport: &mut impl Transport) -> Result<(), String> {
        let (key,access_id,mode)=resume;
        self.require_local_grant(&key)?;
        let grant=self.cache.offline(&key)?;
        let local_google=self.cache.credential(&key)?.token.starts_with("nanfeng-google-v1:");
        self.enter(key,grant,if local_google {"offline"} else {&mode})?;
        if mode=="online" && !local_google {self.verify_or_keep_offline(transport)?;}
        self.access_id=access_id;
        Ok(())
    }
    fn verify_or_keep_offline(&mut self, transport:&mut impl Transport)->Result<(),String>{
        if let Err(error)=self.verify(transport) {
            let invalid_google_time=error=="AUTH_SESSION_TIME_INVALID" && self.key.as_deref()
                .and_then(|key|self.cache.credential(key).ok())
                .is_some_and(|credential|credential.token.starts_with("nanfeng-google-v1:"));
            if matches!(error.as_str(),"NETWORK_UNAVAILABLE"|"CLOUD_NETWORK_UNAVAILABLE"|"RATE_LIMITED") || invalid_google_time {
                // A failed refresh cannot grant access: retain only the already
                // authorized local identity, without adopting remote timestamps.
                let key=self.key.as_deref().ok_or("NOT_SIGNED_IN")?;
                self.require_local_grant(key)?;
                self.cache.offline(key)?;
                self.mode="offline".into();
            } else {
                let key=self.key.clone();self.lock();
                if matches!(error.as_str(),"DEVICE_REVOKED"|"SESSION_INVALID"|"SESSION_EXPIRED"|"GOOGLE_AUTH_REJECTED"|"GOOGLE_IDENTITY_REQUIRED"|"GOOGLE_EMAIL_UNVERIFIED"|"IDENTITY_MISMATCH") {
                    if let Some(key)=key { self.deny(&key,"revoked")?; }
                }
                return Err(error)
            }
        }
        Ok(())
    }
    fn restore_cached_google(&mut self)->Result<(),String>{
        if self.workspace.is_some(){return Ok(())}
        let candidates=self.cache.profiles()?.into_iter().filter(|p|p.offline_allowed&&p.state=="verified").collect::<Vec<_>>();
        // save_verified designates one active owner; never pick an arbitrary historical account.
        if candidates.len()!=1{return Ok(())}
        let saved=&candidates[0];self.require_local_grant(&saved.key)?;
        if !self.cache.credential(&saved.key)?.token.starts_with("nanfeng-google-v1:"){return Ok(())}
        if !self.root.join(&saved.key).try_exists().map_err(|_|"IDENTITY_WORKSPACE_UNAVAILABLE")? {return Err("IDENTITY_WORKSPACE_MISSING".into())}
        let grant=self.cache.offline(&saved.key)?;
        // This is only the previously verified, unexpired local grant. Boot
        // must not put provider latency in front of encrypted local assets.
        // Identity schedules Check after local restoration; authoritative
        // revocation there still locks the session and records a local denial.
        self.enter(saved.key.clone(),grant,"offline")
    }
    pub(crate) fn open(base: PathBuf, keys: Arc<K>) -> Result<Self, String> {
        std::fs::create_dir_all(&base).map_err(|_| "无法创建身份目录")?;
        let cache = IdentityCache::open(&base.join("cache"), keys.clone())?;
        let finance_root = base.join("finance");
        std::fs::create_dir_all(&finance_root).map_err(|_| "无法创建财务目录")?;
        std::fs::create_dir_all(base.join("private")).map_err(|_| "无法创建私人资料目录")?;
        Ok(Self { cache, keys, root: base.join("private"), finance_root,
            workspace: None, finance: None, finance_workspace: None, key: None, access_id: String::new(), mode: "locked".into(), google_avatar:None,
            fund_pending:None,fund_order_pending:None,fund_settlement_pending:None,research_pending:None,investment:Default::default(),recovery_pending:None,automation:Default::default(),configuration:Default::default(),broker_generation:KeyId::generate().map_err(|_|"BROKER_SESSION_UNAVAILABLE")?.to_string(),broker_epoch:0,ai:Default::default() })
    }
    pub(crate) fn lock(&mut self) {
        self.ai=Default::default();
        self.broker_epoch=self.broker_epoch.wrapping_add(1);
        self.configuration.clear();
        let _=self.automation.stop();self.automation=Default::default();
        self.research_pending=None;
        self.investment.clear();
        self.recovery_pending=None;
        self.fund_pending=None;self.fund_order_pending=None;self.fund_settlement_pending=None;
        self.finance = None; self.workspace = None; self.key = None; self.google_avatar=None;
        self.finance_workspace=None;
        self.access_id.clear(); self.mode = "locked".into();
    }
    pub(crate) fn ai_service_settings(&mut self, key: &str, access: &str,
        save: Option<nanfeng_storage::ai_service_settings::Settings>,
        provider_keys: &impl nanfeng_storage::provider_credentials::ProviderKeyRepository,
        transport: &mut impl Transport) -> Result<nanfeng_storage::ai_service_settings::Settings,String> {
        self.require_local_grant(key)?;
        let Some(save) = save else {
            // Local configuration status contains references only. The Android asset lease
            // is checked by the command, and the active identity and local revocation are
            // still verified here. Rendering does not need an online session refresh.
            self.require_active_session(key, Some(access))?;
            self.cache.offline(key)?;
            return self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_ai_service_settings();
        };
        self.authorize(key,Some(access),transport)?;
        let workspace=self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?;
        if self.finance_workspace.is_some(){return Err("AI_READONLY_WORKSPACE".into())}
        if !workspace.read_preferences()?.ai_execution_enabled {return Err("AI_CONNECTION_DISABLED".into());}
        let saved = workspace.save_ai_service_settings_checked(save.revision, save.services, |service| {
            provider_keys.load(&service.credential).map(drop)
                .map_err(|_| "AI_CONNECTION_CREDENTIAL_UNREADABLE".into())
        })?;
        self.ai.clear_previews();
        Ok(saved)
    }
    pub(crate) fn broker_credentials(&mut self,key:&str,access:&str,command:nanfeng_storage::broker_secret_bindings::Command,
        backend:&impl nanfeng_storage::broker_credentials::Backend,transport:&mut impl Transport)->Result<nanfeng_storage::broker_secret_bindings::Status,String>{
        self.require_local_grant(key)?;self.authorize(key,Some(access),transport)?;
        if self.finance_workspace.is_some(){return Err("BROKER_READONLY_WORKSPACE".into())}
        self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.broker_credentials(backend,command)
    }
    pub(crate) fn save_provider_key(&mut self, key: &str, access: &str, provider: String,
        secret: Zeroizing<String>, transport: &mut impl Transport,
        create: impl FnOnce(&nanfeng_core::ai_workflow::ProviderCredentialRef,Zeroizing<String>)->Result<(), &'static str>)
        -> Result<nanfeng_core::ai_workflow::ProviderCredentialRef,String> {
        self.require_local_grant(key)?;
        self.authorize(key,Some(access),transport)?;
        if self.finance_workspace.is_some(){return Err("AI_READONLY_WORKSPACE".into())}
        let workspace=self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?;
        if !workspace.read_preferences()?.ai_execution_enabled {return Err("AI_CONNECTION_DISABLED".into());}
        let reference=nanfeng_core::ai_workflow::ProviderCredentialRef {
            owner:workspace.profile().user_id.clone(),provider,
            id:KeyId::generate().map_err(|_|"AI_CREDENTIAL_UNAVAILABLE")?.to_string(),version:1};
        if !nanfeng_storage::provider_credentials::valid_reference(&reference)
            || !nanfeng_storage::provider_credentials::valid_secret(&secret) {return Err("AI_CREDENTIAL_INVALID".into());}
        create(&reference,secret).map_err(str::to_owned)?;
        Ok(reference)
    }
    pub(crate) fn ai_connection_receipts(&mut self, key:&str, access:&str, transport:&mut impl Transport)
        -> Result<Vec<nanfeng_storage::ai_service_settings::ConnectionReceipt>,String> {
        self.require_local_grant(key)?;
        self.authorize(key,Some(access),transport)?;
        self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.read_ai_connection_receipts()
    }
    fn verify(&mut self, transport: &mut impl Transport) -> Result<(), String> {
        let key = self.key.as_deref().ok_or("NOT_SIGNED_IN")?;
        self.require_local_grant(key)?;
        let credential = self.cache.credential(key)?;
        let (actual,avatar) = google_profile(transport.post("/session", json!({}), Some(&credential.token))?)?;
        let (profile, session) = crate::identity_auth::bind(&credential.profile, actual)?;
        let grant = self.cache.save_verified(&profile, &credential.token, &session)?;
        self.workspace = None;
        self.workspace = Some(PrivateWorkspace::open(&self.root, self.keys.clone(), grant)?);
        self.google_avatar=if credential.token.starts_with("nanfeng-google-v1:"){avatar}else{None};
        self.mode = "online".into();
        Ok(())
    }
    fn enter(&mut self, key: String, grant: nanfeng_storage::identity_workspace::LocalGrant,
        mode: &str) -> Result<(), String> {
        self.ai=Default::default();
        self.workspace = Some(PrivateWorkspace::open(&self.root, self.keys.clone(), grant)?);
        self.key = Some(key); self.mode = mode.into();
        self.access_id = KeyId::generate().map_err(|e| e.to_string())?.to_string();
        Ok(())
    }
    pub(crate) fn dispatch(&mut self, request: Request, transport: &mut impl Transport)
        -> Result<Response, String> {
        self.dispatch_with_finance_clock(request, transport, || {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "系统时间无效".to_string())?.as_millis().try_into()
                .map_err(|_| "系统时间超限".to_string())
        })
    }
    pub(crate) fn dispatch_with_finance_clock(
        &mut self, request: Request, transport: &mut impl Transport,
        finance_clock: impl FnOnce() -> Result<i64, String>,
    ) -> Result<Response, String> {
        // Reject a late request from the previous foreground grant without
        // revoking the current account or returning its new private grant.
        let stale_access = match &request {
            Request::Finance{key,access_id,..}|Request::ConfigurationBackup{key,access_id,..}
            |Request::PrivateTaskDraft{key,access_id,..}|Request::PrivateTaskDraftRefs{key,access_id} =>
                self.key.as_deref()==Some(key) && self.workspace.is_some()
                && !self.access_id.is_empty() && access_id!=&self.access_id,
            _=>false,
        };
        if stale_access {
            let google=self.key.as_deref().map(|key|self.cache.credential(key)).transpose()?
                .is_some_and(|credential|credential.token.starts_with("nanfeng-google-v1:"));
            if google {
                return Ok(Response::remembered_google(self.workspace.as_ref().map(|w|w.profile().clone()),
                    self.google_avatar.clone(),Some("IDENTITY_MISMATCH".into())));
            }
        }
        let prior_key=self.key.clone();
        let mut finance = None;
        let mut configuration=None;
        let mut private_task_draft=None;
        let mut private_economic_pending=None;let mut private_valuation_draft=None;let mut private_question_draft=None;
        let mut private_task_draft_refs=None;
        let mut devices = Vec::new();
        let mut operation_error=None;
        let mut google_selection_pending=matches!(&request,Request::GoogleLogin);
        let result: Result<String, String> = (|| match request {
            Request::Boot => {self.restore_cached_google()?;Ok(String::new())},
            Request::GoogleLogin => {
                // Cancelled/failed account selection must leave the current identity unchanged.
                let mut value=transport.post("/google-login",json!({}),None)?;
                let token=Zeroizing::new(value.as_object_mut().and_then(|o|o.remove("token"))
                    .and_then(|v|v.as_str().map(str::to_owned)).ok_or("AUTH_PROTOCOL")?);
                let (expected,_)=google_profile(value)?;
                let (actual,avatar)=google_profile(transport.post("/session",json!({}),Some(&token))?)?;
                let (profile,session)=crate::identity_auth::bind(&expected,actual)?;
                google_selection_pending=false;
                let grant=self.cache.save_verified(&profile,&token,&session)?;
                let previous=self.key.clone();
                self.lock();
                if let Some(key)=previous.filter(|key|*key!=profile.key()) {self.deny(&key,"switched_out")?;}
                self.enter(profile.key(),grant,"online")?;
                self.google_avatar=avatar;
                let denial=self.denial_path(&profile.key())?;
                if denial.try_exists().map_err(|_|"无法核对本机身份拒绝记录")? {std::fs::remove_file(denial).map_err(|_|"无法完成本机重新授权")?;}
                Ok("Google 账号已由南枫云验证；已打开当前账号的本地加密资料。".into())
            }
            Request::Login { identifier, password, device_label } => {
                let previous = self.key.clone(); self.lock();
                if let Some(key) = previous { self.deny(&key, "switched_out")?; }
                let password = Zeroizing::new(password);
                let mut value = transport.post("/login", json!({"identifier":identifier,
                    "password":password.as_str(), "device_label":device_label}), None)?;
                let token = Zeroizing::new(value.as_object_mut().and_then(|o| o.remove("token"))
                    .and_then(|v| v.as_str().map(str::to_owned)).ok_or("AUTH_PROTOCOL")?);
                let expected: Profile = serde_json::from_value(value).map_err(|_| "AUTH_PROTOCOL")?;
                let actual = serde_json::from_value(transport.post("/session", json!({}), Some(&token))?)
                    .map_err(|_| "AUTH_PROTOCOL")?;
                let (profile, session) = crate::identity_auth::bind(&expected, actual)?;
                let grant = self.cache.save_verified(&profile, &token, &session)?;
                self.enter(profile.key(), grant, "online")?;
                let denial=self.denial_path(&profile.key())?;
                if denial.try_exists().map_err(|_|"无法核对本机身份拒绝记录")? {
                    std::fs::remove_file(denial).map_err(|_|"无法完成本机重新授权")?;
                }
                Ok("邀请身份与设备会话已验证；已打开身份独立加密资料库。".into())
            }
            Request::Offline { key } => {
                self.lock(); self.require_local_grant(&key)?;let grant = self.cache.offline(&key)?;
                self.enter(key, grant, "offline")?;
                Ok("离线进入已验证身份；远端撤销尚未核验。".into())
            }
            Request::Check => { self.verify_or_keep_offline(transport)?; Ok(if self.mode=="offline" {"使用本机已验证身份。"} else {"在线身份与设备会话有效。"}.into()) }
            Request::Logout => {
                let key = self.key.clone().ok_or("NOT_SIGNED_IN")?; self.lock();
                let credential = self.cache.credential(&key)?;
                self.deny(&key, "signed_out")?;
                let online = transport.post("/logout", json!({}), Some(&credential.token)).is_ok();
                Ok(if online { "已注销，资料保留。" } else { "本机已注销；服务尚未确认退出。" }.into())
            }
            Request::Activate { invite, password } => {
                let invite = Zeroizing::new(invite); let password = Zeroizing::new(password);
                transport.post("/activate", json!({"invite":invite.as_str(),"password":password.as_str()}), None)?;
                Ok("邀请已激活，请登录。".into())
            }
            Request::BeginReset { email } => {
                transport.post("/request-reset", json!({"email":email}), None)?;
                Ok("恢复请求已交身份服务；请按服务提供的恢复方式继续。".into())
            }
            Request::ResetPassword { token, password } => {
                let token=Zeroizing::new(token); let password=Zeroizing::new(password);
                transport.post("/reset-password",json!({"token":token.as_str(),"password":password.as_str()}),None)?;
                self.lock(); Ok("密码已重置，请重新登录。".into())
            }
            Request::Devices => {
                self.verify(transport)?;
                let credential=self.cache.credential(self.key.as_deref().ok_or("NOT_SIGNED_IN")?)?;
                devices=transport.post("/devices",json!({}),Some(&credential.token))?.get("devices")
                    .and_then(Value::as_array).cloned().ok_or("AUTH_PROTOCOL")?;
                Ok("设备会话已读取。".into())
            }
            Request::Revoke { device_id } => {
                self.verify(transport)?;
                let key=self.key.clone().ok_or("NOT_SIGNED_IN")?;
                let credential=self.cache.credential(&key)?;
                if credential.profile.device_id==device_id {
                    self.lock(); self.deny(&key,"revoked")?;
                }
                transport.post("/revoke",json!({"device_id":device_id}),Some(&credential.token))?;
                Ok("撤销请求已确认。".into())
            }
            Request::SavePreferences { key, expected_revision, feature_review, hide_financial_data,
                report_currency, ai_execution_enabled } => {
                self.authorize(&key, None, transport)?;
                self.ai.clear_previews();
                self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?.save_preferences(expected_revision,
                    &feature_review, hide_financial_data, report_currency.as_deref(), ai_execution_enabled)?;
                Ok("身份设置已保存。".into())
            }
            Request::ConfigurationBackup{key,access_id,operation}=>{
                self.require_local_grant(&key)?;self.authorize(&key,Some(&access_id),transport)?;
                if matches!(operation.as_ref(),crate::configuration_backup::Request::ApplyConfirm{..}){
                    self.automation.stop()?;
                    self.research_pending=None;self.recovery_pending=None;
                }
                configuration=Some(self.configuration.action(self.workspace.as_mut().ok_or("NOT_SIGNED_IN")?,&self.root,self.keys.clone(),*operation)?);
                Ok("配置包与恢复状态已返回；请核对材料及当前状态。".into())
            }
            Request::PrivateTaskDraftRefs{key,access_id}=>{
                self.require_local_grant(&key)?;self.authorize(&key,Some(&access_id),transport)?;
                if self.finance_workspace.is_some(){return Err("PRIVATE_DRAFT_READONLY_WORKSPACE".into())}
                let profile=self.workspace.as_ref().ok_or("NOT_SIGNED_IN")?.profile();
                private_task_draft_refs=Some(nanfeng_storage::private_task_drafts::TaskDrafts::open(&self.root,self.keys.clone(),profile)?.draft_refs()?);
                Ok("当前身份未提交研究索引已读取；没有执行保存或AI调用。".into())
            }
            Request::PrivateTaskDraft{key,access_id,operation}=>{
                self.require_local_grant(&key)?;self.authorize(&key,Some(&access_id),transport)?;
                if self.finance_workspace.is_some(){return Err("PRIVATE_DRAFT_READONLY_WORKSPACE".into())}
                let profile=self.workspace.as_ref().ok_or("NOT_SIGNED_IN")?.profile();
                let mut drafts=nanfeng_storage::private_task_drafts::TaskDrafts::open(&self.root,self.keys.clone(),profile)?;
                if matches!(&*operation,nanfeng_storage::private_task_drafts::Request::ReadQuestion{..}|nanfeng_storage::private_task_drafts::Request::SaveQuestion{..}){private_question_draft=Some(drafts.request_question(*operation)?)}else if matches!(&*operation,nanfeng_storage::private_task_drafts::Request::ReadValuation{..}|nanfeng_storage::private_task_drafts::Request::SaveValuation{..}){private_valuation_draft=Some(drafts.request_valuation(*operation)?)}else if matches!(&*operation,nanfeng_storage::private_task_drafts::Request::ReadEconomicPending|nanfeng_storage::private_task_drafts::Request::SaveEconomicPending{..}){private_economic_pending=Some(drafts.request_economic(*operation)?)}else{private_task_draft=Some(drafts.request(*operation)?)}
                Ok("本机加密编辑检查点已核对；未执行研究保存或AI调用。".into())
            }
            Request::SaveSample { .. } => Err("ANDROID_OPERATION_UNAVAILABLE".into()),
            Request::Finance { key, access_id, operation } => {
                self.authorize(&key, Some(&access_id), transport)?;
                if matches!(operation.as_ref(),crate::ledger::Request::BrokerPositionRecoveredList{..})&&self.finance_workspace.is_none(){return Err("BROKER_POSITION_RECOVERED_READ_REQUIRED".into())}
                if matches!(operation.as_ref(),crate::ledger::Request::BrokerNavRecoveredList{..})&&self.finance_workspace.is_none(){return Err("BROKER_NAV_RECOVERED_READ_REQUIRED".into())}
                let broker_source=match operation.as_ref(){crate::ledger::Request::BrokerNavCompare{source,confirmed,..}|crate::ledger::Request::BrokerPositionCompare{source,confirmed,..}|crate::ledger::Request::BrokerMonthTradeArchive{source,confirmed,..}|crate::ledger::Request::BrokerMonthParsedRebuild{source,confirmed,..}|crate::ledger::Request::BrokerEconomicConfirm{source,confirmed,..}|crate::ledger::Request::BrokerDividendConfirm{source,confirmed,..}=>Some((source,*confirmed)),crate::ledger::Request::BrokerNavReceipt{source,..}|crate::ledger::Request::BrokerPositionCoverage{source,..}|crate::ledger::Request::BrokerPositionReceipt{source,..}|crate::ledger::Request::BrokerAccountAnalysis{source,..}|crate::ledger::Request::BrokerMonthStatementRead{source,..}|crate::ledger::Request::BrokerMonthParsedRead{source,..}|crate::ledger::Request::BrokerEconomicPreview{source,..}|crate::ledger::Request::BrokerEconomicCancel{source,..}|crate::ledger::Request::BrokerEconomicReceipt{source,..}|crate::ledger::Request::BrokerDividendPrepare{source,..}|crate::ledger::Request::BrokerDividendCancel{source,..}|crate::ledger::Request::BrokerDividendReceipt{source,..}=>Some((source,true)),crate::ledger::Request::BrokerCashOrderReviewFinish{source,publish,confirmed,..}=>Some((source,!*publish||*confirmed)),crate::ledger::Request::BrokerCashOrderReviewPrepare{source,..}|crate::ledger::Request::BrokerEconomicReviewedPreview{source,..}=>Some((source,true)),_=>None};
                // The authenticated recovered ledger owns this immutable read.
                // A live provider lease is neither available nor its authority.
                let recovered_position_read=self.finance_workspace.is_some()&&matches!(operation.as_ref(),crate::ledger::Request::BrokerPositionReceipt{..}|crate::ledger::Request::BrokerNavReceipt{..});
                if let Some((source,confirmed))=broker_source.filter(|_|!recovered_position_read){
                    if !confirmed{return Err("BROKER_MONTH_HUMAN_INTERPRETATION_REQUIRED".into())}
                    let current=self.broker_month_view(&key,&access_id).map_err(|e|format!("BROKER_MONTH_SOURCE_UNAVAILABLE:{e:?}"))?;
                    if source != &current.source {
                        let error = "BROKER_MONTH_SOURCE_MISMATCH";
                        if matches!(operation.as_ref(), crate::ledger::Request::BrokerAccountAnalysis { .. }
                            | crate::ledger::Request::BrokerMonthStatementRead { .. }) {
                            operation_error = Some(error.into());
                            return Ok("报表来源已更新，请重新读取。".into());
                        }
                        return Err(error.into());
                    }
                }
                if matches!(operation.as_ref(),crate::ledger::Request::Close) {
                    self.automation.stop()?;
                    self.research_pending=None;
                    self.investment.clear();
                    self.recovery_pending=None;
                    self.fund_pending=None;self.fund_order_pending=None;self.fund_settlement_pending=None;
                    self.finance=None;self.finance_workspace=None;finance=Some(Box::new(crate::ledger::Response::default()));
                    return Ok("金融账本已锁定，身份会话保留。".into());
                }
                // Ordinary ledger events use their existing preview/confirmation writer. Other
                // workflows need their identity-specific handlers, never an engineering shortcut.
                if !matches!(operation.as_ref(), crate::ledger::Request::Open {..} | crate::ledger::Request::Accounts
                    | crate::ledger::Request::Read { .. } | crate::ledger::Request::Receipt
                    | crate::ledger::Request::Terminal { .. }
                    | crate::ledger::Request::MarketFile { .. }
                    | crate::ledger::Request::DatabaseHealth | crate::ledger::Request::SummaryScopeView
                    | crate::ledger::Request::LedgerSecurityAccountAnalysis {..} | crate::ledger::Request::AssetClassificationRecord {..} | crate::ledger::Request::AssetClassificationReceipt {..} | crate::ledger::Request::FundCalendarObservationRecord {..} | crate::ledger::Request::FundCalendarObservationReceipt {..} | crate::ledger::Request::AccountPrincipalRecord {..} | crate::ledger::Request::AccountPrincipalHistory {..} | crate::ledger::Request::SummaryScopePrepare {..} | crate::ledger::Request::SummaryScopeFinish {..}
                    | crate::ledger::Request::Backup | crate::ledger::Request::BackupMaterials
                    | crate::ledger::Request::BackupPackages
                    | crate::ledger::Request::RevealRecovery {..}
                    | crate::ledger::Request::RecoveryPrepare {..} | crate::ledger::Request::RecoveryConfirm {..}
                    | crate::ledger::Request::RecoveryCancel | crate::ledger::Request::RecoveryList
                    | crate::ledger::Request::RecoveryOpen {..}
                    | crate::ledger::Request::SummaryRead { .. } | crate::ledger::Request::Preview {..}
                    | crate::ledger::Request::SummaryHistory | crate::ledger::Request::SummaryFreeze {..}
                    | crate::ledger::Request::PortfolioReturnHistory
                    | crate::ledger::Request::PortfolioReturnSources {..}
                    | crate::ledger::Request::PortfolioReturnPrepare {..} | crate::ledger::Request::PortfolioReturnFinish {..}
                    | crate::ledger::Request::PortfolioReturnHistoryPage {..}
                    | crate::ledger::Request::PortfolioReturnById {..}
                    | crate::ledger::Request::PortfolioReturnDeclaredDividendCash {..}
                    | crate::ledger::Request::PortfolioReturnContribution {..}
                    | crate::ledger::Request::DefineSecurity {..}
                    | crate::ledger::Request::FileArchive {..} | crate::ledger::Request::FileArchiveActivity {..}
                    | crate::ledger::Request::BrokerMonthTradeArchive {..} | crate::ledger::Request::BrokerPositionRecoveredList{..} | crate::ledger::Request::BrokerNavRecoveredList{..}
                    | crate::ledger::Request::BrokerPdfInspect {..} | crate::ledger::Request::BrokerPdfArchive {..}
                    | crate::ledger::Request::IbkrScreenshotRead{..} | crate::ledger::Request::IbkrScreenshotSave{..} | crate::ledger::Request::BrokerAssetSnapshotRead | crate::ledger::Request::BrokerAssetSnapshotSave {..}
                    | crate::ledger::Request::BrokerPdfView {..} | crate::ledger::Request::BrokerPdfRead {..}
                    | crate::ledger::Request::BrokerActivityBind {..} | crate::ledger::Request::BrokerFlexDailyPreview {..} | crate::ledger::Request::BrokerFlexDailyArchive {..} | crate::ledger::Request::BrokerFlexDailyAnalysis {..} | crate::ledger::Request::BrokerFlexDailySources | crate::ledger::Request::BrokerHoldingCloseSources | crate::ledger::Request::BrokerHoldingDayRecord { .. } | crate::ledger::Request::BrokerHoldingDays { .. } | crate::ledger::Request::BrokerLocalAnalysisSummary { .. } | crate::ledger::Request::BrokerDailyPreview {..} | crate::ledger::Request::BrokerDailyArchive {..} | crate::ledger::Request::BrokerDailyAnalysis {..} | crate::ledger::Request::BrokerDailySources | crate::ledger::Request::BrokerDailyRead {..} | crate::ledger::Request::BrokerActivitySources | crate::ledger::Request::BrokerActivityAnalysis {..}
                    | crate::ledger::Request::FundLedgerAccountAnalysis {..} | crate::ledger::Request::FundAccountAnalysis {..} | crate::ledger::Request::BrokerAccountAnalysis {..} | crate::ledger::Request::BrokerMonthStatementRead {..} | crate::ledger::Request::BrokerMonthParsedRead {..} | crate::ledger::Request::BrokerMonthParsedRebuild {..}
                    | crate::ledger::Request::BrokerPositionCoverage{..}|crate::ledger::Request::BrokerNavCompare{..}|crate::ledger::Request::BrokerPositionCompare{..}|crate::ledger::Request::BrokerNavReceipt{..}|crate::ledger::Request::BrokerPositionReceipt{..}
                    | crate::ledger::Request::BrokerEconomicPreview{..}|crate::ledger::Request::BrokerEconomicConfirm{..}|crate::ledger::Request::BrokerEconomicCancel{..}|crate::ledger::Request::BrokerEconomicReceipt{..}
                    | crate::ledger::Request::BrokerDividendPrepare{..}|crate::ledger::Request::BrokerDividendConfirm{..}|crate::ledger::Request::BrokerDividendCancel{..}|crate::ledger::Request::BrokerDividendReceipt{..}
                    | crate::ledger::Request::BrokerCashOrderReviewPrepare{..}|crate::ledger::Request::BrokerCashOrderReviewFinish{..}|crate::ledger::Request::BrokerEconomicReviewedPreview{..}
                    | crate::ledger::Request::CorporateSourcePrepare{..}|crate::ledger::Request::CorporateSourceFinish{..}|crate::ledger::Request::CorporateSourceRead{..}|crate::ledger::Request::CorporateSourceView{..}
                    | crate::ledger::Request::CorporateApplicationPrepare{..}|crate::ledger::Request::CorporateApplicationFinish{..}|crate::ledger::Request::CorporateApplicationRead{..}|crate::ledger::Request::CorporateApplicationInspect{..}|crate::ledger::Request::CorporateSuccessorPrepare{..}|crate::ledger::Request::CorporateSuccessorFinish{..}|crate::ledger::Request::CorporateSuccessorRead{..}
                    | crate::ledger::Request::DividendReceiptView{..}|crate::ledger::Request::DividendReceiptPrepare{..}|crate::ledger::Request::DividendReceiptFinish{..}|crate::ledger::Request::DividendReceiptRead{..}
                    | crate::ledger::Request::FileSources {..} | crate::ledger::Request::FileSource {..}
                    | crate::ledger::Request::FilePrepare {..} | crate::ledger::Request::FileConfirm {..}
                    | crate::ledger::Request::FileCancel {..} | crate::ledger::Request::FileReceipt {..}
                    | crate::ledger::Request::CashReports
                    | crate::ledger::Request::HoldingArchive {..} | crate::ledger::Request::HoldingArchiveFromFile {..}
                    | crate::ledger::Request::HoldingCompare {..} | crate::ledger::Request::HoldingSources {..}
                    | crate::ledger::Request::HoldingSource {..} | crate::ledger::Request::HoldingReports
                    | crate::ledger::Request::HoldingReportsPage {..} | crate::ledger::Request::ActivityCashMapping {..}
                    | crate::ledger::Request::ActivityCashCompare {..}
                    | crate::ledger::Request::ActivityCashImportPreview {..}
                    | crate::ledger::Request::ActivityCashImportConfirm {..}
                    | crate::ledger::Request::ActivityCashImportReceipt {..}
                    | crate::ledger::Request::ActivityCashImportCancel {..}
                    | crate::ledger::Request::LiabilityRead {..}
                    | crate::ledger::Request::LiabilityPreview {..} | crate::ledger::Request::LiabilityConfirm {..} | crate::ledger::Request::LiabilityCancel {..}
                    | crate::ledger::Request::LiabilityHistoryPreview {..} | crate::ledger::Request::LiabilityHistoryConfirm {..} | crate::ledger::Request::LiabilityHistoryCancel {..}
                    | crate::ledger::Request::LiabilityCashRead {..} | crate::ledger::Request::LiabilityCashPairPreview {..} | crate::ledger::Request::LiabilityCashConfirm {..} | crate::ledger::Request::LiabilityCashCancel {..}
                    | crate::ledger::Request::FxFile {..}
                    | crate::ledger::Request::FundView | crate::ledger::Request::FundHistoryPage {..}
                    | crate::ledger::Request::FundOriginals {..} | crate::ledger::Request::FundOriginalCandidate {..}
                    | crate::ledger::Request::FundAccountOriginalScope {..} | crate::ledger::Request::FundAccountOriginalArchive {..}
                    | crate::ledger::Request::FundFileById {..} | crate::ledger::Request::FundFileMatch {..}
                    | crate::ledger::Request::FundInstitutionAccountConfigure {..} | crate::ledger::Request::FundAccountConfigure {..} | crate::ledger::Request::FundConfigure {..}
                    | crate::ledger::Request::FundArchive {..} | crate::ledger::Request::FundPrepare {..}
                    | crate::ledger::Request::FundConfirm {..} | crate::ledger::Request::FundCancel
                    | crate::ledger::Request::FundOrdersView | crate::ledger::Request::FundOrderPrepare {..}
                    | crate::ledger::Request::FundConfirmationArchive {..} | crate::ledger::Request::FundConfirmationPrepare {..}
                    | crate::ledger::Request::FundOrderFinish {..}
                    | crate::ledger::Request::FundSettlementView | crate::ledger::Request::FundSettlementArchive {..}
                    | crate::ledger::Request::FundSettlementPrepare {..} | crate::ledger::Request::FundSettlementFinish {..}
                    | crate::ledger::Request::AiView | crate::ledger::Request::AiPrepare{..} | crate::ledger::Request::AiConfirm{..}
                    | crate::ledger::Request::AiSendPrepare{..} | crate::ledger::Request::AiSendConfirm{..} | crate::ledger::Request::AiSendCancel{..} | crate::ledger::Request::MarketInsightList
                    | crate::ledger::Request::InvestmentReviewPrepare {..} | crate::ledger::Request::InvestmentReviewFinish {..}
                    | crate::ledger::Request::InvestmentReviewView | crate::ledger::Request::ReviewAlertView
                    | crate::ledger::Request::TypedDecisionView | crate::ledger::Request::DecisionAlertView
                    | crate::ledger::Request::TypedDecisionListings {..}
                    | crate::ledger::Request::TypedDecisionPrepare {..} | crate::ledger::Request::TypedDecisionFinish {..}
                    | crate::ledger::Request::ValuationView {..} | crate::ledger::Request::ValuationCandidate {..}
                    | crate::ledger::Request::ValuationPrepare {..} | crate::ledger::Request::ValuationFinish {..}
                    | crate::ledger::Request::ValuationObservationPrepare {..} | crate::ledger::Request::ValuationObservationFinish {..}
                    | crate::ledger::Request::ValuationPortfolioSource {..} | crate::ledger::Request::ValuationConcentrationInventory {..}
                    | crate::ledger::Request::ValuationObservationFromSummaryPrepare {..}
                    | crate::ledger::Request::ValuationObservationFromSummaryConcentrationPrepare {..}
                    | crate::ledger::Request::SellFollowupView | crate::ledger::Request::SellAlertView
                    | crate::ledger::Request::MeetingView {..} | crate::ledger::Request::MeetingAlertView
                    | crate::ledger::Request::MeetingPlanPrepare {..} | crate::ledger::Request::MeetingPlanRevisionPrepare {..}
                    | crate::ledger::Request::MeetingPlanCancelPrepare {..} | crate::ledger::Request::MeetingArchivePrepare {..} | crate::ledger::Request::MeetingFinish {..}
                    | crate::ledger::Request::WatchView | crate::ledger::Request::FundSettlementAlertView
                    | crate::ledger::Request::WatchSchedulerState | crate::ledger::Request::WatchSchedulerStopAll
                    | crate::ledger::Request::WatchScheduler {..} | crate::ledger::Request::WatchNotificationControl {..}
                    | crate::ledger::Request::TermDepositRead {..}
                    | crate::ledger::Request::ResearchView {..} | crate::ledger::Request::ResearchSave {..}
                    | crate::ledger::Request::ResearchQuestionSave {..} | crate::ledger::Request::ResearchQuestionRevisionSave {..}
                    | crate::ledger::Request::ArchiveTradeTablePreview {..}
                    | crate::ledger::Request::ArchiveMappingTemplates | crate::ledger::Request::ArchiveMappingTemplateSave {..}
                    | crate::ledger::Request::ArchiveTradeTableConfirm {..} | crate::ledger::Request::ArchiveTradeTableReceipt {..}
                    | crate::ledger::Request::ResearchCompare {..}
                    | crate::ledger::Request::ResearchPrepare {..} | crate::ledger::Request::ResearchFinish {..}
                    | crate::ledger::Request::Confirm {..} | crate::ledger::Request::Cancel {..}) {
                    return Err("ANDROID_OPERATION_UNAVAILABLE".into());
                }
                let grant=self.cache.offline(&key)?;
                let now=finance_clock()?;
                if matches!(operation.as_ref(),
                    crate::ledger::Request::BrokerHoldingCloseSources
                    | crate::ledger::Request::BrokerHoldingDayRecord { .. }
                ) {
                    let received = (|| {
                        if self.finance_workspace.is_some() {
                            return Err("恢复审阅工作区为只读".into());
                        }
                        if self.workspace.as_mut().ok_or("私人工作区未打开")?.read_preferences()?.hide_financial_data {
                            return Err("财务内容已隐藏".into());
                        }
                        let ledger = self.finance.as_mut().ok_or("请先解锁资产")?;
                        crate::ledger::execute_context(ledger, *operation, now, Some(&self.finance_root), None)
                    })();
                    match received {
                        Ok(response) => finance = Some(Box::new(response)),
                        Err(error) => operation_error = Some(error),
                    }
                    return Ok(String::new());
                }
                if matches!(&*operation,crate::ledger::Request::RecoveryConfirm{..}|crate::ledger::Request::RecoveryOpen{..}|crate::ledger::Request::SwitchConfirm{..}){self.broker_epoch=self.broker_epoch.wrapping_add(1);}
                if let Some(response)=self.recovery(&key,&grant,&operation,now)? {
                    finance=Some(Box::new(response));return Ok("已处理本人独立恢复工作区，当前库保留。".into());
                }
                if self.finance.is_none() { self.finance=Some(Ledger::open_identity(&self.finance_root,
                    self.keys.clone(), &grant)?); }
                let opening=matches!(&*operation,crate::ledger::Request::Open{..});
                let operation=match *operation {crate::ledger::Request::Open{..}=>crate::ledger::Request::Accounts,other=>other};
                if let Some(response)=self.handle_ai(&operation,now)? {finance=Some(Box::new(response));return Ok("".into())}
                let ledger=self.finance.as_mut().ok_or("NOT_SIGNED_IN")?;
                self.investment.invalidate(&operation);
                if matches!(&operation,crate::ledger::Request::InvestmentReviewPrepare {..}
                    |crate::ledger::Request::ValuationPrepare {..}
                    |crate::ledger::Request::ValuationObservationPrepare {..}
                    |crate::ledger::Request::ValuationObservationFromSummaryPrepare {..}
                    |crate::ledger::Request::ValuationObservationFromSummaryConcentrationPrepare {..}
                    |crate::ledger::Request::MeetingPlanPrepare {..}|crate::ledger::Request::MeetingPlanRevisionPrepare {..}|crate::ledger::Request::MeetingPlanCancelPrepare {..}|crate::ledger::Request::MeetingArchivePrepare {..}
                    |crate::ledger::Request::TypedDecisionPrepare {..}|crate::ledger::Request::PortfolioReturnPrepare{..}|crate::ledger::Request::CorporateSourcePrepare{..}|crate::ledger::Request::BrokerCashOrderReviewPrepare{..}|crate::ledger::Request::SummaryScopePrepare{..}) {
                    self.research_pending=None;
                    self.fund_pending=None;self.fund_order_pending=None;self.fund_settlement_pending=None;
                    ledger.discard_review_previews();
                }
                if matches!(&operation,crate::ledger::Request::InvestmentReviewPrepare {..}|crate::ledger::Request::InvestmentReviewFinish {..})
                    && self.investment.handle_review(ledger,&mut finance,&operation,now)? {
                    return Ok("复盘候选已按当前身份和本人确认处理。".into());
                }
                if matches!(&operation,crate::ledger::Request::MeetingPlanPrepare {..}|crate::ledger::Request::MeetingPlanRevisionPrepare {..}|crate::ledger::Request::MeetingPlanCancelPrepare {..}|crate::ledger::Request::MeetingArchivePrepare {..}|crate::ledger::Request::MeetingFinish {..})
                    && self.investment.handle_meeting(ledger,&mut finance,&operation,now)? {
                    return Ok("会议候选已按当前身份和本人确认处理。".into());
                }
                // Keep rich publication/decision frames off unrelated source paths.
                if matches!(&operation,crate::ledger::Request::ValuationPrepare {..}
                    |crate::ledger::Request::ValuationObservationPrepare {..}
                    |crate::ledger::Request::ValuationObservationFromSummaryPrepare {..}
                    |crate::ledger::Request::ValuationObservationFromSummaryConcentrationPrepare {..}
                    |crate::ledger::Request::ValuationFinish {..}
                    |crate::ledger::Request::ValuationObservationFinish {..}
                    |crate::ledger::Request::TypedDecisionPrepare {..}
                    |crate::ledger::Request::PortfolioReturnPrepare{..}|crate::ledger::Request::PortfolioReturnFinish{..}
                    |crate::ledger::Request::TypedDecisionFinish {..}|crate::ledger::Request::CorporateSourcePrepare{..}|crate::ledger::Request::CorporateSourceFinish{..}|crate::ledger::Request::SummaryScopePrepare{..}|crate::ledger::Request::SummaryScopeFinish{..})
                    && self.investment.handle(ledger,&mut finance,&operation,now)? {
                    return Ok("估值与决定候选已按当前身份和本人确认处理。".into());
                }
                if matches!(&operation,crate::ledger::Request::WatchSchedulerState|crate::ledger::Request::WatchSchedulerStopAll
                    |crate::ledger::Request::WatchScheduler{..}|crate::ledger::Request::WatchNotificationControl{..}) {
                    // Operational OS uncertainty must retain its original attempt receipt. Security
                    // checks above and the Android outer lease checks still fail closed.
                    if let Err(error)=self.automation.handle(&operation,ledger,now){operation_error=Some(error);}
                    let owner=self.workspace.as_ref().ok_or("NOT_SIGNED_IN")?.profile().user_id.clone();
                    let mut response=crate::ledger::execute(ledger,crate::ledger::Request::Accounts,now)?;
                    response.watch_scheduler=Some(self.automation.view(&owner));finance=Some(Box::new(response));
                    return Ok("已处理本人Android本次授权会话的自动化状态。".into());
                }
                if let crate::ledger::Request::ResearchSave {fact,..} = &operation {
                    if !crate::research_session::mobile_save_allowed(fact) {
                        return Err("ANDROID_OPERATION_UNAVAILABLE".into());
                    }
                }
                if matches!(&operation,crate::ledger::Request::ResearchPrepare {..}) {
                    self.fund_pending=None;self.fund_order_pending=None;self.fund_settlement_pending=None;
                    ledger.discard_review_previews();
                }
                if crate::research_session::publication(ledger,&mut self.research_pending,&mut finance,&operation,now)? {
                    return Ok("研究发布候选已按当前身份处理。".into());
                }
                if !crate::fund_session::preserves_settlement(&operation)
                    && !matches!(&operation,crate::ledger::Request::FundSettlementFinish {..}) {self.fund_settlement_pending=None;}
                if matches!(&operation,crate::ledger::Request::FundCancel) {
                    self.fund_pending=None;self.fund_order_pending=None;self.fund_settlement_pending=None;
                    ledger.discard_review_previews();
                    finance=Some(Box::new(crate::ledger::execute(ledger,crate::ledger::Request::Accounts,now)?));
                    return Ok("基金预览已取消，未写入账务。".into());
                }
                if matches!(&operation,crate::ledger::Request::FundInstitutionAccountConfigure {..} | crate::ledger::Request::FundAccountConfigure {..}
                    | crate::ledger::Request::FundConfigure {..} | crate::ledger::Request::FundArchive {..}) {self.fund_pending=None;}
                if crate::fund_session::file(ledger,&mut self.fund_pending,&mut finance,&operation,now)?
                    || crate::fund_session::order(ledger,&mut self.fund_order_pending,&mut finance,&operation,now)? {
                    return Ok("基金候选已按当前身份处理。".into());
                }
                if matches!(&operation,crate::ledger::Request::FundSettlementPrepare {..}
                    | crate::ledger::Request::FundSettlementFinish {..}) {
                    crate::fund_session::settlement(ledger,&mut self.fund_order_pending,
                        &mut self.fund_settlement_pending,&mut finance,&operation,now)?;
                    return Ok("基金结算已按原现金入口处理。".into());
                }
                use crate::ledger::Request as LedgerRequest;
                let analysis_read = matches!(&operation,
                    LedgerRequest::BrokerAccountAnalysis { .. }
                    | LedgerRequest::BrokerMonthStatementRead { .. }
                    | LedgerRequest::BrokerActivitySources
                    | LedgerRequest::BrokerActivityAnalysis { .. }
                    | LedgerRequest::BrokerDailySources
                    | LedgerRequest::BrokerDailyRead { .. }
                    | LedgerRequest::BrokerDailyAnalysis { .. }
                    | LedgerRequest::BrokerFlexDailySources
                    | LedgerRequest::BrokerHoldingDays { .. }
                    | LedgerRequest::BrokerLocalAnalysisSummary { .. }
                    | LedgerRequest::BrokerFlexDailyAnalysis { .. }
                    | LedgerRequest::BrokerAssetSnapshotRead
                    | LedgerRequest::IbkrScreenshotRead { .. }
                    | LedgerRequest::FundAccountAnalysis { .. }
                    | LedgerRequest::FundLedgerAccountAnalysis { .. }
                    | LedgerRequest::LedgerSecurityAccountAnalysis { .. });
                let result = crate::ledger::execute_context(self.finance.as_mut().ok_or("NOT_SIGNED_IN")?,
                    operation, now, Some(&self.finance_root.join("backups").join(&key)), Some(self.keys.clone()));
                let mut response = match result {
                    // The identity/grant and vault were accepted above. A source
                    // failure belongs to this read and publishes no data.
                    Err(error) if analysis_read => {
                        operation_error = Some(error);
                        return Ok("账户资料读取失败，请重试。".into());
                    }
                    other => other?,
                };
                if opening && self.finance_workspace.is_none() {
                    response.broker_display_bootstrap=self.finance.as_mut().ok_or("NOT_SIGNED_IN")?
                        .broker_month_display_bootstrap().ok().flatten();
                    if let Some(bootstrap)=&response.broker_display_bootstrap {response.ibkr_screenshot=self.finance.as_mut().and_then(|ledger|ledger.ibkr_screenshot_read(&bootstrap.raw.account).ok().flatten());}
                    response.fund_display_bootstrap=self.finance.as_mut().ok_or("NOT_SIGNED_IN")?.fund_display_bootstrap().ok();
                    response.broker_asset_snapshot=self.finance.as_mut().ok_or("NOT_SIGNED_IN")?.broker_asset_snapshot_read().ok().flatten();
                }
                finance=Some(Box::new(response)); Ok("已读取当前身份加密账本。".into())
            }
        })();
        let (message, error)=match result {
            Ok(message)=>(message,None),
            Err(error) if google_selection_pending =>
                ("Google 登录未完成，当前账号未切换。".into(),Some(error)),
            Err(error) if error=="ANDROID_OPERATION_UNAVAILABLE" =>
                ("此动作尚未接通 Android 原生入口。".into(),Some(error)),
            Err(error)=>{
                self.lock(); finance=None;
                if matches!(error.as_str(),"DEVICE_REVOKED"|"SESSION_INVALID"|"SESSION_EXPIRED") {
                    if let Some(key)=prior_key {self.deny(&key,"revoked")?;}
                }
                ("操作未完成，私人资料已锁定。".into(),Some(error))
            }
        };
        let error=error.or(operation_error);
        if let Some(response)=finance.as_mut().filter(|response|response.unlocked) {
            response.readonly=self.finance_workspace.is_some();
            if let Some(key)=self.key.as_ref() {
                response.location=match self.finance_workspace.as_ref() {
                    Some(id)=>self.finance_root.join("recovered").join(key).join(id),
                    None=>self.finance_root.join(key),
                }.display().to_string();
            }
        }
        let google_account=if self.workspace.is_some() {
            self.key.as_deref().map(|key|self.cache.credential(key)).transpose()?
                .is_some_and(|credential|credential.token.starts_with("nanfeng-google-v1:"))
        } else {false};
        Ok(Response { google_account, google_avatar:if google_account{self.google_avatar.clone()}else{None}, mode:self.mode.clone(), profile:self.workspace.as_ref().map(|w|w.profile().clone()),
            profiles:self.cache.profiles()?, sample:None,
            preferences:self.workspace.as_mut().map(|w|w.read_preferences()).transpose()?,
            devices, message, error, access_id:self.access_id.clone(), finance,configuration,private_task_draft,private_task_draft_refs,private_economic_pending,private_valuation_draft,private_question_draft })
    }
    fn recovery(&mut self,key:&str,grant:&nanfeng_storage::identity_workspace::LocalGrant,
        operation:&crate::ledger::Request,now:i64)->Result<Option<crate::ledger::Response>,String> {
        use crate::ledger::Request as F;
        use nanfeng_storage::financial_recovery;
        if !matches!(operation,F::RecoveryPrepare{..}|F::RecoveryConfirm{..}|F::RecoveryCancel
            |F::RecoveryList|F::RecoveryOpen{..}) {return Ok(None)}
        let root=self.finance_root.join("recovered").join(key);
        let mut preview=None;let mut research=None;
        if !matches!(operation,F::RecoveryList) {
            self.automation.stop()?;
            self.research_pending=None;self.fund_pending=None;
            self.investment.clear();
            self.fund_order_pending=None;self.fund_settlement_pending=None;
            if let Some(ledger)=self.finance.as_mut(){ledger.discard_review_previews();}
        }
        match operation {
            F::RecoveryPrepare{raw,recovery_code}=>{
                self.recovery_pending=None;
                let material=Zeroizing::new(recovery_code.clone());
                let (pending,view)=financial_recovery::prepare(&root,grant,raw,&material,now)?;
                self.recovery_pending=Some(pending);preview=Some(view);
            }
            F::RecoveryConfirm{token}=>{
                let pending=self.recovery_pending.take().ok_or("恢复预览已失效，请重新选择文件与恢复码")?;
                let (mut ledger,workspace)=pending.confirm(token,grant,self.keys.clone(),now)?;
                research=Some(ledger.recovery_research_summary()?);self.finance=Some(ledger);
                self.finance_workspace=Some(workspace.id);
            }
            F::RecoveryCancel=>self.recovery_pending=None,
            F::RecoveryOpen{workspace}=>{
                self.recovery_pending=None;
                // Opening the same current/recovered directory must not contend with
                // this Runtime's own exclusive vault lock. Drop before opening;
                // failures still follow the normal identity lock/deny path.
                self.finance=None;
                let mut ledger=match workspace {
                    Some(id)=>financial_recovery::open(&root,id,grant,self.keys.clone(),now)?,
                    None=>Ledger::open_identity(&self.finance_root,self.keys.clone(),grant)?,
                };
                if workspace.is_some(){research=Some(ledger.recovery_research_summary()?);}
                self.finance=Some(ledger);
                self.finance_workspace=workspace.clone();
            }
            F::RecoveryList=>(),
            _=>unreachable!(),
        }
        // A recovery preview needs no active source vault. Opening a missing
        // current vault here would defeat independent disaster recovery.
        let mut response=if let Some(ledger)=self.finance.as_mut(){
            crate::ledger::execute(ledger,F::Accounts,now)?
        }else{crate::ledger::Response::default()};
        response.recovery_preview=preview;response.recovery_research=research;
        response.recovery_workspaces=financial_recovery::list(&root)?;
        Ok(Some(response))
    }
    fn require_active_session(&self, key: &str, access: Option<&str>) -> Result<(), String> {
        if self.key.as_deref()!=Some(key) || self.workspace.is_none() || self.access_id.is_empty()
            || access.is_some_and(|id|id!=self.access_id) {return Err("IDENTITY_MISMATCH".into());}
        if !matches!(self.mode.as_str(), "online" | "offline") {return Err("NOT_SIGNED_IN".into());}
        Ok(())
    }
    fn authorize(&mut self, key: &str, access: Option<&str>, transport: &mut impl Transport)
        -> Result<(), String> {
        self.require_active_session(key,access)?;
        if self.mode=="online" { self.verify_or_keep_offline(transport)?; }
        self.cache.offline(key)?;
        Ok(())
    }
    fn denial_path(&self,key:&str)->Result<PathBuf,String> {
        if key.len()!=65 || !key.bytes().enumerate().all(|(i,b)|
            if i==32 {b==b'-'} else {b.is_ascii_hexdigit()}) {return Err("IDENTITY_MISMATCH".into());}
        Ok(self.root.parent().ok_or("身份目录不可用")?.join(format!("denied-{key}")))
    }
    fn require_local_grant(&self,key:&str)->Result<(),String> {
        if self.denial_path(key)?.try_exists().map_err(|_|"无法核对本机授权")? {
            return Err("DEVICE_REVOKED".into());
        }
        Ok(())
    }
    fn deny(&mut self,key:&str,state:&str)->Result<(),String> {
        let path=self.denial_path(key)?;
        match std::fs::OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(file)=>file.sync_all().map_err(|_|"无法保存本机授权拒绝记录")?,
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>(),
            Err(_)=>return Err("无法保存本机授权拒绝记录".into()),
        }
        self.cache.set_state(key,state,false)
    }
}

// Optional display bytes are separated from the strict identity/storage profile.
// URLs, SVG, oversized data and malformed base64 never reach the renderer.
pub(crate) fn google_profile(mut value:Value)->Result<(Profile,Option<String>),String>{
    let avatar=value.as_object_mut().and_then(|fields|fields.remove("google_avatar"))
        .and_then(|v|v.as_str().map(str::to_owned)).filter(|v|{
            v.len()<=131072 && v.strip_prefix("data:image/png;base64,").is_some_and(|bytes|
                !bytes.is_empty() && bytes.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'+'||b==b'/'||b==b'='))
        });
    let profile=serde_json::from_value(value).map_err(|_|"AUTH_PROTOCOL".to_string())?;
    Ok((profile,avatar))
}
