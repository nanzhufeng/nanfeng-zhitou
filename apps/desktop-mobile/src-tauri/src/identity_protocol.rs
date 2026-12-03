//! Shared identity IPC; no renderer-supplied financial owner.
#[path="asset_window_revocation.rs"]
mod asset_window_revocation;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use nanfeng_storage::identity_workspace::{Profile, SavedProfile};
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Boot,
    GoogleLogin,
    #[serde(rename = "request_reset")]
    BeginReset {
        email: String,
    },
    ResetPassword {
        token: String,
        password: String,
    },
    Activate {
        invite: String,
        password: String,
    },
    Login {
        identifier: String,
        password: String,
        device_label: String,
    },
    Offline {
        key: String,
    },
    Check,
    Logout,
    Devices,
    Revoke {
        device_id: String,
    },
    SaveSample {
        key: String,
        value: String,
    },
    SavePreferences {
        key: String,
        expected_revision: u64,
        feature_review: std::collections::BTreeMap<String, nanfeng_storage::workspace_preferences::FeatureReviewChoice>,
        hide_financial_data: bool,
        report_currency: Option<String>,
        ai_execution_enabled: bool,
    },
    ConfigurationBackup {
        key:String,
        access_id:String,
        operation:Box<crate::configuration_backup::Request>,
    },
    PrivateTaskDraft {
        key:String,
        access_id:String,
        operation:Box<nanfeng_storage::private_task_drafts::Request>,
    },
    PrivateTaskDraftRefs {key:String,access_id:String},
    Finance {
        key: String,
        access_id: String,
        operation: Box<crate::ledger::Request>,
    },
}
#[derive(Serialize)]
pub struct Response {
    pub(crate) google_account: bool,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) google_avatar: Option<String>,
    pub(crate) mode: String,
    pub(crate) profile: Option<Profile>,
    pub(crate) profiles: Vec<SavedProfile>,
    pub(crate) sample: Option<String>,
    pub(crate) preferences: Option<nanfeng_storage::workspace_preferences::WorkspacePreferences>,
    pub(crate) devices: Vec<Value>,
    pub(crate) message: String,
    pub(crate) error: Option<String>,
    pub(crate) access_id: String,
    pub(crate) finance: Option<Box<crate::ledger::Response>>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) configuration:Option<Value>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) private_task_draft:Option<nanfeng_storage::private_task_drafts::Receipt>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) private_question_draft:Option<nanfeng_storage::private_task_drafts::QuestionReceipt>,
    pub(crate) private_valuation_draft:Option<nanfeng_storage::private_task_drafts::ValuationReceipt>,
    pub(crate) private_economic_pending:Option<nanfeng_storage::private_task_drafts::EconomicPendingReceipt>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) private_task_draft_refs:Option<Vec<nanfeng_storage::private_task_drafts::DraftRef>>,
}

impl Response {
    pub(crate) fn revokes_asset_window(&self) -> bool {
        asset_window_revocation::required(&self.mode,self.error.as_deref())
    }
    /// Restore display identity only. Private data and financial grants remain independently locked.
    pub(crate) fn remembered_google(profile:Option<Profile>,avatar:Option<String>,error:Option<String>)->Self {
        let remembered=profile.is_some();
        Self {google_account:remembered,google_avatar:if remembered{avatar}else{None},
            mode:if remembered{"remembered"}else{"locked"}.into(),profile,profiles:Vec::new(),sample:None,
            preferences:None,devices:Vec::new(),message:String::new(),error,access_id:String::new(),finance:None,
            configuration:None,private_task_draft:None,private_question_draft:None,private_valuation_draft:None,private_economic_pending:None,private_task_draft_refs:None}
    }
}


