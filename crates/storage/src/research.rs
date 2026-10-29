//! Local research persistence. Publication and journal snapshots have human-only entry points.
pub mod decisions;
pub mod meeting_calendar;
pub mod questions;
pub mod reviews;
pub mod sell_followup;
use crate::{
    events::JournalError,
    securities,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{research::*, securities::IdentitySnapshot};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("research_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("research_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Readback(String),
    #[error(transparent)]
    Identity(#[from] JournalError),
    #[error(transparent)]
    Domain(#[from] ResearchError),
    #[error("研究事实不存在、被篡改、冲突或缓存已过期")]
    Invalid,
}
fn scope_for(cn: &Connection, id: &str) -> Result<ResearchScope, StoreError> {
    cn.query_row(
        "SELECT owner,catalog,entity FROM research_facts WHERE id=?1",
        [id],
        |r| {
            Ok(ResearchScope {
                owner: r.get(0)?,
                catalog: r.get(1)?,
                entity: r.get(2)?,
            })
        },
    )
    .optional()?
    .ok_or(StoreError::Invalid)
}
fn history(
    cn: &Connection,
    scope: &ResearchScope,
) -> Result<(Vec<(i64, ResearchFact)>, IdentitySnapshot), StoreError> {
    let book = securities::load_book(cn, &scope.catalog)?.snapshot();
    Ok((history_with_book(cn, scope, &book)?, book))
}
pub(crate) fn history_with_book(cn: &Connection, scope: &ResearchScope, book: &IdentitySnapshot)
    -> Result<Vec<(i64, ResearchFact)>, StoreError> {
    scope.validate(&book)?;
    let rows = cn
        .prepare(
            "SELECT seq,id,kind,recorded_ms,dedup_key,fact_json,fact_sha256 FROM research_facts
        WHERE owner=?1 AND catalog=?2 AND entity=?3 ORDER BY seq",
        )?
        .query_map(params![scope.owner, scope.catalog, scope.entity], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Vec<u8>>(5)?,
                r.get::<_, String>(6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = vec![];
    let mut facts = vec![];
    for (seq, id, kind, recorded, dedup, b, h) in rows {
        reject_account_original_id(cn,&id)?;
        if seq <= 0 || bytes_hash(&b) != h {
            return Err(StoreError::Invalid);
        }
        let f: ResearchFact = serde_json::from_slice(&b)
            .map_err(|e| StoreError::Readback(crate::parser_feedback::readback(e)))?;
        if f.id() != id
            || f.kind() != kind
            || f.recorded_ms() != recorded
            || f.dedup_key() != dedup
            || f.scope() != scope
            || serde_json::to_vec(&f)? != b
        {
            return Err(StoreError::Invalid);
        }
        validate_append(&facts, &f, &book)?;
        facts.push(f.clone());
        out.push((seq, f));
    }
    Ok(out)
}
fn facts(rows: Vec<(i64, ResearchFact)>) -> Vec<ResearchFact> {
    rows.into_iter().map(|(_, f)| f).collect()
}
pub(crate) fn validated_snapshot(
    cn: &Connection,
    scope: &ResearchScope,
) -> Result<(Vec<ResearchFact>, IdentitySnapshot), StoreError> {
    let (rows, book) = history(cn, scope)?;
    Ok((facts(rows), book))
}
pub(crate) fn insert(cn: &Connection, value: &ResearchFact) -> Result<(), StoreError> {
    reject_account_original_id(cn,value.id())?;
    let b = serde_json::to_vec(value)?;
    let s = value.scope();
    cn.execute("INSERT INTO research_facts(id,kind,owner,catalog,entity,recorded_ms,dedup_key,fact_json,fact_sha256)
        VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![value.id(),value.kind(),s.owner,s.catalog,s.entity,value.recorded_ms(),
        value.dedup_key(),b,bytes_hash(&b)])?;
    Ok(())
}
fn reject_account_original_id(cn:&Connection,id:&str)->Result<(),StoreError>{
    let exists:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_fund_originals')",[],|r|r.get(0))?;
    if exists && cn.query_row("SELECT EXISTS(SELECT 1 FROM identity_fund_originals WHERE id=?1)",[id],|r|r.get::<_,bool>(0))?{return Err(StoreError::Invalid)}
    Ok(())
}
fn append(
    db: &mut EncryptedDatabase,
    value: ResearchFact,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    db.write_domain(|tx| {
        reject_account_original_id(tx,value.id())?;
        let (rows, book) = history(tx, value.scope())?;
        let prior = facts(rows);
        if let Some(old) = prior.iter().find(|f| f.id() == value.id()) {
            return if old == &value {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        validate_append(&prior, &value, &book)?;
        insert(tx, &value)?;
        checkpoint();
        Ok(())
    })
}
pub fn save_original(db: &mut EncryptedDatabase, v: &OriginalReport) -> Result<(), StoreError> {
    append(db, ResearchFact::Original(v.clone()), || {})
}
pub fn save_evidence(db: &mut EncryptedDatabase, v: &ResearchEvidence) -> Result<(), StoreError> {
    save_evidence_with_checkpoint(db, v, || {})
}
#[doc(hidden)]
pub fn save_evidence_with_checkpoint(
    db: &mut EncryptedDatabase,
    v: &ResearchEvidence,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    append(db, ResearchFact::Evidence(v.clone()), checkpoint)
}
pub fn save_candidate(db: &mut EncryptedDatabase, v: &ThesisCandidate) -> Result<(), StoreError> {
    append(db, ResearchFact::Candidate(v.clone()), || {})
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
pub fn load_fact(db: &EncryptedDatabase, id: &str) -> Result<ResearchFact, StoreError> {
    read_snapshot(db, |cn| load_fact_connection(cn, id))
}
pub(crate) fn load_fact_connection(cn: &Connection, id: &str) -> Result<ResearchFact, StoreError> {
    let scope = scope_for(cn, id)?;
    let (rows, _) = history(cn, &scope)?;
    facts(rows).into_iter().find(|f| f.id() == id).ok_or(StoreError::Invalid)
}
pub fn current_review_fingerprint(
    db: &EncryptedDatabase,
    candidate_id: &str,
) -> Result<String, StoreError> {
    read_snapshot(db, |cn| {
        let scope = scope_for(cn, candidate_id)?;
        let (rows, _) = history(cn, &scope)?;
        let prior = facts(rows);
        if !prior
            .iter()
            .any(|f| matches!(f,ResearchFact::Candidate(c) if c.id==candidate_id))
        {
            return Err(StoreError::Invalid);
        }
        Ok(review_fingerprint(&prior, candidate_id))
    })
}
pub fn publish(
    db: &mut EncryptedDatabase,
    command: &PublishThesis,
    actor: &ResearchActor,
) -> Result<ThesisPublication, StoreError> {
    publish_with_checkpoint(db, command, actor, || {})
}
#[doc(hidden)]
pub fn publish_with_checkpoint(
    db: &mut EncryptedDatabase,
    command: &PublishThesis,
    actor: &ResearchActor,
    checkpoint: impl FnOnce(),
) -> Result<ThesisPublication, StoreError> {
    db.write_domain(|tx| {
        let scope = scope_for(tx, &command.candidate_id)?;
        require_human(actor, &scope)?;
        let (rows, book) = history(tx, &scope)?;
        let prior = facts(rows);
        if let Some(old) = prior.iter().find(|f| f.id() == command.id) {
            let ResearchFact::Publication(p) = old else {
                return Err(StoreError::Invalid);
            };
            if p.frozen_candidate.id == command.candidate_id
                && p.candidate_fingerprint == command.expected_candidate_fingerprint
                && p.review_fingerprint == command.expected_review_fingerprint
                && p.confirmed_ms == command.confirmed_ms
                && p.reason == command.reason
            {
                return Ok(p.clone());
            }
            return Err(StoreError::Invalid);
        }
        let p = prepare_publication(&prior, command, actor, &book)?;
        insert(tx, &ResearchFact::Publication(p.clone()))?;
        checkpoint();
        Ok(p)
    })
}
pub fn save_decision(
    db: &mut EncryptedDatabase,
    v: &DecisionSnapshot,
    actor: &ResearchActor,
) -> Result<(), StoreError> {
    save_decision_with_checkpoint(db, v, actor, || {})
}
#[doc(hidden)]
pub fn save_decision_with_checkpoint(
    db: &mut EncryptedDatabase,
    v: &DecisionSnapshot,
    actor: &ResearchActor,
    checkpoint: impl FnOnce(),
) -> Result<(), StoreError> {
    require_human(actor, &v.scope)?;
    append(db, ResearchFact::Decision(v.clone()), checkpoint)
}
fn source(cn: &Connection, request: &ResearchRequest) -> Result<ResearchReport, StoreError> {
    let (rows, book) = history(cn, &request.scope)?;
    Ok(report(&facts(rows), &book, request)?)
}
fn request_key(q: &ResearchRequest) -> String {
    fingerprint(&("nanfeng/research-request/v1", q))
}
pub fn refresh_report(
    db: &mut EncryptedDatabase,
    q: &ResearchRequest,
) -> Result<ResearchReport, StoreError> {
    refresh_report_with_checkpoint(db, q, || {})
}
#[doc(hidden)]
pub fn refresh_report_with_checkpoint(
    db: &mut EncryptedDatabase,
    q: &ResearchRequest,
    checkpoint: impl FnOnce(),
) -> Result<ResearchReport, StoreError> {
    db.write_domain(|tx|{
        let r=source(tx,q)?;let b=serde_json::to_vec(&r)?;
        tx.execute("INSERT INTO research_report_cache VALUES(?1,?2,?3,?4)
            ON CONFLICT(request_key) DO UPDATE SET request_json=excluded.request_json,report_json=excluded.report_json,report_sha256=excluded.report_sha256",
            params![request_key(q),serde_json::to_vec(q)?,b,bytes_hash(&b)])?;checkpoint();Ok(r)
    })
}
fn load_cache(cn: &Connection, q: &ResearchRequest) -> Result<ResearchReport, StoreError> {
    let(req,b,h)=cn.query_row("SELECT request_json,report_json,report_sha256 FROM research_report_cache WHERE request_key=?1",
        [request_key(q)],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?)))
        .optional()?.ok_or(StoreError::Invalid)?;
    if req != serde_json::to_vec(q)? || bytes_hash(&b) != h {
        return Err(StoreError::Invalid);
    }
    let r: ResearchReport = serde_json::from_slice(&b)?;
    if serde_json::to_vec(&r)? != b || r != source(cn, q)? {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load_report(
    db: &EncryptedDatabase,
    q: &ResearchRequest,
) -> Result<ResearchReport, StoreError> {
    read_snapshot(db, |cn| load_cache(cn, q))
}
pub(crate) struct ResearchAuditFacts {
    pub originals: u64,
    pub evidence: u64,
    pub candidates: u64,
    pub publications: u64,
    pub decisions: u64,
    pub canonical: Vec<u8>,
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<ResearchAuditFacts, StoreError> {
    let scopes=cn.prepare("SELECT DISTINCT owner,catalog,entity FROM research_facts ORDER BY owner,catalog,entity")?
        .query_map([],|r|Ok(ResearchScope{owner:r.get(0)?,catalog:r.get(1)?,entity:r.get(2)?}))?.collect::<Result<Vec<_>,_>>()?;
    let mut all = vec![];
    let mut counts = [0u64; 5];
    for scope in scopes {
        let (rows, _) = history(cn, &scope)?;
        for (_, f) in &rows {
            counts[match f {
                ResearchFact::Original(_) => 0,
                ResearchFact::Evidence(_) => 1,
                ResearchFact::Candidate(_) => 2,
                ResearchFact::Publication(_) => 3,
                ResearchFact::Decision(_) => 4,
            }] += 1;
        }
        all.extend(rows);
    }
    let mut canonical = b"nanfeng/research-facts-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&all)?);
    Ok(ResearchAuditFacts {
        originals: counts[0],
        evidence: counts[1],
        candidates: counts[2],
        publications: counts[3],
        decisions: counts[4],
        canonical,
    })
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn
        .prepare("SELECT request_key,request_json FROM research_report_cache ORDER BY request_key")?
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (key, b) in &rows {
        let q: ResearchRequest = serde_json::from_slice(b)?;
        if request_key(&q) != *key || serde_json::to_vec(&q)? != *b {
            return Err(StoreError::Invalid);
        }
        reports.push(load_cache(cn, &q)?);
    }
    let mut canonical = b"nanfeng/research-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&reports)?);
    Ok((rows.len() as u64, canonical))
}
