//! Immutable deposit terms and settlements bound to active confirmed cash roots.
use crate::{
    events,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    events::{AccountContext, Action, Command, Evidence, valid_id},
    term_deposits::{self as core, CashRoot, FundingRevision, MaturityRevision, Projection, Settlement, SettlementAllocationRevision, SettledCashCorrection, Terms},
};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("term_deposits.sql");
pub const MATURITY_REVISION_SCHEMA: &str = include_str!("term_deposit_maturity_revisions.sql");
pub const SETTLEMENT_REVISION_SCHEMA: &str = include_str!("term_deposit_settlement_revisions.sql");
pub const FUNDING_REVISION_SCHEMA: &str = include_str!("term_deposit_funding_revisions.sql");
pub const SETTLED_CASH_CORRECTION_SCHEMA: &str = include_str!("term_deposit_settled_cash_corrections.sql");

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Journal(#[from] events::JournalError),
    #[error(transparent)]
    Domain(#[from] core::DepositError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("存款记录重复、损坏或现金凭证已失效")]
    Invalid,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct DepositView {
    pub terms: Terms,
    pub funding_revisions: Vec<FundingRevision>,
    pub settled_cash_corrections: Vec<SettledCashCorrection>,
    pub maturity_revisions: Vec<MaturityRevision>,
    pub settlement: Option<Settlement>,
    pub settlement_revisions: Vec<SettlementAllocationRevision>,
    pub projection: Projection,
    pub funding_cash: CashRoot,
    pub receipt_cash: Option<CashRoot>,
}

fn load_funding_revisions(
    cn: &Connection, original: &Terms, prefix: i64, known_ms: i64,
) -> Result<(Terms, Vec<FundingRevision>), StoreError> {
    let mut effective = original.clone();
    let mut previous = original.id.clone();
    let mut revisions = Vec::new();
    let mut stmt = cn.prepare("SELECT id,previous_revision,recorded_ms,revision_json,revision_sha256 FROM term_deposit_funding_revisions WHERE deposit_id=?1 AND rowid<=?2 AND recorded_ms<=?3 ORDER BY rowid")?;
    let mut rows = stmt.query(params![original.id, prefix, known_ms])?;
    while let Some(row) = rows.next()? {
        let (id, prior, recorded, bytes, digest): (String, String, i64, Vec<u8>, String) =
            (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
        let revision: FundingRevision = decode(bytes, digest)?;
        if revision.id != id || revision.deposit_id != original.id || revision.previous_revision != prior
            || prior != previous || revision.recorded_ms != recorded || recorded < 0
            || !valid_id(&id) || revision.evidence.validate().is_err()
            || revision.previous_principal != effective.principal
            || revision.previous_opened_ms != effective.opened_ms
            || revision.previous_cash_root != effective.funding_cash_root
            || !revision.principal.is_positive() || revision.opened_ms < 0
            || !valid_id(&revision.funding_cash_root)
            || revisions.last().is_some_and(|last: &FundingRevision| recorded < last.recorded_ms)
        { return Err(StoreError::Invalid); }
        effective.principal = revision.principal;
        effective.opened_ms = revision.opened_ms;
        effective.funding_cash_root = revision.funding_cash_root.clone();
        previous = id;
        revisions.push(revision);
    }
    Ok((effective, revisions))
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn cash_root(
    cn: &Connection,
    context: &AccountContext,
    root: &str,
) -> Result<CashRoot, StoreError> {
    cash_root_at(cn, context, root, i64::MAX, i64::MAX)
}

fn cash_root_at(
    cn: &Connection,
    context: &AccountContext,
    root: &str,
    known_seq: i64,
    known_ms: i64,
) -> Result<CashRoot, StoreError> {
    let journal = events::load(cn, context)?;
    let last_known_seq = journal.records().iter()
        .filter(|row| row.seq <= known_seq && row.recorded_ms <= known_ms)
        .map(|row| row.seq).max().unwrap_or(0);
    let record = journal
        .active_at(last_known_seq)
        .map_err(|_| StoreError::Invalid)?
        .into_iter()
        .find(|row| row.root == root)
        .ok_or(StoreError::Invalid)?;
    let fact = record.event.action.fact().ok_or(StoreError::Invalid)?;
    Ok(CashRoot {
        id: root.to_owned(),
        context: context.clone(),
        amount: fact.amount,
        effective_ms: fact.effective_ms,
        active: true,
    })
}

fn decode<T: serde::de::DeserializeOwned>(bytes: Vec<u8>, digest: String) -> Result<T, StoreError> {
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    Ok(serde_json::from_slice(&bytes)?)
}

fn load_terms(cn: &Connection, id: &str) -> Result<Terms, StoreError> {
    let (bytes, digest): (Vec<u8>, String) = cn.query_row(
        "SELECT terms_json,terms_sha256 FROM term_deposit_terms WHERE id=?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let terms: Terms = decode(bytes, digest)?;
    if terms.id != id {
        return Err(StoreError::Invalid);
    }
    Ok(terms)
}

fn load_settlement(cn: &Connection, id: &str, prefix: i64) -> Result<Option<Settlement>, StoreError> {
    let row: Option<(Vec<u8>, String)> = cn.query_row(
        "SELECT settlement_json,settlement_sha256 FROM term_deposit_settlements WHERE deposit_id=?1 AND rowid<=?2",
        params![id,prefix], |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional()?;
    row.map(|(bytes, digest)| {
        let settlement: Settlement = decode(bytes, digest)?;
        if settlement.deposit_id != id {
            return Err(StoreError::Invalid);
        }
        Ok(settlement)
    })
    .transpose()
}

fn load_maturity_revisions(
    cn: &Connection,
    terms: &Terms,
    prefix: i64,
    known_ms: i64,
) -> Result<(Terms, Vec<MaturityRevision>), StoreError> {
    let mut effective = terms.clone();
    let mut previous = terms.id.clone();
    let mut revisions = Vec::new();
    let mut stmt = cn.prepare("SELECT id,previous_revision,maturity_ms,recorded_ms,revision_json,revision_sha256 FROM term_deposit_maturity_revisions WHERE deposit_id=?1 AND rowid<=?2 AND recorded_ms<=?3 ORDER BY rowid")?;
    let mut rows = stmt.query(params![terms.id, prefix, known_ms])?;
    while let Some(row) = rows.next()? {
        let (id, prior, maturity, recorded, bytes, digest): (String, String, i64, i64, Vec<u8>, String) =
            (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?);
        let revision: MaturityRevision = decode(bytes, digest)?;
        if revision.id != id || revision.deposit_id != terms.id || revision.previous_revision != prior
            || revision.previous_revision != previous || revision.previous_maturity_ms != effective.maturity_ms
            || revision.maturity_ms != maturity || revision.recorded_ms != recorded
            || !valid_id(&revision.id) || revision.evidence.validate().is_err()
            || revision.maturity_ms <= terms.opened_ms || revision.maturity_ms > 253_402_300_799_999
            || revision.recorded_ms < 0
            || revisions.last().is_some_and(|last: &MaturityRevision| revision.recorded_ms < last.recorded_ms)
        { return Err(StoreError::Invalid); }
        effective.maturity_ms = revision.maturity_ms;
        previous = revision.id.clone();
        revisions.push(revision);
    }
    Ok((effective, revisions))
}

fn net_allocation(interest: nanfeng_core::decimal::DecimalValue, tax: nanfeng_core::decimal::DecimalValue,
    penalty: nanfeng_core::decimal::DecimalValue) -> Result<nanfeng_core::decimal::DecimalValue, StoreError> {
    interest.checked_sub_exact(tax).and_then(|value| value.checked_sub_exact(penalty))
        .map_err(|_| StoreError::Invalid)
}

fn load_settlement_revisions(
    cn: &Connection, original: &Settlement, prefix: i64, known_ms: i64,
) -> Result<(Settlement, Vec<SettlementAllocationRevision>), StoreError> {
    let mut effective = original.clone();
    let mut previous = original.id.clone();
    let original_net = net_allocation(original.interest, original.tax, original.penalty)?;
    let zero = "0".parse().expect("static decimal");
    let mut revisions = Vec::new();
    let mut stmt = cn.prepare("SELECT id,previous_revision,recorded_ms,revision_json,revision_sha256 FROM term_deposit_settlement_revisions WHERE deposit_id=?1 AND rowid<=?2 AND recorded_ms<=?3 ORDER BY rowid")?;
    let mut rows = stmt.query(params![original.deposit_id, prefix, known_ms])?;
    while let Some(row) = rows.next()? {
        let (id, prior, recorded, bytes, digest): (String, String, i64, Vec<u8>, String) =
            (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
        let revision: SettlementAllocationRevision = decode(bytes, digest)?;
        if revision.id != id || revision.deposit_id != original.deposit_id
            || revision.previous_revision != prior || prior != previous
            || revision.recorded_ms != recorded || revision.recorded_ms < original.settled_ms
            || !valid_id(&revision.id) || revision.evidence.validate().is_err()
            || revision.previous_interest != effective.interest || revision.previous_tax != effective.tax
            || revision.previous_penalty != effective.penalty
            || [revision.interest, revision.tax, revision.penalty].iter().any(|value| !value.is_positive() && *value != zero)
            || net_allocation(revision.interest, revision.tax, revision.penalty)? != original_net
            || revisions.last().is_some_and(|last: &SettlementAllocationRevision| revision.recorded_ms < last.recorded_ms)
        { return Err(StoreError::Invalid); }
        effective.interest = revision.interest;
        effective.tax = revision.tax;
        effective.penalty = revision.penalty;
        previous = revision.id.clone();
        revisions.push(revision);
    }
    Ok((effective, revisions))
}

fn load_settled_cash_corrections(
    cn: &Connection, terms: &Terms, settlement: &Settlement, prefix: i64, known_ms: i64,
) -> Result<(Terms, Settlement, Vec<SettledCashCorrection>), StoreError> {
    let mut effective_terms = terms.clone();
    let mut effective_settlement = settlement.clone();
    let mut previous = settlement.id.clone();
    let mut history = Vec::new();
    let mut stmt = cn.prepare("SELECT id,previous_revision,recorded_ms,correction_json,correction_sha256 FROM term_deposit_settled_cash_corrections WHERE deposit_id=?1 AND rowid<=?2 AND recorded_ms<=?3 ORDER BY rowid")?;
    let mut rows = stmt.query(params![terms.id, prefix, known_ms])?;
    while let Some(row) = rows.next()? {
        let (id, prior, recorded, bytes, digest): (String, String, i64, Vec<u8>, String) =
            (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
        let correction: SettledCashCorrection = decode(bytes, digest)?;
        if correction.id != id || correction.deposit_id != terms.id || correction.previous_revision != prior
            || prior != previous || correction.recorded_ms != recorded || recorded < 0
            || !valid_id(&id) || correction.evidence.validate().is_err()
            || correction.previous_principal != effective_terms.principal
            || correction.previous_opened_ms != effective_terms.opened_ms
            || correction.previous_funding_cash_root != effective_terms.funding_cash_root
            || correction.previous_settled_ms != effective_settlement.settled_ms
            || correction.previous_receipt_cash_root != effective_settlement.receipt_cash_root
            || !correction.principal.is_positive() || correction.opened_ms < 0 || correction.settled_ms < 0
            || correction.settled_ms > correction.recorded_ms
            || !valid_id(&correction.funding_cash_root) || !valid_id(&correction.receipt_cash_root)
            || correction.funding_cash_root == correction.receipt_cash_root
            || history.last().is_some_and(|last: &SettledCashCorrection| recorded < last.recorded_ms)
        { return Err(StoreError::Invalid); }
        effective_terms.principal = correction.principal;
        effective_terms.opened_ms = correction.opened_ms;
        effective_terms.funding_cash_root = correction.funding_cash_root.clone();
        effective_settlement.settled_ms = correction.settled_ms;
        effective_settlement.receipt_cash_root = correction.receipt_cash_root.clone();
        previous = id;
        history.push(correction);
    }
    Ok((effective_terms, effective_settlement, history))
}

pub fn open(db: &mut EncryptedDatabase, terms: &Terms) -> Result<DepositView, StoreError> {
    db.write_domain(|tx| {
        let funding = cash_root(tx, &terms.context, &terms.funding_cash_root)?;
        let projection = core::project(terms, &funding, None, None, terms.opened_ms)?;
        let bytes = serde_json::to_vec(terms)?;
        tx.execute("INSERT INTO term_deposit_terms(id,owner,account,currency,opened_ms,maturity_ms,funding_cash_root,terms_json,terms_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![terms.id,terms.context.owner,terms.context.account,terms.context.currency,terms.opened_ms,terms.maturity_ms,terms.funding_cash_root,bytes,hash(&bytes)])?;
        Ok(DepositView { terms: terms.clone(), funding_revisions: vec![], settled_cash_corrections: vec![], maturity_revisions: vec![], settlement: None, settlement_revisions: vec![], projection, funding_cash: funding, receipt_cash: None })
    })
}

pub fn funding_revision(db: &EncryptedDatabase, id: &str) -> Result<Option<FundingRevision>, StoreError> {
    db.read_domain(|cn| {
        let row: Option<(Vec<u8>, String)> = cn.query_row(
            "SELECT revision_json,revision_sha256 FROM term_deposit_funding_revisions WHERE id=?1",
            [id], |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?;
        row.map(|(bytes, digest)| decode(bytes, digest)).transpose()
    })
}

pub fn settled_cash_correction(db: &EncryptedDatabase, id: &str) -> Result<Option<SettledCashCorrection>, StoreError> {
    db.read_domain(|cn| {
        let row: Option<(Vec<u8>, String)> = cn.query_row(
            "SELECT correction_json,correction_sha256 FROM term_deposit_settled_cash_corrections WHERE id=?1",
            [id], |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?;
        row.map(|(bytes, digest)| decode(bytes, digest)).transpose()
    })
}

/// The four cash journal events and the immutable deposit correction share one transaction.
pub fn correct_settled_cash(
    db: &mut EncryptedDatabase, correction: &SettledCashCorrection, command: &Command,
    manual_source: &str,
) -> Result<(), StoreError> {
    correct_settled_cash_with_sources(db, correction, command,
        [(manual_source, manual_source, manual_source); 2])
}

pub fn correct_settled_cash_with_sources(
    db: &mut EncryptedDatabase, correction: &SettledCashCorrection, command: &Command,
    sources: [(&str, &str, &str); 2],
) -> Result<(), StoreError> {
    db.write_domain(|tx| {
        if !valid_id(&correction.id) || !valid_id(&correction.deposit_id)
            || command.id != correction.id || command.events.len() != 4
            || correction.recorded_ms < 0 || correction.evidence.validate().is_err()
            || !correction.principal.is_positive() || correction.opened_ms < 0
            || correction.settled_ms < correction.opened_ms || correction.settled_ms > correction.recorded_ms
            || !sources.iter().any(|source| source.2 == crate::financial_files::ACTIVITY_CASH_SOURCE)
                && correction.previous_principal == correction.principal
                && correction.previous_opened_ms == correction.opened_ms
                && correction.previous_settled_ms == correction.settled_ms
        { return Err(StoreError::Invalid); }
        let original = load_terms(tx, &correction.deposit_id)?;
        if original.context != command.context { return Err(StoreError::Invalid); }
        let (terms, _) = load_funding_revisions(tx, &original, i64::MAX, i64::MAX)?;
        let (terms, _) = load_maturity_revisions(tx, &terms, i64::MAX, i64::MAX)?;
        let original_end = load_settlement(tx, &correction.deposit_id, i64::MAX)?.ok_or(StoreError::Invalid)?;
        let (end, _) = load_settlement_revisions(tx, &original_end, i64::MAX, i64::MAX)?;
        let (terms, end, prior) = load_settled_cash_corrections(tx, &terms, &end, i64::MAX, i64::MAX)?;
        let expected = prior.last().map_or(original_end.id.as_str(), |r| r.id.as_str());
        if correction.previous_revision != expected || correction.previous_principal != terms.principal
            || correction.previous_opened_ms != terms.opened_ms
            || correction.previous_funding_cash_root != terms.funding_cash_root
            || correction.previous_settled_ms != end.settled_ms
            || correction.previous_receipt_cash_root != end.receipt_cash_root
            || prior.last().is_some_and(|r| correction.recorded_ms < r.recorded_ms)
            || !valid_id(&correction.funding_cash_root) || !valid_id(&correction.receipt_cash_root)
            || correction.funding_cash_root == correction.receipt_cash_root
        { return Err(StoreError::Invalid); }
        let journal = events::load(tx, &command.context)?;
        let active = journal.active_at(journal.records().last().map_or(0, |r| r.seq))
            .map_err(|_| StoreError::Invalid)?;
        for (index, (root, reverse)) in [(&terms.funding_cash_root, &command.events[0]), (&end.receipt_cash_root, &command.events[1])].into_iter().enumerate() {
            let old = active.iter().find(|r| &r.root == root).ok_or(StoreError::Invalid)?;
            if old.event.id != *root || old.event.evidence.source != sources[index].0
                || !matches!(old.event.action, Action::Record { .. })
                || reverse.evidence.source != sources[index].1
                || !matches!(&reverse.action, Action::Reverse { target, .. } if target == root)
            { return Err(StoreError::Invalid); }
        }
        let zero: nanfeng_core::decimal::DecimalValue = "0".parse().expect("static decimal");
        let net = end.interest.checked_sub_exact(end.tax).map_err(|_| StoreError::Invalid)?
            .checked_sub_exact(end.penalty).map_err(|_| StoreError::Invalid)?;
        let receipt_amount = correction.principal.checked_add_exact(net).map_err(|_| StoreError::Invalid)?;
        for (index, (event, root, amount, effective_ms)) in [
            (&command.events[2], &correction.funding_cash_root, zero.checked_sub_exact(correction.principal).map_err(|_| StoreError::Invalid)?, correction.opened_ms),
            (&command.events[3], &correction.receipt_cash_root, receipt_amount, correction.settled_ms),
        ].into_iter().enumerate() {
            let Action::Record { fact } = &event.action else { return Err(StoreError::Invalid); };
            if &event.id != root || event.evidence.source != sources[index].2
                || fact.amount != amount || fact.effective_ms != effective_ms
                || fact.currency != command.context.currency || fact.order_domain != sources[index].2
            { return Err(StoreError::Invalid); }
        }
        let mut updated_terms = terms;
        updated_terms.principal = correction.principal;
        updated_terms.opened_ms = correction.opened_ms;
        updated_terms.funding_cash_root = correction.funding_cash_root.clone();
        let mut updated_end = end;
        updated_end.settled_ms = correction.settled_ms;
        updated_end.receipt_cash_root = correction.receipt_cash_root.clone();
        events::append_tx(tx, command, || Ok(correction.recorded_ms))?;
        let funding = cash_root(tx, &command.context, &correction.funding_cash_root)?;
        let receipt = cash_root(tx, &command.context, &correction.receipt_cash_root)?;
        core::project(&updated_terms, &funding, Some(&updated_end), Some(&receipt), correction.recorded_ms)?;
        let bytes = serde_json::to_vec(correction)?;
        tx.execute("INSERT INTO term_deposit_settled_cash_corrections(id,deposit_id,previous_revision,recorded_ms,correction_json,correction_sha256) VALUES(?1,?2,?3,?4,?5,?6)",
            params![correction.id,correction.deposit_id,correction.previous_revision,correction.recorded_ms,bytes,hash(&bytes)])?;
        Ok(())
    })
}

/// Cash ownership remains in events; both cash facts and the funding revision commit together.
pub fn correct_funding(
    db: &mut EncryptedDatabase, revision: &FundingRevision, command: &Command,
    manual_source: &str,
) -> Result<(), StoreError> {
    correct_funding_with_sources(db, revision, command, manual_source, manual_source, manual_source)
}

pub fn correct_imported_funding(
    db: &mut EncryptedDatabase, revision: &FundingRevision, command: &Command,
    imported_source: &str, reversal_source: &str,
) -> Result<(), StoreError> {
    correct_funding_with_sources(db, revision, command, imported_source, reversal_source, imported_source)
}

fn correct_funding_with_sources(
    db: &mut EncryptedDatabase, revision: &FundingRevision, command: &Command,
    old_source: &str, reversal_source: &str, replacement_source: &str,
) -> Result<(), StoreError> {
    db.write_domain(|tx| {
        if !valid_id(&revision.id) || !valid_id(&revision.deposit_id)
            || command.id != revision.id || command.events.len() != 2
            || revision.recorded_ms < 0 || revision.evidence.validate().is_err()
            || !revision.principal.is_positive() || revision.opened_ms < 0
            || revision.previous_principal == revision.principal && revision.previous_opened_ms == revision.opened_ms
            || load_settlement(tx, &revision.deposit_id, i64::MAX)?.is_some()
        { return Err(StoreError::Invalid); }
        let original = load_terms(tx, &revision.deposit_id)?;
        if original.context != command.context { return Err(StoreError::Invalid); }
        let (terms, prior_revisions) = load_funding_revisions(tx, &original, i64::MAX, i64::MAX)?;
        let expected = prior_revisions.last().map_or(original.id.as_str(), |row| row.id.as_str());
        if revision.previous_revision != expected || revision.previous_principal != terms.principal
            || revision.previous_opened_ms != terms.opened_ms
            || revision.previous_cash_root != terms.funding_cash_root
            || prior_revisions.last().is_some_and(|row| revision.recorded_ms < row.recorded_ms)
        { return Err(StoreError::Invalid); }
        let (mut updated, _) = load_maturity_revisions(tx, &terms, i64::MAX, i64::MAX)?;
        updated.principal = revision.principal;
        updated.opened_ms = revision.opened_ms;
        updated.funding_cash_root = revision.funding_cash_root.clone();
        let journal = events::load(tx, &command.context)?;
        let active = journal.active_at(journal.records().last().map_or(0, |row| row.seq))
            .map_err(|_| StoreError::Invalid)?;
        let old = active.into_iter().find(|row| row.root == terms.funding_cash_root).ok_or(StoreError::Invalid)?;
        if old.event.evidence.source != old_source || !matches!(old.event.action, Action::Record { .. })
            || old.event.id != terms.funding_cash_root
        { return Err(StoreError::Invalid); }
        let reverse = &command.events[0];
        let replacement = &command.events[1];
        if !matches!(&reverse.action, Action::Reverse { target, .. } if target == &old.event.id)
            || reverse.evidence.source != reversal_source || replacement.evidence.source != replacement_source
            || replacement.id != revision.funding_cash_root
        { return Err(StoreError::Invalid); }
        let Action::Record { fact } = &replacement.action else { return Err(StoreError::Invalid); };
        let zero: nanfeng_core::decimal::DecimalValue = "0".parse().expect("static decimal");
        if fact.amount != zero.checked_sub_exact(revision.principal).map_err(|_| StoreError::Invalid)?
            || fact.effective_ms != revision.opened_ms || fact.currency != command.context.currency
            || fact.order_domain != replacement_source
        { return Err(StoreError::Invalid); }
        events::append_tx(tx, command, || Ok(revision.recorded_ms))?;
        let funding = cash_root(tx, &command.context, &revision.funding_cash_root)?;
        core::project(&updated, &funding, None, None, revision.recorded_ms.max(updated.opened_ms))?;
        let bytes = serde_json::to_vec(revision)?;
        tx.execute("INSERT INTO term_deposit_funding_revisions(id,deposit_id,previous_revision,recorded_ms,revision_json,revision_sha256) VALUES(?1,?2,?3,?4,?5,?6)",
            params![revision.id,revision.deposit_id,revision.previous_revision,revision.recorded_ms,bytes,hash(&bytes)])?;
        Ok(())
    })
}

/// Append a reviewed contract-date correction without changing the cash-funded principal.
pub fn revise_maturity(
    db: &mut EncryptedDatabase,
    context: &AccountContext,
    deposit_id: &str,
    expected_revision: &str,
    revision_id: &str,
    maturity_ms: i64,
    recorded_ms: i64,
    evidence: Evidence,
) -> Result<DepositView, StoreError> {
    db.write_domain(|tx| {
        if !valid_id(deposit_id) || !valid_id(expected_revision) || !valid_id(revision_id)
            || maturity_ms < 0 || recorded_ms < 0 || evidence.validate().is_err()
        { return Err(StoreError::Invalid); }
        let original = load_terms(tx, deposit_id)?;
        if &original.context != context { return Err(StoreError::Invalid); }
        let (terms, funding_revisions) = load_funding_revisions(tx, &original, i64::MAX, i64::MAX)?;
        let (mut terms, revisions) = load_maturity_revisions(tx, &terms, i64::MAX, i64::MAX)?;
        let current = revisions.last().map_or(original.id.as_str(), |row| row.id.as_str());
        if current != expected_revision || terms.maturity_ms == maturity_ms
            || revisions.last().is_some_and(|row| recorded_ms < row.recorded_ms)
            || load_settlement(tx, deposit_id, i64::MAX)?.is_some()
        { return Err(StoreError::Invalid); }
        let previous_maturity_ms = terms.maturity_ms;
        terms.maturity_ms = maturity_ms;
        let funding = cash_root(tx, context, &terms.funding_cash_root)?;
        let projection = core::project(&terms, &funding, None, None, recorded_ms.max(terms.opened_ms))?;
        let revision = MaturityRevision {
            id: revision_id.into(), deposit_id: deposit_id.into(), previous_revision: expected_revision.into(),
            previous_maturity_ms, maturity_ms, recorded_ms, evidence,
        };
        let bytes = serde_json::to_vec(&revision)?;
        tx.execute("INSERT INTO term_deposit_maturity_revisions(id,deposit_id,previous_revision,maturity_ms,recorded_ms,revision_json,revision_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![revision.id,deposit_id,expected_revision,maturity_ms,recorded_ms,bytes,hash(&bytes)])?;
        let mut history = revisions;
        history.push(revision);
        Ok(DepositView { terms, funding_revisions, settled_cash_corrections: vec![], maturity_revisions: history, settlement: None, settlement_revisions: vec![], projection, funding_cash: funding, receipt_cash: None })
    })
}

pub fn settle(
    db: &mut EncryptedDatabase,
    context: &AccountContext,
    settlement: &Settlement,
) -> Result<DepositView, StoreError> {
    db.write_domain(|tx| {
        let original = load_terms(tx, &settlement.deposit_id)?;
        let (terms, funding_revisions) = load_funding_revisions(tx, &original, i64::MAX, i64::MAX)?;
        let (terms, maturity_revisions) = load_maturity_revisions(tx, &terms, i64::MAX, i64::MAX)?;
        if &terms.context != context { return Err(StoreError::Invalid); }
        let funding = cash_root(tx, &terms.context, &terms.funding_cash_root)?;
        let receipt = cash_root(tx, &terms.context, &settlement.receipt_cash_root)?;
        let projection = core::project(&terms, &funding, Some(settlement), Some(&receipt), settlement.settled_ms)?;
        let bytes = serde_json::to_vec(settlement)?;
        tx.execute("INSERT INTO term_deposit_settlements(id,deposit_id,receipt_cash_root,settled_ms,settlement_json,settlement_sha256) VALUES(?1,?2,?3,?4,?5,?6)",
            params![settlement.id,settlement.deposit_id,settlement.receipt_cash_root,settlement.settled_ms,bytes,hash(&bytes)])?;
        Ok(DepositView { terms, funding_revisions, settled_cash_corrections: vec![], maturity_revisions, settlement: Some(settlement.clone()), settlement_revisions: vec![], projection, funding_cash: funding, receipt_cash: Some(receipt) })
    })
}

/// Correct allocation components against the same confirmed receipt; never write another cash fact.
pub fn revise_allocation(
    db: &mut EncryptedDatabase, context: &AccountContext, deposit_id: &str,
    expected_revision: &str, revision_id: &str,
    interest: nanfeng_core::decimal::DecimalValue, tax: nanfeng_core::decimal::DecimalValue,
    penalty: nanfeng_core::decimal::DecimalValue, recorded_ms: i64, evidence: Evidence,
) -> Result<DepositView, StoreError> {
    db.write_domain(|tx| {
        if !valid_id(deposit_id) || !valid_id(expected_revision) || !valid_id(revision_id)
            || recorded_ms < 0 || evidence.validate().is_err()
        { return Err(StoreError::Invalid); }
        let original_terms = load_terms(tx, deposit_id)?;
        if &original_terms.context != context { return Err(StoreError::Invalid); }
        let (terms, funding_revisions) = load_funding_revisions(tx, &original_terms, i64::MAX, i64::MAX)?;
        let (terms, maturity_revisions) = load_maturity_revisions(tx, &terms, i64::MAX, i64::MAX)?;
        let original = load_settlement(tx, deposit_id, i64::MAX)?.ok_or(StoreError::Invalid)?;
        let (settlement, revisions) = load_settlement_revisions(tx, &original, i64::MAX, i64::MAX)?;
        let (terms, mut settlement, settled_cash_corrections) =
            load_settled_cash_corrections(tx, &terms, &settlement, i64::MAX, i64::MAX)?;
        let current = revisions.last().map_or(original.id.as_str(), |row| row.id.as_str());
        if current != expected_revision || recorded_ms < settlement.settled_ms
            || revisions.last().is_some_and(|row| recorded_ms < row.recorded_ms)
            || (settlement.interest == interest && settlement.tax == tax && settlement.penalty == penalty)
        { return Err(StoreError::Invalid); }
        let (previous_interest, previous_tax, previous_penalty) =
            (settlement.interest, settlement.tax, settlement.penalty);
        settlement.interest = interest;
        settlement.tax = tax;
        settlement.penalty = penalty;
        let funding = cash_root(tx, context, &terms.funding_cash_root)?;
        let receipt = cash_root(tx, context, &settlement.receipt_cash_root)?;
        let projection = core::project(&terms, &funding, Some(&settlement), Some(&receipt), recorded_ms)?;
        let revision = SettlementAllocationRevision {
            id: revision_id.into(), deposit_id: deposit_id.into(), previous_revision: expected_revision.into(),
            previous_interest, previous_tax, previous_penalty, interest, tax, penalty, recorded_ms, evidence,
        };
        let bytes = serde_json::to_vec(&revision)?;
        tx.execute("INSERT INTO term_deposit_settlement_revisions(id,deposit_id,previous_revision,recorded_ms,revision_json,revision_sha256) VALUES(?1,?2,?3,?4,?5,?6)",
            params![revision.id,deposit_id,expected_revision,recorded_ms,bytes,hash(&bytes)])?;
        let mut history = revisions;
        history.push(revision);
        Ok(DepositView { terms, funding_revisions, settled_cash_corrections, maturity_revisions, settlement: Some(settlement), settlement_revisions: history,
            projection, funding_cash: funding, receipt_cash: Some(receipt) })
    })
}

pub fn view(
    db: &EncryptedDatabase,
    context: &AccountContext,
    as_of_ms: i64,
) -> Result<Vec<DepositView>, StoreError> {
    view_at(db, context, as_of_ms, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX)
}

/// Rebuild from immutable database/cash prefixes; no future cash revision or settlement leaks in.
pub fn view_at(
    db: &EncryptedDatabase,
    context: &AccountContext,
    as_of_ms: i64,
    known_ms: i64,
    terms_prefix: i64,
    settlements_prefix: i64,
    revisions_prefix: i64,
    settlement_revisions_prefix: i64,
    funding_revisions_prefix: i64,
    settled_cash_corrections_prefix: i64,
    cash_seq: i64,
) -> Result<Vec<DepositView>, StoreError> {
    if terms_prefix == 0 { return Ok(vec![]); }
    db.read_domain(|cn| {
        let mut stmt = cn.prepare("SELECT id FROM term_deposit_terms WHERE owner=?1 AND account=?2 AND currency=?3 AND rowid<=?4 ORDER BY id")?;
        let ids = stmt.query_map(params![context.owner,context.account,context.currency,terms_prefix], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(ids.into_iter().map(|id| {
            let original = load_terms(cn, &id)?;
            let (terms, funding_revisions) = load_funding_revisions(cn, &original, funding_revisions_prefix, known_ms)?;
            let (terms, maturity_revisions) = load_maturity_revisions(cn, &terms, revisions_prefix, known_ms)?;
            if terms.context != *context { return Err(StoreError::Invalid); }
            let original_settlement = load_settlement(cn, &id, settlements_prefix)?;
            let (settlement, settlement_revisions) = match original_settlement {
                Some(original) => {
                    let (effective, history) = load_settlement_revisions(cn, &original, settlement_revisions_prefix, known_ms)?;
                    (Some(effective), history)
                }
                None => (None, vec![]),
            };
            let (terms, settlement, settled_cash_corrections) = match settlement {
                Some(value) => {
                    let (terms, settlement, history) = load_settled_cash_corrections(
                        cn, &terms, &value, settled_cash_corrections_prefix, known_ms)?;
                    (terms, Some(settlement), history)
                }
                None => (terms, None, vec![]),
            };
            if terms.opened_ms > as_of_ms { return Ok(None); }
            let settlement = settlement.filter(|item| item.settled_ms <= as_of_ms);
            let funding = cash_root_at(cn, context, &terms.funding_cash_root, cash_seq, known_ms)?;
            let receipt = settlement.as_ref().map(|s| cash_root_at(cn, context, &s.receipt_cash_root, cash_seq, known_ms)).transpose()?;
            let projection = core::project(&terms, &funding, settlement.as_ref(), receipt.as_ref(), as_of_ms)?;
            Ok(Some(DepositView { terms, funding_revisions, settled_cash_corrections, maturity_revisions, settlement, settlement_revisions, projection, funding_cash: funding, receipt_cash: receipt }))
        }).collect::<Result<Vec<_>, StoreError>>()?.into_iter().flatten().collect())
    })
}
