//! Local cache for a genuinely provider-verified identity, separate from every
//! engineering ledger. Tokens stay inside SQLCipher and are never serialized.
use crate::{credentials::KeyRepository, identity_access, managed::ManagedVault, vault::Migration};
use nanfeng_core::{
    auth::{AuthenticatedSession, OwnerIdentity},
    identity::valid_id,
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};
use zeroize::Zeroizing;
use crate::workspace_preferences::{self, FeatureReviewChoice, WorkspacePreferences};
use std::collections::BTreeMap;
pub const ADAPTER: &str = "local-better-auth-v1";
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub authority: String,
    pub user_id: String,
    pub username: String,
    pub email: String,
    pub device_id: String,
    pub device_label: String,
    pub verified_ms: i64,
    pub expires_ms: i64,
}
impl Profile {
    pub fn key(&self) -> String {
        format!("{}-{}", self.authority, self.user_id)
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !valid_id(&self.authority)
            || !valid_id(&self.user_id)
            || !valid_id(&self.device_id)
            || self.verified_ms <= 0
            || self.expires_ms <= self.verified_ms
        {
            return Err("身份响应无效".into());
        }
        Ok(())
    }
}
#[derive(Serialize)]
pub struct SavedProfile {
    pub key: String,
    pub profile: Profile,
    pub offline_allowed: bool,
    pub state: String,
}
pub struct CachedCredential {
    pub profile: Profile,
    pub token: Zeroizing<String>,
    pub offline_allowed: bool,
    pub state: String,
}
pub struct LocalGrant {
    profile: Profile,
}
impl LocalGrant {
    pub(crate) fn profile(&self) -> &Profile {
        &self.profile
    }
}
pub struct IdentityCache<K: KeyRepository> {
    vault: ManagedVault<K>,
}
impl<K: KeyRepository> IdentityCache<K> {
    pub fn open(root: &Path, keys: Arc<K>) -> Result<Self, String> {
        let mut vault = if root.exists() {
            ManagedVault::open(root, keys)
        } else {
            ManagedVault::create(root, keys)
        }
        .map_err(err)?;
        vault.database().migrate(&[Migration{version:1,name:"verified identity credential cache",sql:"CREATE TABLE identities(id TEXT PRIMARY KEY,profile BLOB NOT NULL,token TEXT NOT NULL,offline_allowed INTEGER NOT NULL,state TEXT NOT NULL);"}]).map_err(err)?;
        Ok(Self { vault })
    }
    pub fn save_verified(
        &mut self,
        profile: &Profile,
        token: &str,
        session: &AuthenticatedSession,
    ) -> Result<LocalGrant, String> {
        profile.validate()?;
        if session.adapter() != ADAPTER
            || session.principal() != profile.user_id
            || session.reference() != profile.device_id
            || session.verified_ms() != profile.verified_ms
            || token.is_empty()
        {
            return Err("在线验证与身份绑定不匹配".into());
        }
        let bytes = serde_json::to_vec(profile).map_err(err)?;
        self.vault.database().write(|tx|{
            tx.execute("UPDATE identities SET offline_allowed=0,token='',state='switched_out' WHERE id<>?1",[profile.key()])?;
            tx.execute("INSERT INTO identities VALUES(?1,?2,?3,1,'verified') ON CONFLICT(id) DO UPDATE SET profile=excluded.profile,token=excluded.token,offline_allowed=1,state='verified'",params![profile.key(),bytes,token])?;Ok(())}).map_err(err)?;
        Ok(LocalGrant {
            profile: profile.clone(),
        })
    }
    pub fn profiles(&mut self) -> Result<Vec<SavedProfile>, String> {
        let rows: Vec<(String, Vec<u8>, bool, String)> = self
            .vault
            .database()
            .read(|cn| {
                cn.prepare(
                    "SELECT id,profile,offline_allowed,state FROM identities ORDER BY rowid",
                )?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect()
            })
            .map_err(err)?;
        rows.into_iter()
            .map(|(key, bytes, offline_allowed, state)| {
                let profile: Profile = serde_json::from_slice(&bytes).map_err(crate::parser_feedback::readback)?;
                profile.validate()?;
                if key != profile.key() {
                    return Err("缓存身份损坏".into());
                }
                Ok(SavedProfile {
                    key,
                    profile,
                    offline_allowed,
                    state,
                })
            })
            .collect()
    }
    pub fn credential(&mut self, key: &str) -> Result<CachedCredential, String> {
        let row: Option<(Vec<u8>, String, bool, String)> = self
            .vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT profile,token,offline_allowed,state FROM identities WHERE id=?1",
                    [key],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()
            })
            .map_err(err)?;
        let (bytes, token, offline_allowed, state) = row.ok_or("没有经过首次认证的本地身份")?;
        let profile: Profile = serde_json::from_slice(&bytes).map_err(crate::parser_feedback::readback)?;
        profile.validate()?;
        if profile.key() != key {
            return Err("缓存身份损坏".into());
        }
        Ok(CachedCredential {
            profile,
            token: Zeroizing::new(token),
            offline_allowed,
            state,
        })
    }
    pub fn offline(&mut self, key: &str) -> Result<LocalGrant, String> {
        let c = self.credential(key)?;
        if !c.offline_allowed {
            return Err("该本地身份已注销或设备已撤销，需要重新在线登录".into());
        }
        Ok(LocalGrant { profile: c.profile })
    }
    pub fn set_state(&mut self, key: &str, state: &str, allow: bool) -> Result<(), String> {
        self.vault.database().write(|tx|{tx.execute("UPDATE identities SET state=?1,offline_allowed=?2,token=CASE WHEN ?2=0 THEN '' ELSE token END WHERE id=?3",params![state,allow,key])?;Ok(())}).map_err(err)
    }
}

