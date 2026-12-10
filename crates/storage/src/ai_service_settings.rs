//! Current local settings, independent of frozen AI tasks. No secret or transport data.
use crate::{credentials::KeyRepository, identity_workspace::PrivateWorkspace};
use nanfeng_core::{ai_routing::{DisplayModel, Mode, Stage}, ai_workflow::{BindingVerification, ProviderBinding, ProviderCredentialRef}};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub(crate) const CONNECTION_SCHEMA: &str = "CREATE TABLE ai_connection_receipts(attempt_id TEXT PRIMARY KEY,slot TEXT NOT NULL,started_ms INTEGER NOT NULL,value TEXT NOT NULL);";
pub(crate) const PENDING_BINDINGS_SCHEMA:&str="CREATE TABLE ai_service_pending_bindings(id INTEGER PRIMARY KEY CHECK(id=1),value TEXT NOT NULL); INSERT INTO ai_service_pending_bindings VALUES(1,'{\"version\":1,\"services\":[]}');";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ConnectionStatus { ResultUnknown, TimeoutUnknown, ResponseVerified, Authentication, Balance, RateLimited, ProviderFailure, RedirectRefused, InvalidOutput, ModelIdMissing, ModelMismatch, ResponseTooLarge, NotSent }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionReceipt {
    pub version: u8,
    pub settings_revision: u64,
    pub service: Service,
    pub session_hash: String,
    pub attempt_id: String,
    pub started_ms: i64,
    pub elapsed_ms: u64,
    pub status: ConnectionStatus,
    pub actual_model: Option<String>,
    pub usage: nanfeng_core::ai_workflow::Usage,
    pub cost: nanfeng_core::ai_workflow::CostStatus,
}
pub fn session_hash(lease: &str) -> String { format!("{:x}", Sha256::digest(lease.as_bytes())) }
fn slot(service: &Service) -> Result<String,String> {
    serde_json::to_string(&(service.role,service.display_model)).map_err(|_|"AI_CONNECTION_INVALID".into())
}
fn validate_receipt(owner: &str, receipt: &ConnectionReceipt) -> Result<(),String> {
    validate(owner,std::slice::from_ref(&receipt.service))?;
    if receipt.version!=1 || receipt.settings_revision>9_007_199_254_740_991
        || receipt.session_hash.len()!=64 || !receipt.session_hash.bytes().all(|c|c.is_ascii_hexdigit())
        || !nanfeng_core::identity::valid_id(&receipt.attempt_id) || receipt.started_ms<0
        || receipt.cost!=nanfeng_core::ai_workflow::CostStatus::Unknown
        || (receipt.status==ConnectionStatus::ResponseVerified && receipt.actual_model!=receipt.service.provider.model_id)
        || (receipt.status!=ConnectionStatus::ResponseVerified && receipt.actual_model.is_some()) {
        return Err("AI_CONNECTION_INVALID".into())
    }
    Ok(())
}

pub(crate) const SCHEMA: &str = "CREATE TABLE ai_service_settings(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL CHECK(revision>=0),value TEXT NOT NULL); INSERT INTO ai_service_settings VALUES(1,0,'{\"version\":1,\"services\":[]}');";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub role: nanfeng_core::ai_routing::Role,
    pub display_model: DisplayModel,
    pub provider: ProviderBinding,
    pub credential: ProviderCredentialRef,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderKeyBinding {
    pub endpoint: String,
    pub credential: ProviderCredentialRef,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub revision: u64,
    pub services: Vec<Service>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_keys: Vec<ProviderKeyBinding>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    version: u8,
    services: Vec<Service>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    provider_keys: Vec<ProviderKeyBinding>,
}

