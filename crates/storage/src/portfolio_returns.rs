//! Frozen explicit account sets and rebuildable aggregate views; no ledger writes.
use crate::{
    portfolio_aggregation as aggregate_store,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    identity::valid_id,
    portfolio_aggregation::AggregateInputs,
    portfolio_projection::ProjectionActor,
    portfolio_returns::{self as core, *},
    research::bytes_hash,
    trade_executions::MAX_TIME_MS,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const FACT_SCHEMA: &str = include_str!("portfolio_returns_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("portfolio_returns_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] core::ReturnError),
    #[error("aggregate permission, source, snapshot or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredApproval {
    cursor: aggregate_store::Cursor,
    approval: TransferApproval,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredRevision {
    cursor: aggregate_store::Cursor,
    prior_transfers: i64,
    revision: TransferRevision,
}
enum StoredTransferFact {
    Approval(Box<StoredApproval>),
    Revision(Box<StoredRevision>),
}
fn transfer_fact(b: &[u8], h: &str) -> Result<StoredTransferFact> {
    if bytes_hash(b) != h {
        return Err(StoreError::Invalid);
    }
    let value: serde_json::Value = serde_json::from_slice(b)?;
    if value.get("approval").is_some() {
        let fact: StoredApproval = serde_json::from_value(value)?;
        if serde_json::to_vec(&fact)? != b {
            return Err(StoreError::Invalid);
        }
        Ok(StoredTransferFact::Approval(Box::new(fact)))
    } else if value.get("revision").is_some() {
        let fact: StoredRevision = serde_json::from_value(value)?;
        if serde_json::to_vec(&fact)? != b {
            return Err(StoreError::Invalid);
        }
        Ok(StoredTransferFact::Revision(Box::new(fact)))
    } else {
        Err(StoreError::Invalid)
    }
}
fn approval(cn: &Connection, id: &str) -> Result<Option<StoredApproval>> {
    let row=cn.query_row("SELECT owner,debit_account,debit_event,credit_account,credit_event,recorded_ms,body_json,body_sha256 FROM portfolio_transfer_approvals WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,i64>(5)?,r.get::<_,Vec<u8>>(6)?,r.get::<_,String>(7)?))).optional()?;
    let Some((owner, da, de, ca, ce, time, b, h)) = row else {
        return Ok(None);
    };
    let StoredTransferFact::Approval(v) = transfer_fact(&b, &h)? else {
        return Err(StoreError::Invalid);
    };
    let a = &v.approval;
    let c = &a.command;
    let q = &c.pair;
    if c.id != id
        || q.portfolio.owner != owner
        || q.debit.account != da
        || q.debit.event_id != de
        || q.credit.account != ca
        || q.credit.event_id != ce
        || c.confirmed_ms != time
    {
        return Err(StoreError::Invalid);
    }
    let inputs =
        aggregate_store::source(cn, &q.portfolio, &v.cursor).map_err(|_| StoreError::Invalid)?;
    if core::validate_existing_transfer(&inputs, c, &ProjectionActor::Human { user_id: owner })?
        != *a
    {
        return Err(StoreError::Invalid);
    }
    Ok(Some(*v))
}
fn transfer_id_reserved(cn: &Connection, id: &str) -> Result<bool> {
    let rows = cn
        .prepare("SELECT id,body_json,body_sha256 FROM portfolio_transfer_approvals")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (row_id, body, hash) in rows {
        if row_id == id {
            return Ok(true);
        }
        if let StoredTransferFact::Revision(stored) = transfer_fact(&body, &hash)?
            && stored
                .revision
                .preview
                .replacement
                .as_ref()
                .is_some_and(|a| a.command.id == id)
        {
            return Ok(true);
        }
    }
    Ok(false)
}
// A leg cannot silently be rebound. Exact zero-fee legacy reconfirmation is retained;
// a nonzero fee/tax pair may have only one active confirmation path.
fn has_nonzero_fee_tax(q: &PairRequest) -> bool {
    q.fee_tax_legs
        .as_ref()
        .is_some_and(|v| v.debit_fee_tax != "0".parse().unwrap())
}
fn compatible(cn: &Connection, q: &PairRequest) -> Result<()> {
    let conflict:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM portfolio_transfer_approvals WHERE owner=?1 AND ((debit_account=?2 AND debit_event=?3) OR (credit_account=?4 AND credit_event=?5) OR (credit_account=?2 AND credit_event=?3) OR (debit_account=?4 AND debit_event=?5)) AND NOT(debit_account=?2 AND debit_event=?3 AND credit_account=?4 AND credit_event=?5))",params![q.portfolio.owner,q.debit.account,q.debit.event_id,q.credit.account,q.credit.event_id],|r|r.get(0))?;
    if conflict {
        return Err(StoreError::Invalid);
    }
    let exact = cn
        .prepare("SELECT body_json,body_sha256 FROM portfolio_transfer_approvals WHERE owner=?1 AND debit_account=?2 AND debit_event=?3 AND credit_account=?4 AND credit_event=?5")?
        .query_map(params![q.portfolio.owner,q.debit.account,q.debit.event_id,q.credit.account,q.credit.event_id],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (body, hash) in exact {
        match transfer_fact(&body, &hash)? {
            StoredTransferFact::Revision(_) => return Err(StoreError::Invalid),
            StoredTransferFact::Approval(existing)
                if has_nonzero_fee_tax(q)
                    || has_nonzero_fee_tax(&existing.approval.command.pair) =>
            {
                return Err(StoreError::Invalid);
            }
            StoredTransferFact::Approval(_) => {}
        }
    }
    Ok(())
}
fn transfer_history(
    cn: &Connection,
    owner: &str,
    limit: i64,
) -> Result<(Vec<TransferApproval>, Vec<TransferRevision>)> {
    let mut statement = cn.prepare("SELECT rowid,id,owner,debit_account,debit_event,credit_account,credit_event,recorded_ms,body_json,body_sha256 FROM portfolio_transfer_approvals WHERE owner=?1 AND rowid<=?2 ORDER BY rowid")?;
    let rows = statement
        .query_map(params![owner, limit], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, Vec<u8>>(8)?,
                r.get::<_, String>(9)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut approvals = vec![];
    let mut revisions = vec![];
    for (rowid, id, row_owner, da, de, ca, ce, time, body, hash) in rows {
        match transfer_fact(&body, &hash)? {
            StoredTransferFact::Approval(stored) => {
                let approval = &stored.approval;
                let pair = &approval.command.pair;
                if approval.command.id != id
                    || row_owner != owner
                    || pair.portfolio.owner != owner
                    || pair.debit.account != da
                    || pair.debit.event_id != de
                    || pair.credit.account != ca
                    || pair.credit.event_id != ce
                    || approval.command.confirmed_ms != time
                {
                    return Err(StoreError::Invalid);
                }
                let inputs = aggregate_store::source(cn, &pair.portfolio, &stored.cursor)
                    .map_err(|_| StoreError::Invalid)?;
                if core::validate_existing_transfer(
                    &inputs,
                    &approval.command,
                    &ProjectionActor::Human {
                        user_id: owner.into(),
                    },
                )? != *approval
                {
                    return Err(StoreError::Invalid);
                }
                approvals.push(approval.clone());
            }
            StoredTransferFact::Revision(stored) => {
                let revision = &stored.revision;
                let command = &revision.command;
                let pair = &revision.preview.revoked.command.pair;
                if command.id != id
                    || row_owner != owner
                    || command.request.owner != owner
                    || pair.debit.account != da
                    || pair.debit.event_id != de
                    || pair.credit.account != ca
                    || pair.credit.event_id != ce
                    || command.confirmed_ms != time
                    || stored.prior_transfers != rowid - 1
                {
                    return Err(StoreError::Invalid);
                }
                let inputs = aggregate_store::source(cn, &pair.portfolio, &stored.cursor)
                    .map_err(|_| StoreError::Invalid)?;
                let scope_approvals: Vec<_> = approvals
                    .iter()
                    .filter(|a| a.command.pair.portfolio == pair.portfolio)
                    .cloned()
                    .collect();
                let scope_revisions: Vec<_> = revisions
                    .iter()
                    .filter(|r: &&TransferRevision| {
                        r.preview.revoked.command.pair.portfolio == pair.portfolio
                    })
                    .cloned()
                    .collect();
                if core::confirm_transfer_revision(
                    &inputs,
                    &scope_approvals,
                    &scope_revisions,
                    command,
                    &ProjectionActor::Human {
                        user_id: owner.into(),
                    },
                )? != *revision
                {
                    return Err(StoreError::Invalid);
                }
                revisions.push(revision.clone());
            }
        }
    }
    Ok((approvals, revisions))
}
pub fn preview_transfer(db: &EncryptedDatabase, q: &PairRequest) -> Result<TransferMatch> {
    read(db, |cn| {
        let inputs = aggregate_store::source(
            cn,
            &q.portfolio,
            &aggregate_store::cursor(cn).map_err(|_| StoreError::Invalid)?,
        )
        .map_err(|_| StoreError::Invalid)?;
        Ok(core::preview_transfer(&inputs, q)?)
    })
}
pub fn confirm_transfer(
    db: &mut EncryptedDatabase,
    c: &ConfirmTransfer,
    a: &ProjectionActor,
) -> Result<TransferApproval> {
    confirm_transfer_with_checkpoint(db, c, a, || {})
}
#[doc(hidden)]
pub fn confirm_transfer_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &ConfirmTransfer,
    a: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<TransferApproval> {
    human(&c.pair.portfolio.owner, a)?;
    db.write_domain(|tx| {
        if let Some(old) = approval(tx, &c.id)? {
            return if old.approval.command == *c {
                Ok(old.approval)
            } else {
                Err(StoreError::Invalid)
            };
        }
        if transfer_id_reserved(tx, &c.id)? {
            return Err(StoreError::Invalid);
        }
        compatible(tx, &c.pair)?;
        let cursor = aggregate_store::cursor(tx).map_err(|_| StoreError::Invalid)?;
        let inputs = aggregate_store::source(tx, &c.pair.portfolio, &cursor)
            .map_err(|_| StoreError::Invalid)?;
        let v = StoredApproval {
            cursor,
            approval: core::confirm_transfer(&inputs, c, a)?,
        };
        let b = serde_json::to_vec(&v)?;
        let q = &c.pair;
        tx.execute(
            "INSERT INTO portfolio_transfer_approvals VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                c.id,
                q.portfolio.owner,
                q.debit.account,
                q.debit.event_id,
                q.credit.account,
                q.credit.event_id,
                c.confirmed_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        checkpoint();
        Ok(v.approval)
    })
}
pub fn load_transfer(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<TransferApproval> {
    read(db, |cn| {
        let matches: bool = cn.query_row(
            "SELECT EXISTS(SELECT 1 FROM portfolio_transfer_approvals WHERE id=?1 AND owner=?2)",
            params![id, owner],
            |r| r.get(0),
        )?;
        if !matches {
            return Err(StoreError::Invalid);
        }
        Ok(approval(cn, id)?.ok_or(StoreError::Invalid)?.approval)
    })
}
fn revision_scope(
    cn: &Connection,
    q: &TransferRevisionRequest,
    transfer_limit: i64,
) -> Result<(
    AggregateInputs,
    Vec<TransferApproval>,
    Vec<TransferRevision>,
)> {
    let (all_approvals, all_revisions) = transfer_history(cn, &q.owner, transfer_limit)?;
    let portfolio = all_approvals
        .iter()
        .find(|a| a.command.id == q.revoke_approval_id)
        .map(|a| a.command.pair.portfolio.clone())
        .or_else(|| {
            all_revisions.iter().find_map(|r| {
                r.preview
                    .replacement
                    .as_ref()
                    .filter(|a| a.command.id == q.revoke_approval_id)
                    .map(|a| a.command.pair.portfolio.clone())
            })
        })
        .ok_or(StoreError::Invalid)?;
    let approvals = all_approvals
        .into_iter()
        .filter(|a| a.command.pair.portfolio == portfolio)
        .collect();
    let revisions = all_revisions
        .into_iter()
        .filter(|r| r.preview.revoked.command.pair.portfolio == portfolio)
        .collect();
    let inputs = aggregate_store::source(
        cn,
        &portfolio,
        &aggregate_store::cursor(cn).map_err(|_| StoreError::Invalid)?,
    )
    .map_err(|_| StoreError::Invalid)?;
    Ok((inputs, approvals, revisions))
}
pub fn preview_transfer_revision(
    db: &EncryptedDatabase,
    q: &TransferRevisionRequest,
) -> Result<TransferRevisionPreview> {
    read(db, |cn| {
        let limit: i64 = cn.query_row(
            "SELECT COALESCE(MAX(rowid),0) FROM portfolio_transfer_approvals",
            [],
            |r| r.get(0),
        )?;
        let (inputs, approvals, revisions) = revision_scope(cn, q, limit)?;
        Ok(core::preview_transfer_revision(
            &inputs, &approvals, &revisions, q,
        )?)
    })
}
pub fn confirm_transfer_revision(
    db: &mut EncryptedDatabase,
    c: &ConfirmTransferRevision,
    actor: &ProjectionActor,
) -> Result<TransferRevision> {
    confirm_transfer_revision_with_checkpoint(db, c, actor, || {})
}
#[doc(hidden)]
pub fn confirm_transfer_revision_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &ConfirmTransferRevision,
    actor: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<TransferRevision> {
    human(&c.request.owner, actor)?;
    db.write_domain(|tx| {
        let existing_owner: Option<String> = tx
            .query_row(
                "SELECT owner FROM portfolio_transfer_approvals WHERE id=?1",
                [&c.id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(owner) = existing_owner {
            if owner != c.request.owner {
                return Err(StoreError::Invalid);
            }
            let limit: i64 = tx.query_row(
                "SELECT COALESCE(MAX(rowid),0) FROM portfolio_transfer_approvals",
                [],
                |r| r.get(0),
            )?;
            let (_, revisions) = transfer_history(tx, &owner, limit)?;
            let old = revisions
                .into_iter()
                .find(|r| r.command.id == c.id)
                .ok_or(StoreError::Invalid)?;
            return if old.command == *c {
                Ok(old)
            } else {
                Err(StoreError::Invalid)
            };
        }
        if transfer_id_reserved(tx, &c.id)? {
            return Err(StoreError::Invalid);
        }
        if let Some(replacement) = &c.request.replacement
            && transfer_id_reserved(tx, &replacement.id)?
        {
            return Err(StoreError::Invalid);
        }
        let prior_transfers: i64 = tx.query_row(
            "SELECT COALESCE(MAX(rowid),0) FROM portfolio_transfer_approvals",
            [],
            |r| r.get(0),
        )?;
        let (inputs, approvals, revisions) = revision_scope(tx, &c.request, prior_transfers)?;
        let revision = core::confirm_transfer_revision(&inputs, &approvals, &revisions, c, actor)?;
        let stored = StoredRevision {
            cursor: aggregate_store::cursor(tx).map_err(|_| StoreError::Invalid)?,
            prior_transfers,
            revision: revision.clone(),
        };
        let body = serde_json::to_vec(&stored)?;
        let pair = &revision.preview.revoked.command.pair;
        tx.execute(
            "INSERT INTO portfolio_transfer_approvals VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                c.id,
                c.request.owner,
                pair.debit.account,
                pair.debit.event_id,
                pair.credit.account,
                pair.credit.event_id,
                c.confirmed_ms,
                body,
                bytes_hash(&body)
            ],
        )?;
        checkpoint();
        Ok(revision)
    })
}
pub fn load_transfer_revision(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<TransferRevision> {
    read(db, |cn| {
        let limit: i64 = cn.query_row(
            "SELECT COALESCE(MAX(rowid),0) FROM portfolio_transfer_approvals",
            [],
            |r| r.get(0),
        )?;
        transfer_history(cn, owner, limit)?
            .1
            .into_iter()
            .find(|r| r.command.id == id)
            .ok_or(StoreError::Invalid)
    })
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    portfolio: aggregate_store::Cursor,
    transfers: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveSnapshot {
    pub id: String,
    pub request: PortfolioReturnRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioReturnSnapshot {
    pub command: SaveSnapshot,
    pub report: PortfolioReturnReport,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSnapshot {
    cursor: Cursor,
    snapshot: PortfolioReturnSnapshot,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cache {
    cursor: Cursor,
    id: String,
    report: PortfolioReturnReport,
}
fn read<T>(db: &EncryptedDatabase, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = f(&tx);
        tx.commit()?;
        Ok(result)
    })?
}
fn decode<T: serde::de::DeserializeOwned + Serialize>(b: &[u8], h: &str) -> Result<T> {
    let v = serde_json::from_slice(b)?;
    if bytes_hash(b) != h || serde_json::to_vec(&v)? != b {
        return Err(StoreError::Invalid);
    }
    Ok(v)
}
fn human(owner: &str, actor: &ProjectionActor) -> Result<()> {
    if matches!(actor,ProjectionActor::Human{user_id} if user_id==owner) {
        Ok(())
    } else {
        Err(StoreError::Invalid)
    }
}
fn cursor(cn: &Connection) -> Result<Cursor> {
    Ok(Cursor {
        portfolio: aggregate_store::cursor(cn).map_err(|_| StoreError::Invalid)?,
        transfers: cn.query_row(
            "SELECT COALESCE(MAX(rowid),0) FROM portfolio_transfer_approvals",
            [],
            |r| r.get(0),
        )?,
    })
}
fn source(
    cn: &Connection,
    q: &PortfolioReturnRequest,
    c: &Cursor,
) -> Result<PortfolioReturnInputs> {
    if c.transfers < 0 || c.transfers > cursor(cn)?.transfers {
        return Err(StoreError::Invalid);
    }
    let accounts =
        aggregate_store::source(cn, &q.portfolio, &c.portfolio).map_err(|_| StoreError::Invalid)?;
    let (all_approvals, all_revisions) = transfer_history(cn, &q.portfolio.owner, c.transfers)?;
    let mut connected: BTreeSet<String> = q.approval_ids.iter().cloned().collect();
    loop {
        let before = connected.len();
        for revision in &all_revisions {
            let revoked = &revision.command.request.revoke_approval_id;
            let replacement = revision.preview.replacement.as_ref().map(|a| &a.command.id);
            if connected.contains(revoked) || replacement.is_some_and(|id| connected.contains(id)) {
                connected.insert(revoked.clone());
                if let Some(id) = replacement {
                    connected.insert(id.clone());
                }
            }
        }
        if connected.len() == before {
            break;
        }
    }
    let approvals = all_approvals
        .into_iter()
        .filter(|a| connected.contains(&a.command.id) && a.command.pair.portfolio == q.portfolio)
        .collect();
    let revisions = all_revisions
        .into_iter()
        .filter(|r| {
            connected.contains(&r.command.request.revoke_approval_id)
                && r.preview.revoked.command.pair.portfolio == q.portfolio
        })
        .collect();
    Ok(PortfolioReturnInputs {
        accounts,
        approvals,
        revisions,
    })
}
fn calculate(
    cn: &Connection,
    q: &PortfolioReturnRequest,
    c: &Cursor,
) -> Result<PortfolioReturnReport> {
    Ok(core::calculate(q, &source(cn, q, c)?))
}
pub fn inspect(
    db: &EncryptedDatabase,
    q: &PortfolioReturnRequest,
) -> Result<PortfolioReturnReport> {
    read(db, |cn| calculate(cn, q, &cursor(cn)?))
}
fn valid_command(c: &SaveSnapshot) -> bool {
    valid_id(&c.id)
        && !c.reason.trim().is_empty()
        && c.reason.len() <= 2048
        && c.confirmed_ms >= c.request.portfolio.known_ms
        && c.confirmed_ms <= MAX_TIME_MS
}
fn confirmed_sources(c: &SaveSnapshot, r: &PortfolioReturnReport) -> bool {
    if r.inputs
        .approvals
        .iter()
        .any(|a| a.command.confirmed_ms > c.confirmed_ms)
    {
        return false;
    }
    if r.inputs
        .revisions
        .iter()
        .any(|revision| revision.command.confirmed_ms > c.confirmed_ms)
    {
        return false;
    }
    r.inputs.accounts.members.iter().all(|m| {
        m.snapshot
            .as_ref()
            .is_none_or(|s| s.confirmed_ms <= c.confirmed_ms)
    })
}
fn snapshot(cn: &Connection, id: &str) -> Result<Option<StoredSnapshot>> {
    let row=cn.query_row("SELECT owner,currency,recorded_ms,body_json,body_sha256 FROM portfolio_return_snapshots WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((owner, currency, time, b, h)) = row else {
        return Ok(None);
    };
    let v: StoredSnapshot = decode(&b, &h)?;
    let c = &v.snapshot.command;
    if !valid_command(c)
        || !confirmed_sources(c, &v.snapshot.report)
        || c.id != id
        || c.request.portfolio.owner != owner
        || c.request.portfolio.report_currency != currency
        || c.confirmed_ms != time
        || calculate(cn, &c.request, &v.cursor)? != v.snapshot.report
        || c.expected_fingerprint != v.snapshot.report.input_fingerprint
    {
        return Err(StoreError::Invalid);
    }
    Ok(Some(v))
}
pub fn save_snapshot(
    db: &mut EncryptedDatabase,
    c: &SaveSnapshot,
    a: &ProjectionActor,
) -> Result<PortfolioReturnSnapshot> {
    save_snapshot_with_checkpoint(db, c, a, || {})
}
#[doc(hidden)]
pub fn save_snapshot_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &SaveSnapshot,
    a: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<PortfolioReturnSnapshot> {
    human(&c.request.portfolio.owner, a)?;
    db.write_domain(|tx| {
        if let Some(v) = snapshot(tx, &c.id)? {
            return if v.snapshot.command == *c {
                Ok(v.snapshot)
            } else {
                Err(StoreError::Invalid)
            };
        }
        if !valid_command(c) {
            return Err(StoreError::Invalid);
        }
        let cursor = cursor(tx)?;
        let report = calculate(tx, &c.request, &cursor)?;
        if !confirmed_sources(c, &report) || report.input_fingerprint != c.expected_fingerprint {
            return Err(StoreError::Invalid);
        }
        let v = StoredSnapshot {
            cursor,
            snapshot: PortfolioReturnSnapshot {
                command: c.clone(),
                report,
            },
        };
        let b = serde_json::to_vec(&v)?;
        tx.execute(
            "INSERT INTO portfolio_return_snapshots VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                c.id,
                c.request.portfolio.owner,
                c.request.portfolio.report_currency,
                c.confirmed_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        checkpoint();
        Ok(v.snapshot)
    })
}
pub fn load_snapshot(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<PortfolioReturnSnapshot> {
    read(db, |cn| {
        let v = snapshot(cn, id)?.ok_or(StoreError::Invalid)?;
        if v.snapshot.command.request.portfolio.owner != owner {
            return Err(StoreError::Invalid);
        }
        Ok(v.snapshot)
    })
}

/// Reads an existing, source-validated frozen return report and derives its
/// account-level money contribution without writing a financial fact.
pub fn account_money_contribution(
    db: &EncryptedDatabase,
    owner: &str,
    snapshot_id: &str,
) -> Result<nanfeng_core::contribution_attribution::ContributionReport> {
    let snapshot = load_snapshot(db, owner, snapshot_id)?;
    Ok(core::account_money_contribution(&snapshot.report)?)
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    id: &str,
    q: &PortfolioReturnRequest,
) -> Result<PortfolioReturnReport> {
    refresh_with_checkpoint(db, id, q, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    q: &PortfolioReturnRequest,
    checkpoint: impl FnOnce(),
) -> Result<PortfolioReturnReport> {
    if !valid_id(id) {
        return Err(StoreError::Invalid);
    }
    db.write_domain(|tx|{let cursor=cursor(tx)?;let report=calculate(tx,q,&cursor)?;let v=Cache{cursor,id:id.into(),report:report.clone()};let b=serde_json::to_vec(&v)?;let old:Option<(String,String)>=tx.query_row("SELECT owner,currency FROM portfolio_return_cache WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if old.is_some_and(|v|v!=(q.portfolio.owner.clone(),q.portfolio.report_currency.clone())){return Err(StoreError::Invalid)}tx.execute("INSERT INTO portfolio_return_cache VALUES(?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET body_json=excluded.body_json,body_sha256=excluded.body_sha256",params![id,q.portfolio.owner,q.portfolio.report_currency,b,bytes_hash(&b)])?;checkpoint();Ok(report)})
}
fn cached(cn: &Connection, owner: &str, id: &str) -> Result<PortfolioReturnReport> {
    let(currency,b,h)=cn.query_row("SELECT currency,body_json,body_sha256 FROM portfolio_return_cache WHERE id=?1 AND owner=?2",params![id,owner],|r|Ok((r.get::<_,String>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?)))?;
    let v: Cache = decode(&b, &h)?;
    if v.id != id
        || v.report.request.portfolio.owner != owner
        || v.report.request.portfolio.report_currency != currency
        || v.cursor != cursor(cn)?
        || calculate(cn, &v.report.request, &v.cursor)? != v.report
    {
        return Err(StoreError::Invalid);
    }
    Ok(v.report)
}
pub fn load_cache(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<PortfolioReturnReport> {
    read(db, |cn| cached(cn, owner, id))
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, u64, Vec<u8>)> {
    let owners = cn
        .prepare("SELECT DISTINCT owner FROM portfolio_transfer_approvals ORDER BY owner")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut approvals = vec![];
    let mut revisions = vec![];
    let transfer_limit: i64 = cn.query_row(
        "SELECT COALESCE(MAX(rowid),0) FROM portfolio_transfer_approvals",
        [],
        |r| r.get(0),
    )?;
    for owner in owners {
        let history = transfer_history(cn, &owner, transfer_limit)?;
        approvals.extend(history.0);
        revisions.extend(history.1);
    }
    let ids = cn
        .prepare("SELECT id FROM portfolio_return_snapshots ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut snapshots = vec![];
    for id in ids {
        snapshots.push(snapshot(cn, &id)?.ok_or(StoreError::Invalid)?);
    }
    Ok((
        (approvals.len() + revisions.len()) as u64,
        snapshots.len() as u64,
        serde_json::to_vec(&(REVISION_VERSION, approvals, revisions, snapshots))?,
    ))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id,owner FROM portfolio_return_cache ORDER BY id")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (id, owner) in ids {
        reports.push(cached(cn, &owner, &id)?);
    }
    Ok((
        reports.len() as u64,
        serde_json::to_vec(&(VERSION, reports))?,
    ))
}

pub mod scoped;