pub struct PrivateWorkspace<K: KeyRepository> {
    vault: ManagedVault<K>,
    profile: Profile,
}
impl<K: KeyRepository> PrivateWorkspace<K> {
    pub fn open(parent: &Path, keys: Arc<K>, grant: LocalGrant) -> Result<Self, String> {
        let p = grant.profile;
        p.validate()?;
        let root = parent.join(p.key());
        let mut vault = if root.exists() {
            ManagedVault::open(&root, keys)
        } else {
            ManagedVault::create(&root, keys)
        }
        .map_err(err)?;
vault.database().migrate(&[Migration{version:1,name:"identity owner binding",sql:identity_access::SCHEMA},Migration{version:2,name:"private identity sample",sql:"CREATE TABLE private_sample(id INTEGER PRIMARY KEY CHECK(id=1),value TEXT NOT NULL); INSERT INTO private_sample VALUES(1,'');"},Migration{version:3,name:"private workspace preferences",sql:"CREATE TABLE workspace_preferences(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL CHECK(revision>=0),value TEXT NOT NULL); INSERT INTO workspace_preferences VALUES(1,0,'{}');"},Migration{version:4,name:"local AI service settings references",sql:crate::ai_service_settings::SCHEMA},Migration{version:5,name:"safe versioned AI connection receipts",sql:crate::ai_service_settings::CONNECTION_SCHEMA},Migration{version:6,name:"portable AI definitions awaiting credential binding",sql:crate::ai_service_settings::PENDING_BINDINGS_SCHEMA},Migration{version:7,name:"durable scoped configuration restore receipts",sql:crate::configuration_backup::APPLY_RECEIPTS_SCHEMA},Migration{version:8,name:"independent broker credential references",sql:crate::broker_secret_bindings::SCHEMA}]).map_err(err)?;
        let directory = identity_access::read_directory(vault.database()).map_err(err)?;
        if directory.identities().next().is_none() {
            let identity = OwnerIdentity::register(
                p.user_id.clone(),
                p.user_id.clone(),
                ADAPTER.into(),
                p.verified_ms,
            )
            .map_err(err)?;
            identity_access::register_owner_identity(vault.database(), &identity).map_err(err)?;
        }
        let directory = identity_access::read_directory(vault.database()).map_err(err)?;
        let binding = directory.identity(&p.user_id).map_err(err)?;
        if binding.principal() != p.user_id || binding.adapter() != ADAPTER {
            return Err("资料库不属于此身份".into());
        }
        Ok(Self { vault, profile: p })
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub(crate) fn ai_settings_database(&mut self) -> &mut crate::vault::EncryptedDatabase {
        self.vault.database()
    }
    pub(crate) fn broker_settings_database(&mut self)->&mut crate::vault::EncryptedDatabase{self.vault.database()}
    pub fn read_preferences(&mut self) -> Result<WorkspacePreferences, String> {
        let (stored_revision, value): (i64, String) = self.vault.database().read(|cn| {
            cn.query_row("SELECT revision,value FROM workspace_preferences WHERE id=1", [], |row| Ok((row.get(0)?, row.get(1)?)))
        }).map_err(err)?;
        let revision = u64::try_from(stored_revision).ok()
            .filter(|value| *value <= 9_007_199_254_740_991)
            .ok_or("设置版本损坏或超出支持范围。")?;
        workspace_preferences::decode(&value, revision)
    }
    pub fn save_preferences(&mut self, expected_revision: u64, choices: &BTreeMap<String, FeatureReviewChoice>, hide_financial_data: bool, report_currency: Option<&str>, ai_execution_enabled: bool) -> Result<WorkspacePreferences, String> {
        workspace_preferences::validate(choices)?;
        workspace_preferences::validate_report_currency(report_currency)?;
        let revision = expected_revision.checked_add(1)
            .filter(|value| *value <= 9_007_199_254_740_991)
            .ok_or("设置版本超出支持范围，未保存。")?;
        let value = serde_json::to_string(&workspace_preferences::StoredPreferencesV4 {
            version: 4,
            feature_review: choices.clone(),
            hide_financial_data,
            report_currency: report_currency.map(str::to_owned),
            ai_execution_enabled,
        }).map_err(err)?;
        let changed = self.vault.database().write(|tx| {
            tx.execute("UPDATE workspace_preferences SET revision=?1,value=?2 WHERE id=1 AND revision=?3", params![revision as i64, value, expected_revision as i64])
        }).map_err(err)?;
        if changed != 1 {
            return Err("PREFERENCES_CONFLICT".into());
        }
        Ok(WorkspacePreferences { revision, feature_review: choices.clone(), hide_financial_data, report_currency: report_currency.map(str::to_owned), ai_execution_enabled })
    }
    pub fn read_sample(&mut self) -> Result<String, String> {
        self.vault
            .database()
            .read(|cn| {
                cn.query_row("SELECT value FROM private_sample WHERE id=1", [], |r| {
                    r.get(0)
                })
            })
            .map_err(err)
    }
    pub fn save_sample(&mut self, value: &str) -> Result<(), String> {
        if value.len() > 4096 {
            return Err("隔离样本最多4096字节".into());
        }
        self.vault
            .database()
            .write(|tx| {
                tx.execute("UPDATE private_sample SET value=?1 WHERE id=1", [value])?;
                Ok(())
            })
            .map_err(err)
    }
}