fn preset_provider(provider: &str, endpoint: &str) -> Option<&'static str> {
    match endpoint {
        "https://openrouter.ai/api/v1/chat/completions" if provider.eq_ignore_ascii_case("OpenRouter") => Some("OpenRouter"),
        "https://api.deepseek.com/chat/completions" | "https://api.deepseek.com/v1/chat/completions"
            if provider.eq_ignore_ascii_case("DeepSeek") => Some("DeepSeek"),
        _ => None,
    }
}
impl Settings {
    /// A direct test may use the saved platform key for a shipped preset without changing a research route.
    pub fn allows_connection_test(&self, service: &Service) -> bool {
        if self.services.contains(service) {
            return true;
        }
        let provider = &service.provider;
        let Some(endpoint) = provider.endpoint.as_deref() else { return false };
        let platform = preset_provider(&provider.provider, endpoint);
        use nanfeng_core::ai_routing::{DisplayModel as Model, Role};
        let preset = match (platform, service.role, service.display_model) {
            (Some("OpenRouter"), Role::BackgroundEvidence, Model::DeepSeekV41Flash1017) => "deepseek/deepseek-v4.1-flash-1017",
            (Some("OpenRouter"), Role::Preliminary, Model::DeepSeekV4Pro0813) => "deepseek/deepseek-v4-pro-0813",
            (Some("OpenRouter"), Role::CoreJudgment, Model::Gpt62Sol) => "openai/gpt-6.2-sol",
            (Some("OpenRouter"), Role::IndependentReview, Model::ClaudeOpus55) => "anthropic/claude-opus-5.5",
            (Some("OpenRouter"), Role::ExtremeReview, Model::ClaudeFable52) => "anthropic/claude-fable-5.2",
            (Some("DeepSeek"), Role::BackgroundEvidence, Model::DeepSeekV41Flash1017) => "deepseek-flash",
            (Some("DeepSeek"), Role::Preliminary, Model::DeepSeekV4Pro0813) => "deepseek-v4-pro",
            _ => return false,
        };
        provider.model_id.as_deref() == Some(preset)
            && provider.verification == BindingVerification::Configured
            && provider.provider == service.credential.provider
            && self.provider_keys.iter().any(|key| key.endpoint == endpoint && key.credential == service.credential)
    }
}
impl ProviderKeyBinding {
    fn platform(&self) -> Option<&'static str> {
        preset_provider(&self.credential.provider, &self.endpoint)
    }

    fn from_service(service: &Service) -> Option<Self> {
        let endpoint = service.provider.endpoint.as_deref()?;
        preset_provider(&service.credential.provider, endpoint)?;
        Some(Self {endpoint: endpoint.into(), credential: service.credential.clone()})
    }
}
/// Portable definitions deliberately cannot contain a credential or old authorization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortableService {
    pub role: nanfeng_core::ai_routing::Role,
    pub display_model: DisplayModel,
    pub provider: String,
    pub endpoint: String,
    pub model_id: String,
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct PendingBindings{version:u8,services:Vec<PortableService>}
pub(crate) fn decode_pending(value:&str)->Result<Vec<PortableService>,String>{
    if value.len()>64*1024{return Err("AI_SETTINGS_INVALID".into())}
    let stored:PendingBindings=serde_json::from_str(value).map_err(|_|"AI_SETTINGS_INVALID")?;
    if stored.version!=1{return Err("AI_SETTINGS_VERSION_UNSUPPORTED".into())}
    validate_portable(&stored.services)?;Ok(stored.services)
}
pub(crate) fn encode_pending(services:Vec<PortableService>)->Result<String,String>{
    validate_portable(&services)?;
    serde_json::to_string(&PendingBindings{version:1,services}).map_err(|_|"AI_SETTINGS_INVALID".into())
}
impl PortableService {
    pub fn from_bound(service:&Service)->Self {
        Self {role:service.role,display_model:service.display_model,provider:service.provider.provider.clone(),
            endpoint:service.provider.endpoint.clone().unwrap_or_default(),model_id:service.provider.model_id.clone().unwrap_or_default()}
    }
}
fn supported(role:nanfeng_core::ai_routing::Role,display_model:DisplayModel) -> bool {
    let matches = |stage: Stage| stage.role == role && stage.display_model.same_catalog_family(display_model);
    matches(nanfeng_core::ai_routing::preparation_stage()) || [Mode::ManualQuick, Mode::ManualStandard,
        Mode::ManualDeep, Mode::ManualExtreme, Mode::RealtimeSentiment].into_iter()
        .any(|mode| nanfeng_core::ai_routing::route(mode, &[]).is_ok_and(|stages| stages.into_iter().any(matches)))
}
fn text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && value.trim() == value && !value.chars().any(char::is_control)
}
fn valid_definition(service:&PortableService)->bool {
    let endpoint=&service.endpoint;
    supported(service.role,service.display_model) && text(&service.provider,256)
        && endpoint.strip_prefix("https://").is_some_and(|value|!value.split('/').next().unwrap_or_default().is_empty())
        && text(&service.model_id,256) && !service.model_id.chars().any(char::is_whitespace)
        && text(endpoint,2048) && !endpoint.contains(['@','?','#','\\']) && !endpoint.chars().any(char::is_whitespace)
        && url::Url::parse(endpoint).is_ok_and(|url|url.scheme()=="https" && url.host_str().is_some()
            && url.username().is_empty() && url.password().is_none() && url.query().is_none()
            && url.fragment().is_none() && url.path().ends_with("/chat/completions"))
}
pub fn validate_portable(services:&[PortableService])->Result<(),String>{
    if services.len()>6 || services.iter().enumerate().any(|(i,s)|!valid_definition(s)
        || services[..i].iter().any(|v|v.role==s.role && v.display_model==s.display_model)) {
        return Err("AI_SETTINGS_INVALID".into())
    }
    Ok(())
}
pub(crate) fn decode(owner:&str,revision:i64,value:&str)->Result<Settings,String>{
    let revision=u64::try_from(revision).ok().filter(|v|*v<=9_007_199_254_740_991).ok_or("AI_SETTINGS_INVALID")?;
    let stored:Stored=serde_json::from_str(value).map_err(|_|"AI_SETTINGS_INVALID")?;
    if stored.version!=1{return Err("AI_SETTINGS_VERSION_UNSUPPORTED".into())}
    validate(owner,&stored.services)?;
    let mut provider_keys = stored.provider_keys;
    for (i, binding) in provider_keys.iter().enumerate() {
        if binding.credential.owner != owner || !crate::provider_credentials::valid_reference(&binding.credential)
            || binding.platform().is_none() || provider_keys[..i].iter().any(|key| key.platform() == binding.platform()) {
            return Err("AI_SETTINGS_INVALID".into());
        }
    }
    // Old versions only saved role bindings. Seed missing platform keys from the last saved line.
    for binding in stored.services.iter().rev().filter_map(ProviderKeyBinding::from_service) {
        if !provider_keys.iter().any(|key| key.platform() == binding.platform()) {
            provider_keys.push(binding);
        }
    }
    Ok(Settings {revision, services: stored.services, provider_keys})
}
pub fn validate(owner: &str, services: &[Service]) -> Result<(), String> {
    if services.len() > 6 {return Err("AI_SETTINGS_INVALID".into())}
    for (index, service) in services.iter().enumerate() {
        let binding = &service.provider;
        if !valid_definition(&PortableService::from_bound(service)) || services[..index].iter().any(|s| s.role == service.role && s.display_model == service.display_model)
            || !crate::provider_credentials::valid_reference(&service.credential) || service.credential.owner != owner
            || service.credential.provider != binding.provider || binding.verification != BindingVerification::Configured
        {
            return Err("AI_SETTINGS_INVALID".into())
        }
    }
    Ok(())
}
impl<K: KeyRepository> PrivateWorkspace<K> {
    pub fn read_ai_pending_bindings(&mut self)->Result<Vec<PortableService>,String>{
        let raw:String=self.ai_settings_database().read(|cn|cn.query_row("SELECT CASE WHEN length(CAST(value AS BLOB))<=65536 THEN value ELSE NULL END FROM ai_service_pending_bindings WHERE id=1",[],|r|r.get(0))).map_err(|_|"AI_SETTINGS_UNAVAILABLE")?;
        let pending=decode_pending(&raw)?;let settings=self.read_ai_service_settings()?;
        let definitions=settings.services.iter().map(PortableService::from_bound).chain(pending.iter().cloned()).collect::<Vec<_>>();validate_portable(&definitions)?;Ok(pending)
    }
    pub fn latest_ai_connection(&mut self, service:&Service) -> Result<Option<ConnectionReceipt>,String> {
        let service_slot=slot(service)?;
        let owner=self.profile().user_id.clone();
        self.ai_settings_database().read(|cn| {
            let mut query=cn.prepare("SELECT value FROM ai_connection_receipts WHERE slot=?1 ORDER BY started_ms DESC,rowid DESC")?;
            let mut rows=query.query([service_slot])?;
            while let Some(row)=rows.next()? {
                let value:String=row.get(0)?;
                let Ok(receipt)=serde_json::from_str::<ConnectionReceipt>(&value) else {
                    return Ok(Err("AI_CONNECTION_INVALID".into()));
                };
                if let Err(error)=validate_receipt(&owner,&receipt) {
                    return Ok(Err(error));
                }
                if &receipt.service==service {
                    return Ok(Ok(Some(receipt)));
                }
            }
            Ok(Ok(None))
        }).map_err(|_|"AI_CONNECTION_UNAVAILABLE")?
    }
    pub fn read_ai_connection_receipts(&mut self) -> Result<Vec<ConnectionReceipt>,String> {
        let values: Vec<String> = self.ai_settings_database().read(|cn| {
            let mut query=cn.prepare("SELECT value FROM ai_connection_receipts ORDER BY started_ms DESC,rowid DESC LIMIT 100")?;
            let rows=query.query_map([],|r|r.get(0))?; rows.collect()
        }).map_err(|_|"AI_CONNECTION_UNAVAILABLE")?;
        values.into_iter().map(|value| {
            let receipt=serde_json::from_str(&value).map_err(|_|"AI_CONNECTION_INVALID")?;
            validate_receipt(&self.profile().user_id,&receipt)?; Ok(receipt)
        }).collect()
    }
    pub fn begin_ai_connection(&mut self, receipt: &ConnectionReceipt) -> Result<(),String> {
        validate_receipt(&self.profile().user_id,receipt)?;
        self.read_ai_connection_receipts()?; // Never replace an unknown or corrupt format.
        let settings=self.read_ai_service_settings()?;
        if settings.revision!=receipt.settings_revision || !settings.allows_connection_test(&receipt.service)
            || receipt.status!=ConnectionStatus::ResultUnknown || receipt.actual_model.is_some() {
            return Err("AI_CONNECTION_STALE".into())
        }
        let value=serde_json::to_string(receipt).map_err(|_|"AI_CONNECTION_INVALID")?;
        let service_slot=slot(&receipt.service)?;
        self.ai_settings_database().write(|tx|tx.execute("INSERT INTO ai_connection_receipts(attempt_id,slot,started_ms,value) VALUES(?1,?2,?3,?4)",params![receipt.attempt_id,service_slot,receipt.started_ms,value]))
            .map_err(|_|"AI_CONNECTION_UNAVAILABLE")?;
        Ok(())
    }
    pub fn finish_ai_connection(&mut self, expected: &ConnectionReceipt, receipt: &ConnectionReceipt) -> Result<(),String> {
        validate_receipt(&self.profile().user_id,receipt)?;
        let settings=self.read_ai_service_settings()?;
        let current=self.read_ai_connection_receipts()?;
        if settings.revision!=expected.settings_revision || !settings.allows_connection_test(&expected.service)
            || !current.contains(expected) || receipt.service!=expected.service
            || receipt.settings_revision!=expected.settings_revision || receipt.session_hash!=expected.session_hash
            || receipt.attempt_id!=expected.attempt_id || receipt.started_ms!=expected.started_ms {
            return Err("AI_CONNECTION_STALE".into())
        }
        let old=serde_json::to_string(expected).map_err(|_|"AI_CONNECTION_INVALID")?;
        let value=serde_json::to_string(receipt).map_err(|_|"AI_CONNECTION_INVALID")?;
        let changed=self.ai_settings_database().write(|tx|tx.execute("UPDATE ai_connection_receipts SET value=?1 WHERE attempt_id=?2 AND value=?3",params![value,receipt.attempt_id,old]))
            .map_err(|_|"AI_CONNECTION_UNAVAILABLE")?;
        if changed!=1 {return Err("AI_CONNECTION_STALE".into())} Ok(())
    }
    /// Load only a reference still bound in the open identity's saved settings.
    pub fn reveal_saved_provider_key(
        &mut self,
        revision: u64,
        reference: &ProviderCredentialRef,
        keys: &impl crate::provider_credentials::ProviderKeyRepository,
    ) -> Result<zeroize::Zeroizing<String>, String> {
        if !self.read_preferences()?.ai_execution_enabled {
            return Err("AI_CONNECTION_DISABLED".into());
        }
        let settings = self.read_ai_service_settings()?;
        if reference.owner != self.profile().user_id
            || revision != settings.revision
            || !(settings.provider_keys.iter().any(|key| &key.credential == reference)
                || settings.services.iter().any(|service| &service.credential == reference))
        {
            return Err("AI_CREDENTIAL_STALE".into());
        }
        keys.load(reference).map_err(|_| "AI_CREDENTIAL_UNREADABLE".into())
    }

