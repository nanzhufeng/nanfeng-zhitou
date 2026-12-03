//! Immutable analysis inputs and a rebuildable, read-only overlap report.
use crate::{
    events::JournalError,
    securities,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{fund_overlap::*, securities::IdentitySnapshot};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const FACT_SCHEMA: &str = include_str!("fund_overlap_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("fund_overlap_cache.sql");
/// Publication order, independent of source/knowledge timestamps. `None` keeps
/// databases without this optional owner readable without inventing a prefix.
pub(crate) fn publication_boundary(cn: &Connection) -> rusqlite::Result<Option<i64>> {
    let installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_overlap_facts')", [], |r| r.get(0))?;
    if installed { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM fund_overlap_facts", [], |r| r.get(0)).map(Some) } else { Ok(None) }
}
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Identity(#[from] JournalError),
    #[error(transparent)]
    Domain(#[from] OverlapError),
    #[error("重叠分析事实不存在、冲突、被篡改或缓存已过期")]
    Invalid,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "fact",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum Fact {
    Disclosure(FundHoldingDisclosure),
    Direct(DirectHoldingSnapshot),
}
impl Fact {
    fn id(&self) -> &str {
        match self {
            Self::Disclosure(d) => &d.id,
            Self::Direct(d) => &d.id,
        }
    }
    fn catalog(&self) -> &str {
        match self {
            Self::Disclosure(d) => &d.catalog,
            Self::Direct(d) => &d.catalog,
        }
    }
    fn index(&self) -> (String, String, String, i64, String, String) {
        match self {
            Self::Disclosure(d) => (
                "disclosure".into(),
                d.catalog.clone(),
                d.fund.clone(),
                d.as_of_ms,
                d.evidence.source.clone(),
                d.evidence.record_key.clone(),
            ),
            Self::Direct(d) => (
                "direct".into(),
                d.catalog.clone(),
                format!("{}:{}", d.owner, d.account),
                d.as_of_ms,
                d.evidence.source.clone(),
                d.evidence.record_key.clone(),
            ),
        }
    }
    fn validate(&self, book: &IdentitySnapshot) -> Result<(), OverlapError> {
        match self {
            Self::Disclosure(d) => d.validate(book),
            Self::Direct(d) => d.validate(book),
        }
    }
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn load_fact(cn: &Connection, id: &str) -> Result<Fact, StoreError> {
    let row = cn
        .query_row(
            "SELECT kind,catalog,scope,as_of_ms,source,record_key,fact_json,fact_sha256
        FROM fund_overlap_facts WHERE id=?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Vec<u8>>(6)?,
                    r.get::<_, String>(7)?,
                ))
            },
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    let (kind, catalog, scope, date, source, key, b, h) = row;
    if hash(&b) != h {
        return Err(StoreError::Invalid);
    }
    let fact: Fact = serde_json::from_slice(&b)?;
    if fact.id() != id
        || fact.index() != (kind, catalog, scope, date, source, key)
        || serde_json::to_vec(&fact)? != b
    {
        return Err(StoreError::Invalid);
    }
    fact.validate(&securities::load_book(cn, fact.catalog())?.snapshot())?;
    Ok(fact)
}
fn save_fact(
    db: &mut EncryptedDatabase,
    fact: Fact,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    db.write_domain(|tx| {
        fact.validate(&securities::load_book(tx, fact.catalog())?.snapshot())?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM fund_overlap_facts WHERE id=?1)",
            [fact.id()],
            |r| r.get(0),
        )?;
        if exists {
            return if load_fact(tx, fact.id())? == fact {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        let (kind, catalog, scope, date, source, key) = fact.index();
        let b = serde_json::to_vec(&fact)?;
        tx.execute(
            "INSERT INTO fund_overlap_facts VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                fact.id(),
                kind,
                catalog,
                scope,
                date,
                source,
                key,
                b,
                hash(&b)
            ],
        )?;
        refresh_all_caches(tx)?;
        checkpoint();
        Ok(())
    })
}
pub fn save_disclosure(
    db: &mut EncryptedDatabase,
    fact: &FundHoldingDisclosure,
) -> Result<(), StoreError> {
    save_disclosure_with_checkpoint(db, fact, || {})
}
#[doc(hidden)]
pub fn save_disclosure_with_checkpoint(
    db: &mut EncryptedDatabase,
    fact: &FundHoldingDisclosure,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    save_fact(db, Fact::Disclosure(fact.clone()), checkpoint)
}
pub fn save_direct(
    db: &mut EncryptedDatabase,
    fact: &DirectHoldingSnapshot,
) -> Result<(), StoreError> {
    save_direct_with_checkpoint(db, fact, || {})
}
#[doc(hidden)]
pub fn save_direct_with_checkpoint(
    db: &mut EncryptedDatabase,
    fact: &DirectHoldingSnapshot,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    save_fact(db, Fact::Direct(fact.clone()), checkpoint)
}
pub fn load_disclosure(
    db: &EncryptedDatabase,
    id: &str,
) -> Result<FundHoldingDisclosure, StoreError> {
    read_snapshot(db, |cn| match load_fact(cn, id)? {
        Fact::Disclosure(d) => Ok(d),
        _ => Err(StoreError::Invalid),
    })
}
pub fn load_direct(db: &EncryptedDatabase, id: &str) -> Result<DirectHoldingSnapshot, StoreError> {
    read_snapshot(db, |cn| match load_fact(cn, id)? {
        Fact::Direct(d) => Ok(d),
        _ => Err(StoreError::Invalid),
    })
}
pub fn list_disclosures(
    db: &EncryptedDatabase,
    catalog: &str,
) -> Result<Vec<FundHoldingDisclosure>, StoreError> {
    read_snapshot(db, |cn| {
        let ids = cn
            .prepare("SELECT id FROM fund_overlap_facts WHERE kind='disclosure' AND catalog=?1 ORDER BY id")?
            .query_map([catalog], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        ids.iter().map(|id| load_disclosure_from(cn, id)).collect()
    })
}
pub fn list_directs(
    db: &EncryptedDatabase,
    owner: &str,
) -> Result<Vec<DirectHoldingSnapshot>, StoreError> {
    read_snapshot(db, |cn| {
        let ids = cn
            .prepare("SELECT id FROM fund_overlap_facts WHERE kind='direct' AND scope LIKE ?1 ORDER BY id")?
            .query_map([format!("{owner}:%")], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        ids.iter().map(|id| load_direct_from(cn, id)).collect()
    })
}
fn load_disclosure_from(cn: &Connection, id: &str) -> Result<FundHoldingDisclosure, StoreError> {
    match load_fact(cn, id)? {
        Fact::Disclosure(value) => Ok(value),
        _ => Err(StoreError::Invalid),
    }
}
fn load_direct_from(cn: &Connection, id: &str) -> Result<DirectHoldingSnapshot, StoreError> {
    match load_fact(cn, id)? {
        Fact::Direct(value) => Ok(value),
        _ => Err(StoreError::Invalid),
    }
}
fn read_snapshot<T>(
    db: &EncryptedDatabase,
    read: impl FnOnce(&Connection) -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = read(&tx);
        tx.commit()?;
        Ok(result)
    })?
}
fn source(cn: &Connection, request: &OverlapRequest) -> Result<OverlapReport, StoreError> {
    let Fact::Direct(direct) = load_fact(cn, &request.direct_snapshot_id)? else {
        return Err(StoreError::Invalid);
    };
    let book = securities::load_book(cn, &direct.catalog)?.snapshot();
    let ids = cn
        .prepare("SELECT id FROM fund_overlap_facts WHERE catalog=?1 ORDER BY id")?
        .query_map([&direct.catalog], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut disclosures = vec![];
    let mut directs = vec![];
    for id in ids {
        match load_fact(cn, &id)? {
            Fact::Disclosure(d) => disclosures.push(d),
            Fact::Direct(d) => directs.push(d),
        }
    }
    Ok(analyze(request, &book, &disclosures, &directs)?)
}
fn request_key(request: &OverlapRequest) -> Result<String, StoreError> {
    Ok(hash(&serde_json::to_vec(&(
        "nanfeng/overlap-request/v1",
        request,
    ))?))
}
fn refresh_all_caches(cn: &Connection) -> Result<(), StoreError> {
    let rows = cn
        .prepare("SELECT request_key,request_json FROM fund_overlap_cache ORDER BY request_key")?
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (key, request_json) in rows {
        let request: OverlapRequest = serde_json::from_slice(&request_json)?;
        if request_key(&request)? != key || serde_json::to_vec(&request)? != request_json {
            return Err(StoreError::Invalid);
        }
        let report = source(cn, &request)?;
        let report_json = serde_json::to_vec(&report)?;
        cn.execute(
            "UPDATE fund_overlap_cache SET report_json=?2,report_sha256=?3 WHERE request_key=?1",
            params![key, report_json, hash(&report_json)],
        )?;
    }
    Ok(())
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    request: &OverlapRequest,
) -> Result<OverlapReport, StoreError> {
    refresh_with_checkpoint(db, request, || {})
}
pub fn preview(
    db: &EncryptedDatabase,
    request: &OverlapRequest,
) -> Result<OverlapReport, StoreError> {
    request.validate()?;
    read_snapshot(db, |cn| source(cn, request))
}
/// Probe checkpoint runs after cache write and before the enclosing transaction commits.
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    request: &OverlapRequest,
    checkpoint: impl FnOnce(),
) -> Result<OverlapReport, StoreError> {
    request.validate()?;
    db.write_domain(|tx| {
        let report = source(tx, request)?;
        let b = serde_json::to_vec(&report)?;
        tx.execute(
            "INSERT INTO fund_overlap_cache VALUES(?1,?2,?3,?4)
            ON CONFLICT(request_key) DO UPDATE SET request_json=excluded.request_json,
            report_json=excluded.report_json,report_sha256=excluded.report_sha256",
            params![
                request_key(request)?,
                serde_json::to_vec(request)?,
                b,
                hash(&b)
            ],
        )?;
        checkpoint();
        Ok(report)
    })
}
fn load_cache(cn: &Connection, request: &OverlapRequest) -> Result<OverlapReport, StoreError> {
    request.validate()?;
    let (q,b,h)=cn.query_row("SELECT request_json,report_json,report_sha256 FROM fund_overlap_cache WHERE request_key=?1",
        [request_key(request)?],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?)))
        .optional()?.ok_or(StoreError::Invalid)?;
    if serde_json::to_vec(request)? != q || hash(&b) != h {
        return Err(StoreError::Invalid);
    }
    let report: OverlapReport = serde_json::from_slice(&b)?;
    if serde_json::to_vec(&report)? != b || report != source(cn, request)? {
        return Err(StoreError::Invalid);
    }
    Ok(report)
}
pub fn load(db: &EncryptedDatabase, request: &OverlapRequest) -> Result<OverlapReport, StoreError> {
    read_snapshot(db, |cn| load_cache(cn, request))
}
pub fn list_reports(db: &EncryptedDatabase) -> Result<Vec<OverlapReport>, StoreError> {
    read_snapshot(db, |cn| {
        let requests = cn
            .prepare("SELECT request_json FROM fund_overlap_cache ORDER BY request_key")?
            .query_map([], |row| row.get::<_, Vec<u8>>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        requests
            .iter()
            .map(|bytes| {
                let request: OverlapRequest = serde_json::from_slice(bytes)?;
                load_cache(cn, &request)
            })
            .collect()
    })
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, u64, Vec<u8>), StoreError> {
    let ids = cn
        .prepare("SELECT id FROM fund_overlap_facts ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let facts = ids
        .iter()
        .map(|id| load_fact(cn, id))
        .collect::<Result<Vec<_>, _>>()?;
    let disclosures = facts
        .iter()
        .filter(|f| matches!(f, Fact::Disclosure(_)))
        .count() as u64;
    let mut out = b"nanfeng/overlap-facts-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&facts)?);
    Ok((disclosures, facts.len() as u64 - disclosures, out))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn
        .prepare("SELECT request_key,request_json FROM fund_overlap_cache ORDER BY request_key")?
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (key, q) in &rows {
        let request: OverlapRequest = serde_json::from_slice(q)?;
        if request_key(&request)? != *key || serde_json::to_vec(&request)? != *q {
            return Err(StoreError::Invalid);
        }
        reports.push(load_cache(cn, &request)?);
    }
    let mut out = b"nanfeng/overlap-cache-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&reports)?);
    Ok((rows.len() as u64, out))
}
