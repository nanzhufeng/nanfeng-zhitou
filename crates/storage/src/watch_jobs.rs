//! Local immutable jobs and inbox records; this module performs no scheduling or dispatch.
use crate::{
    research,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    research::{ResearchActor, ResearchScope, bytes_hash, require_human},
    securities::IdentitySnapshot,
    watch_jobs::*,
};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("watch_jobs_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("watch_jobs_cache.sql");
pub const HANDLING_SCHEMA: &str = include_str!("watch_notification_handling.sql");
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
    Valuation(#[from] crate::valuation::StoreError),
    #[error(transparent)]
    Domain(#[from] WatchError),
    #[error(transparent)]
    Actor(#[from] nanfeng_core::research::ResearchError),
    #[error("观察任务事实缺失、篡改或缓存已过期")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
struct Snapshot {
    rows: Vec<(i64, WatchFact)>,
    book: IdentitySnapshot,
    job: WatchJob,
}
impl Snapshot {
    fn facts(&self) -> Vec<WatchFact> {
        self.rows.iter().map(|(_, f)| f.clone()).collect()
    }
}
fn job_scope(cn: &Connection, id: &str) -> Result<ResearchScope> {
    cn.query_row(
        "SELECT owner,catalog,entity FROM watch_job_facts WHERE job_id=?1 AND kind='job'",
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
fn job_for_fact(cn: &Connection, id: &str) -> Result<String> {
    cn.query_row(
        "SELECT job_id FROM watch_job_facts WHERE id=?1",
        [id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(StoreError::Invalid)
}
fn sources(cn: &Connection, j: &WatchJob) -> Result<WatchSources> {
    let (_, book) = research::validated_snapshot(cn, &j.scope)?;
    sources_with_book(cn, j, &book)
}
fn sources_with_book(cn: &Connection, j: &WatchJob, book: &IdentitySnapshot) -> Result<WatchSources> {
    let research = research::history_with_book(cn, &j.scope, book)?.into_iter().map(|(_,f)|f).collect();
    let valuations = crate::valuation::validated_facts_with_book(cn, &j.scope, book)?;
    let calendar = if j.local_schedule { vec![] } else { crate::market_sessions::validated_list(
        cn,
        &j.scope.catalog,
        &j.calendar.listing,
        j.calendar.revision,
    )? };
    Ok(WatchSources {
        research,
        valuations,
        calendar,
    })
}
fn empty_sources() -> WatchSources {
    WatchSources {
        research: vec![],
        valuations: vec![],
        calendar: vec![],
    }
}
fn history(cn: &Connection, id: &str) -> Result<Snapshot> {
    let scope = job_scope(cn, id)?;
    let (_, book) = research::validated_snapshot(cn, &scope)?;
    history_with_book(cn, id, &book)
}
fn history_with_book(cn: &Connection, id: &str, book: &IdentitySnapshot) -> Result<Snapshot> {
    let scope = job_scope(cn, id)?;
    let rows=cn.prepare("SELECT seq,id,owner,catalog,entity,task_key,kind,recorded_ms,dedup_key,fact_json,fact_sha256 FROM watch_job_facts WHERE job_id=?1 ORDER BY seq")?.query_map([id],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,String>(6)?,r.get::<_,i64>(7)?,r.get::<_,String>(8)?,r.get::<_,Vec<u8>>(9)?,r.get::<_,String>(10)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut out = vec![];
    let mut h = vec![];
    let mut job: Option<WatchJob> = None;
    for (seq, fid, owner, catalog, entity, key, kind, time, dedup, bytes, hash) in rows {
        if seq <= 0
            || bytes_hash(&bytes) != hash
            || owner != scope.owner
            || catalog != scope.catalog
            || entity != scope.entity
        {
            return Err(StoreError::Invalid);
        }
        let f: WatchFact = serde_json::from_slice(&bytes)?;
        if f.id() != fid
            || f.job_id() != id
            || f.kind() != kind
            || f.recorded_ms() != time
            || f.dedup_key() != dedup
            || serde_json::to_vec(&f)? != bytes
        {
            return Err(StoreError::Invalid);
        }
        if let WatchFact::Job(j) = &f {
            if j.scope != scope {
                return Err(StoreError::Invalid);
            }
            job = Some(j.as_ref().clone());
        }
        if job.as_ref().map(|j| j.task_key.as_str()) != Some(key.as_str()) {
            return Err(StoreError::Invalid);
        }
        h.push(f.clone());
        out.push((seq, f));
    }
    let j = job.ok_or(StoreError::Invalid)?;
    let actual = if j.privacy.allow_evaluation {
        sources_with_book(cn, &j, book)?
    } else {
        empty_sources()
    };
    for f in &h {
        if let WatchFact::Run(r) = f
            && (!r
                .sources
                .research
                .iter()
                .all(|v| actual.research.contains(v))
                || !r
                    .sources
                    .valuations
                    .iter()
                    .all(|v| actual.valuations.contains(v))
                || !r
                    .sources
                    .calendar
                    .iter()
                    .all(|v| actual.calendar.contains(v)))
        {
            return Err(StoreError::Invalid);
        }
    }
    validate_history(&h, &book)?;
    Ok(Snapshot {
        rows: out,
        book: book.clone(),
        job: j,
    })
}
fn read_snapshot<T>(
    db: &EncryptedDatabase,
    read: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let out = read(&tx);
        tx.commit()?;
        Ok(out)
    })?
}
pub(crate) fn insert(cn: &Connection, j: &WatchJob, f: &WatchFact) -> Result<()> {
    let bytes = serde_json::to_vec(f)?;
    cn.execute("INSERT INTO watch_job_facts(id,job_id,owner,catalog,entity,task_key,kind,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",params![f.id(),f.job_id(),j.scope.owner,j.scope.catalog,j.scope.entity,j.task_key,f.kind(),f.recorded_ms(),f.dedup_key(),bytes,bytes_hash(&bytes)])?;
    Ok(())
}
pub fn create_job(db: &mut EncryptedDatabase, j: &WatchJob) -> Result<()> {
    create_with_checkpoint(db, j, || {})
}
#[doc(hidden)]
pub fn create_with_checkpoint(
    db: &mut EncryptedDatabase,
    j: &WatchJob,
    checkpoint: impl FnOnce(),
) -> Result<()> {
    db.write_domain(|tx| {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM watch_job_facts WHERE job_id=?1)",
            [&j.id],
            |r| r.get(0),
        )?;
        if exists {
            return if history(tx, &j.id)?.job == *j {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        let (_, b) = research::validated_snapshot(tx, &j.scope)?;
        validate_job(j, &b)?;
        insert(tx, j, &WatchFact::Job(Box::new(j.clone())))?;
        checkpoint();
        Ok(())
    })
}
pub fn load_fact(db: &EncryptedDatabase, id: &str) -> Result<WatchFact> {
    read_snapshot(db, |cn| {
        let j = job_for_fact(cn, id)?;
        history(cn, &j)?
            .facts()
            .into_iter()
            .find(|f| f.id() == id)
            .ok_or(StoreError::Invalid)
    })
}
pub fn load_history(db: &EncryptedDatabase, id: &str) -> Result<Vec<WatchFact>> {
    read_snapshot(db, |cn| Ok(history(cn, id)?.facts()))
}
pub fn open(db: &mut EncryptedDatabase, cmd: &OpenRun) -> Result<WatchRun> {
    open_with_checkpoint(db, cmd, || {})
}
#[doc(hidden)]
pub fn open_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &OpenRun,
    checkpoint: impl FnOnce(),
) -> Result<WatchRun> {
    db.write_domain(|tx| {
        let s = history(tx, &cmd.job_id)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == cmd.id) {
            let WatchFact::Run(r) = old else {
                return Err(StoreError::Invalid);
            };
            return if r.job_id == cmd.job_id
                && r.scheduled_ms == cmd.scheduled_ms
                && r.triggered_ms == cmd.triggered_ms
            {
                Ok(r.as_ref().clone())
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cutoff = cmd
            .triggered_ms
            .checked_sub(s.job.cutoff_lag_ms)
            .ok_or(StoreError::Invalid)?;
        let mut src = if s.job.privacy.allow_evaluation {
            sources(tx, &s.job)?
        } else {
            empty_sources()
        };
        src.research.retain(|v| v.recorded_ms() <= cutoff);
        src.valuations.retain(|v| v.recorded_ms() <= cutoff);
        src.calendar.retain(|v| v.recorded_ms <= cutoff);
        let r = open_run(&h, &src, &s.book, cmd)?;
        insert(tx, &s.job, &WatchFact::Run(Box::new(r.clone())))?;
        checkpoint();
        Ok(r)
    })
}
pub fn begin(db: &mut EncryptedDatabase, cmd: &StartWatchAttempt) -> Result<WatchAttempt> {
    begin_with_checkpoint(db, cmd, || {})
}
#[doc(hidden)]
pub fn begin_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &StartWatchAttempt,
    checkpoint: impl FnOnce(),
) -> Result<WatchAttempt> {
    db.write_domain(|tx| {
        let id = job_for_fact(tx, &cmd.run_id)?;
        let s = history(tx, &id)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == cmd.id) {
            let WatchFact::Attempt(a) = old else {
                return Err(StoreError::Invalid);
            };
            return if a.run_id == cmd.run_id
                && a.request_id == cmd.request_id
                && a.started_ms == cmd.started_ms
            {
                Ok(a.clone())
            } else {
                Err(StoreError::Invalid)
            };
        }
        let a = start_attempt(&h, &s.book, cmd)?;
        insert(tx, &s.job, &WatchFact::Attempt(a.clone()))?;
        checkpoint();
        Ok(a)
    })
}
pub fn finish(db: &mut EncryptedDatabase, cmd: &FinishWatchAttempt) -> Result<Vec<WatchFact>> {
    finish_with_checkpoint(db, cmd, |_| {})
}
#[doc(hidden)]
pub fn finish_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &FinishWatchAttempt,
    mut checkpoint: impl FnMut(usize),
) -> Result<Vec<WatchFact>> {
    db.write_domain(|tx| {
        let id = job_for_fact(tx, &cmd.attempt_id)?;
        let s = history(tx, &id)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == cmd.id) {
            let WatchFact::Completion(c) = old else {
                return Err(StoreError::Invalid);
            };
            if &c.command != cmd {
                return Err(StoreError::Invalid);
            }
            return Ok(h
                .iter()
                .filter(|f| {
                    f.id() == cmd.id
                        || matches!(f,WatchFact::Notification(n)if n.completion_id==cmd.id)
                })
                .cloned()
                .collect());
        }
        let out = finish_attempt(&h, &s.book, cmd)?;
        for (i, f) in out.iter().enumerate() {
            insert(tx, &s.job, f)?;
            checkpoint(i)
        }
        Ok(out)
    })
}
fn human_append(db: &mut EncryptedDatabase, f: WatchFact, actor: &ResearchActor) -> Result<()> {
    db.write_domain(|tx| {
        require_human(actor, &job_scope(tx, f.job_id())?)?;
        let s = history(tx, f.job_id())?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|v| v.id() == f.id()) {
            return if old == &f {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        validate_append(&h, &f, &s.book)?;
        insert(tx, &s.job, &f)
    })
}
pub fn authorize_retry(
    db: &mut EncryptedDatabase,
    v: &WatchRetry,
    actor: &ResearchActor,
) -> Result<()> {
    human_append(db, WatchFact::Retry(v.clone()), actor)
}
pub fn resolve_cost(
    db: &mut EncryptedDatabase,
    v: &WatchCostConfirmation,
    actor: &ResearchActor,
) -> Result<()> {
    human_append(db, WatchFact::Cost(v.clone()), actor)
}
pub fn cancel(
    db: &mut EncryptedDatabase,
    v: &WatchCancellation,
    actor: &ResearchActor,
) -> Result<()> {
    human_append(db, WatchFact::Cancel(v.clone()), actor)
}
fn source(cn: &Connection, id: &str) -> Result<WatchReport> {
    let s = history(cn, id)?;
    Ok(report(&s.facts(), &s.book, id)?)
}
pub fn refresh_report(db: &mut EncryptedDatabase, id: &str) -> Result<WatchReport> {
    refresh_with_checkpoint(db, id, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    checkpoint: impl FnOnce(),
) -> Result<WatchReport> {
    db.write_domain(|tx|{
    let r=source(tx,id)?;let bytes=serde_json::to_vec(&r)?;tx.execute("INSERT INTO watch_job_report_cache VALUES(?1,?2,?3) ON CONFLICT(job_id) DO UPDATE SET report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![id,bytes,bytes_hash(&bytes)])?;checkpoint();Ok(r)
})
}
fn load_cache(cn: &Connection, id: &str) -> Result<WatchReport> {
    let (bytes, hash) = cn
        .query_row(
            "SELECT report_json,report_sha256 FROM watch_job_report_cache WHERE job_id=?1",
            [id],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    if bytes_hash(&bytes) != hash {
        return Err(StoreError::Invalid);
    }
    let r: WatchReport = serde_json::from_slice(&bytes)?;
    if serde_json::to_vec(&r)? != bytes || r != source(cn, id)? {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load_report(db: &EncryptedDatabase, id: &str) -> Result<WatchReport> {
    read_snapshot(db, |cn| load_cache(cn, id))
}
pub(crate) struct WatchAudit {
    pub jobs: u64,
    pub runs: u64,
    pub attempts: u64,
    pub notifications: u64,
    pub canonical: Vec<u8>,
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<WatchAudit> {
    let ids = cn
        .prepare("SELECT DISTINCT job_id FROM watch_job_facts ORDER BY job_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut all = vec![];
    let mut counts = [0u64; 4];
    for id in ids {
        let s = history(cn, &id)?;
        for (_, f) in &s.rows {
            match f {
                WatchFact::Job(_) => counts[0] += 1,
                WatchFact::Run(_) => counts[1] += 1,
                WatchFact::Attempt(_) => counts[2] += 1,
                WatchFact::Notification(_) => counts[3] += 1,
                _ => {}
            }
        }
        all.extend(s.rows)
    }
    let mut canonical = b"nanfeng/watch-job-facts-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&all)?);
    Ok(WatchAudit {
        jobs: counts[0],
        runs: counts[1],
        attempts: counts[2],
        notifications: counts[3],
        canonical,
    })
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT job_id FROM watch_job_report_cache ORDER BY job_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for id in &ids {
        reports.push(load_cache(cn, id)?)
    }
    let mut canonical = b"nanfeng/watch-job-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&reports)?);
    Ok((ids.len() as u64, canonical))
}

// Identity-only frozen review adapter. All projections and append rules remain in core.
pub(crate) fn validated_snapshot(
    cn: &Connection,
    id: &str,
) -> Result<(Vec<WatchFact>, IdentitySnapshot)> {
    let s = history(cn, id)?;
    Ok((s.facts(), s.book))
}
pub(crate) fn notification_handling_for_owner(
    cn: &Connection,
    owner: &str,
) -> Result<Vec<NotificationHandling>> {
    notification_handling_with_book(cn,owner,None)
}
pub(crate) fn notification_handling_with_book(cn: &Connection, owner: &str, book: Option<&IdentitySnapshot>) -> Result<Vec<NotificationHandling>> {
    let rows = cn.prepare("SELECT id,job_id,owner,notification_id,handled_ms,fact_json,fact_sha256 FROM watch_notification_handling ORDER BY seq")?
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, String>(3)?, row.get::<_, i64>(4)?, row.get::<_, Vec<u8>>(5)?, row.get::<_, String>(6)?)))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut actions = Vec::with_capacity(rows.len());
    let mut histories = std::collections::BTreeMap::new();
    for (id, job_id, row_owner, notification_id, handled_ms, bytes, hash) in rows {
        if row_owner != owner || bytes_hash(&bytes) != hash {
            return Err(StoreError::Invalid);
        }
        let action: NotificationHandling = serde_json::from_slice(&bytes)?;
        if action.id != id || action.job_id != job_id || action.handled_by != row_owner
            || action.notification_id != notification_id || action.handled_ms != handled_ms
            || serde_json::to_vec(&action)? != bytes
        {
            return Err(StoreError::Invalid);
        }
        if !histories.contains_key(&job_id) {
            histories.insert(job_id.clone(), match book {Some(b)=>history_with_book(cn,&job_id,b)?.facts(),None=>history(cn, &job_id)?.facts()});
        }
        let prior = actions.iter().filter(|a: &&NotificationHandling| a.job_id == job_id)
            .cloned().collect::<Vec<_>>();
        validate_notification_handling(&histories[&job_id], &prior, &action)?;
        actions.push(action);
    }
    Ok(actions)
}
pub fn load_notification_handling(db: &EncryptedDatabase, owner: &str) -> Result<Vec<NotificationHandling>> {
    Ok(db.read(|cn| Ok(notification_handling_for_owner(cn, owner)))??)
}
pub fn apply_notification_handling(
    db: &mut EncryptedDatabase,
    scope: &ResearchScope,
    expected: &str,
    action: &NotificationHandling,
) -> Result<()> {
    db.write_domain(|tx| {
        let (history, _) = validated_snapshot(tx, &action.job_id)?;
        let Some(WatchFact::Job(job)) = history.first() else { return Err(StoreError::Invalid) };
        if job.scope != *scope {
            return Err(StoreError::Invalid);
        }
        let all = notification_handling_for_owner(tx, &scope.owner)?;
        if let Some(existing) = all.iter().find(|a| a.id == action.id) {
            return if existing == action { Ok(()) } else { Err(StoreError::Invalid) };
        }
        if identity_review_fingerprint(tx, scope, &action.job_id)? != expected {
            return Err(StoreError::Invalid);
        }
        let prior = all.into_iter().filter(|a| a.job_id == action.job_id).collect::<Vec<_>>();
        validate_notification_handling(&history, &prior, action)?;
        insert_notification_handling(tx,action)?;
        Ok(())
    })
}
pub(crate) fn identity_sources(cn: &Connection, j: &WatchJob) -> Result<WatchSources> {
    if j.privacy.allow_evaluation {
        sources(cn, j)
    } else {
        Ok(empty_sources())
    }
}
pub(crate) fn identity_review_fingerprint(
    cn: &Connection,
    scope: &ResearchScope,
    id: &str,
) -> Result<String> {
    let exists: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM watch_job_facts WHERE job_id=?1)",
        [id],
        |r| r.get(0),
    )?;
    let h = if exists {
        let s = history(cn, id)?;
        if s.job.scope != *scope {
            return Err(StoreError::Invalid);
        }
        s.facts()
    } else {
        vec![]
    };
    let (r, b) = research::validated_snapshot(cn, scope)?;
    let v = crate::valuation::validated_facts(cn, scope)?;
    let (_, calendar) = crate::market_sessions::audit_facts(cn).map_err(|_| StoreError::Invalid)?;
    Ok(nanfeng_core::research::fingerprint(&(
        WATCH_VERSION,
        "identity-review",
        scope,
        id,
        h,
        r,
        v,
        b,
        calendar,
    )))
}
pub(crate) fn apply_identity_review(
    db: &mut EncryptedDatabase,
    scope: &ResearchScope,
    id: &str,
    expected: &str,
    additions: &[WatchFact],
    calendar: &Option<nanfeng_core::market_sessions::MarketSessionObservation>,
) -> Result<()> {
    db.write_domain(|tx| {
        let owner: String = tx.query_row(
            "SELECT owner FROM financial_identity WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        if owner != scope.owner || (additions.is_empty() && calendar.is_none()) {
            return Err(StoreError::Invalid);
        }
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM watch_job_facts WHERE job_id=?1)",
            [id],
            |r| r.get(0),
        )?;
        let mut h = if exists {
            let s = history(tx, id)?;
            if s.job.scope != *scope {
                return Err(StoreError::Invalid);
            }
            s.facts()
        } else {
            vec![]
        };
        if !additions.is_empty() && additions.iter().all(|f| h.contains(f)) && calendar.is_none() {
            return Ok(());
        }
        if identity_review_fingerprint(tx, scope, id)? != expected {
            return Err(StoreError::Invalid);
        }
        let (_, b) = research::validated_snapshot(tx, scope)?;
        if let Some(c) = calendar {
            if c.catalog != scope.catalog
                || !b.listing_versions.iter().any(|l| {
                    l.id == c.listing
                        && l.revision == c.listing_revision
                        && l.instrument == scope.entity
                })
            {
                return Err(StoreError::Invalid);
            }
            crate::market_sessions::save_tx(tx, c).map_err(|_| StoreError::Invalid)?;
        }
        for f in additions {
            if f.job_id() != id {
                return Err(StoreError::Invalid);
            }
            validate_append(&h, f, &b)?;
            h.push(f.clone());
            let Some(WatchFact::Job(j)) = h.first() else {
                return Err(StoreError::Invalid);
            };
            if j.scope != *scope {
                return Err(StoreError::Invalid);
            }
            insert(tx, j, f)?;
        }
        history(tx, id)?;
        Ok(())
    })
}

pub(crate) fn ordinary_snapshot(cn: &Connection, id: &str, book: &IdentitySnapshot) -> Result<Vec<WatchFact>> { Ok(history_with_book(cn,id,book)?.facts()) }

pub(crate) fn insert_notification_handling(cn: &Connection, action: &NotificationHandling) -> Result<()> {
    let bytes=serde_json::to_vec(action)?;
    cn.execute("INSERT INTO watch_notification_handling(id,job_id,owner,notification_id,handled_ms,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![action.id,action.job_id,action.handled_by,action.notification_id,action.handled_ms,bytes,bytes_hash(&bytes)])?;
    Ok(())
}