    pub fn read_ai_service_settings(&mut self) -> Result<Settings, String> {
        let (revision, value): (i64, String) = self.ai_settings_database().read(|cn| cn.query_row(
            "SELECT revision,value FROM ai_service_settings WHERE id=1", [], |r| Ok((r.get(0)?, r.get(1)?))))
            .map_err(|_| "AI_SETTINGS_UNAVAILABLE")?;
        decode(&self.profile().user_id,revision,&value)
    }
    pub fn save_ai_service_settings(&mut self, expected_revision: u64, services: Vec<Service>) -> Result<Settings, String> {
        self.save_ai_service_settings_checked(expected_revision, services, |_| Ok(()))
    }

    pub fn save_ai_service_settings_checked(
        &mut self,
        expected_revision: u64,
        services: Vec<Service>,
        mut check_service: impl FnMut(&Service) -> Result<(), String>,
    ) -> Result<Settings, String> {
        validate(&self.profile().user_id, &services)?;
        // Re-read rejects unknown/corrupt formats before any replacement, even with a matching revision.
        let current = self.read_ai_service_settings()?;
        if current.revision != expected_revision { return Err("AI_SETTINGS_CONFLICT".into()); }
        let changed = |service: &Service| !current.services.contains(service);
        // A preserved definition may refer to a retired provider or an unavailable key.
        // Verify every newly introduced or modified binding before committing the update.
        for service in services.iter().filter(|service| changed(service)) {
            check_service(service)?;
        }
        let mut provider_keys = current.provider_keys.clone();
        if services.is_empty() {
            provider_keys.clear();
        }
        for binding in services.iter().filter(|service| changed(service)).filter_map(ProviderKeyBinding::from_service) {
            // Reusing an older role binding must not replace a newer platform key.
            if current.services.iter().any(|service| service.credential == binding.credential
                && service.provider.endpoint.as_deref().and_then(|endpoint| preset_provider(&service.credential.provider, endpoint)) == binding.platform()) {
                continue;
            }
            provider_keys.retain(|key| key.platform() != binding.platform());
            provider_keys.push(binding);
        }
        let pending = self.read_ai_pending_bindings()?.into_iter().filter(|pending| {
            !services.iter().any(|service| service.role == pending.role
                && (service.display_model == pending.display_model
                    || changed(service) && service.display_model.same_catalog_family(pending.display_model)))
        }).collect::<Vec<_>>();
        validate_portable(&services.iter().map(PortableService::from_bound).chain(pending.iter().cloned()).collect::<Vec<_>>())?;
        let pending=encode_pending(pending)?;
        let revision = expected_revision.checked_add(1).filter(|v| *v <= 9_007_199_254_740_991).ok_or("AI_SETTINGS_INVALID")?;
        let value = serde_json::to_string(&Stored {version: 1, services: services.clone(), provider_keys: provider_keys.clone()}).map_err(|_| "AI_SETTINGS_INVALID")?;
        let changed = self.ai_settings_database().write(|tx| {
            let changed=tx.execute("UPDATE ai_service_settings SET revision=?1,value=?2 WHERE id=1 AND revision=?3",params![revision as i64,value,expected_revision as i64])?;
            if changed==1 {tx.execute("UPDATE ai_service_pending_bindings SET value=?1 WHERE id=1",[pending])?;}
            Ok(changed)
        }).map_err(|_| "AI_SETTINGS_UNAVAILABLE")?;
        if changed != 1 {return Err("AI_SETTINGS_CONFLICT".into())}
        Ok(Settings {revision, services, provider_keys})
    }
}
