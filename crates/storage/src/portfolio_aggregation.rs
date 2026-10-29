//! Frozen explicit account sets and rebuildable aggregate views; no ledger writes.
use crate::{
    accounts, events, fx_reporting, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    identity::valid_id,
    portfolio_aggregation::{self as core, *},
    portfolio_projection::ProjectionActor,
    research::bytes_hash,
    trade_executions::MAX_TIME_MS,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
fn is_zero(value: &i64) -> bool { *value == 0 }
pub const FACT_SCHEMA: &str = include_str!("portfolio_aggregation_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("portfolio_aggregation_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] AggregateError),
    #[error("aggregate permission, source, snapshot or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Cursor {
    accounts: i64,
    currencies: i64,
    fx: i64,
    contexts: i64,
    snapshots: i64,
    trades: i64,
    cash: i64,
    positions: i64,
    returns: i64,
    #[serde(default)]
    term_deposits: i64,
    #[serde(default)]
    term_settlements: i64,
    #[serde(default)]
    term_maturity_revisions: i64,
    #[serde(default)]
    term_settlement_revisions: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    term_funding_revisions: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) term_settled_cash_corrections: i64,
}
impl Cursor {
    fn values(&self) -> [i64; 15] {
        [
            self.accounts,
            self.currencies,
            self.fx,
            self.contexts,
            self.snapshots,
            self.trades,
            self.cash,
            self.positions,
            self.returns,
            self.term_deposits,
            self.term_settlements,
            self.term_maturity_revisions,
            self.term_settlement_revisions,
            self.term_funding_revisions,
            self.term_settled_cash_corrections,
        ]
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveSnapshot {
    pub id: String,
    pub request: AggregateRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateSnapshot {
    pub command: SaveSnapshot,
    pub report: AggregateReport,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSnapshot {
    cursor: Cursor,
    snapshot: AggregateSnapshot,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cache {
    cursor: Cursor,
    id: String,
    report: AggregateReport,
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
pub(crate) fn cursor(cn: &Connection) -> Result<Cursor> {
    let mut cursor = cn.query_row("SELECT (SELECT COALESCE(MAX(rowid),0) FROM account_history),(SELECT COALESCE(MAX(rowid),0) FROM currency_history),(SELECT COALESCE(MAX(rowid),0) FROM fx_rate_observations),(SELECT COALESCE(MAX(rowid),0) FROM fx_reporting_contexts),(SELECT COALESCE(MAX(rowid),0) FROM fx_reporting_snapshots),(SELECT COALESCE(MAX(rowid),0) FROM trade_executions),(SELECT COALESCE(MAX(rowid),0) FROM cash_events),(SELECT COALESCE(MAX(rowid),0) FROM portfolio_projection_snapshots),(SELECT COALESCE(MAX(rowid),0) FROM strict_return_reports)",[],|r|Ok(Cursor{accounts:r.get(0)?,currencies:r.get(1)?,fx:r.get(2)?,contexts:r.get(3)?,snapshots:r.get(4)?,trades:r.get(5)?,cash:r.get(6)?,positions:r.get(7)?,returns:r.get(8)?,term_deposits:0,term_settlements:0,term_maturity_revisions:0,term_settlement_revisions:0,term_funding_revisions:0,term_settled_cash_corrections:0}))?;
    let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_terms')", [], |row| row.get(0))?;
    if installed != 0 {
        cursor.term_deposits = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_terms", [], |row| row.get(0))?;
        cursor.term_settlements = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_settlements", [], |row| row.get(0))?;
        let revisions_installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_maturity_revisions')", [], |row| row.get(0))?;
        if revisions_installed != 0 {
            cursor.term_maturity_revisions = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_maturity_revisions", [], |row| row.get(0))?;
        }
        let settlement_revisions_installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_settlement_revisions')", [], |row| row.get(0))?;
        if settlement_revisions_installed != 0 {
            cursor.term_settlement_revisions = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_settlement_revisions", [], |row| row.get(0))?;
        }
        let funding_revisions_installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_funding_revisions')", [], |row| row.get(0))?;
        if funding_revisions_installed != 0 {
            cursor.term_funding_revisions = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_funding_revisions", [], |row| row.get(0))?;
        }
        let corrections_installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_settled_cash_corrections')", [], |row| row.get(0))?;
        if corrections_installed != 0 {
            cursor.term_settled_cash_corrections = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_settled_cash_corrections", [], |row| row.get(0))?;
        }
    }
    Ok(cursor)
}
fn versions(
    cn: &Connection,
    table: &str,
    key: &str,
    end: i64,
    owner: &str,
) -> Result<BTreeSet<(String, u32)>> {
    Ok(cn
        .prepare(&format!(
            "SELECT {key},revision FROM {table} WHERE rowid<=?1 AND owner=?2"
        ))?
        .query_map(params![end, owner], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?)
}
fn unresolved_term_deposit(
    cn: &Connection, deposit_cursor: i64, settlement_cursor: i64,
    owner: &str, account: &str, at_ms: i64,
) -> Result<bool> {
    if deposit_cursor == 0 { return Ok(false); }
    let found: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM term_deposit_terms t LEFT JOIN term_deposit_settlements e ON e.deposit_id=t.id AND e.rowid<=?2 WHERE t.rowid<=?1 AND t.owner=?3 AND t.account=?4 AND t.opened_ms<=?5 AND (e.settled_ms IS NULL OR e.settled_ms>?5))", params![deposit_cursor,settlement_cursor,owner,account,at_ms], |row| row.get(0))?;
    Ok(found != 0)
}
#[cfg(test)]
mod term_deposit_guard_tests {
    use super::*;
    #[test]
    fn unresolved_principal_blocks_only_the_relevant_account_and_time() {
        let cn = Connection::open_in_memory().unwrap();
        cn.execute_batch("CREATE TABLE term_deposit_terms(id TEXT,owner TEXT,account TEXT,opened_ms INTEGER);CREATE TABLE term_deposit_settlements(deposit_id TEXT,settled_ms INTEGER);INSERT INTO term_deposit_terms VALUES('d','owner','account',20);INSERT INTO term_deposit_settlements VALUES('d',40);").unwrap();
        assert!(!unresolved_term_deposit(&cn,1,1,"owner","account",19).unwrap());
        assert!(unresolved_term_deposit(&cn,1,0,"owner","account",50).unwrap(),"older knowledge must not see a later settlement");
        assert!(unresolved_term_deposit(&cn,1,1,"owner","account",30).unwrap());
        assert!(!unresolved_term_deposit(&cn,1,1,"owner","account",40).unwrap());
        assert!(!unresolved_term_deposit(&cn,1,1,"other","account",30).unwrap());
    }
}
pub(crate) fn source(cn: &Connection, q: &AggregateRequest, c: &Cursor) -> Result<AggregateInputs> {
    if c.values()
        .into_iter()
        .zip(cursor(cn)?.values())
        .any(|(v, end)| v < 0 || v > end)
    {
        return Err(StoreError::Invalid);
    }
    let registry = accounts::audit_registry(cn).map_err(|_| StoreError::Invalid)?;
    let ar = versions(cn, "account_history", "account", c.accounts, &q.owner)?;
    let cr = versions(cn, "currency_history", "code", c.currencies, &q.owner)?;
    let ids = cn
        .prepare("SELECT id FROM fx_reporting_snapshots WHERE rowid<=?1 AND owner=?2")?
        .query_map(params![c.snapshots, q.owner], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
    let mut members = vec![];
    for s in &q.members {
        let mut m = AccountInput {
            selection: s.clone(),
            account: None,
            currency: None,
            snapshot: None,
            source_issues: vec![],
        };
        if unresolved_term_deposit(cn,c.term_deposits,c.term_settlements,&q.owner,&s.context.account,q.at_ms)? {
            m.source_issues.push("term_deposit_principal_not_in_aggregate".into());
        }
        if s.context.owner == q.owner {
            m.account = registry
                .account_history
                .iter()
                .filter(|a| {
                    a.owner == q.owner
                        && a.id == s.context.account
                        && a.changed_ms <= q.known_ms
                        && ar.contains(&(a.id.clone(), a.revision))
                })
                .max_by_key(|a| a.revision)
                .cloned();
            m.currency = registry
                .currency_history
                .iter()
                .filter(|v| {
                    v.owner == q.owner
                        && v.code == s.context.currency
                        && v.changed_ms <= q.known_ms
                        && cr.contains(&(v.code.clone(), v.revision))
                })
                .max_by_key(|v| v.revision)
                .cloned();
            if ids.contains(&s.fx_snapshot_id) {
                let f = fx_reporting::load_snapshot_connection(cn, &q.owner, &s.fx_snapshot_id)
                    .map_err(|_| StoreError::Invalid)?;
                m.snapshot = Some(AccountSnapshot {
                    id: f.command.id,
                    confirmed_ms: f.command.confirmed_ms,
                    report: f.report,
                });
            }
        }
        if let Some(snapshot) = &m.snapshot {
            let trade_ids = cn
                .prepare(
                    "SELECT id FROM trade_executions WHERE rowid<=?1 AND owner=?2 AND account=?3",
                )?
                .query_map(params![c.trades, q.owner, s.context.account], |r| {
                    r.get::<_, String>(0)
                })?
                .collect::<std::result::Result<BTreeSet<_>, _>>()?;
            for t in trade_executions::validated_list(cn, &q.owner, &s.context.account)? {
                if trade_ids.contains(&t.id)
                    && t.recorded_ms <= q.known_ms
                    && t.trade_ms <= q.at_ms
                    && !snapshot
                        .report
                        .inputs
                        .holdings
                        .iter()
                        .any(|h| h.report.inputs.trades.contains(&t))
                {
                    m.source_issues
                        .push(format!("uncovered_account_trade:{}", t.id));
                }
            }
            if m.account
                .as_ref()
                .is_some_and(|a| a.currency == s.context.currency)
            {
                let j = events::load(cn, &s.context).map_err(|_| StoreError::Invalid)?;
                let latest = j
                    .records()
                    .iter()
                    .filter(|r| r.seq <= c.cash && r.recorded_ms <= q.known_ms)
                    .map(|r| r.seq)
                    .max()
                    .unwrap_or(0);
                if snapshot
                    .report
                    .inputs
                    .cash
                    .iter()
                    .any(|v| v.spec.known_seq < latest)
                    || snapshot
                        .report
                        .inputs
                        .returns
                        .iter()
                        .any(|v| v.spec.analysis.balance.known_seq < latest)
                {
                    m.source_issues
                        .push("uncovered_account_cash_knowledge_prefix".into());
                }
            }
        }
        members.push(m);
    }
    let fx = fx_reporting::source_fx_connection(cn, &q.owner, c.fx, c.contexts)
        .map_err(|_| StoreError::Invalid)?;
    Ok(AggregateInputs { members, fx })
}
fn calculate(cn: &Connection, q: &AggregateRequest, c: &Cursor) -> Result<AggregateReport> {
    Ok(core::aggregate(q, &source(cn, q, c)?)?)
}
pub fn inspect(db: &EncryptedDatabase, q: &AggregateRequest) -> Result<AggregateReport> {
    read(db, |cn| calculate(cn, q, &cursor(cn)?))
}
fn valid_command(c: &SaveSnapshot) -> bool {
    valid_id(&c.id)
        && !c.reason.trim().is_empty()
        && c.reason.len() <= 2048
        && c.confirmed_ms >= c.request.known_ms
        && c.confirmed_ms <= MAX_TIME_MS
}
fn confirmed_sources(c: &SaveSnapshot, r: &AggregateReport) -> bool {
    r.inputs.members.iter().all(|m| {
        m.snapshot
            .as_ref()
            .is_none_or(|s| s.confirmed_ms <= c.confirmed_ms)
    })
}
fn snapshot(cn: &Connection, id: &str) -> Result<Option<StoredSnapshot>> {
    let row=cn.query_row("SELECT owner,currency,recorded_ms,body_json,body_sha256 FROM portfolio_aggregate_snapshots WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((owner, currency, time, b, h)) = row else {
        return Ok(None);
    };
    let v: StoredSnapshot = decode(&b, &h)?;
    let c = &v.snapshot.command;
    if !valid_command(c)
        || !confirmed_sources(c, &v.snapshot.report)
        || c.id != id
        || c.request.owner != owner
        || c.request.report_currency != currency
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
) -> Result<AggregateSnapshot> {
    save_snapshot_with_checkpoint(db, c, a, || {})
}
#[doc(hidden)]
pub fn save_snapshot_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &SaveSnapshot,
    a: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<AggregateSnapshot> {
    human(&c.request.owner, a)?;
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
            snapshot: AggregateSnapshot {
                command: c.clone(),
                report,
            },
        };
        let b = serde_json::to_vec(&v)?;
        tx.execute(
            "INSERT INTO portfolio_aggregate_snapshots VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                c.id,
                c.request.owner,
                c.request.report_currency,
                c.confirmed_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        checkpoint();
        Ok(v.snapshot)
    })
}
pub fn load_snapshot(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<AggregateSnapshot> {
    read(db, |cn| {
        let v = snapshot(cn, id)?.ok_or(StoreError::Invalid)?;
        if v.snapshot.command.request.owner != owner {
            return Err(StoreError::Invalid);
        }
        Ok(v.snapshot)
    })
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    id: &str,
    q: &AggregateRequest,
) -> Result<AggregateReport> {
    refresh_with_checkpoint(db, id, q, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    q: &AggregateRequest,
    checkpoint: impl FnOnce(),
) -> Result<AggregateReport> {
    if !valid_id(id) {
        return Err(StoreError::Invalid);
    }
    db.write_domain(|tx|{let cursor=cursor(tx)?;let report=calculate(tx,q,&cursor)?;let v=Cache{cursor,id:id.into(),report:report.clone()};let b=serde_json::to_vec(&v)?;let old:Option<(String,String)>=tx.query_row("SELECT owner,currency FROM portfolio_aggregate_cache WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;if old.is_some_and(|v|v!=(q.owner.clone(),q.report_currency.clone())){return Err(StoreError::Invalid)}tx.execute("INSERT INTO portfolio_aggregate_cache VALUES(?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET body_json=excluded.body_json,body_sha256=excluded.body_sha256",params![id,q.owner,q.report_currency,b,bytes_hash(&b)])?;checkpoint();Ok(report)})
}
fn cached(cn: &Connection, owner: &str, id: &str) -> Result<AggregateReport> {
    let(currency,b,h)=cn.query_row("SELECT currency,body_json,body_sha256 FROM portfolio_aggregate_cache WHERE id=?1 AND owner=?2",params![id,owner],|r|Ok((r.get::<_,String>(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?)))?;
    let v: Cache = decode(&b, &h)?;
    if v.id != id
        || v.report.request.owner != owner
        || v.report.request.report_currency != currency
        || v.cursor != cursor(cn)?
        || calculate(cn, &v.report.request, &v.cursor)? != v.report
    {
        return Err(StoreError::Invalid);
    }
    Ok(v.report)
}
pub fn load_cache(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<AggregateReport> {
    read(db, |cn| cached(cn, owner, id))
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id FROM portfolio_aggregate_snapshots ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut snapshots = vec![];
    for id in ids {
        snapshots.push(snapshot(cn, &id)?.ok_or(StoreError::Invalid)?);
    }
    Ok((
        snapshots.len() as u64,
        serde_json::to_vec(&(VERSION, snapshots))?,
    ))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id,owner FROM portfolio_aggregate_cache ORDER BY id")?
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
