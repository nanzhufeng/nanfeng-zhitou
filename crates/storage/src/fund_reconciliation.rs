//! Rebuildable reports; refresh writes this cache only, never financial facts.
use crate::{
    fund_orders, fund_platform_profiles, fund_statement_snapshots,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    fund_platforms::FundPlatformProfile,
    fund_position_projection::{
        FUND_POSITION_VERSION, FundPositionProjectionResult, LEGACY_FUND_POSITION_VERSION,
        project_version,
    },
    fund_reconciliation::{
        FundReconciliation, FundSnapshotStatus, FundStatementSnapshot, reconcile,
    },
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

fn zero_end(v: &i64) -> bool {
    *v == 0
}
pub const SCHEMA: &str = include_str!("fund_reconciliation.sql");
pub const LEGACY_RECONCILIATION_VERSION: &str = "fund-statement-reconciliation-v1";
pub const RECONCILIATION_VERSION: &str = "fund-statement-reconciliation-v2";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundReconciliationReport {
    #[serde(default, skip_serializing_if = "zero_end")]
    pub termination_end: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terminations: Vec<nanfeng_core::fund_orders::FundOrderTermination>,
    pub version: String,
    pub snapshot: FundStatementSnapshot,
    pub projection: FundPositionProjectionResult,
    pub projection_currency: Option<String>,
    pub result: FundReconciliation,
    pub input_fingerprint: String,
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
    Orders(#[from] fund_orders::StoreError),
    #[error(transparent)]
    Statement(#[from] fund_statement_snapshots::StoreError),
    #[error(transparent)]
    Profile(#[from] fund_platform_profiles::StoreError),
    #[error("基金对账缓存不存在、已过期或被篡改")]
    Invalid,
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

pub(crate) fn source(cn: &Connection, id: &str) -> Result<FundReconciliationReport, StoreError> {
    source_prefix_terminations(
        cn,
        id,
        i64::MAX,
        i64::MAX,
        i64::MAX,
        RECONCILIATION_VERSION,
        i64::MAX,
    )
}
pub(crate) fn source_prefix_terminations(
    cn: &Connection,
    id: &str,
    order_end: i64,
    confirmation_end: i64,
    statement_end: i64,
    version: &str,
    termination_end: i64,
) -> Result<FundReconciliationReport, StoreError> {
    let projection_version = match version {
        LEGACY_RECONCILIATION_VERSION => LEGACY_FUND_POSITION_VERSION,
        RECONCILIATION_VERSION => FUND_POSITION_VERSION,
        _ => return Err(StoreError::Invalid),
    };
    let snapshot = fund_statement_snapshots::load_connection(cn, id)?;
    let (mut orders, mut confirmations) = fund_orders::list_connection(cn)?;
    let ids = |table: &str, end: i64| -> Result<BTreeSet<String>, StoreError> {
        Ok(cn
            .prepare(&format!("SELECT id FROM {table} WHERE rowid<=?1"))?
            .query_map([end], |r| r.get(0))?
            .collect::<Result<_, _>>()?)
    };
    let order_ids = ids("fund_orders", order_end)?;
    let confirmation_ids = ids("fund_order_confirmations", confirmation_end)?;
    orders.retain(|o| order_ids.contains(&o.id));
    confirmations.retain(|c| confirmation_ids.contains(&c.id));

    // All peers at this position cutoff contribute to conflict detection and replay.
    let peer_ids = cn
        .prepare(
            "SELECT id FROM fund_statement_snapshots
        WHERE owner=?1 AND account=?2 AND catalog=?3 AND fund=?4 AND rowid<=?5 ORDER BY id",
        )?
        .query_map(
            params![
                snapshot.owner,
                snapshot.account,
                snapshot.catalog,
                snapshot.fund,
                statement_end
            ],
            |r| r.get::<_, String>(0),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let peers = peer_ids
        .iter()
        .map(|id| fund_statement_snapshots::load_connection(cn, id))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|s| s.as_of_ms == snapshot.as_of_ms)
        .collect::<Vec<_>>();
    let profile_ids: BTreeSet<_> = peers.iter().map(|s| s.profile_id.as_str()).collect();
    let profiles: Vec<FundPlatformProfile> = profile_ids
        .into_iter()
        .map(|id| fund_platform_profiles::read_connection(cn, id))
        .collect::<Result<_, _>>()?;
    let mut input_fingerprint = hash(&serde_json::to_vec(&(
        version,
        projection_version,
        id,
        &peers,
        &profiles,
        &orders,
        &confirmations,
    ))?);
    let actual_end = fund_orders::termination_end(cn)?;
    if termination_end < 0 || (termination_end != i64::MAX && termination_end > actual_end) {
        return Err(StoreError::Invalid);
    }
    let termination_end = termination_end.min(actual_end);
    let terminations: Vec<_> = fund_orders::terminations_connection(cn, termination_end)?
        .into_iter()
        .filter(|t| {
            t.owner == snapshot.owner
                && t.account == snapshot.account
                && t.catalog == snapshot.catalog
                && t.fund == snapshot.fund
        })
        .collect();
    if termination_end > 0 {
        input_fingerprint = hash(&serde_json::to_vec(&(
            "fund-termination-context-v1",
            &input_fingerprint,
            termination_end,
            &terminations,
        ))?);
    }
    let projection = project_version(
        projection_version,
        &orders,
        &confirmations,
        &snapshot.owner,
        &snapshot.account,
        &snapshot.catalog,
        &snapshot.fund,
        snapshot.as_of_ms,
    )
    .map_err(|_| StoreError::Invalid)?;
    let currencies: BTreeSet<_> = orders
        .iter()
        .filter(|o| {
            o.owner == snapshot.owner
                && o.account == snapshot.account
                && o.catalog == snapshot.catalog
                && o.fund == snapshot.fund
                && o.order_date_ms <= snapshot.as_of_ms
        })
        .map(|o| o.currency.clone())
        .collect();
    let projection_currency = if currencies.len() == 1 {
        currencies.into_iter().next()
    } else {
        None
    };
    let conflict = peers.iter().any(|s| {
        s.status == FundSnapshotStatus::Confirmed
            && (s.currency != snapshot.currency
                || s.shares != snapshot.shares
                || s.nav != snapshot.nav
                || s.nav_date_ms != snapshot.nav_date_ms)
            || (s.status == FundSnapshotStatus::Confirmed
                && s.book_cost.is_some() && snapshot.book_cost.is_some()
                && s.book_cost != snapshot.book_cost)
    });
    let result = if snapshot.status == FundSnapshotStatus::Confirmed && conflict {
        FundReconciliation::Unknown {
            reason: "conflicting_statements".into(),
        }
    } else {
        reconcile(&projection, &snapshot, projection_currency.as_deref())
    };
    Ok(FundReconciliationReport {
        termination_end,
        terminations,
        version: version.into(),
        snapshot,
        projection,
        projection_currency,
        result,
        input_fingerprint,
    })
}
/// Pure read: no cache refresh, financial facts or source archival.
pub fn inspect(db: &EncryptedDatabase, id: &str) -> Result<FundReconciliationReport, StoreError> {
    inspect_version(db, id, RECONCILIATION_VERSION)
}
/// Explicit historical replay; unsupported versions are rejected by the same source owner.
pub fn inspect_version(
    db: &EncryptedDatabase,
    id: &str,
    version: &str,
) -> Result<FundReconciliationReport, StoreError> {
    db.read(|cn| {
        Ok(source_prefix_terminations(
            cn,
            id,
            i64::MAX,
            i64::MAX,
            i64::MAX,
            version,
            i64::MAX,
        ))
    })?
}
pub fn refresh(
    db: &mut EncryptedDatabase,
    id: &str,
) -> Result<FundReconciliationReport, StoreError> {
    refresh_with_checkpoint(db, id, || {})
}
/// Synchronous precommit checkpoint for deterministic crash/recovery probes.
/// It receives no storage access and cannot alter the report.
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    checkpoint: impl FnOnce(),
) -> Result<FundReconciliationReport, StoreError> {
    db.write_domain(|tx| {
        let report = source(tx, id)?;
        let b = serde_json::to_vec(&report)?;
        tx.execute(
            "INSERT INTO fund_reconciliation_cache VALUES(?1,?2,?3)
            ON CONFLICT(snapshot_id) DO UPDATE SET report_json=excluded.report_json,
            report_sha256=excluded.report_sha256",
            params![id, b, hash(&b)],
        )?;
        checkpoint();
        Ok(report)
    })
}
fn load_connection(cn: &Connection, id: &str) -> Result<FundReconciliationReport, StoreError> {
    let (b, d) = cn
        .query_row(
            "SELECT report_json,report_sha256 FROM fund_reconciliation_cache
        WHERE snapshot_id=?1",
            [id],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    if hash(&b) != d {
        return Err(StoreError::Invalid);
    }
    let report: FundReconciliationReport = serde_json::from_slice(&b)?;
    if serde_json::to_vec(&report)? != b
        || report
            != source_prefix_terminations(
                cn,
                id,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                &report.version,
                i64::MAX,
            )?
    {
        return Err(StoreError::Invalid);
    }
    Ok(report)
}
pub fn load(db: &EncryptedDatabase, id: &str) -> Result<FundReconciliationReport, StoreError> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let result = load_connection(&tx, id);
        tx.commit()?;
        Ok(result)
    })?
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let ids = cn
        .prepare("SELECT snapshot_id FROM fund_reconciliation_cache ORDER BY snapshot_id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let reports = ids
        .iter()
        .map(|id| load_connection(cn, id))
        .collect::<Result<Vec<_>, _>>()?;
    let mut b = b"nanfeng/fund-reconciliation-cache-audit/v1".to_vec();
    b.extend(serde_json::to_vec(&reports)?);
    Ok((reports.len() as u64, b))
}
