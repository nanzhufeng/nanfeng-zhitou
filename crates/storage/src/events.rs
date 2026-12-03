//! SQLCipher adapter for the core cash journal. Explicit installation only.
use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::events::*;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("events.sql");
#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error(transparent)]
    Analysis(#[from] nanfeng_core::cash_analysis::CashAnalysisError),
    #[error(transparent)]
    Identity(#[from] nanfeng_core::securities::IdentityError),
    #[error(transparent)]
    LocalIdentity(#[from] crate::identity_access::IdentityAccessError),
    #[error(transparent)]
    Account(#[from] nanfeng_core::accounts::AccountError),
    #[error(transparent)]
    Domain(#[from] EventError),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Encoding(#[from] serde_json::Error),
    #[error("命令 ID 已用于不同内容")]
    CommandConflict,
    #[error("账户币种上下文未登记或不匹配")]
    AccountMismatch,
    #[error("记录时间不可用")]
    Clock,
    #[error("持久化事件或回执不一致")]
    Corrupt,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub command_id: String,
    pub sequences: Vec<String>,
}

fn check_account(cn: &Connection, c: &AccountContext) -> Result<(), JournalError> {
    crate::accounts::context(cn, c, false)?;
    Ok(())
}
pub fn append(
    db: &mut EncryptedDatabase,
    command: &Command,
    mut clock: impl FnMut() -> Result<i64, JournalError>,
) -> Result<Receipt, JournalError> {
    db.write_domain(|tx| append_tx(tx, command, &mut clock))
}
/// Same cash owner within a caller-owned atomic transaction.
pub fn append_tx(
    tx: &Transaction<'_>,
    command: &Command,
    mut clock: impl FnMut() -> Result<i64, JournalError>,
) -> Result<Receipt, JournalError> {
    command.validate()?;
    let bytes = serde_json::to_vec(command)?;
    let c = &command.context;
    check_account(tx, c)?;
    let prior: Option<(Vec<u8>, Vec<u8>)> = tx
        .query_row(
            "SELECT command,receipt FROM cash_commands WHERE owner=?1 AND account=?2 AND id=?3",
            params![c.owner, c.account, command.id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((previous, receipt)) = prior {
        if previous != bytes {
            return Err(JournalError::CommandConflict);
        }
        let receipt: Receipt = serde_json::from_slice(&receipt)?;
        verify_receipt(tx, command, &receipt)?;
        return Ok(receipt);
    }
    crate::accounts::context(tx, c, true)?;
    let bindings = source_bindings(tx)?;
    if command.events.iter().any(|e| {
        matches!(e.action, Action::Record { .. })
            && bindings.iter().any(|b| {
                b.context == *c
                    && b.source == e.evidence.source
                    && b.natural_key == e.evidence.natural_key
            })
    }) {
        return Err(JournalError::Domain(EventError::Duplicate));
    }
    let mut journal = load(tx, c)?;
    let last: i64 = tx.query_row("SELECT COALESCE(MAX(seq),0) FROM cash_events", [], |r| {
        r.get(0)
    })?;
    let end = last
        .checked_add(command.events.len() as i64)
        .ok_or(JournalError::Corrupt)?;
    let receipt = Receipt {
        command_id: command.id.clone(),
        sequences: (last + 1..=end).map(|s| s.to_string()).collect(),
    };
    tx.execute(
        "INSERT INTO cash_commands(owner,account,id,command,receipt) VALUES (?1,?2,?3,?4,?5)",
        params![
            c.owner,
            c.account,
            command.id,
            bytes,
            serde_json::to_vec(&receipt)?
        ],
    )?;
    for (index, event) in command.events.iter().enumerate() {
        let recorded = journal.push(event.clone(), last + index as i64 + 1, clock()?)?;
        insert(tx, c, &command.id, &recorded)?;
    }
    save_heads(tx, c, &journal)?;
    Ok(receipt)
}

fn verify_receipt(
    cn: &Connection,
    command: &Command,
    receipt: &Receipt,
) -> Result<(), JournalError> {
    let journal = load(cn, &command.context)?;
    verify_receipt_in_journal(cn, command, receipt, &journal)
}
fn verify_receipt_in_journal(
    cn: &Connection,
    command: &Command,
    receipt: &Receipt,
    journal: &Journal,
) -> Result<(), JournalError> {
    if receipt.command_id != command.id || receipt.sequences.len() != command.events.len() {
        return Err(JournalError::Corrupt);
    }
    let mut stmt = cn.prepare(
        "SELECT seq FROM cash_events WHERE owner=?1 AND account=?2 AND command_id=?3 ORDER BY seq",
    )?;
    let actual = stmt
        .query_map(
            params![command.context.owner, command.context.account, command.id],
            |r| r.get::<_, i64>(0),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    if actual.iter().map(ToString::to_string).collect::<Vec<_>>() != receipt.sequences {
        return Err(JournalError::Corrupt);
    }
    for (seq, event) in actual.iter().zip(&command.events) {
        if !journal
            .records()
            .iter()
            .any(|r| r.seq == *seq && &r.event == event)
        {
            return Err(JournalError::Corrupt);
        }
    }
    Ok(())
}
fn insert(
    tx: &Transaction<'_>,
    c: &AccountContext,
    command: &str,
    r: &RecordedEvent,
) -> Result<(), JournalError> {
    let bytes = serde_json::to_vec(r)?;
    let hash = Sha256::digest(&bytes);
    let e = &r.event;
    let f = e.action.fact();
    let (account, currency) = crate::accounts::context(tx, c, true)?;
    tx.execute("INSERT INTO cash_events(seq,owner,account,id,command_id,root,root_source,root_key,revision,source,natural_key,source_version,target,amount,currency,effective_ms,business_order,order_domain,recorded_ms,payload,payload_sha,account_revision,currency_revision) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",params![r.seq,c.owner,c.account,e.id,command,r.root,r.root_source,r.root_key,r.revision,e.evidence.source,e.evidence.natural_key,e.evidence.version,e.action.target(),f.map(|f|f.amount.to_string()),f.map(|f|&f.currency),f.map(|f|f.effective_ms),f.map(|f|f.order),f.map(|f|&f.order_domain),r.recorded_ms,bytes,hash.as_slice(),account.revision,currency.revision])?;
    Ok(())
}
pub(crate) fn load(cn: &Connection, c: &AccountContext) -> Result<Journal, JournalError> {
    check_account(cn, c)?;
    let mut stmt=cn.prepare("SELECT seq,payload,payload_sha,id,root,root_source,root_key,revision,source,natural_key,source_version,target,amount,currency,effective_ms,business_order,order_domain,recorded_ms,account_revision,currency_revision FROM cash_events WHERE owner=?1 AND account=?2 ORDER BY seq")?;
    let mut rows = stmt.query(params![c.owner, c.account])?;
    let mut records = vec![];
    while let Some(row) = rows.next()? {
        let bytes: Vec<u8> = row.get(1)?;
        let hash: Vec<u8> = row.get(2)?;
        if Sha256::digest(&bytes).as_slice() != hash {
            return Err(JournalError::Corrupt);
        }
        let r: RecordedEvent = serde_json::from_slice(&bytes)?;
        let e = &r.event;
        let f = e.action.fact();
        let strings = [
            Some(e.id.as_str()),
            Some(r.root.as_str()),
            Some(r.root_source.as_str()),
            Some(r.root_key.as_str()),
            Some(e.evidence.source.as_str()),
            Some(e.evidence.natural_key.as_str()),
            Some(e.evidence.version.as_str()),
            e.action.target(),
            f.map(|f| f.currency.as_str()),
            f.map(|f| f.order_domain.as_str()),
        ];
        for (index, expected) in [3, 4, 5, 6, 8, 9, 10, 11, 13, 16].into_iter().zip(strings) {
            if row.get::<_, Option<String>>(index)?.as_deref() != expected {
                return Err(JournalError::Corrupt);
            }
        }
        if row.get::<_, i64>(0)? != r.seq
            || row.get::<_, u32>(7)? != r.revision
            || row.get::<_, Option<String>>(12)? != f.map(|f| f.amount.to_string())
            || row.get::<_, Option<i64>>(14)? != f.map(|f| f.effective_ms)
            || row.get::<_, Option<u32>>(15)? != f.map(|f| f.order)
            || row.get::<_, i64>(17)? != r.recorded_ms
        {
            return Err(JournalError::Corrupt);
        }
        crate::accounts::event_context(cn, c, row.get(18)?, row.get(19)?)?;
        records.push(r);
    }
    Ok(Journal::from_records(c.clone(), records)?)
}
fn save_heads(tx: &Transaction<'_>, c: &AccountContext, j: &Journal) -> Result<(), JournalError> {
    tx.execute(
        "DELETE FROM cash_heads WHERE owner=?1 AND account=?2",
        params![c.owner, c.account],
    )?;
    for r in j.heads_at(i64::MAX).values() {
        let f = r.event.action.fact();
        tx.execute("INSERT INTO cash_heads(owner,account,root,id,effective_ms,business_order,order_domain) VALUES (?1,?2,?3,?4,?5,?6,?7)",params![c.owner,c.account,r.root,r.event.id,f.map(|f|f.effective_ms),f.map(|f|f.order),f.map(|f|&f.order_domain)])?;
    }
    Ok(())
}
pub fn read_journal(db: &EncryptedDatabase, c: &AccountContext) -> Result<Journal, JournalError> {
    db.read(|cn| Ok(load(cn, c)))?
}
pub fn rebuild_heads(db: &mut EncryptedDatabase, c: &AccountContext) -> Result<(), JournalError> {
    db.write_domain(|tx| save_heads(tx, c, &load(tx, c)?))
}

/// Local comparison evidence. No identifiers, amounts or source bytes are
/// returned. This digest is not authentication or anonymization for sharing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashStoreAudit {
    pub audit_version: u32,
    pub event_data_version: u32,
    pub replay_version: String,
    pub accounts: u64,
    pub commands: u64,
    pub events: u64,
    pub currency_definitions: u64,
    pub registry_revisions: u64,
    pub identity_catalogs: u64,
    pub instruments: u64,
    pub listing_versions: u64,
    pub mapping_versions: u64,
    pub cash_analyses: u64,
    pub authenticated_principals: u64,
    pub authenticated_owner_bindings: u64,
    pub identity_access_records: u64,
    pub cloud_privacy_records: u64,
    pub ai_frozen_plans: u64,
    pub market_price_observations: u64,
    pub fx_rate_observations: u64,
    pub market_session_observations: u64,
    pub corporate_action_observations: u64,
    pub trade_executions: u64,
    #[serde(default)]
    pub liability_events: u64,
    #[serde(default)]
    pub liability_history_events: u64,
    #[serde(default)]
    pub liability_cash_binding_events: u64,
    #[serde(default)]
    pub trade_cash_binding_events: u64,
    pub position_projection_caches: u64,
    pub trade_cash_effect_views: u64,
    pub declared_cash_balances: u64,
    pub trade_ledger_views: u64,
    pub corporate_action_proposal_caches: u64,
    pub import_sessions: u64,
    pub import_duplicate_reviews: u64,
    pub import_reconciliations: u64,
    pub connector_capabilities: u64,
    pub corporate_action_reviews: u64,
    pub corporate_action_apply_authorizations: u64,
    pub fund_orders: u64,
    pub fund_order_confirmations: u64,
    pub fund_position_projection_caches: u64,
    pub fund_cash_effect_views: u64,
    pub fund_nav_observations: u64,
    pub fund_nav_resolution_caches: u64,
    pub fund_platform_profiles: u64,
    pub fund_statement_snapshots: u64,
    pub fund_reconciliation_caches: u64,
    pub fund_holding_disclosures: u64,
    pub direct_holding_snapshots: u64,
    pub fund_overlap_caches: u64,
    pub research_originals: u64,
    pub research_evidence: u64,
    pub research_candidates: u64,
    pub research_publications: u64,
    pub research_decisions: u64,
    pub research_report_caches: u64,
    pub valuation_candidates: u64,
    pub valuation_publications: u64,
    pub opportunity_observations: u64,
    pub valuation_report_caches: u64,
    pub ai_workflow_tasks: u64,
    pub ai_workflow_attempts: u64,
    pub ai_stage_candidates: u64,
    pub ai_candidate_reviews: u64,
    pub ai_workflow_report_caches: u64,
    pub watch_jobs: u64,
    pub watch_runs: u64,
    pub watch_attempts: u64,
    pub watch_notifications: u64,
    pub watch_report_caches: u64,
    pub import_batches: u64,
    pub import_batch_commits: u64,
    pub import_batch_executions: u64,
    pub import_batch_report_caches: u64,
    pub market_inputs: u64,
    pub market_snapshots: u64,
    pub market_preview_caches: u64,
    pub portfolio_snapshots: u64,
    pub portfolio_report_caches: u64,
    pub strict_return_reports: u64,
    pub strict_return_caches: u64,
    pub action_applications: u64,
    pub action_projection_snapshots: u64,
    pub action_projection_caches: u64,
    pub fx_reporting_contexts: u64,
    pub fx_reporting_snapshots: u64,
    pub fx_reporting_caches: u64,
    pub portfolio_aggregate_snapshots: u64,
    pub portfolio_aggregate_caches: u64,
    pub portfolio_transfer_approvals: u64,
    pub portfolio_return_snapshots: u64,
    pub portfolio_return_caches: u64,
    pub facts_sha256: String,
}

/// All queries share one SQLite read transaction, including foreign-key,
/// account, command and event coverage checks. Derived heads are excluded.
pub fn audit_cash_store(db: &EncryptedDatabase) -> Result<CashStoreAudit, JournalError> {
    db.read(|cn| {
        let snapshot = cn.unchecked_transaction()?;
        let result = audit_snapshot(&snapshot);
        snapshot.commit()?;
        Ok(result)
    })?
}
fn audit_snapshot(cn: &Connection) -> Result<CashStoreAudit, JournalError> {
    if cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(JournalError::Corrupt);
    }
    let mut statement =
        cn.prepare("SELECT owner,account,currency FROM cash_accounts ORDER BY owner,account")?;
    let accounts = statement
        .query_map([], |r| {
            Ok(AccountContext {
                owner: r.get(0)?,
                account: r.get(1)?,
                currency: r.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut digest = Sha256::new();
    // Legacy cash-only stores retain their v2 fingerprint; an installed identity
    // catalog (even empty) changes the mandatory domain contract to v3.
    let identity_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='security_catalogs')",[],|r|r.get(0))?;
    let identities = if identity_installed {
        crate::securities::audit_identities(cn)?
    } else {
        vec![]
    };
    let analysis_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='cash_analysis_requests')",[],|r|r.get(0))?;
    let analyses = if analysis_installed {
        crate::cash_analysis::audit_inputs(cn)?
    } else {
        vec![]
    };
    let local_identity_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='auth_principals')",
        [],
        |r| r.get(0),
    )?;
    let local_identity = if local_identity_installed {
        Some(crate::identity_access::audit_facts(cn)?)
    } else {
        None
    };
    let cloud_privacy_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='cloud_privacy_records')", [], |r| r.get(0))?;
    let cloud_privacy = if cloud_privacy_installed {
        Some(crate::cloud_privacy::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let ai_routing_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ai_frozen_plans')",
        [],
        |r| r.get(0),
    )?;
    let projections_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='position_projection_cache')", [], |r| r.get(0))?;
    let projections = if projections_installed {
        Some(crate::position_projection::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let import_reconciliations_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_reconciliation_cache')", [], |r| r.get(0))?;
    let import_reconciliations = if import_reconciliations_installed {
        Some(crate::import_reconciliation::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let connector_capabilities_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='connector_capability_facts')", [], |r| r.get(0))?;
    let connector_capabilities = if connector_capabilities_installed {
        Some(crate::connector_capabilities::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let corporate_action_reviews_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='corporate_action_review_history')", [], |r| r.get(0))?;
    let corporate_action_reviews = if corporate_action_reviews_installed {
        Some(crate::corporate_action_reviews::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let corporate_action_apply_authorizations_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='corporate_action_apply_authorizations')", [], |r| r.get(0))?;
    let corporate_action_apply_authorizations = if corporate_action_apply_authorizations_installed {
        Some(
            crate::corporate_action_apply_authorizations::audit_facts(cn)
                .map_err(|_| JournalError::Corrupt)?,
        )
    } else {
        None
    };
    let fund_orders_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_orders')",
        [],
        |r| r.get(0),
    )?;
    let fund_orders = if fund_orders_installed {
        Some(crate::fund_orders::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_position_projections_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_position_projection_cache')",
        [],
        |r| r.get(0),
    )?;
    let fund_position_projections = if fund_position_projections_installed {
        Some(crate::fund_position_projection::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_nav_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_nav_observations')", [], |r| r.get(0))?;
    let fund_nav = if fund_nav_installed {
        Some(crate::fund_nav::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_nav_resolution_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_nav_resolution_cache')", [], |r| r.get(0))?;
    let fund_nav_resolutions = if fund_nav_resolution_installed {
        Some(crate::fund_nav::audit_resolution_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_platform_profiles_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_platform_profiles')", [], |r| r.get(0))?;
    let fund_platform_profiles = if fund_platform_profiles_installed {
        Some(crate::fund_platform_profiles::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_statements_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_statement_snapshots')", [], |r| r.get(0))?;
    let fund_statements = if fund_statements_installed {
        Some(crate::fund_statement_snapshots::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_reconciliations_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_reconciliation_cache')", [], |r| r.get(0))?;
    let fund_reconciliations = if fund_reconciliations_installed {
        Some(crate::fund_reconciliation::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let overlap_facts_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_overlap_facts')",[],|r|r.get(0))?;
    let overlap_facts = if overlap_facts_installed {
        Some(crate::fund_overlap::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let overlap_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_overlap_cache')",[],|r|r.get(0))?;
    let overlap_caches = if overlap_caches_installed {
        Some(crate::fund_overlap::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let returns_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='strict_return_reports')",[],|r|r.get(0))?;
    let fx_report_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fx_reporting_contexts')",[],|r|r.get(0))?;
    let portfolio_return_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='portfolio_return_snapshots')",[],|r|r.get(0))?;
    let portfolio_return = if portfolio_return_installed {
        Some(crate::portfolio_returns::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let portfolio_return_cache_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='portfolio_return_cache')",[],|r|r.get(0))?;
    let portfolio_return_cache = if portfolio_return_cache_installed {
        Some(crate::portfolio_returns::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let aggregate_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='portfolio_aggregate_snapshots')",[],|r|r.get(0))?;
    let aggregate = if aggregate_installed {
        Some(crate::portfolio_aggregation::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let aggregate_cache_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='portfolio_aggregate_cache')",[],|r|r.get(0))?;
    let aggregate_cache = if aggregate_cache_installed {
        Some(crate::portfolio_aggregation::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fx_report = if fx_report_installed {
        Some(crate::fx_reporting::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fx_cache_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fx_reporting_cache')",[],|r|r.get(0))?;
    let fx_cache = if fx_cache_installed {
        Some(crate::fx_reporting::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let applied_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='corporate_action_applications')",[],|r|r.get(0))?;
    let applied = if applied_installed {
        Some(crate::action_application::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let action_cache_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='action_projection_cache')",[],|r|r.get(0))?;
    let action_cache = if action_cache_installed {
        Some(crate::action_application::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let returns = if returns_installed {
        Some(crate::strict_returns::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let return_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='strict_return_cache')",[],|r|r.get(0))?;
    let return_caches = if return_caches_installed {
        Some(crate::strict_returns::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let portfolio_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='portfolio_projection_snapshots')",[],|r|r.get(0))?;
    let portfolio = if portfolio_installed {
        Some(crate::portfolio_projection::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let portfolio_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='portfolio_projection_cache')",[],|r|r.get(0))?;
    let portfolio_caches = if portfolio_caches_installed {
        Some(crate::portfolio_projection::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let market_intake_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='market_intake_facts')",[],|r|r.get(0))?;
    let market_intake = if market_intake_installed {
        Some(crate::market_intake::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let market_preview_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='market_intake_preview_cache')",[],|r|r.get(0))?;
    let market_preview = if market_preview_installed {
        Some(crate::market_intake::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let batches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_batch_facts')",[],|r|r.get(0))?;
    let batches = if batches_installed {
        Some(crate::import_batches::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let batch_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_batch_report_cache')",[],|r|r.get(0))?;
    let batch_caches = if batch_caches_installed {
        Some(crate::import_batches::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let watch_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='watch_job_facts')",
        [],
        |r| r.get(0),
    )?;
    let watch = if watch_installed {
        Some(crate::watch_jobs::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let watch_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='watch_job_report_cache')",[],|r|r.get(0))?;
    let watch_caches = if watch_caches_installed {
        Some(crate::watch_jobs::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let workflow_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ai_workflow_facts')",[],|r|r.get(0))?;
    let workflow = if workflow_installed {
        Some(crate::ai_workflow::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let workflow_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ai_workflow_report_cache')",[],|r|r.get(0))?;
    let workflow_caches = if workflow_caches_installed {
        Some(crate::ai_workflow::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let valuation_facts_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='valuation_facts')",
        [],
        |r| r.get(0),
    )?;
    let valuation_facts = if valuation_facts_installed {
        Some(crate::valuation::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let valuation_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='valuation_report_cache')",[],|r|r.get(0))?;
    let valuation_caches = if valuation_caches_installed {
        Some(crate::valuation::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let research_facts_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='research_facts')",
        [],
        |r| r.get(0),
    )?;
    let research_facts = if research_facts_installed {
        Some(crate::research::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let research_caches_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='research_report_cache')",[],|r|r.get(0))?;
    let research_caches = if research_caches_installed {
        Some(crate::research::audit_caches(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fund_cash_effects_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_cash_effect_view_cache')", [], |r| r.get(0))?;
    let fund_cash_effects = if fund_cash_effects_installed {
        Some(crate::fund_cash_effects::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let duplicate_reviews_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_duplicate_review_history')", [], |r| r.get(0))?;
    let duplicate_reviews = if duplicate_reviews_installed {
        Some(crate::import_duplicate_reviews::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let import_sessions_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='import_session_facts')", [], |r| r.get(0))?;
    let import_sessions = if import_sessions_installed {
        Some(crate::import_sessions::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let proposal_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='corporate_action_proposal_cache')", [], |r| r.get(0))?;
    let proposals = if proposal_installed {
        Some(
            crate::corporate_action_proposals::audit_facts(cn)
                .map_err(|_| JournalError::Corrupt)?,
        )
    } else {
        None
    };
    let trade_ledger_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='trade_ledger_view_cache')", [], |r| r.get(0))?;
    let trade_ledger = if trade_ledger_installed {
        Some(crate::trade_ledger::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let declared_balances_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='declared_cash_balances')", [], |r| r.get(0))?;
    let declared_balances = if declared_balances_installed {
        Some(crate::declared_cash_balances::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let trade_cash_effects_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='trade_cash_effect_view_cache')", [], |r| r.get(0))?;
    let trade_cash_effects = if trade_cash_effects_installed {
        Some(crate::trade_cash_effects::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let trades_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='trade_executions')",
        [],
        |r| r.get(0),
    )?;
    let trades = if trades_installed {
        Some(crate::trade_executions::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let corporate_actions_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='corporate_action_observations')", [], |r| r.get(0))?;
    let corporate_actions = if corporate_actions_installed {
        Some(crate::corporate_actions::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let market_sessions_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='market_session_observations')", [], |r| r.get(0))?;
    let market_sessions = if market_sessions_installed {
        Some(crate::market_sessions::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let fx_rates_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fx_rate_observations')", [], |r| r.get(0))?;
    let fx_rates = if fx_rates_installed {
        Some(crate::fx_rates::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let market_prices_installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='market_price_observations')", [], |r| r.get(0))?;
    let market_prices = if market_prices_installed {
        Some(crate::market_prices::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let liabilities_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='liability_events')",
        [],
        |row| row.get(0),
    )?;
    let liabilities = if liabilities_installed {
        Some(crate::liabilities::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let liability_history_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='liability_history_events')",
        [],
        |row| row.get(0),
    )?;
    let liability_history = if liability_history_installed {
        Some(crate::liabilities::audit_history_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let liability_cash_bindings_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='liability_cash_binding_events')",
        [],
        |row| row.get(0),
    )?;
    let liability_cash_bindings = if liability_cash_bindings_installed {
        Some(crate::liability_cash_bindings::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let trade_cash_bindings_installed: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='trade_cash_binding_events')",
        [],
        |row| row.get(0),
    )?;
    let trade_cash_bindings = if trade_cash_bindings_installed {
        Some(crate::trade_cash_bindings::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    let ai_routing = if ai_routing_installed {
        Some(crate::ai_routing::audit_facts(cn).map_err(|_| JournalError::Corrupt)?)
    } else {
        None
    };
    fingerprint_item(
        &mut digest,
        if overlap_caches_installed && trade_cash_bindings_installed {
            b"nanfeng/cash-store-audit/v63"
        } else if overlap_facts_installed && trade_cash_bindings_installed {
            b"nanfeng/cash-store-audit/v62"
        } else if trade_cash_bindings_installed {
            b"nanfeng/cash-store-audit/v61"
        } else if liability_cash_bindings_installed {
            b"nanfeng/cash-store-audit/v60"
        } else if liability_history_installed {
            b"nanfeng/cash-store-audit/v59"
        } else if liabilities_installed {
            b"nanfeng/cash-store-audit/v58"
        } else if portfolio_return_cache_installed {
            b"nanfeng/cash-store-audit/v57"
        } else if portfolio_return_installed {
            b"nanfeng/cash-store-audit/v56"
        } else if aggregate_cache_installed {
            b"nanfeng/cash-store-audit/v55"
        } else if aggregate_installed {
            b"nanfeng/cash-store-audit/v54"
        } else if fx_cache_installed {
            b"nanfeng/cash-store-audit/v53"
        } else if fx_report_installed {
            b"nanfeng/cash-store-audit/v52"
        } else if action_cache_installed {
            b"nanfeng/cash-store-audit/v51"
        } else if applied_installed {
            b"nanfeng/cash-store-audit/v50"
        } else if return_caches_installed {
            b"nanfeng/cash-store-audit/v49"
        } else if returns_installed {
            b"nanfeng/cash-store-audit/v48"
        } else if portfolio_caches_installed {
            b"nanfeng/cash-store-audit/v47"
        } else if portfolio_installed {
            b"nanfeng/cash-store-audit/v46"
        } else if market_preview_installed {
            b"nanfeng/cash-store-audit/v45"
        } else if market_intake_installed {
            b"nanfeng/cash-store-audit/v44"
        } else if batch_caches_installed {
            b"nanfeng/cash-store-audit/v43"
        } else if batches_installed {
            b"nanfeng/cash-store-audit/v42"
        } else if watch_caches_installed {
            b"nanfeng/cash-store-audit/v41"
        } else if watch_installed {
            b"nanfeng/cash-store-audit/v40"
        } else if workflow_caches_installed {
            b"nanfeng/cash-store-audit/v39"
        } else if workflow_installed {
            b"nanfeng/cash-store-audit/v38"
        } else if valuation_caches_installed {
            b"nanfeng/cash-store-audit/v37"
        } else if valuation_facts_installed {
            b"nanfeng/cash-store-audit/v36"
        } else if research_caches_installed {
            b"nanfeng/cash-store-audit/v35"
        } else if research_facts_installed {
            b"nanfeng/cash-store-audit/v34"
        } else if overlap_caches_installed {
            b"nanfeng/cash-store-audit/v33"
        } else if overlap_facts_installed {
            b"nanfeng/cash-store-audit/v32"
        } else if fund_reconciliations_installed {
            b"nanfeng/cash-store-audit/v31"
        } else if fund_statements_installed {
            b"nanfeng/cash-store-audit/v30"
        } else if fund_platform_profiles_installed {
            b"nanfeng/cash-store-audit/v29"
        } else if fund_nav_resolution_installed {
            b"nanfeng/cash-store-audit/v28"
        } else if fund_nav_installed {
            b"nanfeng/cash-store-audit/v27"
        } else if fund_cash_effects_installed {
            b"nanfeng/cash-store-audit/v26"
        } else if fund_position_projections_installed {
            b"nanfeng/cash-store-audit/v25"
        } else if fund_orders_installed {
            b"nanfeng/cash-store-audit/v24"
        } else if corporate_action_apply_authorizations_installed {
            b"nanfeng/cash-store-audit/v23"
        } else if corporate_action_reviews_installed {
            b"nanfeng/cash-store-audit/v22"
        } else if connector_capabilities_installed {
            b"nanfeng/cash-store-audit/v21"
        } else if import_reconciliations_installed {
            b"nanfeng/cash-store-audit/v20"
        } else if duplicate_reviews_installed {
            b"nanfeng/cash-store-audit/v19"
        } else if import_sessions_installed {
            b"nanfeng/cash-store-audit/v18"
        } else if proposal_installed {
            b"nanfeng/cash-store-audit/v17"
        } else if trade_ledger_installed {
            b"nanfeng/cash-store-audit/v16"
        } else if declared_balances_installed {
            b"nanfeng/cash-store-audit/v15"
        } else if trade_cash_effects_installed {
            b"nanfeng/cash-store-audit/v14"
        } else if projections_installed {
            b"nanfeng/cash-store-audit/v13"
        } else if trades_installed {
            b"nanfeng/cash-store-audit/v12"
        } else if corporate_actions_installed {
            b"nanfeng/cash-store-audit/v11"
        } else if market_sessions_installed {
            b"nanfeng/cash-store-audit/v10"
        } else if fx_rates_installed {
            b"nanfeng/cash-store-audit/v9"
        } else if market_prices_installed {
            b"nanfeng/cash-store-audit/v8"
        } else if ai_routing_installed {
            b"nanfeng/cash-store-audit/v7"
        } else if cloud_privacy_installed {
            b"nanfeng/cash-store-audit/v6"
        } else if local_identity_installed {
            b"nanfeng/cash-store-audit/v5"
        } else if analysis_installed {
            b"nanfeng/cash-store-audit/v4"
        } else if identity_installed {
            b"nanfeng/cash-store-audit/v3"
        } else {
            b"nanfeng/cash-store-audit/v2"
        },
    );
    if let Some((_, canonical)) = &trade_cash_bindings {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &liability_cash_bindings {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &liability_history {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &liabilities {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, _, canonical)) = &applied {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, _, canonical)) = &fx_report {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &aggregate {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &aggregate_cache {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, _, canonical)) = &portfolio_return {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &portfolio_return_cache {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &fx_cache {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &action_cache {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &returns {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &return_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &portfolio {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &portfolio_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some(facts) = &market_intake {
        fingerprint_item(&mut digest, &facts.canonical);
    }
    if let Some((_, canonical)) = &market_preview {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some(facts) = &batches {
        fingerprint_item(&mut digest, &facts.canonical);
    }
    if let Some((_, canonical)) = &batch_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some(facts) = &watch {
        fingerprint_item(&mut digest, &facts.canonical);
    }
    if let Some((_, canonical)) = &watch_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some(facts) = &workflow {
        fingerprint_item(&mut digest, &facts.canonical);
    }
    if let Some((_, canonical)) = &workflow_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some(facts) = &valuation_facts {
        fingerprint_item(&mut digest, &facts.canonical);
    }
    if let Some((_, canonical)) = &valuation_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some(facts) = &research_facts {
        fingerprint_item(&mut digest, &facts.canonical);
    }
    if let Some((_, canonical)) = &research_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, _, canonical)) = &overlap_facts {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &overlap_caches {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &fund_reconciliations {
        fingerprint_item(&mut digest, canonical);
    }
    if let Some((_, canonical)) = &fund_statements {
        fingerprint_item(&mut digest, canonical);
    }
    if fund_platform_profiles_installed {
        fingerprint_item(
            &mut digest,
            &fund_platform_profiles
                .as_ref()
                .expect("fund platform profiles")
                .1,
        );
    }
    if fund_nav_resolution_installed {
        fingerprint_item(
            &mut digest,
            &fund_nav_resolutions
                .as_ref()
                .expect("fund nav resolutions")
                .1,
        );
    }
    let classification_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='asset_classification_evidence')",[],|r|r.get(0))?;
    if classification_installed{let facts=crate::account_analysis::classification::audit_facts(cn).map_err(|_|JournalError::Corrupt)?;if facts.0>0{fingerprint_item(&mut digest,&facts.1);}}
    let calendar_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_calendar_evidence')",[],|r|r.get(0))?;
    if calendar_installed {let facts=crate::account_analysis::fund_calendar::audit_facts(cn).map_err(|_|JournalError::Corrupt)?;if facts.0>0{fingerprint_item(&mut digest,&facts.1);}}
    let principal_installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='account_principal_histories')",[],|r|r.get(0))?;
    if principal_installed {let principal=crate::account_analysis::principal_store::audit_facts(cn).map_err(|_|JournalError::Corrupt)?;if principal.0>0{fingerprint_item(&mut digest,&principal.1);}}
    if fund_nav_installed {
        fingerprint_item(&mut digest, &fund_nav.as_ref().expect("fund nav").1);
    }
    if fund_cash_effects_installed {
        fingerprint_item(
            &mut digest,
            &fund_cash_effects
                .as_ref()
                .expect("installed fund cash effects")
                .1,
        );
    }
    if fund_position_projections_installed {
        fingerprint_item(
            &mut digest,
            &fund_position_projections
                .as_ref()
                .expect("installed fund position projections")
                .1,
        );
    }
    if fund_orders_installed {
        fingerprint_item(
            &mut digest,
            &fund_orders
                .as_ref()
                .expect("installed fund orders")
                .canonical,
        );
    }
    if corporate_action_apply_authorizations_installed {
        fingerprint_item(
            &mut digest,
            &corporate_action_apply_authorizations
                .as_ref()
                .expect("installed authorizations")
                .1,
        );
    }
    if corporate_action_reviews_installed {
        fingerprint_item(
            &mut digest,
            &corporate_action_reviews
                .as_ref()
                .expect("installed corporate action reviews")
                .1,
        );
    }
    if connector_capabilities_installed {
        fingerprint_item(
            &mut digest,
            &connector_capabilities
                .as_ref()
                .expect("installed connector capabilities")
                .1,
        );
    }
    if import_reconciliations_installed {
        fingerprint_item(
            &mut digest,
            &import_reconciliations
                .as_ref()
                .expect("installed reconciliation")
                .1,
        );
    }
    if duplicate_reviews_installed {
        fingerprint_item(
            &mut digest,
            &duplicate_reviews
                .as_ref()
                .expect("installed duplicate reviews")
                .1,
        );
    }
    if import_sessions_installed {
        fingerprint_item(
            &mut digest,
            &import_sessions
                .as_ref()
                .expect("installed import sessions")
                .1,
        );
    }
    if proposal_installed {
        fingerprint_item(
            &mut digest,
            &proposals.as_ref().expect("installed proposals").1,
        );
    }
    if trade_ledger_installed {
        fingerprint_item(
            &mut digest,
            &trade_ledger.as_ref().expect("installed trade ledger").1,
        );
    }
    if declared_balances_installed {
        fingerprint_item(
            &mut digest,
            &declared_balances
                .as_ref()
                .expect("installed declared balances")
                .1,
        );
    }
    if trade_cash_effects_installed {
        fingerprint_item(
            &mut digest,
            &trade_cash_effects
                .as_ref()
                .expect("installed trade cash effects")
                .1,
        );
    }
    if projections_installed {
        fingerprint_item(
            &mut digest,
            &projections.as_ref().expect("installed projections").1,
        );
    }
    if trades_installed {
        fingerprint_item(&mut digest, &trades.as_ref().expect("installed trades").1);
    }
    if corporate_actions_installed {
        fingerprint_item(
            &mut digest,
            &corporate_actions
                .as_ref()
                .expect("installed corporate actions")
                .1,
        );
    }
    if market_sessions_installed {
        fingerprint_item(
            &mut digest,
            &market_sessions
                .as_ref()
                .expect("installed market sessions")
                .1,
        );
    }
    if fx_rates_installed {
        fingerprint_item(
            &mut digest,
            &fx_rates.as_ref().expect("installed fx rates").1,
        );
    }
    if market_prices_installed {
        fingerprint_item(
            &mut digest,
            &market_prices.as_ref().expect("installed prices").1,
        );
    }
    if ai_routing_installed {
        fingerprint_item(
            &mut digest,
            &[
                u8::from(cloud_privacy_installed),
                u8::from(local_identity_installed),
                u8::from(analysis_installed),
                u8::from(identity_installed),
            ],
        );
        fingerprint_item(
            &mut digest,
            &ai_routing.as_ref().expect("installed routing facts").1,
        );
    }
    if cloud_privacy_installed {
        fingerprint_item(
            &mut digest,
            &[
                u8::from(local_identity_installed),
                u8::from(analysis_installed),
                u8::from(identity_installed),
            ],
        );
        fingerprint_item(
            &mut digest,
            &cloud_privacy.as_ref().expect("installed privacy facts").1,
        );
    }
    if local_identity_installed {
        fingerprint_item(
            &mut digest,
            &[u8::from(analysis_installed), u8::from(identity_installed)],
        );
        fingerprint_item(
            &mut digest,
            &local_identity
                .as_ref()
                .expect("installed identity facts")
                .canonical,
        );
    }
    if analysis_installed {
        fingerprint_item(&mut digest, &[u8::from(identity_installed)]);
        fingerprint_item(
            &mut digest,
            nanfeng_core::cash_analysis::CASH_ANALYSIS_VERSION.as_bytes(),
        );
        fingerprint_item(&mut digest, &serde_json::to_vec(&analyses)?);
    }
    if identity_installed {
        fingerprint_item(&mut digest, &serde_json::to_vec(&identities)?);
    }
    let registry = crate::accounts::audit_registry(cn)?;
    fingerprint_item(&mut digest, &serde_json::to_vec(&registry)?);
    fingerprint_item(&mut digest, &EVENT_DATA_VERSION.to_be_bytes());
    fingerprint_item(&mut digest, REPLAY_VERSION.as_bytes());
    let mut event_count = 0u64;
    let mut command_count = 0u64;
    for context in &accounts {
        let journal = load(cn, context)?;
        fingerprint_item(&mut digest, b"account");
        fingerprint_item(&mut digest, &serde_json::to_vec(context)?);
        for record in journal.records() {
            fingerprint_item(&mut digest, b"event");
            fingerprint_item(&mut digest, &serde_json::to_vec(record)?);
            let versions: (u32, u32) = cn.query_row(
                "SELECT account_revision,currency_revision FROM cash_events WHERE seq=?1",
                [record.seq],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            fingerprint_item(&mut digest, &serde_json::to_vec(&versions)?);
            event_count = event_count.checked_add(1).ok_or(JournalError::Corrupt)?;
        }
        let mut commands = cn.prepare("SELECT id,command,receipt FROM cash_commands WHERE owner=?1 AND account=?2 ORDER BY id")?;
        let mut rows = commands.query(params![context.owner, context.account])?;
        let mut covered = std::collections::BTreeSet::new();
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let bytes: Vec<u8> = row.get(1)?;
            let receipt_bytes: Vec<u8> = row.get(2)?;
            let command: Command = serde_json::from_slice(&bytes)?;
            let receipt: Receipt = serde_json::from_slice(&receipt_bytes)?;
            command.validate()?;
            if command.id != id
                || &command.context != context
                || serde_json::to_vec(&command)? != bytes
                || serde_json::to_vec(&receipt)? != receipt_bytes
            {
                return Err(JournalError::Corrupt);
            }
            verify_receipt_in_journal(cn, &command, &receipt, &journal)?;
            for seq in &receipt.sequences {
                if !covered.insert(seq.clone()) {
                    return Err(JournalError::Corrupt);
                }
            }
            fingerprint_item(&mut digest, b"command");
            fingerprint_item(&mut digest, &bytes);
            fingerprint_item(&mut digest, &receipt_bytes);
            command_count = command_count.checked_add(1).ok_or(JournalError::Corrupt)?;
        }
        if covered.len() != journal.records().len()
            || journal
                .records()
                .iter()
                .any(|r| !covered.contains(&r.seq.to_string()))
        {
            return Err(JournalError::Corrupt);
        }
    }
    let totals: (i64, i64) = cn.query_row(
        "SELECT (SELECT COUNT(*) FROM cash_commands),(SELECT COUNT(*) FROM cash_events)",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if (u64::try_from(totals.0).ok(), u64::try_from(totals.1).ok())
        != (Some(command_count), Some(event_count))
    {
        return Err(JournalError::Corrupt);
    }
    let settlements =
        crate::fund_settlements::audit_facts(cn).map_err(|_| JournalError::Corrupt)?;
    if !settlements.is_empty() {
        digest.update(b"fund-settlements-v1");
        digest.update(settlements);
    }
    let bindings = source_bindings(cn)?;
    if !bindings.is_empty() {
        digest.update(b"cash-source-bindings-v1");
        digest.update(serde_json::to_vec(&bindings)?);
    }
    Ok(CashStoreAudit {
        audit_version: if trade_cash_bindings_installed {
            61
        } else if liability_cash_bindings_installed {
            60
        } else if liability_history_installed {
            59
        } else if liabilities_installed {
            58
        } else if portfolio_return_cache_installed {
            57
        } else if portfolio_return_installed {
            56
        } else if aggregate_cache_installed {
            55
        } else if aggregate_installed {
            54
        } else if fx_cache_installed {
            53
        } else if fx_report_installed {
            52
        } else if action_cache_installed {
            51
        } else if applied_installed {
            50
        } else if return_caches_installed {
            49
        } else if returns_installed {
            48
        } else if portfolio_caches_installed {
            47
        } else if portfolio_installed {
            46
        } else if market_preview_installed {
            45
        } else if market_intake_installed {
            44
        } else if batch_caches_installed {
            43
        } else if batches_installed {
            42
        } else if watch_caches_installed {
            41
        } else if watch_installed {
            40
        } else if workflow_caches_installed {
            39
        } else if workflow_installed {
            38
        } else if valuation_caches_installed {
            37
        } else if valuation_facts_installed {
            36
        } else if research_caches_installed {
            35
        } else if research_facts_installed {
            34
        } else if overlap_caches_installed {
            33
        } else if overlap_facts_installed {
            32
        } else if fund_reconciliations_installed {
            31
        } else if fund_statements_installed {
            30
        } else if fund_platform_profiles_installed {
            29
        } else if fund_nav_resolution_installed {
            28
        } else if fund_nav_installed {
            27
        } else if fund_cash_effects_installed {
            26
        } else if fund_position_projections_installed {
            25
        } else if fund_orders_installed {
            24
        } else if corporate_action_apply_authorizations_installed {
            23
        } else if corporate_action_reviews_installed {
            22
        } else if connector_capabilities_installed {
            21
        } else if import_reconciliations_installed {
            20
        } else if duplicate_reviews_installed {
            19
        } else if import_sessions_installed {
            18
        } else if proposal_installed {
            17
        } else if trade_ledger_installed {
            16
        } else if declared_balances_installed {
            15
        } else if trade_cash_effects_installed {
            14
        } else if projections_installed {
            13
        } else if trades_installed {
            12
        } else if corporate_actions_installed {
            11
        } else if market_sessions_installed {
            10
        } else if fx_rates_installed {
            9
        } else if market_prices_installed {
            8
        } else if ai_routing_installed {
            7
        } else if cloud_privacy_installed {
            6
        } else if local_identity_installed {
            5
        } else if analysis_installed {
            4
        } else if identity_installed {
            3
        } else {
            2
        },
        event_data_version: EVENT_DATA_VERSION,
        replay_version: REPLAY_VERSION.into(),
        accounts: accounts.len() as u64,
        commands: command_count,
        events: event_count,
        currency_definitions: registry.currencies.len() as u64,
        registry_revisions: (registry.currency_history.len() + registry.account_history.len())
            as u64,
        identity_catalogs: identities.len() as u64,
        instruments: identities.iter().map(|s| s.instruments.len() as u64).sum(),
        listing_versions: identities
            .iter()
            .map(|s| s.listing_versions.len() as u64)
            .sum(),
        mapping_versions: identities
            .iter()
            .map(|s| s.mapping_versions.len() as u64)
            .sum(),
        cash_analyses: analyses.len() as u64,
        authenticated_principals: local_identity.as_ref().map_or(0, |facts| facts.principals),
        authenticated_owner_bindings: local_identity.as_ref().map_or(0, |facts| facts.bindings),
        identity_access_records: local_identity
            .as_ref()
            .map_or(0, |facts| facts.access_records),
        cloud_privacy_records: cloud_privacy.as_ref().map_or(0, |facts| facts.0),
        ai_frozen_plans: ai_routing.as_ref().map_or(0, |facts| facts.0),
        market_price_observations: market_prices.as_ref().map_or(0, |facts| facts.0),
        fx_rate_observations: fx_rates.as_ref().map_or(0, |facts| facts.0),
        market_session_observations: market_sessions.as_ref().map_or(0, |facts| facts.0),
        corporate_action_observations: corporate_actions.as_ref().map_or(0, |facts| facts.0),
        trade_executions: trades.as_ref().map_or(0, |facts| facts.0),
        liability_events: liabilities.as_ref().map_or(0, |facts| facts.0),
        liability_history_events: liability_history.as_ref().map_or(0, |facts| facts.0),
        liability_cash_binding_events: liability_cash_bindings.as_ref().map_or(0, |facts| facts.0),
        trade_cash_binding_events: trade_cash_bindings.as_ref().map_or(0, |facts| facts.0),
        position_projection_caches: projections.as_ref().map_or(0, |facts| facts.0),
        trade_cash_effect_views: trade_cash_effects.as_ref().map_or(0, |facts| facts.0),
        declared_cash_balances: declared_balances.as_ref().map_or(0, |facts| facts.0),
        trade_ledger_views: trade_ledger.as_ref().map_or(0, |facts| facts.0),
        corporate_action_proposal_caches: proposals.as_ref().map_or(0, |facts| facts.0),
        import_sessions: import_sessions.as_ref().map_or(0, |facts| facts.0),
        import_duplicate_reviews: duplicate_reviews.as_ref().map_or(0, |facts| facts.0),
        import_reconciliations: import_reconciliations.as_ref().map_or(0, |facts| facts.0),
        connector_capabilities: connector_capabilities.as_ref().map_or(0, |facts| facts.0),
        corporate_action_reviews: corporate_action_reviews.as_ref().map_or(0, |facts| facts.0),
        corporate_action_apply_authorizations: corporate_action_apply_authorizations
            .as_ref()
            .map_or(0, |facts| facts.0),
        fund_orders: fund_orders.as_ref().map_or(0, |facts| facts.orders),
        fund_order_confirmations: fund_orders.as_ref().map_or(0, |facts| facts.confirmations),
        fund_position_projection_caches: fund_position_projections
            .as_ref()
            .map_or(0, |facts| facts.0),
        fund_cash_effect_views: fund_cash_effects.as_ref().map_or(0, |facts| facts.0),
        fund_nav_observations: fund_nav.as_ref().map_or(0, |facts| facts.0),
        fund_nav_resolution_caches: fund_nav_resolutions.as_ref().map_or(0, |facts| facts.0),
        fund_platform_profiles: fund_platform_profiles.as_ref().map_or(0, |facts| facts.0),
        fund_statement_snapshots: fund_statements.as_ref().map_or(0, |facts| facts.0),
        fund_reconciliation_caches: fund_reconciliations.as_ref().map_or(0, |facts| facts.0),
        fund_holding_disclosures: overlap_facts.as_ref().map_or(0, |f| f.0),
        direct_holding_snapshots: overlap_facts.as_ref().map_or(0, |f| f.1),
        fund_overlap_caches: overlap_caches.as_ref().map_or(0, |f| f.0),
        research_originals: research_facts.as_ref().map_or(0, |f| f.originals),
        research_evidence: research_facts.as_ref().map_or(0, |f| f.evidence),
        research_candidates: research_facts.as_ref().map_or(0, |f| f.candidates),
        research_publications: research_facts.as_ref().map_or(0, |f| f.publications),
        research_decisions: research_facts.as_ref().map_or(0, |f| f.decisions),
        research_report_caches: research_caches.as_ref().map_or(0, |f| f.0),
        valuation_candidates: valuation_facts.as_ref().map_or(0, |f| f.candidates),
        valuation_publications: valuation_facts.as_ref().map_or(0, |f| f.publications),
        opportunity_observations: valuation_facts.as_ref().map_or(0, |f| f.observations),
        valuation_report_caches: valuation_caches.as_ref().map_or(0, |f| f.0),
        ai_workflow_tasks: workflow.as_ref().map_or(0, |f| f.tasks),
        ai_workflow_attempts: workflow.as_ref().map_or(0, |f| f.attempts),
        ai_stage_candidates: workflow.as_ref().map_or(0, |f| f.stage_results),
        ai_candidate_reviews: workflow.as_ref().map_or(0, |f| f.reviews),
        ai_workflow_report_caches: workflow_caches.as_ref().map_or(0, |f| f.0),
        watch_jobs: watch.as_ref().map_or(0, |f| f.jobs),
        watch_runs: watch.as_ref().map_or(0, |f| f.runs),
        watch_attempts: watch.as_ref().map_or(0, |f| f.attempts),
        watch_notifications: watch.as_ref().map_or(0, |f| f.notifications),
        watch_report_caches: watch_caches.as_ref().map_or(0, |f| f.0),
        import_batches: batches.as_ref().map_or(0, |f| f.batches),
        import_batch_commits: batches.as_ref().map_or(0, |f| f.commits),
        import_batch_executions: batches.as_ref().map_or(0, |f| f.imported),
        import_batch_report_caches: batch_caches.as_ref().map_or(0, |f| f.0),
        market_inputs: market_intake.as_ref().map_or(0, |v| v.inputs),
        market_snapshots: market_intake.as_ref().map_or(0, |v| v.snapshots),
        market_preview_caches: market_preview.as_ref().map_or(0, |v| v.0),
        portfolio_snapshots: portfolio.as_ref().map_or(0, |v| v.0),
        portfolio_report_caches: portfolio_caches.as_ref().map_or(0, |v| v.0),
        strict_return_reports: returns.as_ref().map_or(0, |v| v.0),
        strict_return_caches: return_caches.as_ref().map_or(0, |v| v.0),
        action_applications: applied.as_ref().map_or(0, |v| v.0),
        action_projection_snapshots: applied.as_ref().map_or(0, |v| v.1),
        action_projection_caches: action_cache.as_ref().map_or(0, |v| v.0),
        fx_reporting_contexts: fx_report.as_ref().map_or(0, |v| v.0),
        fx_reporting_snapshots: fx_report.as_ref().map_or(0, |v| v.1),
        fx_reporting_caches: fx_cache.as_ref().map_or(0, |v| v.0),
        portfolio_aggregate_snapshots: aggregate.as_ref().map_or(0, |v| v.0),
        portfolio_aggregate_caches: aggregate_cache.as_ref().map_or(0, |v| v.0),
        portfolio_transfer_approvals: portfolio_return.as_ref().map_or(0, |v| v.0),
        portfolio_return_snapshots: portfolio_return.as_ref().map_or(0, |v| v.1),
        portfolio_return_caches: portfolio_return_cache.as_ref().map_or(0, |v| v.0),
        facts_sha256: format!("{:x}", digest.finalize()),
    })
}
fn fingerprint_item(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

#[cfg(test)]
mod audit_tests {
    use super::*;
    use crate::vault::{DatabaseKey, Migration};
    #[test]
    fn audit_uses_a_consistent_read_snapshot_while_another_connection_commits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snapshot.db");
        let key = DatabaseKey::generate().unwrap();
        let mut reader = EncryptedDatabase::create(&path, Some(&key)).unwrap();
        reader
            .migrate(&[
                Migration {
                    version: 1,
                    name: "snapshot",
                    sql: SCHEMA,
                },
                Migration {
                    version: 2,
                    name: "account_registry",
                    sql: crate::accounts::SCHEMA,
                },
            ])
            .unwrap();
        let c = AccountContext {
            owner: format!("{:032x}", 1),
            account: format!("{:032x}", 2),
            currency: "USD".into(),
        };
        crate::accounts::register_currency(&mut reader, &c.owner, "USD", 2, 100).unwrap();
        crate::accounts::set_currency_enabled(&mut reader, &c.owner, "USD", 1, true, 100).unwrap();
        crate::accounts::open_account(&mut reader, &c.owner, &c.account, "USD", 100).unwrap();
        crate::accounts::set_account_state(
            &mut reader,
            &c.owner,
            &c.account,
            1,
            nanfeng_core::accounts::AccountState::Active,
            100,
        )
        .unwrap();
        let before = audit_cash_store(&reader).unwrap();
        let mut writer = EncryptedDatabase::open(&path, Some(&key)).unwrap();
        let during = reader
            .read(|cn| {
                let snapshot = cn.unchecked_transaction()?;
                snapshot.query_row("SELECT COUNT(*) FROM cash_accounts", [], |r| {
                    r.get::<_, i64>(0)
                })?;
                let command = Command {
                    context: c.clone(),
                    id: format!("{:032x}", 3),
                    events: vec![NewEvent {
                        id: format!("{:032x}", 4),
                        evidence: Evidence {
                            source: "snapshot".into(),
                            natural_key: "record".into(),
                            version: "1".into(),
                            raw: vec![0, 255],
                        },
                        action: Action::Record {
                            fact: CashFact {
                                amount: "0.00000001".parse().unwrap(),
                                currency: "USD".into(),
                                effective_ms: 100,
                                order: 1,
                                order_domain: "confirmed".into(),
                            },
                        },
                    }],
                };
                append(&mut writer, &command, || Ok(200)).unwrap();
                let result = audit_snapshot(&snapshot).unwrap();
                snapshot.commit()?;
                Ok(result)
            })
            .unwrap();
        assert_eq!(during, before);
        assert_eq!(audit_cash_store(&reader).unwrap().events, 1);
    }
}

#[cfg(test)]
mod fx_audit_tests {
    use super::*;
    use crate::vault::{DatabaseKey, Migration};
    use nanfeng_core::fx_rates::{FxRateObservation, FxStatus};

    #[test]
    fn installed_fx_facts_upgrade_cash_audit_to_v9() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fx-audit.db");
        let mut database =
            EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([6; 32]))).unwrap();
        database
            .migrate(&[
                Migration {
                    version: 1,
                    name: "events",
                    sql: SCHEMA,
                },
                Migration {
                    version: 2,
                    name: "accounts",
                    sql: crate::accounts::SCHEMA,
                },
                Migration {
                    version: 3,
                    name: "fx",
                    sql: crate::fx_rates::SCHEMA,
                },
            ])
            .unwrap();
        let owner = format!("{:032x}", 1);
        crate::accounts::register_currency(&mut database, &owner, "USD", 2, 100).unwrap();
        crate::accounts::set_currency_enabled(&mut database, &owner, "USD", 1, true, 100).unwrap();
        crate::fx_rates::save(
            &mut database,
            &FxRateObservation {
                id: format!("{:032x}", 2),
                base_currency: "EUR".into(),
                quote_currency: "USD".into(),
                rate: Some("1.2".parse().unwrap()),
                effective_ms: 10,
                recorded_ms: 20,
                source: "fixture".into(),
                semantic_version: "v1".into(),
                status: FxStatus::Official,
            },
        )
        .unwrap();
        let audit = audit_cash_store(&database).unwrap();
        assert_eq!(audit.audit_version, 9);
        assert_eq!(audit.fx_rate_observations, 1);
    }
}

#[cfg(test)]
mod market_session_audit_tests {
    use super::*;
    use crate::vault::{DatabaseKey, Migration};
    #[test]
    fn installed_market_session_schema_upgrades_cash_audit_to_v10() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = EncryptedDatabase::create(
            &directory.path().join("audit.db"),
            Some(&DatabaseKey::from_bytes([5; 32])),
        )
        .unwrap();
        database
            .migrate(&[
                Migration {
                    version: 1,
                    name: "events",
                    sql: SCHEMA,
                },
                Migration {
                    version: 2,
                    name: "accounts",
                    sql: crate::accounts::SCHEMA,
                },
                Migration {
                    version: 3,
                    name: "sessions",
                    sql: crate::market_sessions::SCHEMA,
                },
            ])
            .unwrap();
        let owner = format!("{:032x}", 1);
        crate::accounts::register_currency(&mut database, &owner, "USD", 2, 1).unwrap();
        crate::accounts::set_currency_enabled(&mut database, &owner, "USD", 1, true, 1).unwrap();
        let audit = audit_cash_store(&database).unwrap();
        assert_eq!(
            (audit.audit_version, audit.market_session_observations),
            (10, 0)
        );
    }
}

pub const SOURCE_BINDING_SCHEMA: &str = include_str!("cash_source_bindings.sql");
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashSourceBinding {
    pub context: AccountContext,
    pub source: String,
    pub natural_key: String,
    pub event_id: String,
    pub evidence: Evidence,
    pub recorded_ms: i64,
}
fn bindings_installed(cn: &Connection) -> Result<bool, JournalError> {
    Ok(cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='cash_source_bindings')",[],|r|r.get(0))?)
}
fn validate_binding(cn: &Connection, b: &CashSourceBinding) -> Result<(), JournalError> {
    b.context.validate()?;
    b.evidence.validate()?;
    Evidence {
        source: b.source.clone(),
        natural_key: b.natural_key.clone(),
        version: "binding-v1".into(),
        raw: vec![1],
    }
    .validate()?;
    let j = load(cn, &b.context)?;
    let e = j
        .records()
        .iter()
        .find(|e| e.event.id == b.event_id)
        .ok_or(JournalError::Corrupt)?;
    if e.event.action.fact().is_none()
        || b.recorded_ms < e.recorded_ms
        || b.recorded_ms > 253402300799999
    {
        return Err(JournalError::Corrupt);
    }
    if j.records().iter().any(|r| {
        r.revision == 1
            && r.root_source == b.source
            && r.root_key == b.natural_key
            && r.root != e.root
    }) {
        return Err(JournalError::CommandConflict);
    }
    Ok(())
}
pub(crate) fn source_bindings(cn: &Connection) -> Result<Vec<CashSourceBinding>, JournalError> {
    if !bindings_installed(cn)? {
        return Ok(vec![]);
    }
    let rows=cn.prepare("SELECT owner,account,source,natural_key,event_id,payload,sha256 FROM cash_source_bindings ORDER BY owner,account,source,natural_key")?.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,Vec<u8>>(5)?,r.get::<_,String>(6)?)))?.collect::<Result<Vec<_>,_>>()?;
    rows.into_iter()
        .map(|(owner, account, source, key, event, bytes, h)| {
            let b: CashSourceBinding = serde_json::from_slice(&bytes)?;
            if serde_json::to_vec(&b)? != bytes
                || format!("{:x}", Sha256::digest(&bytes)) != h
                || (
                    b.context.owner.clone(),
                    b.context.account.clone(),
                    b.source.clone(),
                    b.natural_key.clone(),
                    b.event_id.clone(),
                ) != (owner, account, source, key, event)
            {
                return Err(JournalError::Corrupt);
            }
            validate_binding(cn, &b)?;
            Ok(b)
        })
        .collect()
}
pub fn bind_source_tx(tx: &Transaction<'_>, b: &CashSourceBinding) -> Result<(), JournalError> {
    validate_binding(tx, b)?;
    let existing = source_bindings(tx)?;
    if let Some(old) = existing
        .iter()
        .find(|x| x.context == b.context && x.source == b.source && x.natural_key == b.natural_key)
    {
        return if old == b {
            Ok(())
        } else {
            Err(JournalError::CommandConflict)
        };
    }
    crate::accounts::context(tx, &b.context, true)?;
    let j = load(tx, &b.context)?;
    if !j
        .heads_at(i64::MAX)
        .values()
        .any(|r| r.event.id == b.event_id && r.event.action.fact().is_some())
    {
        return Err(JournalError::CommandConflict);
    }
    let bytes = serde_json::to_vec(b)?;
    tx.execute(
        "INSERT INTO cash_source_bindings VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            b.context.owner,
            b.context.account,
            b.source,
            b.natural_key,
            b.event_id,
            bytes,
            format!("{:x}", Sha256::digest(&bytes))
        ],
    )?;
    Ok(())
}
