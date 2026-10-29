//! One Human application write path; no synthetic trades or cash postings.
use crate::{
    accounts, corporate_actions, events, fx_reporting, securities, trade_executions,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    action_application::{self as core, *},
    events::AccountContext,
    identity::valid_id,
    portfolio_projection::{CostStatus, ProjectionActor},
    research::{bytes_hash, fingerprint},
    securities::InstrumentKind,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const FACT_SCHEMA: &str = include_str!("action_application_facts.sql");
pub const CACHE_SCHEMA: &str = include_str!("action_application_cache.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] ActionError),
    #[error("action source, permission, snapshot or cache mismatch")]
    Invalid,
}
type Result<T> = std::result::Result<T, StoreError>;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    trades: i64,
    observations: i64,
    records: i64,
}
/// Immutable financial-read boundary. Absence in an older return is unknown,
/// never permission to substitute the current application history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinancialPrefix {
    pub trades: i64,
    pub observations: i64,
    pub applications: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dividend_bindings: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dividend_cash: Option<i64>,
}
impl FinancialPrefix {
    pub fn capture(cn: &Connection) -> std::result::Result<Self, rusqlite::Error> {
        let binding_table: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='cash_source_bindings')", [], |r| r.get(0))?;
        let dividend_bindings = if binding_table { Some(cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM cash_source_bindings", [], |r| r.get(0))?) } else { None };
        let cash_table: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='cash_events')", [], |r| r.get(0))?;
        let dividend_cash = if cash_table { Some(cn.query_row("SELECT COALESCE(MAX(seq),0) FROM cash_events", [], |r| r.get(0))?) } else { None };
        cn.query_row("SELECT (SELECT COALESCE(MAX(rowid),0) FROM trade_executions),(SELECT COALESCE(MAX(rowid),0) FROM corporate_action_observations),(SELECT COALESCE(MAX(rowid),0) FROM corporate_action_applications)", [], |r| Ok(Self {
            trades: r.get(0)?, observations: r.get(1)?, applications: r.get(2)?,
            dividend_bindings, dividend_cash,
        }))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredRecord {
    cursor: Cursor,
    request: ActionRequest,
    command: Option<ApplyAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delivery_command: Option<DeliverSuccessorPosition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cash_receivable_command: Option<ConfirmMergerCashReceivable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cash_binding_command: Option<BindMergerCashReceivableCash>,
    record: ActionRecord,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveSnapshot {
    pub id: String,
    pub request: ActionRequest,
    pub expected_fingerprint: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionSnapshot {
    pub command: SaveSnapshot,
    pub report: ActionReport,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSnapshot {
    cursor: Cursor,
    snapshot: ActionSnapshot,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cache {
    cursor: Cursor,
    id: String,
    report: ActionReport,
}
fn human(scope: &ActionScope, actor: &ProjectionActor) -> Result<()> {
    if matches!(actor,ProjectionActor::Human{user_id} if user_id==&scope.context.owner) {
        Ok(())
    } else {
        Err(ActionError::HumanRequired.into())
    }
}
fn read<T>(db: &EncryptedDatabase, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    db.read(|cn| {
        // Recovery/summary replay may already own a consistent read snapshot.
        // Reuse that transaction without committing or rolling it back here.
        let tx = if cn.is_autocommit() { Some(cn.unchecked_transaction()?) } else { None };
        let result = f(cn);
        if let Some(tx) = tx { tx.commit()?; }
        Ok(result)
    })?
}
fn cursor(cn: &Connection) -> Result<Cursor> {
    Ok(cn.query_row("SELECT (SELECT COALESCE(MAX(rowid),0) FROM trade_executions),(SELECT COALESCE(MAX(rowid),0) FROM corporate_action_observations),(SELECT COALESCE(MAX(rowid),0) FROM corporate_action_applications)",[],|r|Ok(Cursor{trades:r.get(0)?,observations:r.get(1)?,records:r.get(2)?}))?)
}
fn prefix(cn: &Connection, table: &str, end: i64) -> Result<std::collections::BTreeSet<String>> {
    Ok(cn
        .prepare(&format!("SELECT id FROM {table} WHERE rowid<=?1"))?
        .query_map([end], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?)
}
fn decode<T: serde::de::DeserializeOwned + Serialize>(b: &[u8], h: &str) -> Result<T> {
    let r = serde_json::from_slice(b)?;
    if bytes_hash(b) != h || serde_json::to_vec(&r)? != b {
        return Err(StoreError::Invalid);
    }
    Ok(r)
}
fn record_raw(cn: &Connection, id: &str) -> Result<Option<StoredRecord>> {
    let row=cn.query_row("SELECT owner,account,catalog,instrument,recorded_ms,authorization_id,target,body_json,body_sha256 FROM corporate_action_applications WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,i64>(4)?,r.get::<_,Option<String>>(5)?,r.get::<_,Option<String>>(6)?,r.get::<_,Vec<u8>>(7)?,r.get::<_,String>(8)?))).optional()?;
    let Some((owner, account, catalog, instrument, time, auth, target, b, h)) = row else {
        return Ok(None);
    };
    let v: StoredRecord = decode(&b, &h)?;
    let r = &v.record;
    let s = &r.scope;
    let (expected_auth, expected_target) = match &r.body {
        ActionRecordBody::Apply { authorization, .. } => (Some(authorization.id.clone()), None),
        ActionRecordBody::Revoke { target, .. } => (None, Some(target.clone())),
        ActionRecordBody::DeliverSuccessorPosition { .. } => (None, None),
        ActionRecordBody::RevokeSuccessorPositionDelivery { target, .. } => {
            (None, Some(target.clone()))
        }
        ActionRecordBody::ConfirmMergerCashReceivable { .. } => (None, None),
        ActionRecordBody::RevokeMergerCashReceivable { target, .. } => {
            (None, Some(target.clone()))
        }
        ActionRecordBody::BindMergerCashReceivableCash { .. } => (None, None),
        ActionRecordBody::RevokeMergerCashReceivableCashBinding { target, .. } => (None, Some(target.clone())),
        ActionRecordBody::AbandonRightsEntitlement { .. } => (None, None),
        ActionRecordBody::RevokeRightsEntitlementAbandonment { target, .. } => (None, Some(target.clone())),
        ActionRecordBody::ExerciseRightsEntitlement { .. } => (None, None),
        ActionRecordBody::RevokeRightsEntitlementExercise { target, .. } => (None, Some(target.clone())),
        ActionRecordBody::BindRightsExerciseCash { .. } => (None, None),
        ActionRecordBody::RevokeRightsExerciseCashBinding { target, .. } => (None, Some(target.clone())),
        ActionRecordBody::SellRightsEntitlement { .. } => (None, None),
        ActionRecordBody::RevokeRightsEntitlementSale { target, .. } => (None, Some(target.clone())),
    };
    if r.id != id
        || s.context.owner != owner
        || s.context.account != account
        || s.catalog != catalog
        || s.instrument != instrument
        || time != r.recorded_ms
        || auth != expected_auth
        || target != expected_target
        || !core::record_valid(r)
        || v.request.scope != *s
    {
        return Err(StoreError::Invalid);
    }
    Ok(Some(v))
}
fn validate_successor_identity(cn: &Connection, candidate: &ActionCandidate) -> Result<()> {
    if candidate.version != SUCCESSOR_IDENTITY_VERSION
        && candidate.version != MERGER_CASH_VERSION
        && candidate.version != MERGER_FRACTIONAL_CASH_VERSION
        && candidate.version != RIGHTS_VERSION
        && candidate.version != MULTI_SUCCESSOR_VERSION
        && candidate.version != MULTI_SUCCESSOR_MERGER_VERSION
        && candidate.version != CROSS_CURRENCY_SUCCESSOR_VERSION
        && candidate.version != MERGER_CASH_TAX_JURISDICTION_VERSION
        && candidate.version != MULTI_SUCCESSOR_MERGER_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION
        && candidate.version != CROSS_CURRENCY_SUCCESSOR_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION
        && candidate.version != CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION
        && candidate.version != CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION
        && candidate.version != CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION
        && candidate.version != MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION
    {
        return Ok(());
    }
    if candidate.version == MERGER_CASH_TAX_JURISDICTION_VERSION
        && matches!(
            &candidate.proposal,
            nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
                successor_position: None,
                rights_entitlement: None,
                successor_positions,
                ..
            } if successor_positions.is_empty()
        )
    {
        return Ok(());
    }
    let mut targets = Vec::new();
    match &candidate.proposal {
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            successor_positions,
            successor_position: None,
            ..
        } if matches!(
            candidate.version.as_str(),
            MULTI_SUCCESSOR_VERSION
                | MULTI_SUCCESSOR_MERGER_VERSION
                | MULTI_SUCCESSOR_MERGER_CASH_VERSION
                | MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION
                | MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION
                | MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION
                | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION
        ) => {
            if candidate.details.successor_listing.is_some()
                || candidate.details.successor_listing_revision.is_some()
                || candidate.details.successor_cost_numerator.is_some()
                || candidate.details.successor_cost_denominator.is_some()
                || successor_positions.is_empty()
                || successor_positions.len() != candidate.details.successor_allocations.len()
            {
                return Err(StoreError::Invalid);
            }
            for (successor, allocation) in successor_positions.iter().zip(&candidate.details.successor_allocations) {
                let (Some(listing), Some(revision)) = (successor.listing.as_ref(), successor.listing_revision) else {
                    return Err(StoreError::Invalid);
                };
                if successor.instrument != allocation.instrument
                    || listing != &allocation.listing
                    || revision != allocation.listing_revision
                {
                    return Err(StoreError::Invalid);
                }
                targets.push((&successor.instrument, listing, revision));
            }
        }
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal { successor_position: Some(successor), .. } => {
            let (Some(listing), Some(revision)) = (successor.listing.as_ref(), successor.listing_revision) else { return Err(StoreError::Invalid); };
            if candidate.details.successor_listing.as_ref() != Some(listing)
                || candidate.details.successor_listing_revision != Some(revision)
            {
                return Err(StoreError::Invalid);
            }
            targets.push((&successor.instrument, listing, revision));
        }
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal { rights_entitlement: Some(rights), .. } => {
            let (Some(listing), Some(revision)) = (rights.deliverable_listing.as_ref(), rights.deliverable_listing_revision) else { return Err(StoreError::Invalid); };
            if candidate.details.successor_listing.as_ref() != Some(listing)
                || candidate.details.successor_listing_revision != Some(revision)
            {
                return Err(StoreError::Invalid);
            }
            targets.push((&rights.deliverable_instrument, listing, revision));
        }
        _ => return Err(StoreError::Invalid),
    }
    let book = securities::load_book(cn, &candidate.request.scope.catalog)
        .map_err(|_| StoreError::Invalid)?
        .snapshot();
    let at = candidate.details.entitlement_ms;
    let cross_fx = candidate.details.successor_fx.as_ref();
    let multi_quote_version = matches!(
        candidate.version.as_str(),
        MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION
            | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION
            | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION
            | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION
            | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION
    );
    if multi_quote_version
        && (cross_fx.is_some()
            || candidate.details.successor_allocation_fx.len() != targets.len())
    {
        return Err(StoreError::Invalid);
    }
    let mut multi_quote_currencies = BTreeSet::new();
    for (instrument_id, listing_id, revision) in targets {
        let target_fx = if multi_quote_version {
            let proofs: Vec<_> = candidate
                .details
                .successor_allocation_fx
                .iter()
                .filter(|value|
                    value.instrument == *instrument_id
                        && value.listing == *listing_id
                        && value.listing_revision == revision)
                .collect();
            if proofs.len() != 1 {
                return Err(StoreError::Invalid);
            }
            multi_quote_currencies.insert(proofs[0].proof.quote_currency.as_str());
            Some(&proofs[0].proof)
        } else {
            cross_fx
        };
        if multi_quote_version
            && target_fx.is_some_and(|proof|
                proof.base_currency != candidate.request.scope.context.currency
                    || proof.quote_currency == proof.base_currency
                    || !valid_id(&proof.observation_id)
                    || !valid_id(&proof.context_id)
                    || proof.effective_ms > at
                    || proof.known_ms < proof.effective_ms
                    || proof.known_ms > candidate.request.known_ms
                    || proof.max_age_ms > 86_400_000
                    || at.saturating_sub(proof.effective_ms) > proof.max_age_ms)
        {
            return Err(StoreError::Invalid);
        }
        let instrument = book
            .instruments
            .iter()
            .find(|value| value.id == *instrument_id)
            .ok_or(StoreError::Invalid)?;
        let listing = book
            .listing_versions
            .iter()
            .find(|value| value.id == *listing_id && value.revision == revision)
            .ok_or(StoreError::Invalid)?;
        if instrument.catalog != candidate.request.scope.catalog
            || instrument.recorded_ms > candidate.request.known_ms
            || !matches!(
                instrument.kind,
                InstrumentKind::Stock | InstrumentKind::Etf | InstrumentKind::DepositaryReceipt
            )
            || listing.catalog != candidate.request.scope.catalog
            || listing.instrument != *instrument_id
            || (matches!(candidate.version.as_str(), CROSS_CURRENCY_SUCCESSOR_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION | CROSS_CURRENCY_SUCCESSOR_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION | CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION) && (target_fx.is_none() || listing.currency != target_fx.unwrap().quote_currency))
            || (matches!(candidate.version.as_str(), MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION) && (target_fx.is_none() || listing.currency != target_fx.unwrap().quote_currency))
            || (!matches!(candidate.version.as_str(), CROSS_CURRENCY_SUCCESSOR_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION | CROSS_CURRENCY_SUCCESSOR_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION | CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION) && listing.currency != candidate.request.scope.context.currency)
            || listing.recorded_ms > candidate.request.known_ms
            || !listing
                .periods
                .iter()
                .any(|period| period.from_ms <= at && period.to_ms.is_none_or(|end| at < end))
        {
            return Err(StoreError::Invalid);
        }
    }
    if multi_quote_version && multi_quote_currencies.len() < 2 {
        return Err(StoreError::Invalid);
    }
    let proofs: Vec<&SuccessorFxProof> = if multi_quote_version {
        candidate.details.successor_allocation_fx.iter().map(|value| &value.proof).collect()
    } else if matches!(candidate.version.as_str(), CROSS_CURRENCY_SUCCESSOR_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION | CROSS_CURRENCY_SUCCESSOR_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION | CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION | CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION | MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION) {
        vec![cross_fx.ok_or(StoreError::Invalid)?]
    } else {
        vec![]
    };
    for proof in proofs {
        let fx = fx_reporting::current_inputs_connection(cn, &candidate.request.scope.context.owner).map_err(|_| StoreError::Invalid)?;
        let conversion = nanfeng_core::fx_reporting::convert(&fx, &nanfeng_core::fx_reporting::ConversionRequest {
            owner: candidate.request.scope.context.owner.clone(), base: proof.base_currency.clone(), quote: proof.quote_currency.clone(),
            amount: "1".parse().map_err(|_| StoreError::Invalid)?, at_ms: candidate.details.entitlement_ms,
            known_ms: proof.known_ms, max_age_ms: proof.max_age_ms,
        });
        if conversion.status != nanfeng_core::fx_reporting::ConversionStatus::Direct || conversion.rate != Some(proof.rate)
            || conversion.observation_ids != vec![proof.observation_id.clone()] || conversion.context_ids != vec![proof.context_id.clone()]
        { return Err(StoreError::Invalid); }
    }
    Ok(())
}
fn source(cn: &Connection, q: &ActionRequest, c: &Cursor) -> Result<ActionInputs> {
    let end = cursor(cn)?;
    if c.trades < 0
        || c.observations < 0
        || c.records < 0
        || c.trades > end.trades
        || c.observations > end.observations
        || c.records > end.records
    {
        return Err(StoreError::Invalid);
    }
    let s = &q.scope;
    let a = accounts::account(cn, &s.context.owner, &s.context.account)
        .map_err(|_| StoreError::Invalid)?;
    if a.currency != s.context.currency {
        return Err(StoreError::Invalid);
    }
    let b = securities::load_book(cn, &s.catalog)
        .map_err(|_| StoreError::Invalid)?
        .snapshot();
    let instrument = b
        .instruments
        .into_iter()
        .find(|i| i.id == s.instrument)
        .ok_or(StoreError::Invalid)?;
    let listing = b
        .listing_versions
        .into_iter()
        .find(|l| l.id == s.listing && l.revision == s.listing_revision)
        .ok_or(StoreError::Invalid)?;
    let ids = prefix(cn, "trade_executions", c.trades)?;
    let trades = trade_executions::validated_list(cn, &s.context.owner, &s.context.account)
        .map_err(|_| StoreError::Invalid)?
        .into_iter()
        .filter(|t| t.catalog == s.catalog && t.instrument == s.instrument && ids.contains(&t.id))
        .collect();
    let ids = prefix(cn, "corporate_action_observations", c.observations)?;
    let observations = corporate_actions::validated_instrument(cn, &s.catalog, &s.instrument)
        .map_err(|_| StoreError::Invalid)?
        .into_iter()
        .filter(|a| ids.contains(&a.id))
        .collect();
    let ids=cn.prepare("SELECT id FROM corporate_action_applications WHERE owner=?1 AND account=?2 AND catalog=?3 AND instrument=?4 AND rowid<=?5 ORDER BY rowid")?.query_map(params![s.context.owner,s.context.account,s.catalog,s.instrument,c.records],|r|r.get::<_,String>(0))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let records = ids
        .into_iter()
        .map(|id| {
            record_raw(cn, &id)?
                .map(|v| v.record)
                .ok_or(StoreError::Invalid)
        })
        .collect::<Result<Vec<_>>>()?;
    for record in &records {
        if let ActionRecordBody::Apply { candidate, .. } = &record.body {
            validate_successor_identity(cn, candidate)?;
        }
    }
    Ok(ActionInputs {
        instrument,
        listing,
        trades,
        observations,
        records,
    })
}
fn validate_merger_cash_binding(
    cn: &Connection,
    c: &BindMergerCashReceivableCash,
    snapshot: &Cursor,
) -> Result<()> {
    let report = core::replay(&c.request, &source(cn, &c.request, snapshot)?)?;
    let entitlement = report
        .merger_cash_receivables
        .iter()
        .find(|value| value.application_id == c.application_id)
        .ok_or(StoreError::Invalid)?;
    if report.status != CostStatus::Ready
        || !entitlement.receivable_confirmed
        || entitlement.cash_booked
        || entitlement.currency != c.request.scope.context.currency
    {
        return Err(StoreError::Invalid);
    }
    let journal = events::load(cn, &c.request.scope.context).map_err(|_| StoreError::Invalid)?;
    let active = journal.active_at(i64::MAX).map_err(|_| StoreError::Invalid)?;
    let cash = active
        .into_iter()
        .into_iter()
        .find(|record| record.root == c.cash_root)
        .ok_or(StoreError::Invalid)?;
    let fact = cash.event.action.fact().ok_or(StoreError::Invalid)?;
    if cash.revision != 1
        || cash.recorded_ms > c.recorded_ms
        || !fact.amount.is_positive()
        || fact.currency != c.request.scope.context.currency
        || fact.currency != entitlement.currency
        || fact.amount != entitlement.amount
        || fact.effective_ms < entitlement.payable_ms
    {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
fn validate_rights_exercise_cash_binding(
    cn: &Connection,
    c: &BindRightsExerciseCash,
    snapshot: &Cursor,
) -> Result<()> {
    let report = core::replay(&c.request, &source(cn, &c.request, snapshot)?)?;
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id).ok_or(StoreError::Invalid)?;
    if report.status != CostStatus::Ready || entitlement.abandoned
        || !entitlement.exercise_booked {
        return Err(StoreError::Invalid);
    }
    let expected: nanfeng_core::decimal::DecimalValue = "0".parse::<nanfeng_core::decimal::DecimalValue>().map_err(|_| StoreError::Invalid)?
        .checked_sub_exact(entitlement.maximum_subscription_cash).map_err(|_| StoreError::Invalid)?;
    let journal = events::load(cn, &c.request.scope.context).map_err(|_| StoreError::Invalid)?;
    let active = journal.active_at(i64::MAX).map_err(|_| StoreError::Invalid)?;
    let cash = active.into_iter().find(|record| record.root == c.cash_root).ok_or(StoreError::Invalid)?;
    let fact = cash.event.action.fact().ok_or(StoreError::Invalid)?;
    if cash.revision != 1 || cash.recorded_ms > c.recorded_ms || fact.amount != expected
        || fact.currency != c.request.scope.context.currency || fact.effective_ms < c.request.business_ms {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
fn validate_rights_sale_cash_binding(
    cn: &Connection,
    c: &SellRightsEntitlement,
    snapshot: &Cursor,
) -> Result<()> {
    let report = core::replay(&c.request, &source(cn, &c.request, snapshot)?)?;
    let entitlement = report.rights_entitlements.iter().find(|value| value.application_id == c.application_id).ok_or(StoreError::Invalid)?;
    if report.status != CostStatus::Ready || entitlement.abandoned || entitlement.expired
        || entitlement.exercise_booked || entitlement.cash_booked || entitlement.sold {
        return Err(StoreError::Invalid);
    }
    let application = report.inputs.records.iter().find(|record| record.id == c.application_id).ok_or(StoreError::Invalid)?;
    let ActionRecordBody::Apply { candidate, .. } = &application.body else { return Err(StoreError::Invalid); };
    let effective_ms = candidate.observations.first().map(|value| value.effective_ms).ok_or(StoreError::Invalid)?;
    let journal = events::load(cn, &c.request.scope.context).map_err(|_| StoreError::Invalid)?;
    let active = journal.active_at(i64::MAX).map_err(|_| StoreError::Invalid)?;
    let cash = active.into_iter().find(|record| record.root == c.cash_root).ok_or(StoreError::Invalid)?;
    let fact = cash.event.action.fact().ok_or(StoreError::Invalid)?;
    if cash.revision != 1 || cash.recorded_ms > c.recorded_ms || !fact.amount.is_positive()
        || fact.currency != c.request.scope.context.currency || fact.effective_ms < effective_ms
        || fact.effective_ms > entitlement.exercise_deadline_ms || fact.effective_ms > c.request.business_ms {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
fn validate_record(cn: &Connection, v: &StoredRecord) -> Result<()> {
    let i = source(cn, &v.request, &v.cursor)?;
    let actor = ProjectionActor::Human {
        user_id: v.record.operator.clone(),
    };
    let actual = match (&v.command, &v.delivery_command, &v.cash_receivable_command, &v.cash_binding_command, &v.record.body) {
        (Some(c), None, None, None, ActionRecordBody::Apply { .. }) if c.request == v.request => {
            core::validate_applied_record(&i, c, &v.record, &actor)?;
            v.record.clone()
        }
        (None, Some(c), None, None, ActionRecordBody::DeliverSuccessorPosition { .. })
            if c.request == v.request =>
        {
            core::deliver_successor_position(&i, c, &actor)?
        }
        (None, None, Some(c), None, ActionRecordBody::ConfirmMergerCashReceivable { .. })
            if c.request == v.request =>
        {
            core::confirm_merger_cash_receivable(&i, c, &actor)?
        }
        (None, None, None, Some(c), ActionRecordBody::BindMergerCashReceivableCash { .. })
            if c.request == v.request =>
        {
            validate_merger_cash_binding(cn, c, &v.cursor)?;
            core::bind_merger_cash_receivable_cash(&i, c, &actor)?
        }
        (None, None, None, None, ActionRecordBody::Revoke { target, reason }) => core::revoke(
            &i,
            &v.record.id,
            target,
            v.record.recorded_ms,
            reason,
            &actor,
        )?,
        (None, None, None, None, ActionRecordBody::RevokeSuccessorPositionDelivery { target, reason }) => {
            core::revoke_successor_position_delivery(
                &i,
                &RevokeSuccessorPositionDelivery {
                    id: v.record.id.clone(),
                    request: v.request.clone(),
                    target: target.clone(),
                    recorded_ms: v.record.recorded_ms,
                    reason: reason.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::RevokeMergerCashReceivable { target, reason }) => {
            core::revoke_merger_cash_receivable(
                &i,
                &RevokeMergerCashReceivable {
                    id: v.record.id.clone(),
                    request: v.request.clone(),
                    target: target.clone(),
                    recorded_ms: v.record.recorded_ms,
                    reason: reason.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::RevokeMergerCashReceivableCashBinding { target, reason }) => {
            core::revoke_merger_cash_receivable_cash_binding(
                &i,
                &RevokeMergerCashReceivableCashBinding {
                    id: v.record.id.clone(),
                    request: v.request.clone(),
                    target: target.clone(),
                    recorded_ms: v.record.recorded_ms,
                    reason: reason.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::AbandonRightsEntitlement { application_id, expected_entitlement_fingerprint, evidence }) => {
            core::abandon_rights_entitlement(
                &i,
                &AbandonRightsEntitlement {
                    id: v.record.id.clone(), request: v.request.clone(), application_id: application_id.clone(),
                    expected_entitlement_fingerprint: expected_entitlement_fingerprint.clone(), recorded_ms: v.record.recorded_ms, evidence: evidence.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::RevokeRightsEntitlementAbandonment { target, reason }) => {
            core::revoke_rights_entitlement_abandonment(
                &i,
                &RevokeRightsEntitlementAbandonment {
                    id: v.record.id.clone(), request: v.request.clone(), target: target.clone(),
                    recorded_ms: v.record.recorded_ms, reason: reason.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::ExerciseRightsEntitlement { application_id, expected_entitlement_fingerprint, evidence }) => {
            core::exercise_rights_entitlement(
                &i,
                &ExerciseRightsEntitlement {
                    id: v.record.id.clone(), request: v.request.clone(), application_id: application_id.clone(),
                    expected_entitlement_fingerprint: expected_entitlement_fingerprint.clone(), recorded_ms: v.record.recorded_ms, evidence: evidence.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::RevokeRightsEntitlementExercise { target, reason }) => {
            core::revoke_rights_entitlement_exercise(
                &i,
                &RevokeRightsEntitlementExercise {
                    id: v.record.id.clone(), request: v.request.clone(), target: target.clone(),
                    recorded_ms: v.record.recorded_ms, reason: reason.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::BindRightsExerciseCash { application_id, expected_entitlement_fingerprint, cash_root, evidence }) => {
            let command = BindRightsExerciseCash {
                id: v.record.id.clone(), request: v.request.clone(), application_id: application_id.clone(),
                expected_entitlement_fingerprint: expected_entitlement_fingerprint.clone(), cash_root: cash_root.clone(),
                recorded_ms: v.record.recorded_ms, evidence: evidence.clone(),
            };
            validate_rights_exercise_cash_binding(cn, &command, &v.cursor)?;
            core::bind_rights_exercise_cash(&i, &command, &actor)?
        }
        (None, None, None, None, ActionRecordBody::RevokeRightsExerciseCashBinding { target, reason }) => {
            core::revoke_rights_exercise_cash_binding(
                &i,
                &RevokeRightsExerciseCashBinding {
                    id: v.record.id.clone(), request: v.request.clone(), target: target.clone(),
                    recorded_ms: v.record.recorded_ms, reason: reason.clone(),
                },
                &actor,
            )?
        }
        (None, None, None, None, ActionRecordBody::SellRightsEntitlement { application_id, expected_entitlement_fingerprint, quantity, cash_root, evidence }) => {
            let command = SellRightsEntitlement {
                id: v.record.id.clone(), request: v.request.clone(), application_id: application_id.clone(),
                expected_entitlement_fingerprint: expected_entitlement_fingerprint.clone(), quantity: *quantity, cash_root: cash_root.clone(),
                recorded_ms: v.record.recorded_ms, evidence: evidence.clone(),
            };
            validate_rights_sale_cash_binding(cn, &command, &v.cursor)?;
            core::sell_rights_entitlement(&i, &command, &actor)?
        }
        (None, None, None, None, ActionRecordBody::RevokeRightsEntitlementSale { target, reason }) => {
            core::revoke_rights_entitlement_sale(
                &i,
                &RevokeRightsEntitlementSale {
                    id: v.record.id.clone(), request: v.request.clone(), target: target.clone(),
                    recorded_ms: v.record.recorded_ms, reason: reason.clone(),
                },
                &actor,
            )?
        }
        _ => return Err(StoreError::Invalid),
    };
    if actual != v.record {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
pub fn load_record(db: &EncryptedDatabase, c: &AccountContext, id: &str) -> Result<ActionRecord> {
    read(db, |cn| {
        let r = record_raw(cn, id)?.ok_or(StoreError::Invalid)?;
        if r.record.scope.context != *c {
            return Err(StoreError::Invalid);
        }
        validate_record(cn, &r)?;
        Ok(r.record)
    })
}
pub fn inspect(db: &EncryptedDatabase, q: &ActionRequest) -> Result<ActionReport> {
    read(db, |cn| {
        let current = cursor(cn)?;
        let input = source(cn, q, &current)?;
        let report = core::replay(q, &input)?;
        for record in core::active_rights_exercise_cash_bindings(&input.records, &q.scope).map_err(|_| StoreError::Invalid)? {
            let ActionRecordBody::BindRightsExerciseCash { application_id, expected_entitlement_fingerprint, cash_root, evidence } = &record.body else { unreachable!() };
            let original = record_raw(cn, &record.id)?.ok_or(StoreError::Invalid)?;
            validate_rights_exercise_cash_binding(cn, &BindRightsExerciseCash {
                id: record.id.clone(), request: original.request, application_id: application_id.clone(),
                expected_entitlement_fingerprint: expected_entitlement_fingerprint.clone(), cash_root: cash_root.clone(),
                recorded_ms: record.recorded_ms, evidence: evidence.clone(),
            }, &current)?;
        }
        Ok(report)
    })
}
/// Reuse the canonical corporate-action replay against an explicit frozen prefix.
/// This does not write projection caches, trades, cash or application records.
pub fn inspect_financial_prefix(
    db: &EncryptedDatabase,
    q: &ActionRequest,
    frozen: &FinancialPrefix,
) -> Result<ActionReport> {
    read(db, |cn| {
        let c = Cursor { trades: frozen.trades, observations: frozen.observations, records: frozen.applications };
        let input = source(cn, q, &c)?;
        for record in &input.records {
            let stored = record_raw(cn, &record.id)?.ok_or(StoreError::Invalid)?;
            validate_record(cn, &stored)?;
        }
        // Cash binding proof paths use their own stored command cursors. They
        // are audited above; never replace the requested replay prefix.
        core::replay(q, &input).map_err(StoreError::from)
    })
}

/// Recover only an already recorded Human history declaration for this exact
/// scope. A financial read must not invent completeness from a trade list.
pub fn financial_history(
    db: &EncryptedDatabase, scope: &ActionScope, known_ms: i64, frozen: &FinancialPrefix,
) -> Result<Option<ActionHistory>> {
    read(db, |cn| {
        let ids = cn.prepare("SELECT id FROM corporate_action_applications WHERE owner=?1 AND account=?2 AND catalog=?3 AND instrument=?4 AND recorded_ms<=?5 AND rowid<=?6 ORDER BY rowid DESC")?
            .query_map(params![scope.context.owner, scope.context.account, scope.catalog, scope.instrument, known_ms, frozen.applications], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for id in ids {
            let stored = record_raw(cn, &id)?.ok_or(StoreError::Invalid)?;
            validate_record(cn, &stored)?;
            let s = &stored.request.scope;
            if s.context == scope.context && s.catalog == scope.catalog && s.instrument == scope.instrument
                && s.listing == scope.listing && s.listing_revision == scope.listing_revision && s.unit == scope.unit {
                return Ok(s.history.clone());
            }
        }
        Ok(None)
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialPosition {
    pub request: ActionRequest,
    pub position: Option<nanfeng_core::position_projection::PositionProjection>,
    pub action_report: Option<ActionReport>,
    pub issue: Option<String>,
}
pub fn financial_position_at(
    db: &EncryptedDatabase, mut q: ActionRequest, frozen: &FinancialPrefix,
) -> Result<FinancialPosition> {
    q.scope.history = financial_history(db, &q.scope, q.known_ms, frozen)?;
    let mut report = inspect_financial_prefix(db, &q, frozen)?;
    crate::dividend_cash_receipts::mark_booked(db, &q, frozen, &mut report).map_err(|_| StoreError::Invalid)?;
    let has_action = report.inputs.observations.iter().any(|a| a.effective_ms <= q.business_ms && a.recorded_ms <= q.known_ms)
        || report.inputs.records.iter().any(|r| r.recorded_ms <= q.known_ms);
    if has_action {
        Ok(FinancialPosition { request: q, position: report.position.clone(), issue: report.issue.clone(), action_report: Some(report) })
    } else {
        let position = nanfeng_core::position_projection::project_at(&report.inputs.trades, q.business_ms, q.known_ms)
            .map_err(|_| StoreError::Invalid)?;
        Ok(FinancialPosition { request: q, position: Some(position), action_report: None, issue: None })
    }
}
fn validate_successor_position_target(
    cn: &Connection,
    q: &SuccessorPositionRequest,
) -> Result<()> {
    let account = accounts::account(cn, &q.context.owner, &q.context.account)
        .map_err(|_| StoreError::Invalid)?;
    if account.currency != q.context.currency {
        return Err(StoreError::Invalid);
    }
    let book = securities::load_book(cn, &q.catalog)
        .map_err(|_| StoreError::Invalid)?
        .snapshot();
    let instrument = book
        .instruments
        .iter()
        .find(|value| value.id == q.instrument)
        .ok_or(StoreError::Invalid)?;
    let listing = book
        .listing_versions
        .iter()
        .find(|value| value.id == q.listing && value.revision == q.listing_revision)
        .ok_or(StoreError::Invalid)?;
    if instrument.catalog != q.catalog
        || instrument.recorded_ms > q.known_ms
        || !matches!(
            instrument.kind,
            InstrumentKind::Stock | InstrumentKind::Etf | InstrumentKind::DepositaryReceipt
        )
        || listing.catalog != q.catalog
        || listing.instrument != q.instrument
        || listing.recorded_ms > q.known_ms
        || !listing.periods.iter().any(|period| {
            period.from_ms <= q.business_ms
                && period.to_ms.is_none_or(|end| q.business_ms < end)
        })
    {
        return Err(StoreError::Invalid);
    }
    Ok(())
}
pub fn inspect_successor_position(
    db: &EncryptedDatabase,
    q: &SuccessorPositionRequest,
) -> Result<SuccessorPositionView> {
    read(db, |cn| {
        validate_successor_position_target(cn, q)?;
        let current = cursor(cn)?;
        let ids = cn
            .prepare("SELECT id FROM corporate_action_applications WHERE owner=?1 AND account=?2 AND catalog=?3 AND rowid<=?4 ORDER BY rowid")?
            .query_map(
                params![q.context.owner, q.context.account, q.catalog, current.records],
                |row| row.get::<_, String>(0),
            )?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut scopes = Vec::new();
        for id in ids {
            let record = record_raw(cn, &id)?.ok_or(StoreError::Invalid)?;
            let ActionRecordBody::Apply { candidate, .. } = &record.record.body else {
                continue;
            };
            let target = match &candidate.proposal {
                nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal { successor_position: Some(successor), .. } => {
                    successor.instrument == q.instrument
                        && successor.listing.as_deref() == Some(q.listing.as_str())
                        && successor.listing_revision == Some(q.listing_revision)
                }
                nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal { rights_entitlement: Some(rights), .. } => {
                    rights.deliverable_instrument == q.instrument
                        && rights.deliverable_listing.as_deref() == Some(q.listing.as_str())
                        && rights.deliverable_listing_revision == Some(q.listing_revision)
                }
                nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal { successor_positions, .. } => successor_positions.iter().any(|successor| {
                    successor.instrument == q.instrument
                        && successor.listing.as_deref() == Some(q.listing.as_str())
                        && successor.listing_revision == Some(q.listing_revision)
                }),
                _ => false,
            };
            if target && !scopes.contains(&record.record.scope)
            {
                scopes.push(record.record.scope.clone());
            }
        }
        let reports = scopes
            .iter()
            .map(|scope| {
                let parent = ActionRequest {
                    scope: scope.clone(),
                    business_ms: q.business_ms,
                    known_ms: q.known_ms,
                };
                Ok(core::replay(&parent, &source(cn, &parent, &current)?)?)
            })
            .collect::<Result<Vec<_>>>()?;
        let trades = trade_executions::validated_list(cn, &q.context.owner, &q.context.account)
            .map_err(|_| StoreError::Invalid)?
            .into_iter()
            .filter(|trade| {
                trade.catalog == q.catalog
                    && trade.instrument == q.instrument
                    && trade.listing == q.listing
                    && trade.listing_revision == q.listing_revision
            })
            .collect::<Vec<_>>();
        let effects = load_successor_position_effects(cn, q)?;
        Ok(core::replay_successor_position_with_trades_and_effects(q, &reports, &trades, &effects)?)
    })
}
fn load_successor_position_effects(cn:&Connection,q:&SuccessorPositionRequest)->Result<Vec<SuccessorPositionEffect>>{
    let rows=cn.prepare("SELECT body_json,body_sha256 FROM successor_position_effects WHERE owner=?1 AND account=?2 AND catalog=?3 AND instrument=?4 AND listing=?5 AND listing_revision=?6 AND recorded_ms<=?7 ORDER BY rowid")?
        .query_map(params![q.context.owner,q.context.account,q.catalog,q.instrument,q.listing,q.listing_revision,q.known_ms],|row|Ok((row.get::<_,Vec<u8>>(0)?,row.get::<_,String>(1)?)))?
        .collect::<std::result::Result<Vec<_>,_>>()?;
    let mut effects=Vec::new();
    for (body,hash) in rows { let command:ApplySuccessorPositionEffect=decode(&body,&hash)?; if command.request.context!=q.context || command.request.catalog!=q.catalog || command.request.instrument!=q.instrument || command.request.listing!=q.listing || command.request.listing_revision!=q.listing_revision || command.request.business_ms!=q.business_ms || command.request.known_ms>q.known_ms {return Err(StoreError::Invalid)}; verify_successor_effect(cn,&command)?; effects.push(command.effect); }
    Ok(effects)
}
fn verify_successor_effect(cn: &Connection, c: &ApplySuccessorPositionEffect) -> Result<()> {
    if !valid_id(&c.id) || !valid_id(&c.action_observation_id) || c.evidence.trim().is_empty() || c.evidence.trim() != c.evidence || c.recorded_ms < c.request.known_ms { return Err(StoreError::Invalid); }
    validate_successor_position_target(cn, &c.request)?;
    let current = cursor(cn)?;
    let ids = cn.prepare("SELECT id FROM corporate_action_applications WHERE owner=?1 AND account=?2 AND catalog=?3 AND rowid<=?4 ORDER BY rowid")?.query_map(params![c.request.context.owner,c.request.context.account,c.request.catalog,current.records],|row|row.get::<_,String>(0))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let mut scopes = Vec::new();
    for id in ids {
        let record=record_raw(cn,&id)?.ok_or(StoreError::Invalid)?;
        let ActionRecordBody::Apply{candidate,..}=&record.record.body else {continue};
        let nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal{successor_position, successor_positions, ..}=&candidate.proposal else {continue};
        let legacy = successor_position.as_ref().is_some_and(|successor| {
            successor.instrument==c.request.instrument
                && successor.listing.as_deref()==Some(c.request.listing.as_str())
                && successor.listing_revision==Some(c.request.listing_revision)
        });
        let multi = successor_positions.iter().any(|successor| {
            successor.instrument==c.request.instrument
                && successor.listing.as_deref()==Some(c.request.listing.as_str())
                && successor.listing_revision==Some(c.request.listing_revision)
        });
        if (legacy || multi) && !scopes.contains(&record.record.scope) {scopes.push(record.record.scope.clone())}
    }
    let reports=scopes.iter().map(|scope|{let parent=ActionRequest{scope:scope.clone(),business_ms:c.request.business_ms,known_ms:c.request.known_ms};Ok(core::replay(&parent,&source(cn,&parent,&current)?)?)}).collect::<Result<Vec<_>>>()?;
    let base=core::replay_successor_position(&c.request,&reports)?;
    if base.status != nanfeng_core::portfolio_projection::CostStatus::Ready || fingerprint(&base.delivered) != c.expected_delivery_fingerprint { return Err(StoreError::Invalid); }
    let observation=corporate_actions::validated_instrument(cn,&c.request.catalog,&c.request.instrument).map_err(|_|StoreError::Invalid)?.into_iter().find(|value|value.id==c.action_observation_id).ok_or(StoreError::Invalid)?;
    if observation.listing!=c.request.listing || observation.listing_revision!=c.request.listing_revision || observation.effective_ms!=c.effect.effective_ms || !matches!(observation.kind,nanfeng_core::corporate_actions::CorporateActionKind::Split|nanfeng_core::corporate_actions::CorporateActionKind::ReverseSplit|nanfeng_core::corporate_actions::CorporateActionKind::StockDividend|nanfeng_core::corporate_actions::CorporateActionKind::AdrRatio) || observation.terms.ratio_numerator!=Some(c.effect.numerator) || observation.terms.ratio_denominator!=Some(c.effect.denominator) { return Err(StoreError::Invalid); }
    core::replay_successor_position_with_trades_and_effects(
        &c.request,
        &reports,
        &[],
        std::slice::from_ref(&c.effect),
    )?;
    Ok(())
}
pub fn save_successor_position_effect(db:&mut EncryptedDatabase,c:&ApplySuccessorPositionEffect,actor:&ProjectionActor)->Result<SuccessorPositionEffect>{
    if !matches!(actor,ProjectionActor::Human{user_id}if user_id==&c.request.context.owner){return Err(StoreError::Invalid)};
    db.write_domain(|tx|{
        let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT body_json,body_sha256 FROM successor_position_effects WHERE id=?1",[&c.id],|row|Ok((row.get(0)?,row.get(1)?))).optional()?;
        if let Some((body,hash))=old { let value:ApplySuccessorPositionEffect=decode(&body,&hash)?; return if value==*c{Ok(value.effect)}else{Err(StoreError::Invalid)}; }
        verify_successor_effect(tx,c)?;
        let body=serde_json::to_vec(c)?;
        tx.execute("INSERT INTO successor_position_effects VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",params![c.id,c.request.context.owner,c.request.context.account,c.request.catalog,c.request.instrument,c.request.listing,c.request.listing_revision,c.recorded_ms,body,bytes_hash(&body)])?;
        Ok(c.effect.clone())
    })
}
pub fn preview(
    db: &EncryptedDatabase,
    q: &ActionRequest,
    action_id: &str,
    d: &ActionDetails,
) -> Result<(ActionReport, Option<ActionCandidate>)> {
    read(db, |cn| {
        let result = core::preview(
            q,
            &source(cn, q, &cursor(cn)?)?,
            action_id,
            d,
        )?;
        if let Some(candidate) = &result.1 {
            validate_successor_identity(cn, candidate)?;
        }
        Ok(result)
    })
}
fn insert_record(tx: &Connection, v: &StoredRecord) -> Result<()> {
    let r = &v.record;
    let s = &r.scope;
    let latest:i64=tx.query_row("SELECT COALESCE(MAX(recorded_ms),0) FROM corporate_action_applications WHERE owner=?1 AND account=?2",params![s.context.owner,s.context.account],|r|r.get(0))?;
    if r.recorded_ms < latest {
        return Err(StoreError::Invalid);
    }
    let (auth, target) = match &r.body {
        ActionRecordBody::Apply { authorization, .. } => (Some(&authorization.id), None),
        ActionRecordBody::Revoke { target, .. } => (None, Some(target)),
        ActionRecordBody::DeliverSuccessorPosition { .. } => (None, None),
        ActionRecordBody::RevokeSuccessorPositionDelivery { target, .. } => (None, Some(target)),
        ActionRecordBody::ConfirmMergerCashReceivable { .. } => (None, None),
        ActionRecordBody::RevokeMergerCashReceivable { target, .. } => (None, Some(target)),
        ActionRecordBody::BindMergerCashReceivableCash { .. } => (None, None),
        ActionRecordBody::RevokeMergerCashReceivableCashBinding { target, .. } => (None, Some(target)),
        ActionRecordBody::AbandonRightsEntitlement { .. } => (None, None),
        ActionRecordBody::RevokeRightsEntitlementAbandonment { target, .. } => (None, Some(target)),
        ActionRecordBody::ExerciseRightsEntitlement { .. } => (None, None),
        ActionRecordBody::RevokeRightsEntitlementExercise { target, .. } => (None, Some(target)),
        ActionRecordBody::BindRightsExerciseCash { .. } => (None, None),
        ActionRecordBody::RevokeRightsExerciseCashBinding { target, .. } => (None, Some(target)),
        ActionRecordBody::SellRightsEntitlement { .. } => (None, None),
        ActionRecordBody::RevokeRightsEntitlementSale { target, .. } => (None, Some(target)),
    };
    let b = serde_json::to_vec(v)?;
    tx.execute(
        "INSERT INTO corporate_action_applications VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            r.id,
            s.context.owner,
            s.context.account,
            s.catalog,
            s.instrument,
            r.recorded_ms,
            auth,
            target,
            b,
            bytes_hash(&b)
        ],
    )?;
    Ok(())
}
pub fn apply(
    db: &mut EncryptedDatabase,
    c: &ApplyAction,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    apply_with_checkpoint(db, c, actor, || {})
}
/// Exact immutable application lookup for identity command receipt recovery.
pub fn read_applied_record(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<Option<ActionRecord>> {
    db.read_domain(|cn| {
        let Some(stored) = record_raw(cn, id)? else { return Ok(None); };
        if stored.record.scope.context.owner != owner { return Err(StoreError::Invalid); }
        validate_record(cn, &stored)?;
        Ok(Some(stored.record))
    })
}
#[doc(hidden)]
pub fn apply_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &ApplyAction,
    actor: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<ActionRecord> {
    apply_checked_with_checkpoint(db, c, actor, None, checkpoint)
}
pub fn apply_at_financial_prefix(db: &mut EncryptedDatabase, c: &ApplyAction, actor: &ProjectionActor, prefix: &FinancialPrefix) -> Result<ActionRecord> {
    apply_checked_with_checkpoint(db, c, actor, Some(prefix), || {})
}
fn apply_checked_with_checkpoint(db: &mut EncryptedDatabase, c: &ApplyAction, actor: &ProjectionActor, expected: Option<&FinancialPrefix>, checkpoint: impl FnOnce()) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.command.as_ref() == Some(c) {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        if expected.is_some_and(|prefix| FinancialPrefix::capture(tx).ok().as_ref() != Some(prefix)) { return Err(StoreError::Invalid); }
        let cursor = cursor(tx)?;
        let record = core::apply(&source(tx, &c.request, &cursor)?, c, actor)?;
        if let ActionRecordBody::Apply { candidate, .. } = &record.body {
            validate_successor_identity(tx, candidate)?;
        }
        let stored = StoredRecord {
            cursor,
            request: c.request.clone(),
            command: Some(c.clone()),
            delivery_command: None,
            cash_receivable_command: None,
            cash_binding_command: None,
            record: record.clone(),
        };
        insert_record(tx, &stored)?;
        checkpoint();
        Ok(record)
    })
}
pub fn deliver_successor_position(
    db: &mut EncryptedDatabase,
    c: &DeliverSuccessorPosition,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.delivery_command.as_ref() == Some(c) {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        let record = core::deliver_successor_position(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: Some(c.clone()),
                cash_receivable_command: None,
                cash_binding_command: None,
                record: record.clone(),
            },
        )?;
        Ok(record)
    })
}
pub fn revoke_successor_position_delivery(
    db: &mut EncryptedDatabase,
    c: &RevokeSuccessorPositionDelivery,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request
                && v.record.recorded_ms == c.recorded_ms
                && v.record.body
                    == (ActionRecordBody::RevokeSuccessorPositionDelivery {
                        target: c.target.clone(),
                        reason: c.reason.clone(),
                    })
            {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_successor_position_delivery(
            &source(tx, &c.request, &cursor)?,
            c,
            actor,
        )?;
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: None,
                cash_receivable_command: None,
                cash_binding_command: None,
                record: record.clone(),
            },
        )?;
        Ok(record)
    })
}
pub fn confirm_merger_cash_receivable(
    db: &mut EncryptedDatabase,
    c: &ConfirmMergerCashReceivable,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.cash_receivable_command.as_ref() == Some(c) {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        let record = core::confirm_merger_cash_receivable(
            &source(tx, &c.request, &cursor)?,
            c,
            actor,
        )?;
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: None,
                cash_receivable_command: Some(c.clone()),
                cash_binding_command: None,
                record: record.clone(),
            },
        )?;
        Ok(record)
    })
}
pub fn revoke_merger_cash_receivable(
    db: &mut EncryptedDatabase,
    c: &RevokeMergerCashReceivable,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request
                && v.record.recorded_ms == c.recorded_ms
                && v.record.body
                    == (ActionRecordBody::RevokeMergerCashReceivable {
                        target: c.target.clone(),
                        reason: c.reason.clone(),
                    })
            {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_merger_cash_receivable(
            &source(tx, &c.request, &cursor)?,
            c,
            actor,
        )?;
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: None,
                cash_receivable_command: None,
                cash_binding_command: None,
                record: record.clone(),
            },
        )?;
        Ok(record)
    })
}
pub fn abandon_rights_entitlement(
    db: &mut EncryptedDatabase,
    c: &AbandonRightsEntitlement,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::AbandonRightsEntitlement {
                    application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(), evidence: c.evidence.clone(),
                }) { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        let record = core::abandon_rights_entitlement(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn revoke_rights_entitlement_abandonment(
    db: &mut EncryptedDatabase,
    c: &RevokeRightsEntitlementAbandonment,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::RevokeRightsEntitlementAbandonment { target: c.target.clone(), reason: c.reason.clone() })
                { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_rights_entitlement_abandonment(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn exercise_rights_entitlement(
    db: &mut EncryptedDatabase,
    c: &ExerciseRightsEntitlement,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::ExerciseRightsEntitlement {
                    application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(), evidence: c.evidence.clone(),
                }) { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        let record = core::exercise_rights_entitlement(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn revoke_rights_entitlement_exercise(
    db: &mut EncryptedDatabase,
    c: &RevokeRightsEntitlementExercise,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::RevokeRightsEntitlementExercise { target: c.target.clone(), reason: c.reason.clone() })
                { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_rights_entitlement_exercise(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn bind_rights_exercise_cash(
    db: &mut EncryptedDatabase,
    c: &BindRightsExerciseCash,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::BindRightsExerciseCash {
                    application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
                    cash_root: c.cash_root.clone(), evidence: c.evidence.clone(),
                }) { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        validate_rights_exercise_cash_binding(tx, c, &cursor)?;
        let record = core::bind_rights_exercise_cash(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn revoke_rights_exercise_cash_binding(
    db: &mut EncryptedDatabase,
    c: &RevokeRightsExerciseCashBinding,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::RevokeRightsExerciseCashBinding { target: c.target.clone(), reason: c.reason.clone() })
                { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_rights_exercise_cash_binding(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn sell_rights_entitlement(
    db: &mut EncryptedDatabase,
    c: &SellRightsEntitlement,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::SellRightsEntitlement {
                    application_id: c.application_id.clone(), expected_entitlement_fingerprint: c.expected_entitlement_fingerprint.clone(),
                    quantity: c.quantity, cash_root: c.cash_root.clone(), evidence: c.evidence.clone(),
                }) { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        validate_rights_sale_cash_binding(tx, c, &cursor)?;
        let record = core::sell_rights_entitlement(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn revoke_rights_entitlement_sale(
    db: &mut EncryptedDatabase,
    c: &RevokeRightsEntitlementSale,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request && v.record.recorded_ms == c.recorded_ms
                && v.record.body == (ActionRecordBody::RevokeRightsEntitlementSale { target: c.target.clone(), reason: c.reason.clone() })
                { Ok(v.record) } else { Err(StoreError::Invalid) };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_rights_entitlement_sale(&source(tx, &c.request, &cursor)?, c, actor)?;
        insert_record(tx, &StoredRecord {
            cursor, request: c.request.clone(), command: None, delivery_command: None,
            cash_receivable_command: None, cash_binding_command: None, record: record.clone(),
        })?;
        Ok(record)
    })
}
pub fn bind_merger_cash_receivable_cash(
    db: &mut EncryptedDatabase,
    c: &BindMergerCashReceivableCash,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.cash_binding_command.as_ref() == Some(c) {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        validate_merger_cash_binding(tx, c, &cursor)?;
        let record = core::bind_merger_cash_receivable_cash(
            &source(tx, &c.request, &cursor)?,
            c,
            actor,
        )?;
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: None,
                cash_receivable_command: None,
                cash_binding_command: Some(c.clone()),
                record: record.clone(),
            },
        )?;
        Ok(record)
    })
}
pub fn revoke_merger_cash_receivable_cash_binding(
    db: &mut EncryptedDatabase,
    c: &RevokeMergerCashReceivableCashBinding,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request
                && v.record.recorded_ms == c.recorded_ms
                && v.record.body
                    == (ActionRecordBody::RevokeMergerCashReceivableCashBinding {
                        target: c.target.clone(),
                        reason: c.reason.clone(),
                    })
            {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke_merger_cash_receivable_cash_binding(
            &source(tx, &c.request, &cursor)?,
            c,
            actor,
        )?;
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: None,
                cash_receivable_command: None,
                cash_binding_command: None,
                record: record.clone(),
            },
        )?;
        Ok(record)
    })
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeAction {
    pub id: String,
    pub request: ActionRequest,
    pub target: String,
    pub recorded_ms: i64,
    pub reason: String,
}
pub fn revoke(
    db: &mut EncryptedDatabase,
    c: &RevokeAction,
    actor: &ProjectionActor,
) -> Result<ActionRecord> {
    revoke_with_checkpoint(db, c, actor, || {})
}
#[doc(hidden)]
pub fn revoke_with_checkpoint(
    db: &mut EncryptedDatabase,
    c: &RevokeAction,
    actor: &ProjectionActor,
    checkpoint: impl FnOnce(),
) -> Result<ActionRecord> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = record_raw(tx, &c.id)? {
            validate_record(tx, &v)?;
            return if v.request == c.request
                && v.record.recorded_ms == c.recorded_ms
                && v.record.body
                    == (ActionRecordBody::Revoke {
                        target: c.target.clone(),
                        reason: c.reason.clone(),
                    })
            {
                Ok(v.record)
            } else {
                Err(StoreError::Invalid)
            };
        }
        let cursor = cursor(tx)?;
        let record = core::revoke(
            &source(tx, &c.request, &cursor)?,
            &c.id,
            &c.target,
            c.recorded_ms,
            &c.reason,
            actor,
        )?;
        if record.scope != c.request.scope || c.recorded_ms < c.request.known_ms {
            return Err(StoreError::Invalid);
        }
        insert_record(
            tx,
            &StoredRecord {
                cursor,
                request: c.request.clone(),
                command: None,
                delivery_command: None,
                cash_receivable_command: None,
                cash_binding_command: None,
                record: record.clone(),
            },
        )?;
        checkpoint();
        Ok(record)
    })
}
fn snapshot_raw(cn: &Connection, id: &str) -> Result<Option<StoredSnapshot>> {
    let row=cn.query_row("SELECT owner,account,recorded_ms,body_json,body_sha256 FROM action_projection_snapshots WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((owner, account, time, b, h)) = row else {
        return Ok(None);
    };
    let v: StoredSnapshot = decode(&b, &h)?;
    let c = &v.snapshot.command;
    if c.id != id
        || c.request.scope.context.owner != owner
        || c.request.scope.context.account != account
        || c.confirmed_ms != time
        || !valid_id(id)
        || c.reason.is_empty()
        || c.confirmed_ms < c.request.known_ms
        || c.confirmed_ms > nanfeng_core::trade_executions::MAX_TIME_MS
    {
        return Err(StoreError::Invalid);
    }
    let report = core::replay(&c.request, &source(cn, &c.request, &v.cursor)?)?;
    if report != v.snapshot.report || report.input_fingerprint != c.expected_fingerprint {
        return Err(StoreError::Invalid);
    }
    Ok(Some(v))
}
pub fn save_snapshot(
    db: &mut EncryptedDatabase,
    c: &SaveSnapshot,
    actor: &ProjectionActor,
) -> Result<ActionSnapshot> {
    human(&c.request.scope, actor)?;
    db.write_domain(|tx| {
        if let Some(v) = snapshot_raw(tx, &c.id)? {
            return if v.snapshot.command == *c {
                Ok(v.snapshot)
            } else {
                Err(StoreError::Invalid)
            };
        }
        if !valid_id(&c.id)
            || c.reason.trim().is_empty()
            || c.confirmed_ms < c.request.known_ms
            || c.confirmed_ms > nanfeng_core::trade_executions::MAX_TIME_MS
        {
            return Err(StoreError::Invalid);
        }
        let cursor = cursor(tx)?;
        let report = core::replay(&c.request, &source(tx, &c.request, &cursor)?)?;
        if report.input_fingerprint != c.expected_fingerprint {
            return Err(StoreError::Invalid);
        }
        let v = StoredSnapshot {
            cursor,
            snapshot: ActionSnapshot {
                command: c.clone(),
                report,
            },
        };
        let b = serde_json::to_vec(&v)?;
        tx.execute(
            "INSERT INTO action_projection_snapshots VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                c.id,
                c.request.scope.context.owner,
                c.request.scope.context.account,
                c.confirmed_ms,
                b,
                bytes_hash(&b)
            ],
        )?;
        Ok(v.snapshot)
    })
}
pub fn load_snapshot(
    db: &EncryptedDatabase,
    c: &AccountContext,
    id: &str,
) -> Result<ActionSnapshot> {
    read(db, |cn| {
        let v = load_snapshot_connection(cn, id)?;
        if v.command.request.scope.context != *c {
            return Err(StoreError::Invalid);
        }
        Ok(v)
    })
}
pub(crate) fn load_snapshot_connection(cn: &Connection, id: &str) -> Result<ActionSnapshot> {
    Ok(snapshot_raw(cn, id)?.ok_or(StoreError::Invalid)?.snapshot)
}
pub fn refresh(db: &mut EncryptedDatabase, id: &str, q: &ActionRequest) -> Result<ActionReport> {
    refresh_with_checkpoint(db, id, q, || {})
}
#[doc(hidden)]
pub fn refresh_with_checkpoint(
    db: &mut EncryptedDatabase,
    id: &str,
    q: &ActionRequest,
    checkpoint: impl FnOnce(),
) -> Result<ActionReport> {
    if !valid_id(id) {
        return Err(StoreError::Invalid);
    }
    db.write_domain(|tx|{let cursor=cursor(tx)?;let report=core::replay(q,&source(tx,q,&cursor)?)?;let v=Cache{cursor,id:id.into(),report:report.clone()};let b=serde_json::to_vec(&v)?;
        let old:Option<(String,String)>=tx.query_row("SELECT owner,account FROM action_projection_cache WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
        let c=&q.scope.context;if old.is_some_and(|v|v!=(c.owner.clone(),c.account.clone())){return Err(StoreError::Invalid)}
        tx.execute("INSERT INTO action_projection_cache VALUES(?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET body_json=excluded.body_json,body_sha256=excluded.body_sha256",params![id,c.owner,c.account,b,bytes_hash(&b)])?;checkpoint();Ok(report)
    })
}
fn cached(cn: &Connection, c: &AccountContext, id: &str) -> Result<ActionReport> {
    let(b,h)=cn.query_row("SELECT body_json,body_sha256 FROM action_projection_cache WHERE id=?1 AND owner=?2 AND account=?3",params![id,c.owner,c.account],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,String>(1)?)))?;
    let v: Cache = decode(&b, &h)?;
    if v.id != id
        || v.report.request.scope.context != *c
        || v.cursor != cursor(cn)?
        || core::replay(
            &v.report.request,
            &source(cn, &v.report.request, &v.cursor)?,
        )? != v.report
    {
        return Err(StoreError::Invalid);
    }
    Ok(v.report)
}
pub fn load_cache(db: &EncryptedDatabase, c: &AccountContext, id: &str) -> Result<ActionReport> {
    read(db, |cn| cached(cn, c, id))
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id FROM corporate_action_applications ORDER BY rowid")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut records = vec![];
    for id in ids {
        let v = record_raw(cn, &id)?.ok_or(StoreError::Invalid)?;
        let row: i64 = cn.query_row(
            "SELECT rowid FROM corporate_action_applications WHERE id=?1",
            [&id],
            |r| r.get(0),
        )?;
        let previous: i64 = cn.query_row(
            "SELECT COALESCE(MAX(rowid),0) FROM corporate_action_applications WHERE rowid<?1",
            [row],
            |r| r.get(0),
        )?;
        if v.cursor.records != previous {
            return Err(StoreError::Invalid);
        }
        validate_record(cn, &v)?;
        records.push(v);
    }
    let ids = cn
        .prepare("SELECT id FROM action_projection_snapshots ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut snapshots = vec![];
    for id in ids {
        snapshots.push(snapshot_raw(cn, &id)?.ok_or(StoreError::Invalid)?);
    }
    Ok((
        records.len() as u64,
        snapshots.len() as u64,
        serde_json::to_vec(&(VERSION, records, snapshots))?,
    ))
}
pub(crate) fn audit_caches(cn: &Connection) -> Result<(u64, Vec<u8>)> {
    let ids = cn
        .prepare("SELECT id,body_json,body_sha256 FROM action_projection_cache ORDER BY id")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut reports = vec![];
    for (id, b, h) in ids {
        let v: Cache = decode(&b, &h)?;
        reports.push(cached(cn, &v.report.request.scope.context, &id)?);
    }
    Ok((reports.len() as u64, fingerprint(&reports).into_bytes()))
}
