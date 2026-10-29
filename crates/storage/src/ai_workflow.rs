//! Durable local simulation. No keys, provider calls or formal financial writes.
use crate::{
    research,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    ai_workflow::*,
    research::{ResearchActor, ResearchFact, ResearchScope, bytes_hash, require_human},
    securities::IdentitySnapshot,
};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("ai_workflow_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("ai_workflow_cache.sql");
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
    Domain(#[from] WorkflowError),
    #[error(transparent)]
    Actor(#[from] nanfeng_core::research::ResearchError),
    #[error("AI 任务事实缺失、篡改或缓存已过期")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
struct Snapshot {
    rows: Vec<(i64, WorkflowFact)>,
    research: Vec<ResearchFact>,
    book: IdentitySnapshot,
}
impl Snapshot {
    fn facts(&self) -> Vec<WorkflowFact> {
        self.rows.iter().map(|(_, f)| f.clone()).collect()
    }
}
fn task_scope(cn: &Connection, id: &str) -> Result<ResearchScope> {
    cn.query_row(
        "SELECT owner,catalog,entity FROM ai_workflow_facts WHERE task_id=?1 AND kind='task'",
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
fn task_for_fact(cn: &Connection, id: &str) -> Result<String> {
    cn.query_row(
        "SELECT task_id FROM ai_workflow_facts WHERE id=?1",
        [id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(StoreError::Invalid)
}
fn validate_calculation(cn: &Connection, t: &FrozenTask, book: &IdentitySnapshot) -> Result<()> {
    if let Some(p) = &t.calculation {
        let facts = crate::valuation::validated_facts_with_book(cn, &t.scope, book)?;
        if !facts.iter().any(|f|matches!(f,nanfeng_core::valuation::ValuationFact::Publication(actual) if actual==p.as_ref())){return Err(StoreError::Invalid)}
    }
    Ok(())
}
fn history(cn: &Connection, id: &str) -> Result<Snapshot> {
    let scope = task_scope(cn, id)?;
    let (research, book) = research::validated_snapshot(cn, &scope)?;
    history_with_inputs(cn, id, &scope, research, book)
}
fn history_with_inputs(cn: &Connection, id: &str, scope: &ResearchScope, research: Vec<ResearchFact>, book: IdentitySnapshot) -> Result<Snapshot> {
    let rows=cn.prepare("SELECT seq,id,owner,catalog,entity,kind,recorded_ms,dedup_key,fact_json,fact_sha256 FROM ai_workflow_facts WHERE task_id=?1 ORDER BY seq")?.query_map([id],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,i64>(6)?,r.get::<_,String>(7)?,r.get::<_,Vec<u8>>(8)?,r.get::<_,String>(9)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut out = vec![];
    let mut h = vec![];
    for (seq, fid, owner, catalog, entity, kind, time, dedup, bytes, hash) in rows {
        if seq <= 0
            || bytes_hash(&bytes) != hash
            || owner != scope.owner
            || catalog != scope.catalog
            || entity != scope.entity
        {
            return Err(StoreError::Invalid);
        }
        let f: WorkflowFact = serde_json::from_slice(&bytes)?;
        if f.id() != fid
            || f.task_id() != id
            || f.kind() != kind
            || f.recorded_ms() != time
            || f.dedup_key() != dedup
            || serde_json::to_vec(&f)? != bytes
        {
            return Err(StoreError::Invalid);
        }
        if let WorkflowFact::Task(t) = &f {
            if &t.scope != scope {
                return Err(StoreError::Invalid);
            }
            validate_calculation(cn, t, &book)?;
        }
        h.push(f.clone());
        out.push((seq, f));
    }
    validate_history(&h, &research, &book)?;
    Ok(Snapshot {
        rows: out,
        research,
        book,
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
fn insert(cn: &Connection, s: &ResearchScope, f: &WorkflowFact) -> Result<()> {
    let bytes = serde_json::to_vec(f)?;
    cn.execute("INSERT INTO ai_workflow_facts(id,task_id,owner,catalog,entity,kind,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",params![f.id(),f.task_id(),s.owner,s.catalog,s.entity,f.kind(),f.recorded_ms(),f.dedup_key(),bytes,bytes_hash(&bytes)])?;
    Ok(())
}
pub fn create_task(db: &mut EncryptedDatabase, t: &FrozenTask) -> Result<()> {
    create_task_with_checkpoint(db, t, || {})
}
#[doc(hidden)]
pub fn create_task_with_checkpoint(
    db: &mut EncryptedDatabase,
    t: &FrozenTask,
    checkpoint: impl FnOnce(),
) -> Result<()> {
    db.write_domain(|tx|{
    let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM ai_workflow_facts WHERE task_id=?1)",[&t.id],|r|r.get(0))?;
    if exists{let old=history(tx,&t.id)?;return if matches!(old.rows.first(),Some((_,WorkflowFact::Task(existing))) if existing.as_ref()==t){Ok(())}else{Err(StoreError::Invalid)}}
    let(r,b)=research::validated_snapshot(tx,&t.scope)?;validate_task(t,&r,&b)?;validate_calculation(tx,t,&b)?;insert(tx,&t.scope,&WorkflowFact::Task(Box::new(t.clone())))?;checkpoint();Ok(())
})
}
pub fn load_fact(db: &EncryptedDatabase, id: &str) -> Result<WorkflowFact> {
    read_snapshot(db, |cn| {
        let t = task_for_fact(cn, id)?;
        history(cn, &t)?
            .facts()
            .into_iter()
            .find(|f| f.id() == id)
            .ok_or(StoreError::Invalid)
    })
}
pub fn load_history(db: &EncryptedDatabase, id: &str) -> Result<Vec<WorkflowFact>> {
    read_snapshot(db, |cn| Ok(history(cn, id)?.facts()))
}
pub fn begin(db: &mut EncryptedDatabase, cmd: &StartAttempt) -> Result<Attempt> {
    begin_with_checkpoint(db, cmd, || {})
}
#[doc(hidden)]
pub fn begin_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &StartAttempt,
    checkpoint: impl FnOnce(),
) -> Result<Attempt> {
    db.write_domain(|tx| {
        let s = history(tx, &cmd.task_id)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == cmd.id) {
            let WorkflowFact::Attempt(a) = old else {
                return Err(StoreError::Invalid);
            };
            return if a.task_id == cmd.task_id
                && a.stage_index == cmd.stage_index
                && a.request_id == cmd.request_id
                && a.started_ms == cmd.started_ms
            {
                Ok(a.clone())
            } else {
                Err(StoreError::Invalid)
            };
        }
        let a = begin_attempt(&h, &s.research, &s.book, cmd)?;
        insert(
            tx,
            &task_scope(tx, &cmd.task_id)?,
            &WorkflowFact::Attempt(a.clone()),
        )?;
        checkpoint();
        Ok(a)
    })
}
pub fn finish(db: &mut EncryptedDatabase, cmd: &FinishAttempt) -> Result<Vec<WorkflowFact>> {
    finish_with_checkpoint(db, cmd, |_| {})
}
#[doc(hidden)]
pub fn finish_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &FinishAttempt,
    mut checkpoint: impl FnMut(usize),
) -> Result<Vec<WorkflowFact>> {
    db.write_domain(|tx| {
        let id = task_for_fact(tx, &cmd.attempt_id)?;
        let s = history(tx, &id)?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|f| f.id() == cmd.id) {
            let WorkflowFact::Finished(v) = old else {
                return Err(StoreError::Invalid);
            };
            if &v.command != cmd {
                return Err(StoreError::Invalid);
            }
            return Ok(h
                .iter()
                .filter(|f| {
                    f.id() == cmd.id
                        || matches!(f,WorkflowFact::Stage(stage) if stage.completion_id==cmd.id)
                })
                .cloned()
                .collect());
        }
        let out = finish_attempt(&h, &s.research, &s.book, cmd)?;
        let scope = task_scope(tx, &id)?;
        for (i, f) in out.iter().enumerate() {
            insert(tx, &scope, f)?;
            checkpoint(i);
        }
        Ok(out)
    })
}
fn human_append(
    db: &mut EncryptedDatabase,
    f: WorkflowFact,
    actor: &ResearchActor,
    checkpoint: impl FnOnce(),
) -> Result<()> {
    db.write_domain(|tx| {
        let scope = task_scope(tx, f.task_id())?;
        require_human(actor, &scope)?;
        let s = history(tx, f.task_id())?;
        let h = s.facts();
        if let Some(old) = h.iter().find(|v| v.id() == f.id()) {
            return if old == &f {
                Ok(())
            } else {
                Err(StoreError::Invalid)
            };
        }
        validate_append(&h, &f, &s.research, &s.book)?;
        insert(tx, &scope, &f)?;
        checkpoint();
        Ok(())
    })
}
pub fn authorize_retry(
    db: &mut EncryptedDatabase,
    v: &RetryApproval,
    actor: &ResearchActor,
) -> Result<()> {
    human_append(db, WorkflowFact::Retry(v.clone()), actor, || {})
}
pub fn resolve_cost(
    db: &mut EncryptedDatabase,
    v: &CostResolution,
    actor: &ResearchActor,
) -> Result<()> {
    human_append(db, WorkflowFact::Cost(v.clone()), actor, || {})
}
pub fn review_candidate(
    db: &mut EncryptedDatabase,
    v: &HumanReview,
    actor: &ResearchActor,
) -> Result<()> {
    review_with_checkpoint(db, v, actor, || {})
}
#[doc(hidden)]
pub fn review_with_checkpoint(
    db: &mut EncryptedDatabase,
    v: &HumanReview,
    actor: &ResearchActor,
    checkpoint: impl FnOnce(),
) -> Result<()> {
    human_append(db, WorkflowFact::Review(v.clone()), actor, checkpoint)
}
pub fn cancel(db: &mut EncryptedDatabase, v: &Cancellation, actor: &ResearchActor) -> Result<()> {
    human_append(db, WorkflowFact::Cancelled(v.clone()), actor, || {})
}
fn source(cn: &Connection, id: &str) -> Result<TaskReport> {
    let s = history(cn, id)?;
    Ok(report(&s.facts(), &s.research, &s.book, id)?)
}
pub fn refresh_report(db: &mut EncryptedDatabase, id: &str) -> Result<TaskReport> {
    refresh_with_checkpoint(db, id, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    checkpoint: impl FnOnce(),
) -> Result<TaskReport> {
    db.write_domain(|tx|{
    let r=source(tx,id)?;let bytes=serde_json::to_vec(&r)?;tx.execute("INSERT INTO ai_workflow_report_cache VALUES(?1,?2,?3) ON CONFLICT(task_id) DO UPDATE SET report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![id,bytes,bytes_hash(&bytes)])?;checkpoint();Ok(r)
})
}
fn load_cache(cn: &Connection, id: &str) -> Result<TaskReport> {
    let (bytes, hash) = cn
        .query_row(
            "SELECT report_json,report_sha256 FROM ai_workflow_report_cache WHERE task_id=?1",
            [id],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    if bytes_hash(&bytes) != hash {
        return Err(StoreError::Invalid);
    }
    let r: TaskReport = serde_json::from_slice(&bytes)?;
    if serde_json::to_vec(&r)? != bytes || r != source(cn, id)? {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load_report(db: &EncryptedDatabase, id: &str) -> Result<TaskReport> {
    read_snapshot(db, |cn| load_cache(cn, id))
}
pub(crate) struct WorkflowAudit {
    pub tasks: u64,
    pub attempts: u64,
    pub stage_results: u64,
    pub reviews: u64,
    pub canonical: Vec<u8>,
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<WorkflowAudit> {
    let ids = cn
        .prepare("SELECT DISTINCT task_id FROM ai_workflow_facts ORDER BY task_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut all = vec![];
    let mut counts = [0u64; 4];
    for id in ids {
        let s = history(cn, &id)?;
        for (_, f) in &s.rows {
            match f {
                WorkflowFact::Task(_) => counts[0] += 1,
                WorkflowFact::Attempt(_) => counts[1] += 1,
                WorkflowFact::Stage(_) => counts[2] += 1,
                WorkflowFact::Review(_) => counts[3] += 1,
                _ => {}
            }
        }
        all.extend(s.rows);
    }
    let mut canonical = b"nanfeng/ai-workflow-facts-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&all)?);
    Ok(WorkflowAudit {
        tasks: counts[0],
        attempts: counts[1],
        stage_results: counts[2],
        reviews: counts[3],
        canonical,
    })
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT task_id FROM ai_workflow_report_cache ORDER BY task_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for id in &ids {
        reports.push(load_cache(cn, id)?);
    }
    let mut canonical = b"nanfeng/ai-workflow-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&reports)?);
    Ok((ids.len() as u64, canonical))
}
// Pure snapshot and atomic identity preview application; no alternate workflow rules.
pub(crate) fn validated_snapshot(
    cn: &Connection,
    id: &str,
) -> Result<(Vec<WorkflowFact>, Vec<ResearchFact>, IdentitySnapshot)> {
    let s = history(cn, id)?;
    Ok((s.facts(), s.research, s.book))
}
/// The ordinary domain supplies its own catalog snapshot; validation and replay stay shared.
pub(crate) fn validated_snapshot_with_book(cn: &Connection, id: &str, scope: &ResearchScope, book: &IdentitySnapshot) -> Result<(Vec<WorkflowFact>, Vec<ResearchFact>, IdentitySnapshot)> {
    if task_scope(cn, id)? != *scope { return Err(StoreError::Invalid); }
    let research = research::history_with_book(cn, scope, book)?.into_iter().map(|(_, f)| f).collect();
    let snapshot = history_with_inputs(cn, id, scope, research, book.clone())?;
    Ok((snapshot.facts(), snapshot.research, snapshot.book))
}
pub(crate) fn identity_review_fingerprint(
    cn: &Connection,
    scope: &ResearchScope,
    task_id: &str,
) -> Result<String> {
    let exists: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM ai_workflow_facts WHERE task_id=?1)",
        [task_id],
        |r| r.get(0),
    )?;
    let h = if exists {
        let s = history(cn, task_id)?;
        if s.facts()
            .first()
            .is_none_or(|f| !matches!(f,WorkflowFact::Task(t) if t.scope==*scope))
        {
            return Err(StoreError::Invalid);
        }
        s.facts()
    } else {
        vec![]
    };
    let (r, _) = research::validated_snapshot(cn, scope)?;
    let v = crate::valuation::validated_facts(cn, scope)?;
    Ok(nanfeng_core::research::fingerprint(&(
        WORKFLOW_VERSION,
        "identity-review",
        scope,
        task_id,
        h,
        r,
        v,
    )))
}
pub(crate) fn apply_identity_review(
    db: &mut EncryptedDatabase,
    scope: &ResearchScope,
    task_id: &str,
    expected: &str,
    additions: &[WorkflowFact],
) -> Result<()> {
    db.write_domain(|tx| {
        let actual: String = tx.query_row(
            "SELECT owner FROM financial_identity WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        if actual != scope.owner || additions.is_empty() {
            return Err(StoreError::Invalid);
        }
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM ai_workflow_facts WHERE task_id=?1)",
            [task_id],
            |r| r.get(0),
        )?;
        let mut h = if exists {
            history(tx, task_id)?.facts()
        } else {
            vec![]
        };
        if h.first()
            .is_some_and(|f| !matches!(f,WorkflowFact::Task(t) if t.scope==*scope))
        {
            return Err(StoreError::Invalid);
        }
        if additions.iter().all(|f| h.contains(f)) {
            return Ok(());
        }
        if identity_review_fingerprint(tx, scope, task_id)? != expected {
            return Err(StoreError::Invalid);
        }
        let (r, b) = research::validated_snapshot(tx, scope)?;
        for f in additions {
            if f.task_id() != task_id {
                return Err(StoreError::Invalid);
            }
            if let WorkflowFact::Task(t) = f {
                if t.scope != *scope {
                    return Err(StoreError::Invalid);
                }
                validate_calculation(tx, t, &b)?
            }
            validate_append(&h, f, &r, &b)?;
            insert(tx, scope, f)?;
            h.push(f.clone());
        }
        validate_history(&h, &r, &b)?;
        Ok(())
    })
}
