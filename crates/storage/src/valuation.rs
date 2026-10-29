//! Immutable local valuation and observation facts. No financial ledger writes.
use crate::{
    research,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    research::{
        ResearchActor, ResearchFact, ResearchScope, bytes_hash, fingerprint, require_human,
    },
    securities::IdentitySnapshot,
    valuation::*,
};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("valuation_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("valuation_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Research(#[from] research::StoreError),
    #[error(transparent)]
    Actor(#[from] nanfeng_core::research::ResearchError),
    #[error(transparent)]
    Domain(#[from] ValuationError),
    #[error("估值事实、索引或报告无效、被篡改或已过期")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
struct Snapshot {
    rows: Vec<(i64, ValuationFact)>,
    research: Vec<ResearchFact>,
    book: IdentitySnapshot,
}
impl Snapshot {
    fn facts(&self) -> Vec<ValuationFact> {
        self.rows.iter().map(|(_, f)| f.clone()).collect()
    }
}
fn scope_for(cn: &Connection, id: &str) -> Result<ResearchScope> {
    cn.query_row(
        "SELECT owner,catalog,entity FROM valuation_facts WHERE id=?1",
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
fn history(cn: &Connection, scope: &ResearchScope) -> Result<Snapshot> {
    let (research, book) = research::validated_snapshot(cn, scope)?;
    history_with_book(cn, scope, research, book)
}
fn history_with_book(cn: &Connection, scope: &ResearchScope, research: Vec<ResearchFact>, book: IdentitySnapshot) -> Result<Snapshot> {
    scope.validate(&book)?;
    let rows=cn.prepare("SELECT seq,id,kind,recorded_ms,dedup_key,fact_json,fact_sha256 FROM valuation_facts WHERE owner=?1 AND catalog=?2 AND entity=?3 ORDER BY seq")?
        .query_map(params![scope.owner,scope.catalog,scope.entity],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,String>(4)?,r.get::<_,Vec<u8>>(5)?,r.get::<_,String>(6)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut out = vec![];
    let mut prior = vec![];
    for (seq, id, kind, recorded, dedup, bytes, hash) in rows {
        if seq <= 0 || bytes_hash(&bytes) != hash {
            return Err(StoreError::Invalid);
        }
        let f: ValuationFact = serde_json::from_slice(&bytes)?;
        if f.id() != id
            || f.kind() != kind
            || f.recorded_ms() != recorded
            || f.dedup_key() != dedup
            || f.scope() != scope
            || serde_json::to_vec(&f)? != bytes
        {
            return Err(StoreError::Invalid);
        }
        validate_append(&prior, &f, &research, &book)?;
        prior.push(f.clone());
        out.push((seq, f));
    }
    Ok(Snapshot {
        rows: out,
        research,
        book,
    })
}
pub(crate) fn validated_facts(
    cn: &Connection,
    scope: &ResearchScope,
) -> Result<Vec<ValuationFact>> {
    Ok(history(cn, scope)?.facts())
}
pub(crate) fn validated_facts_with_book(cn: &Connection, scope: &ResearchScope, book: &IdentitySnapshot) -> Result<Vec<ValuationFact>> {
    let research=research::history_with_book(cn,scope,book)?.into_iter().map(|(_,fact)|fact).collect();
    Ok(history_with_book(cn,scope,research,book.clone())?.facts())
}
fn read_snapshot<T>(
    db: &EncryptedDatabase,
    read: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = read(&tx);
        tx.commit()?;
        Ok(result)
    })?
}
pub(crate) fn insert(cn: &Connection, f: &ValuationFact) -> Result<()> {
    let bytes = serde_json::to_vec(f)?;
    let s = f.scope();
    cn.execute("INSERT INTO valuation_facts(id,kind,owner,catalog,entity,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![f.id(),f.kind(),s.owner,s.catalog,s.entity,f.recorded_ms(),f.dedup_key(),bytes,bytes_hash(&bytes)])?;
    Ok(())
}
fn append(db: &mut EncryptedDatabase, f: ValuationFact, checkpoint: impl FnOnce()) -> Result<()> {
    db.write_domain(|tx| {
        let s = history(tx, f.scope())?;
        let prior = s.facts();
        if let Some(old) = prior.iter().find(|v| v.id() == f.id()) {
            return if old == &f {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        validate_append(&prior, &f, &s.research, &s.book)?;
        insert(tx, &f)?;
        checkpoint();
        Ok(())
    })
}
pub fn save_candidate(db: &mut EncryptedDatabase, c: &ValuationCandidate) -> Result<()> {
    save_candidate_with_checkpoint(db, c, || {})
}
#[doc(hidden)]
pub fn save_candidate_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &ValuationCandidate,
    checkpoint: impl FnOnce(),
) -> Result<()> {
    append(db, ValuationFact::Candidate(c.clone()), checkpoint)
}
pub fn save_observation(
    db: &mut EncryptedDatabase,
    o: &OpportunityObservation,
    actor: &ResearchActor,
) -> Result<()> {
    save_observation_with_checkpoint(db, o, actor, || {})
}
#[doc(hidden)]
pub fn save_observation_with_checkpoint(
    db: &mut EncryptedDatabase,
    o: &OpportunityObservation,
    actor: &ResearchActor,
    checkpoint: impl FnOnce(),
) -> Result<()> {
    require_human(actor, &o.scope)?;
    append(db, ValuationFact::Observation(o.clone()), checkpoint)
}
pub fn load_fact(db: &EncryptedDatabase, id: &str) -> Result<ValuationFact> {
    read_snapshot(db, |cn| {
        let scope = scope_for(cn, id)?;
        history(cn, &scope)?
            .facts()
            .into_iter()
            .find(|f| f.id() == id)
            .ok_or(StoreError::Invalid)
    })
}
pub fn calculate_candidate(db: &EncryptedDatabase, id: &str) -> Result<ValuationCalculation> {
    read_snapshot(db, |cn| {
        let s = history(cn, &scope_for(cn, id)?)?;
        let h = s.facts();
        let c = h
            .iter()
            .find_map(|f| match f {
                ValuationFact::Candidate(c) if c.id == id => Some(c),
                _ => None,
            })
            .ok_or(StoreError::Invalid)?;
        Ok(calculate(c, &s.research, &s.book)?)
    })
}
pub fn current_review_fingerprint(db: &EncryptedDatabase, id: &str) -> Result<String> {
    read_snapshot(db, |cn| {
        let s = history(cn, &scope_for(cn, id)?)?;
        let h = s.facts();
        if !h
            .iter()
            .any(|f| matches!(f,ValuationFact::Candidate(c) if c.id==id))
        {
            return Err(StoreError::Invalid);
        }
        Ok(review_fingerprint(&h, &s.research, id))
    })
}
pub fn publish(
    db: &mut EncryptedDatabase,
    cmd: &PublishValuation,
    actor: &ResearchActor,
) -> Result<ValuationPublication> {
    publish_with_checkpoint(db, cmd, actor, || {})
}
#[doc(hidden)]
pub fn publish_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &PublishValuation,
    actor: &ResearchActor,
    checkpoint: impl FnOnce(),
) -> Result<ValuationPublication> {
    db.write_domain(|tx| {
        let scope = scope_for(tx, &cmd.candidate_id)?;
        require_human(actor, &scope)?;
        let s = history(tx, &scope)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == cmd.id) {
            let ValuationFact::Publication(p) = old else {
                return Err(StoreError::Invalid);
            };
            if p.frozen_candidate.id == cmd.candidate_id
                && fingerprint(&p.calculation) == cmd.expected_calculation_fingerprint
                && p.review_fingerprint == cmd.expected_review_fingerprint
                && p.confirmed_ms == cmd.confirmed_ms
                && p.reason == cmd.reason
            {
                return Ok(p.clone());
            }
            return Err(StoreError::Invalid);
        }
        let p = prepare_publication(&h, &s.research, &s.book, cmd, actor)?;
        insert(tx, &ValuationFact::Publication(p.clone()))?;
        checkpoint();
        Ok(p)
    })
}
fn source(cn: &Connection, q: &OpportunityRequest) -> Result<OpportunityReport> {
    let s = history(cn, &q.scope)?;
    Ok(report(&s.facts(), &s.research, &s.book, q)?)
}
/// Recompute a report at the caller's fixed knowledge time without relying on
/// the mutable UI cache. Used when a human decision freezes one exact report.
pub fn report_at(db: &EncryptedDatabase, q: &OpportunityRequest) -> Result<OpportunityReport> {
    read_snapshot(db, |cn| source(cn, q))
}
fn request_key(q: &OpportunityRequest) -> String {
    fingerprint(&("nanfeng/valuation-request/v1", q))
}
pub fn refresh_report(
    db: &mut EncryptedDatabase,
    q: &OpportunityRequest,
) -> Result<OpportunityReport> {
    refresh_report_with_checkpoint(db, q, || {})
}
#[doc(hidden)]
pub fn refresh_report_with_checkpoint(
    db: &mut EncryptedDatabase,
    q: &OpportunityRequest,
    checkpoint: impl FnOnce(),
) -> Result<OpportunityReport> {
    db.write_domain(|tx|{
    let r=source(tx,q)?;let bytes=serde_json::to_vec(&r)?;
    tx.execute("INSERT INTO valuation_report_cache VALUES(?1,?2,?3,?4) ON CONFLICT(request_key) DO UPDATE SET request_json=excluded.request_json,report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![request_key(q),serde_json::to_vec(q)?,bytes,bytes_hash(&bytes)])?;checkpoint();Ok(r)
})
}
fn load_cache(cn: &Connection, q: &OpportunityRequest) -> Result<OpportunityReport> {
    let(req,bytes,hash)=cn.query_row("SELECT request_json,report_json,report_sha256 FROM valuation_report_cache WHERE request_key=?1",[request_key(q)],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?))).optional()?.ok_or(StoreError::Invalid)?;
    if req != serde_json::to_vec(q)? || bytes_hash(&bytes) != hash {
        return Err(StoreError::Invalid);
    }
    let r: OpportunityReport = serde_json::from_slice(&bytes)?;
    if serde_json::to_vec(&r)? != bytes || r != source(cn, q)? {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load_report(db: &EncryptedDatabase, q: &OpportunityRequest) -> Result<OpportunityReport> {
    read_snapshot(db, |cn| load_cache(cn, q))
}
pub(crate) struct ValuationAuditFacts {
    pub candidates: u64,
    pub publications: u64,
    pub observations: u64,
    pub canonical: Vec<u8>,
    pub source_observations: Vec<OpportunityObservation>,
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<ValuationAuditFacts> {
    let scopes=cn.prepare("SELECT DISTINCT owner,catalog,entity FROM valuation_facts ORDER BY owner,catalog,entity")?.query_map([],|r|Ok(ResearchScope{owner:r.get(0)?,catalog:r.get(1)?,entity:r.get(2)?}))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut all = vec![];
    let mut counts = [0u64; 3];
    for scope in scopes {
        let s = history(cn, &scope)?;
        for (_, f) in &s.rows {
            counts[match f {
                ValuationFact::Candidate(_) => 0,
                ValuationFact::Publication(_) => 1,
                ValuationFact::Observation(_) => 2,
            }] += 1;
        }
        all.extend(s.rows);
    }
    let mut canonical = b"nanfeng/valuation-facts-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&all)?);
    let source_observations = all
        .iter()
        .filter_map(|(_, fact)| match fact {
            ValuationFact::Observation(observation) if observation.portfolio_source.is_some() => {
                Some(observation.clone())
            }
            _ => None,
        })
        .collect();
    Ok(ValuationAuditFacts {
        candidates: counts[0],
        publications: counts[1],
        observations: counts[2],
        canonical,
        source_observations,
    })
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let rows = cn
        .prepare(
            "SELECT request_key,request_json FROM valuation_report_cache ORDER BY request_key",
        )?
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (key, bytes) in &rows {
        let q: OpportunityRequest = serde_json::from_slice(bytes)?;
        if request_key(&q) != *key || serde_json::to_vec(&q)? != *bytes {
            return Err(StoreError::Invalid);
        }
        reports.push(load_cache(cn, &q)?);
    }
    let mut canonical = b"nanfeng/valuation-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&reports)?);
    Ok((rows.len() as u64, canonical))
}

// Identity workflow checks the frozen review and appends in one transaction.
pub(crate) fn save_reviewed_observation(
    db: &mut EncryptedDatabase,
    o: &OpportunityObservation,
    actor: &ResearchActor,
    expected: &str,
) -> Result<()> {
    db.write_domain(|tx| {
        require_human(actor, &o.scope)?;
        let s = history(tx, &o.scope)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == o.id) {
            return if old == &ValuationFact::Observation(o.clone()) {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        if review_fingerprint(&h, &s.research, &o.id) != expected {
            return Err(StoreError::Invalid);
        }
        let fact = ValuationFact::Observation(o.clone());
        validate_append(&h, &fact, &s.research, &s.book)?;
        insert(tx, &fact)
    })
}
