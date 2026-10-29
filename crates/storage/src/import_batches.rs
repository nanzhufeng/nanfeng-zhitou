//! Local raw archive and reviewed import use case. Only human confirmation calls the trade owner.
use crate::{
    accounts, securities, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{import_batches::*, research::bytes_hash, trade_executions::TradeExecution};
use rusqlite::{Connection, OptionalExtension, params};
pub const FACT_SCHEMA: &str = include_str!("import_batches_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("import_batches_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ImportBatchError),
    #[error(transparent)]
    Trade(#[from] trade_executions::TradeStoreError),
    #[error(transparent)]
    Context(#[from] crate::events::JournalError),
    #[error("导入事实、来源、写入回执或缓存不一致")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
struct Snapshot {
    rows: Vec<(i64, ImportFact)>,
    batch: ImportBatch,
    commit: Option<ImportCommit>,
}
fn current(cn: &Connection, b: &ImportBatch) -> Result<(ImportContext, Vec<TradeExecution>)> {
    let t = &b.request.template;
    let book = securities::load_book(cn, &t.catalog)?.snapshot();
    let listing = book
        .listing_versions
        .into_iter()
        .find(|l| l.id == t.listing && l.revision == t.listing_revision)
        .ok_or(StoreError::Invalid)?;
    let c = ImportContext {
        account: accounts::account(cn, &t.owner, &t.account)?,
        currency: accounts::currency(cn, &t.owner, &t.currency)?,
        listing,
    };
    Ok((
        c,
        trade_executions::validated_list(cn, &t.owner, &t.account)?,
    ))
}
fn history(cn: &Connection, id: &str) -> Result<Snapshot> {
    let rows=cn.prepare("SELECT seq,id,owner,account,kind,recorded_ms,raw_sha256,fact_json,fact_sha256 FROM import_batch_facts WHERE batch_id=?1 ORDER BY seq")?.query_map([id],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,i64>(5)?,r.get::<_,String>(6)?,r.get::<_,Vec<u8>>(7)?,r.get::<_,String>(8)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut out = vec![];
    let mut batch: Option<ImportBatch> = None;
    let mut commit = None;
    for (seq, fid, owner, account, kind, time, raw_hash, bytes, hash) in rows {
        if seq <= 0 || bytes_hash(&bytes) != hash {
            return Err(StoreError::Invalid);
        }
        let f: ImportFact = serde_json::from_slice(&bytes)?;
        if f.id() != fid
            || f.batch_id() != id
            || f.kind() != kind
            || f.recorded_ms() != time
            || serde_json::to_vec(&f)? != bytes
        {
            return Err(StoreError::Invalid);
        }
        match &f {
            ImportFact::Batch(b) => {
                if batch.is_some() || !out.is_empty() {
                    return Err(StoreError::Invalid);
                }
                validate_batch(b)?;
                batch = Some(b.as_ref().clone());
            }
            ImportFact::Commit(c) => {
                let b = batch.as_ref().ok_or(StoreError::Invalid)?;
                if commit.is_some() {
                    return Err(StoreError::Invalid);
                }
                validate_commit(b, c)?;
                let (ctx, actual) = current(cn, b)?;
                if ctx.listing != c.reviewed.context.listing
                    || ctx.account.owner != c.reviewed.context.account.owner
                    || ctx.account.id != c.reviewed.context.account.id
                    || ctx.account.currency != c.reviewed.context.account.currency
                    || ctx.currency.code != c.reviewed.context.currency.code
                    || !c
                        .reviewed
                        .existing
                        .iter()
                        .chain(c.imported.iter())
                        .all(|v| actual.contains(v))
                {
                    return Err(StoreError::Invalid);
                }
                commit = Some(c.as_ref().clone());
            }
        }
        let b = batch.as_ref().ok_or(StoreError::Invalid)?;
        if owner != b.request.template.owner
            || account != b.request.template.account
            || raw_hash != b.raw_sha256
        {
            return Err(StoreError::Invalid);
        }
        out.push((seq, f));
    }
    Ok(Snapshot {
        rows: out,
        batch: batch.ok_or(StoreError::Invalid)?,
        commit,
    })
}
fn read_snapshot<T>(
    db: &EncryptedDatabase,
    read: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    db.read(|cn| {
        // Keep a caller's frozen snapshot and transaction ownership intact.
        let tx = if cn.is_autocommit() { Some(cn.unchecked_transaction()?) } else { None };
        let out = read(cn);
        if let Some(tx) = tx { tx.commit()?; }
        Ok(out)
    })?
}
fn insert(cn: &Connection, b: &ImportBatch, f: &ImportFact) -> Result<()> {
    let bytes = serde_json::to_vec(f)?;
    cn.execute("INSERT INTO import_batch_facts(id,batch_id,owner,account,kind,recorded_ms,raw_sha256,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![f.id(),f.batch_id(),b.request.template.owner,b.request.template.account,f.kind(),f.recorded_ms(),b.raw_sha256,bytes,bytes_hash(&bytes)])?;
    Ok(())
}
pub fn archive_bytes(
    db: &mut EncryptedDatabase,
    request: &ArchiveRequest,
    raw: &[u8],
) -> Result<ImportBatch> {
    archive_with_checkpoint(db, request, raw, || {})
}
#[doc(hidden)]
pub fn archive_with_checkpoint(
    db: &mut EncryptedDatabase,
    request: &ArchiveRequest,
    raw: &[u8],
    checkpoint: impl FnOnce(),
) -> Result<ImportBatch> {
    let b = archive(request, raw)?;
    db.write_domain(|tx| {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM import_batch_facts WHERE batch_id=?1)",
            [&request.id],
            |r| r.get(0),
        )?;
        if exists {
            return if history(tx, &request.id)?.batch == b {
                Ok(b)
            } else {
                Err(StoreError::Invalid)
            };
        }
        insert(tx, &b, &ImportFact::Batch(Box::new(b.clone())))?;
        checkpoint();
        Ok(b)
    })
}
pub fn load_batch(db: &EncryptedDatabase, id: &str) -> Result<ImportBatch> {
    read_snapshot(db, |cn| Ok(history(cn, id)?.batch))
}
pub fn load_commit(db: &EncryptedDatabase, id: &str) -> Result<Option<ImportCommit>> {
    read_snapshot(db, |cn| Ok(history(cn, id)?.commit))
}
pub fn confirm_import(
    db: &mut EncryptedDatabase,
    cmd: &ConfirmImport,
    actor: &ImportActor,
) -> Result<ImportCommit> {
    confirm_with_checkpoint(db, cmd, actor, |_| {})
}
/// One reviewed file can span listings/accounts. Freeze all previews against the
/// same pre-commit state, then append every trade, commit and source link in one transaction.
pub fn confirm_file(
    db: &mut EncryptedDatabase,
    commands: &[ConfirmImport],
    actor: &ImportActor,
    existing: impl FnOnce(&Connection) -> Result<Option<Vec<ImportCommit>>>,
    finish: impl FnOnce(&Connection, &[ImportCommit]) -> Result<()>,
) -> Result<Vec<ImportCommit>> {
    db.write_domain(|tx| {
        if let Some(commits) = existing(tx)? {
            return Ok(commits);
        }
        let mut commits = Vec::new();
        for cmd in commands {
            let s = history(tx, &cmd.batch_id)?;
            require_human(actor, &s.batch.request.template.owner)?;
            if s.commit.is_some() {
                return Err(StoreError::Invalid);
            }
            let (ctx, existing) = current(tx, &s.batch)?;
            commits.push(confirm(&s.batch, &ctx, &existing, cmd, actor)?);
        }
        for c in &commits {
            for v in &c.imported {
                if !trade_executions::save_tx(tx, v)? {
                    return Err(StoreError::Invalid);
                }
            }
            let batch = history(tx, &c.command.batch_id)?.batch;
            insert(tx, &batch, &ImportFact::Commit(Box::new(c.clone())))?;
        }
        finish(tx, &commits)?;
        Ok(commits)
    })
}
#[doc(hidden)]
pub fn confirm_with_checkpoint(
    db: &mut EncryptedDatabase,
    cmd: &ConfirmImport,
    actor: &ImportActor,
    mut checkpoint: impl FnMut(usize),
) -> Result<ImportCommit> {
    db.write_domain(|tx| {
        let s = history(tx, &cmd.batch_id)?;
        require_human(actor, &s.batch.request.template.owner)?;
        if let Some(c) = s.commit {
            return if c.command == *cmd {
                Ok(c)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let (ctx, existing) = current(tx, &s.batch)?;
        let c = confirm(&s.batch, &ctx, &existing, cmd, actor)?;
        for (i, v) in c.imported.iter().enumerate() {
            if !trade_executions::save_tx(tx, v)? {
                return Err(StoreError::Invalid);
            }
            checkpoint(i);
        }
        insert(tx, &s.batch, &ImportFact::Commit(Box::new(c.clone())))?;
        checkpoint(c.imported.len());
        Ok(c)
    })
}
fn source(cn: &Connection, id: &str) -> Result<ImportReport> {
    let s = history(cn, id)?;
    let preview = if let Some(c) = &s.commit {
        c.reviewed.clone()
    } else {
        let (ctx, existing) = current(cn, &s.batch)?;
        preview(&s.batch, &ctx, &existing)?
    };
    Ok(ImportReport {
        preview,
        commit: s.commit,
    })
}
pub fn refresh_report(db: &mut EncryptedDatabase, id: &str) -> Result<ImportReport> {
    refresh_with_checkpoint(db, id, || {})
}
pub fn inspect(db: &EncryptedDatabase, id: &str) -> Result<ImportReport> {
    read_snapshot(db, |cn| source(cn, id))
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    checkpoint: impl FnOnce(),
) -> Result<ImportReport> {
    db.write_domain(|tx|{
    let r=source(tx,id)?;let bytes=serde_json::to_vec(&r)?;tx.execute("INSERT INTO import_batch_report_cache VALUES(?1,?2,?3) ON CONFLICT(batch_id) DO UPDATE SET report_json=excluded.report_json,report_sha256=excluded.report_sha256",params![id,bytes,bytes_hash(&bytes)])?;checkpoint();Ok(r)
})
}
fn load_cache(cn: &Connection, id: &str) -> Result<ImportReport> {
    let (bytes, hash) = cn
        .query_row(
            "SELECT report_json,report_sha256 FROM import_batch_report_cache WHERE batch_id=?1",
            [id],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    if bytes_hash(&bytes) != hash {
        return Err(StoreError::Invalid);
    }
    let r: ImportReport = serde_json::from_slice(&bytes)?;
    if serde_json::to_vec(&r)? != bytes || r != source(cn, id)? {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
pub fn load_report(db: &EncryptedDatabase, id: &str) -> Result<ImportReport> {
    read_snapshot(db, |cn| load_cache(cn, id))
}
pub(crate) struct ImportAudit {
    pub batches: u64,
    pub commits: u64,
    pub imported: u64,
    pub canonical: Vec<u8>,
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<ImportAudit> {
    let ids = cn
        .prepare("SELECT DISTINCT batch_id FROM import_batch_facts ORDER BY batch_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let (mut all, mut commits, mut imported) = (vec![], 0, 0);
    for id in &ids {
        let s = history(cn, id)?;
        if let Some(c) = s.commit {
            commits += 1;
            imported += c.imported.len() as u64;
        }
        all.extend(s.rows);
    }
    let mut canonical = b"nanfeng/import-batches-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&all)?);
    Ok(ImportAudit {
        batches: ids.len() as u64,
        commits,
        imported,
        canonical,
    })
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT batch_id FROM import_batch_report_cache ORDER BY batch_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for id in &ids {
        reports.push(load_cache(cn, id)?)
    }
    let mut canonical = b"nanfeng/import-batch-cache-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&reports)?);
    Ok((ids.len() as u64, canonical))
}
