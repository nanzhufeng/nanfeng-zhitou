//! Identity-encrypted notes about the six bundled external tools. No network access or health claim.
use crate::{
    credentials::KeyRepository,
    ledger_workflow::Ledger,
    vault::{EncryptedDatabase, VaultError},
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("market_tools.sql");
const TOOL_IDS: [&str; 6] = [
    "multi-asset",
    "tech-analysis",
    "earnings-image",
    "dca-lab",
    "us-valuation",
    "institutional-13f",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Unknown,
    UserReportedAvailable,
    UserReportedUnavailable,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolNoteDraft {
    pub tool_id: String,
    pub expected_revision: u64,
    pub version: Option<String>,
    pub status: ToolStatus,
    pub association: String,
    pub permission: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolNote {
    pub tool_id: String,
    pub owner: String,
    pub revision: u64,
    pub version: Option<String>,
    pub status: ToolStatus,
    pub association: String,
    pub permission: String,
    pub note: String,
    pub updated_ms: i64,
    pub last_health_check_ms: Option<i64>,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("工具登记无效、版本已改变或本地记录损坏；请重新读取后核对")]
    Invalid,
}

fn valid_text(value: &str, max: usize) -> bool {
    value.len() <= max && !value.chars().any(char::is_control)
}
fn valid(note: &ToolNote) -> bool {
    TOOL_IDS.contains(&note.tool_id.as_str())
        && !note.owner.is_empty()
        && note.revision > 0
        && note.revision <= 9_007_199_254_740_991
        && note.updated_ms >= 0
        && note.last_health_check_ms.is_none()
        && note.version.as_deref().is_none_or(|v| valid_text(v, 60))
        && valid_text(&note.association, 120)
        && valid_text(&note.permission, 120)
        && valid_text(&note.note, 500)
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn decode(
    tool_id: String,
    owner: String,
    revision: i64,
    updated_ms: i64,
    bytes: Vec<u8>,
    hash: String,
) -> Result<ToolNote, StoreError> {
    if digest(&bytes) != hash {
        return Err(StoreError::Invalid);
    }
    let note: ToolNote = serde_json::from_slice(&bytes)?;
    if note.tool_id != tool_id
        || note.owner != owner
        || note.revision != revision as u64
        || note.updated_ms != updated_ms
        || !valid(&note)
        || serde_json::to_vec(&note)? != bytes
    {
        return Err(StoreError::Invalid);
    }
    Ok(note)
}

pub fn list(db: &EncryptedDatabase, owner: &str) -> Result<Vec<ToolNote>, StoreError> {
    db.read_domain(|cn| {
        let foreign: i64 = cn.query_row("SELECT count(*) FROM market_tool_notes WHERE owner!=?1", [owner], |r|r.get(0))?;
        if foreign != 0 { return Err(StoreError::Invalid); }
        let mut stmt = cn.prepare("SELECT tool_id,owner,revision,updated_ms,body_json,body_sha256 FROM market_tool_notes ORDER BY tool_id")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?
            .collect::<rusqlite::Result<Vec<(String,String,i64,i64,Vec<u8>,String)>>>()?;
        rows.into_iter().map(|(id,owner,rev,ms,body,hash)| decode(id,owner,rev,ms,body,hash)).collect()
    })
}

pub fn save(
    db: &mut EncryptedDatabase,
    owner: &str,
    draft: ToolNoteDraft,
    now: i64,
) -> Result<ToolNote, StoreError> {
    if !TOOL_IDS.contains(&draft.tool_id.as_str())
        || now < 0
        || draft.expected_revision > 9_007_199_254_740_990
        || draft.version.as_deref().is_some_and(|v| !valid_text(v, 60))
        || !valid_text(&draft.association, 120)
        || !valid_text(&draft.permission, 120)
        || !valid_text(&draft.note, 500)
    {
        return Err(StoreError::Invalid);
    }
    db.write_domain(|tx| {
        let prior: Option<(String,i64,i64,Vec<u8>,String)> = tx.query_row(
            "SELECT owner,revision,updated_ms,body_json,body_sha256 FROM market_tool_notes WHERE tool_id=?1",
            [&draft.tool_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
        ).optional()?;
        if let Some((existing_owner,rev,ms,body,hash)) = prior {
            decode(draft.tool_id.clone(),existing_owner.clone(),rev,ms,body,hash)?;
            if existing_owner != owner || rev != draft.expected_revision as i64 { return Err(StoreError::Invalid); }
        } else if draft.expected_revision != 0 { return Err(StoreError::Invalid); }
        let note = ToolNote { tool_id: draft.tool_id.clone(), owner: owner.into(),
            revision: draft.expected_revision + 1, version: draft.version,
            status: draft.status, association: draft.association, permission: draft.permission,
            note: draft.note, updated_ms: now, last_health_check_ms: None };
        if !valid(&note) { return Err(StoreError::Invalid); }
        let body = serde_json::to_vec(&note)?;
        tx.execute("INSERT INTO market_tool_notes(tool_id,owner,revision,updated_ms,body_json,body_sha256) VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(tool_id) DO UPDATE SET revision=excluded.revision,updated_ms=excluded.updated_ms,body_json=excluded.body_json,body_sha256=excluded.body_sha256",
            params![note.tool_id,note.owner,note.revision as i64,note.updated_ms,body,digest(&body)])?;
        Ok(note)
    })
}

impl<K: KeyRepository> Ledger<K> {
    pub fn market_tool_notes(&mut self) -> Result<Vec<ToolNote>, String> {
        list(self.vault.database(), &self.owner).map_err(|e| e.to_string())
    }
    pub fn save_market_tool_note(
        &mut self,
        draft: ToolNoteDraft,
        now: i64,
    ) -> Result<ToolNote, String> {
        self.financial_writable()?;
        save(self.vault.database(), &self.owner, draft, now).map_err(|e| e.to_string())
    }
}
