//! Append-only, explicitly confirmed principal for one exact portfolio scope.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, vault::EncryptedDatabase};
use nanfeng_core::account_analysis::principal::{Basis, SourceHistory};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = "CREATE TABLE account_principal_histories(id TEXT PRIMARY KEY,owner TEXT NOT NULL,scope TEXT NOT NULL,recorded_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);CREATE TRIGGER principal_no_update BEFORE UPDATE ON account_principal_histories BEGIN SELECT RAISE(ABORT,'immutable principal');END;CREATE TRIGGER principal_no_delete BEFORE DELETE ON account_principal_histories BEGIN SELECT RAISE(ABORT,'immutable principal');END;CREATE TRIGGER principal_no_replace BEFORE INSERT ON account_principal_histories WHEN EXISTS(SELECT 1 FROM account_principal_histories WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable principal');END;";
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub owner: String,
    pub scope: crate::fund_portfolio::Scope,
    pub currency: String,
    pub history: SourceHistory,
    pub evidence: String,
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct History {
    pub scope_id: String,
    pub currency: String,
    pub records: Vec<Record>,
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
impl<K: KeyRepository> Ledger<K> {
    /// Read the original append-only receipts, including superseded versions.
    /// This is separate from the as-of principal used by frozen analysis sources.
    pub fn account_principal_history(&mut self, scope_id: &str, currency: &str) -> Result<History, String> {
        self.broker_month_read_identity()?;
        if !nanfeng_core::identity::valid_id(scope_id) || !matches!(currency, "CNY" | "USD" | "HKD") {
            return Err("本金范围或币种无效".into());
        }
        let records = self.vault.database().read(|cn| Ok((|| {
            crate::fund_portfolio::read_scope(cn, &self.owner, scope_id)?;
            let (_, body) = audit_facts(cn)?;
            let all: Vec<Record> = serde_json::from_slice(&body).map_err(|_| "本金历史读取失败")?;
            Ok::<_, String>(all.into_iter().rev().filter(|r| r.owner == self.owner && r.scope.id == scope_id && r.currency == currency).collect())
        })())).map_err(|_| "本金历史读取失败")??;
        Ok(History { scope_id: scope_id.into(), currency: currency.into(), records })
    }

    pub fn record_account_principal(
        &mut self,
        id: &str,
        scope_id: &str,
        currency: &str,
        history: SourceHistory,
        evidence: &str,
        confirmed: bool,
        now: i64,
    ) -> Result<Record, String> {
        self.financial_writable()?;
        self.broker_month_read_identity()?;
        if !confirmed
            || !nanfeng_core::identity::valid_id(id)
            || evidence.trim().is_empty()
            || evidence.len() > 2000
        {
            return Err("请核对本金的完整范围与来源后确认".into());
        }
        let through = history
            .through_date
            .as_deref()
            .ok_or("请明确本金投入明细覆盖日期")?;
        let basis = history.bind(scope_id, currency, through, evidence)?;
        if now < basis.through_ms || !basis.principal_at(basis.through_ms)?.is_positive() {
            return Err("本金覆盖日期或合计无效".into());
        }
        let record = self
            .vault
            .database()
            .read(|cn| Ok(crate::fund_portfolio::read_scope(cn, &self.owner, scope_id)))
            .map_err(|_| "本金范围读取失败")??;
        let existing = self
            .vault
            .database()
            .read(|cn| {
                use rusqlite::OptionalExtension;
                cn.query_row(
                    "SELECT body,sha256 FROM account_principal_histories WHERE id=?1",
                    [id],
                    |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?)),
                )
                .optional()
            })
            .map_err(|_| "本金确认回执读取失败")?;
        if let Some((body, digest)) = existing {
            let old: Record = serde_json::from_slice(&body).map_err(|_| "本金确认回执损坏")?;
            if hash(&body) == digest
                && old.owner == self.owner
                && old.scope.id == scope_id
                && old.currency == currency
                && old.history == history
                && old.evidence == evidence
                && old.id == id
                && serde_json::to_vec(&old).map_err(|e| e.to_string())? == body
            {
                return Ok(old);
            }
            return Err("该本金确认编号已有不同来源，请核对原记录".into());
        }
        let record = Record {
            id: id.into(),
            owner: self.owner.clone(),
            scope: record,
            currency: currency.into(),
            history,
            evidence: evidence.into(),
            recorded_ms: now,
        };
        let body = serde_json::to_vec(&record).map_err(|e| e.to_string())?;
        let digest = hash(&body);
        self.vault
            .database()
            .write_domain(|tx| -> Result<(), crate::fund_nav::StoreError> {
                use rusqlite::OptionalExtension;
                let old: Option<(Vec<u8>, String)> = tx
                    .query_row(
                        "SELECT body,sha256 FROM account_principal_histories WHERE id=?1",
                        [id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                if let Some((old, h)) = old {
                    if old == body && h == digest {
                        return Ok(());
                    }
                    return Err(rusqlite::Error::InvalidQuery.into());
                }
                tx.execute(
                    "INSERT INTO account_principal_histories VALUES(?1,?2,?3,?4,?5,?6)",
                    rusqlite::params![id, self.owner, scope_id, now, body, digest],
                )?;
                Ok(())
            })
            .map_err(|_| "本金来源保存失败；请保留原确认编号核对")?;
        Ok(record)
    }
}
pub(super) fn read(
    db: &EncryptedDatabase,
    owner: &str,
    scope: &crate::fund_portfolio::Scope,
    currency: &str,
    known: i64,
) -> Result<Option<(Record, Basis)>, String> {
    db.read(|cn|Ok((||{
  let mut stmt=cn.prepare("SELECT id,owner,scope,recorded_ms,body,sha256 FROM account_principal_histories ORDER BY rowid").map_err(|e|e.to_string())?;
  let mut result=None;
  let records=stmt.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?))).map_err(|e|e.to_string())?;
  for r in records {let(id,o,s,at,body,h)=r.map_err(|e|e.to_string())?;let v:Record=serde_json::from_slice(&body).map_err(|_|"本金来源损坏")?;
   if hash(&body)!=h||serde_json::to_vec(&v).map_err(|e|e.to_string())?!=body||v.id!=id||v.owner!=o||v.scope.id!=s||v.recorded_ms!=at||o!=owner{return Err("本金来源完整性或身份不一致".into())}
   if s==scope.id&&v.currency==currency&&at<=known {if serde_json::to_vec(&v.scope).map_err(|e|e.to_string())?!=serde_json::to_vec(scope).map_err(|e|e.to_string())?{return Err("本金与当前范围版本不一致".into())}let basis=v.history.bind(&scope.id,currency,v.history.through_date.as_deref().ok_or("本金覆盖日期缺失")?,&v.id)?;result=Some((v,basis));}
  }Ok(result)
 })())).map_err(|_|"本金来源读取失败".to_owned())?
}

pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(usize, Vec<u8>), String> {
    let owner: String = cn
        .query_row(
            "SELECT owner FROM financial_identity WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .map_err(|_| "本金身份缺失")?;
    let mut stmt=cn.prepare("SELECT id,owner,scope,recorded_ms,body,sha256 FROM account_principal_histories ORDER BY rowid").map_err(|e|e.to_string())?;
    let mut records = vec![];
    for row in stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, Vec<u8>>(4)?,
                r.get::<_, String>(5)?,
            ))
        })
        .map_err(|e| e.to_string())?
    {
        let (id, o, s, at, body, digest) = row.map_err(|e| e.to_string())?;
        let v: Record = serde_json::from_slice(&body).map_err(|_| "本金原件损坏")?;
        if records.len() >= 20000
            || hash(&body) != digest
            || serde_json::to_vec(&v).map_err(|e| e.to_string())? != body
            || v.id != id
            || v.owner != owner
            || o != owner
            || v.scope.owner != owner
            || v.scope.id != s
            || v.recorded_ms != at
            || v.evidence.trim().is_empty()
        {
            return Err("本金来源完整性无效".into());
        }
        let scope = crate::fund_portfolio::read_scope(cn, &owner, &s)?;
        if serde_json::to_vec(&scope).map_err(|e| e.to_string())?
            != serde_json::to_vec(&v.scope).map_err(|e| e.to_string())?
        {
            return Err("本金范围已变化".into());
        }
        let b = v.history.bind(
            &s,
            &v.currency,
            v.history
                .through_date
                .as_deref()
                .ok_or("缺少本金覆盖日期")?,
            &id,
        )?;
        if at < b.through_ms {
            return Err("本金确认早于覆盖日期".into());
        }
        records.push(v);
    }
    Ok((
        records.len(),
        serde_json::to_vec(&records).map_err(|e| e.to_string())?,
    ))
}
