//! Explicit local identities only. Profiles own permissions; statements and orders own holdings.
use nanfeng_core::{
    fund_platforms::{FundPlatform, MAX_TIME_MS},
    identity::valid_id,
    research::bytes_hash,
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
pub const SCHEMA: &str = include_str!("fund_accounts.sql");
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    pub id: String,
    pub owner: String,
    pub platform: FundPlatform,
    pub label: String,
    pub created_ms: i64,
}
impl Account {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !self.platform.valid()
            || !valid_id(&self.id)
            || !valid_id(&self.owner)
            || self.label.trim() != self.label
            || self.label.is_empty()
            || self.label.len() > 120
            || self.label.chars().any(char::is_control)
            || !(1..=MAX_TIME_MS).contains(&self.created_ms)
        {
            return Err("本地基金账户身份、别名或时间无效".into());
        }
        Ok(())
    }
}
pub(crate) fn read(cn: &Connection, owner: &str, id: &str) -> Result<Account, String> {
    let (o, p, b, h): (String, String, Vec<u8>, String) = cn
        .query_row(
            "SELECT owner,platform,body,sha256 FROM identity_fund_accounts WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(|e| e.to_string())?;
    let a: Account = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
    a.validate()?;
    if a.id != id
        || a.owner != owner
        || o != owner
        || serde_json::to_value(a.platform).unwrap().as_str() != Some(p.as_str())
        || bytes_hash(&b) != h
        || serde_json::to_vec(&a).unwrap() != b
    {
        return Err("基金账户身份绑定或原文校验失败".into());
    }
    if let Some(id)=a.platform.institution_id(){let channel=crate::fund_institutions::read(cn,owner,&id)?;if channel.recorded_ms>a.created_ms{return Err("基金账户早于购买渠道登记".into());}}
    Ok(a)
}
pub(crate) fn list(cn: &Connection, owner: &str) -> Result<Vec<Account>, String> {
    let installed: bool = cn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_fund_accounts')",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if !installed {
        return Ok(vec![]);
    }
    let ids: Vec<String> = cn
        .prepare("SELECT id FROM identity_fund_accounts ORDER BY rowid")
        .map_err(|e| e.to_string())?
        .query_map([], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    ids.into_iter().map(|id| read(cn, owner, &id)).collect()
}
pub(crate) fn insert(tx: &rusqlite::Transaction<'_>, a: &Account) -> Result<(), String> {
    a.validate()?;
    if let Some(id)=a.platform.institution_id(){let channel=crate::fund_institutions::read(tx,&a.owner,&id)?;if channel.recorded_ms>a.created_ms{return Err("基金账户早于购买渠道登记".into());}}
    let b = serde_json::to_vec(a).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO identity_fund_accounts VALUES(?1,?2,?3,?4,?5)",
        params![
            a.id,
            a.owner,
            serde_json::to_value(a.platform).unwrap().as_str().unwrap(),
            b,
            bytes_hash(&b)
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
