//! Exact owner-reviewed association; never posts or invents cash.
use crate::{action_application::{self, FinancialPrefix}, events, vault::EncryptedDatabase};
use nanfeng_core::{action_application::{ActionRequest, ActionReport}, events::{Journal, Evidence}, identity::valid_id, research::fingerprint};
use serde::{Serialize, Deserialize};
const SOURCE: &str = "corporate-dividend-income-v1";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Choice {
    pub request: ActionRequest,
    pub entitlement: nanfeng_core::action_application::DividendEntitlement,
    pub cash: Vec<CashChoice>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub paid_receipt: Option<Saved>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CashChoice {
    pub root: String,
    pub amount: String,
    pub currency: String,
    pub effective_ms: i64,
    pub source: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct View { pub account: String, pub business_ms: i64, pub as_of_ms: i64, pub choices: Vec<Choice>, pub issues: Vec<String> }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Draft { pub account: String, pub business_ms: i64, pub application_id: String, pub cash_root: String, pub evidence: String }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Preview { pub token: String, pub receipt: Receipt, pub prefix: FinancialPrefix }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Saved { pub token: String, pub receipt: Receipt }
pub(crate) fn receipt_token(receipt: &Receipt) -> String {
    if !receipt.cash_roots.is_empty(){return fingerprint(&(&receipt.request,&receipt.application_id,&receipt.cash_root,&receipt.cash_roots,&receipt.entitlement_fingerprint,receipt.dividend_income_confirmed,&receipt.evidence))}
    fingerprint(&(&receipt.request, &receipt.application_id, &receipt.cash_root,
        &receipt.entitlement_fingerprint, receipt.dividend_income_confirmed, &receipt.evidence))
}

impl<K: crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K> {
    /// Scopes come from existing applied actions, never a frontend JSON/hash.
    pub fn dividend_receipt_view(&mut self, account: &str, business_ms: i64, now: i64) -> std::result::Result<View, String> {
        if !(0..=253402300799999).contains(&now) || business_ms < 0 || business_ms > now { return Err("dividend_view_time_invalid".into()); }
        let info = self.account(account)?;
        let context = self.context(&info);
        let db = self.vault.database();
        let requests = db.read_domain(|cn| -> Result<Vec<ActionRequest>> {
            let mut stmt = cn.prepare("SELECT body_json FROM corporate_action_applications WHERE owner=?1 AND account=?2 AND recorded_ms<=?3 ORDER BY rowid DESC LIMIT 129").map_err(err)?;
            let rows = stmt.query_map(rusqlite::params![context.owner, account, now], |r| r.get::<_, Vec<u8>>(0)).map_err(err)?;
            let bodies = rows.collect::<std::result::Result<Vec<_>, _>>().map_err(err)?;
            if bodies.len() > 128 { return Err("dividend_view_scope_limit_use_narrower_history".into()); }
            let mut requests = Vec::new();
            for bytes in bodies {
                let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(crate::parser_feedback::readback).map_err(err)?;
                let mut request: ActionRequest = serde_json::from_value(value.get("request").cloned().ok_or("dividend_application_request_missing")?).map_err(crate::parser_feedback::readback_value).map_err(err)?;
                if request.scope.context != context { return Err("dividend_application_context_invalid".into()); }
                request.scope.history = None;
                request.business_ms = business_ms; request.known_ms = now;
                if !requests.contains(&request) { requests.push(request); }
            }
            Ok(requests)
        }).map_err(|e| e.to_string())?;
        let prefix = db.read(FinancialPrefix::capture).map_err(|e| e.to_string())?;
        let journal = events::read_journal(db, &context).map_err(|e| e.to_string())?;
        let active = journal.active_at(now).map_err(|e| e.to_string())?;
        let paid = db.read_domain(|cn| -> Result<Vec<Saved>> {
            events::source_bindings(cn).map_err(err)?.into_iter()
                .filter(|b|b.source==SOURCE&&b.context==context&&b.recorded_ms<=now)
                .map(|b|{let receipt:Receipt=serde_json::from_slice(&b.evidence.raw).map_err(err)?;Ok(Saved{token:receipt_token(&receipt),receipt})}).collect()
        }).map_err(|e|e.to_string())?;
        let mut choices = Vec::new();
        let mut issues = Vec::new();
        for request in requests {
            let position = action_application::financial_position_at(db, request.clone(), &prefix).map_err(|e| e.to_string())?;
            let request = position.request.clone();
            if let Some(issue) = &position.issue { issues.push(format!("{}: {issue}", request.scope.listing)); }
            if let Some(report) = position.action_report {
                for entitlement in report.dividends {
                    let mut cash = Vec::new();
                    if !entitlement.cash_booked && entitlement.due {
                        for row in &active {
                            let candidate = Receipt { request: request.clone(), application_id: entitlement.application_id.clone(), cash_root: row.root.clone(),cash_roots:vec![], entitlement_fingerprint: fingerprint(&entitlement), dividend_income_confirmed: true, recorded_ms: now, evidence: "candidate_only".into() };
                            if check_cash(&journal, &request, &candidate, &entitlement).is_ok() {
                                let fact = row.event.action.fact().ok_or("dividend_cash_not_a_fact")?;
                                cash.push(CashChoice { root: row.root.clone(), amount: fact.amount.to_string(), currency: fact.currency.clone(), effective_ms: fact.effective_ms, source: row.event.evidence.source.clone() });
                            }
                        }
                    }
                    let paid_receipt=paid.iter().find(|s|s.receipt.application_id==entitlement.application_id).cloned();
                    choices.push(Choice { request: request.clone(), entitlement, cash, paid_receipt });
                }
            }
        }
        Ok(View { account: account.into(), business_ms, as_of_ms: now, choices, issues })
    }
    pub fn prepare_dividend_receipt(&mut self, draft: Draft, now: i64) -> std::result::Result<Preview, String> {
        self.financial_writable()?;
        self.pending_dividend_receipt = None;
        if draft.evidence.trim().is_empty() || draft.evidence.len() > 2048 { return Err("dividend_evidence_required".into()); }
        let before = self.vault.database().read(FinancialPrefix::capture).map_err(|e| e.to_string())?;
        let view = self.dividend_receipt_view(&draft.account, draft.business_ms, now)?;
        let choice = view.choices.into_iter().find(|c| c.entitlement.application_id == draft.application_id).ok_or("dividend_entitlement_missing")?;
        if !choice.cash.iter().any(|c| c.root == draft.cash_root) { return Err("dividend_cash_not_eligible".into()); }
        let receipt = Receipt { request: choice.request, application_id: draft.application_id, cash_root: draft.cash_root,cash_roots:vec![], entitlement_fingerprint: fingerprint(&choice.entitlement), dividend_income_confirmed: true, recorded_ms: now, evidence: draft.evidence };
        let prefix = self.vault.database().read(FinancialPrefix::capture).map_err(|e| e.to_string())?;
        if prefix != before { return Err("dividend_preview_source_changed_prepare_again".into()); }
        let preview = Preview { token: receipt_token(&receipt), receipt, prefix };
        self.pending_dividend_receipt = Some(Box::new(preview.clone()));
        Ok(preview)
    }
    pub fn read_dividend_receipt(&mut self, token: &str) -> std::result::Result<Option<Saved>, String> {
        if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("dividend_token_invalid".into()); }
        let owner = self.owner.clone();
        self.vault.database().read_domain(|cn| -> Result<_> {
            for b in events::source_bindings(cn).map_err(err)?.into_iter().filter(|b| b.source == SOURCE && b.context.owner == owner) {
                let receipt: Receipt = serde_json::from_slice(&b.evidence.raw).map_err(crate::parser_feedback::readback).map_err(err)?;
                if receipt_token(&receipt) == token { return Ok(Some(Saved { token: token.into(), receipt })); }
            }
            Ok(None)
        }).map_err(|e| e.to_string())
    }
    pub fn finish_dividend_receipt(&mut self, token: &str, confirmed: bool, now: i64) -> std::result::Result<Option<Saved>, String> {
        self.financial_writable()?;
        if !confirmed { return Ok(None); }
        if let Some(saved) = self.read_dividend_receipt(token)? { return Ok(Some(saved)); }
        let preview = self.pending_dividend_receipt.as_ref().ok_or("dividend_preview_expired")?.as_ref().clone();
        if preview.token != token || now < preview.receipt.recorded_ms || now > 253402300799999 { return Err("dividend_preview_token_or_time_invalid".into()); }
        if self.vault.database().read(FinancialPrefix::capture).map_err(|e| e.to_string())? != preview.prefix { return Err("dividend_preview_source_changed_prepare_again".into()); }
        let mut receipt = preview.receipt;
        receipt.recorded_ms = now;
        bind_checked(self.vault.database(), &receipt, &self.owner, Some(&preview.prefix)).map_err(|e| e.to_string())?;
        self.pending_dividend_receipt = None;
        Ok(Some(Saved { token: token.into(), receipt }))
    }
    pub fn confirm_dividend_cash_receipt(&mut self, receipt: &Receipt, confirmed: bool, now: i64) -> std::result::Result<bool, String> {
        self.financial_writable()?;
        if receipt.request.scope.context.owner != self.owner || receipt.recorded_ms != now {
            return Err("dividend_receipt_identity_or_time_invalid".into());
        }
        if !confirmed { return Ok(false); }
        bind(self.vault.database(), receipt, &self.owner).map_err(|e| e.to_string())?;
        Ok(true)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub request: ActionRequest,
    pub application_id: String,
    pub cash_root: String,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub cash_roots: Vec<String>,
    pub entitlement_fingerprint: String,
    pub dividend_income_confirmed: bool,
    pub recorded_ms: i64,
    pub evidence: String,
}
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)] Vault(#[from] crate::vault::VaultError),
    #[error("{0}")] Invalid(String),
}
impl From<&str> for Error { fn from(value: &str) -> Self { Self::Invalid(value.into()) } }
type Result<T> = std::result::Result<T, Error>;
fn err(e: impl std::fmt::Display) -> Error { Error::Invalid(e.to_string()) }

pub fn bind(db: &mut EncryptedDatabase, receipt: &Receipt, actor: &str) -> Result<()> {
    bind_checked(db, receipt, actor, None)
}
fn bind_checked(db: &mut EncryptedDatabase, receipt: &Receipt, actor: &str, expected_prefix: Option<&FinancialPrefix>) -> Result<()> {
    bind_checked_with_source(db, receipt, actor, expected_prefix, None)
}
pub(crate) fn bind_checked_with_source(db: &mut EncryptedDatabase, receipt: &Receipt, actor: &str, expected_prefix: Option<&FinancialPrefix>, source_binding: Option<&events::CashSourceBinding>) -> Result<()> {
    bind_checked_with_source_posting(db, receipt, actor, expected_prefix, source_binding, None)
}
/// The caller's reviewed source-first cash command and both original bindings
/// commit together; this still uses the single existing cash Journal writer.
pub(crate) fn bind_checked_with_source_posting(db: &mut EncryptedDatabase, receipt: &Receipt, actor: &str, expected_prefix: Option<&FinancialPrefix>, source_binding: Option<&events::CashSourceBinding>, posting: Option<&nanfeng_core::events::Command>) -> Result<()> {
    let bindings:Vec<_>=source_binding.into_iter().cloned().collect();
    bind_checked_with_source_postings(db,receipt,actor,expected_prefix,&bindings,posting)
}
pub(crate) fn bind_checked_with_source_postings(db: &mut EncryptedDatabase, receipt: &Receipt, actor: &str, expected_prefix: Option<&FinancialPrefix>, source_bindings: &[events::CashSourceBinding], posting: Option<&nanfeng_core::events::Command>) -> Result<()> {
    let roots=if receipt.cash_roots.is_empty(){vec![receipt.cash_root.clone()]}else{receipt.cash_roots.clone()};
    if roots.first()!=Some(&receipt.cash_root)||roots.len()>16||roots.iter().any(|r|!valid_id(r))||roots.iter().collect::<std::collections::BTreeSet<_>>().len()!=roots.len(){return Err("dividend_cash_roots_invalid".into())}
    if let Some(command)=posting {
        if source_bindings.len()!=roots.len() || source_bindings.iter().map(|b|&b.event_id).collect::<std::collections::BTreeSet<_>>()!=roots.iter().collect::<std::collections::BTreeSet<_>>() || command.context!=receipt.request.scope.context || command.id!=receipt.cash_root || command.events.iter().map(|e|&e.id).collect::<Vec<_>>()!=roots.iter().collect::<Vec<_>>() {
            return Err("dividend_source_first_command_invalid".into());
        }
    }
    for binding in source_bindings {
        if binding.context != receipt.request.scope.context || !roots.contains(&binding.event_id)
            || binding.recorded_ms != receipt.recorded_ms || binding.source != crate::broker_dividend_receipts::SOURCE {
            return Err("dividend_broker_binding_context_invalid".into());
        }
    }
    if actor != receipt.request.scope.context.owner || !valid_id(actor) || !valid_id(&receipt.application_id)
        || !valid_id(&receipt.cash_root) || !receipt.dividend_income_confirmed || receipt.evidence.trim().is_empty()
        || receipt.evidence.len() > 2048 || receipt.recorded_ms < receipt.request.known_ms
        || receipt.request.business_ms > receipt.recorded_ms || receipt.recorded_ms > 253402300799999 {
        return Err("dividend_receipt_identity_or_review_invalid".into());
    }
    let existing = db.read_domain(|cn| -> Result<_> {
        Ok(events::source_bindings(cn).map_err(err)?.into_iter().find(|b| b.context == receipt.request.scope.context && b.source == SOURCE && b.natural_key == receipt.application_id))
    })?;
    if let Some(existing) = existing {
        let saved: Receipt = serde_json::from_slice(&existing.evidence.raw).map_err(crate::parser_feedback::readback).map_err(err)?;
        if !source_bindings.is_empty() { return Err("dividend_entitlement_already_associated_review_source".into()); }
        return if &saved == receipt { Ok(()) } else { Err("dividend_receipt_conflict".into()) };
    }
    let prefix = db.read(FinancialPrefix::capture).map_err(err)?;
    if expected_prefix.is_some_and(|expected| expected != &prefix) { return Err("dividend_receipt_source_changed".into()); }
    let mut request = receipt.request.clone(); request.known_ms = receipt.recorded_ms;
    let report = action_application::financial_position_at(db, request.clone(), &prefix).map_err(err)?;
    if report.request.scope != receipt.request.scope { return Err("dividend_receipt_scope_changed".into()); }
    let report = report.action_report.ok_or("dividend_entitlement_missing")?;
    let entitlement = report.dividends.iter().find(|e| e.application_id == receipt.application_id).ok_or("dividend_entitlement_missing")?;
    if entitlement.cash_booked || fingerprint(entitlement) != receipt.entitlement_fingerprint {
        return Err("dividend_entitlement_changed_or_already_booked".into());
    }
    db.write_domain(|tx| -> Result<()> {
        let all = events::source_bindings(tx).map_err(err)?;
        for binding in source_bindings {
            if all.iter().any(|b| b.context.owner == actor && b.source == binding.source && b.natural_key == binding.natural_key) {
                return Err("dividend_broker_source_already_associated".into());
            }
        }
        if let Some(existing) = all.iter().find(|b| b.context == request.scope.context && b.source == SOURCE && b.natural_key == receipt.application_id) {
            let saved: Receipt = serde_json::from_slice(&existing.evidence.raw).map_err(crate::parser_feedback::readback).map_err(err)?;
            if !source_bindings.is_empty() { return Err("dividend_entitlement_already_associated_review_source".into()); }
            return if &saved == receipt { Ok(()) } else { Err("dividend_receipt_conflict".into()) };
        }
        if FinancialPrefix::capture(tx).map_err(err)? != prefix { return Err("dividend_receipt_source_changed".into()); }
        for binding in all.iter().filter(|b|b.context==request.scope.context&&b.source==SOURCE){
            let prior:Receipt=serde_json::from_slice(&binding.evidence.raw).map_err(crate::parser_feedback::readback).map_err(err)?;
            if roots.contains(&prior.cash_root)||prior.cash_roots.iter().any(|r|roots.contains(r)){return Err("dividend_cash_already_associated".into())}
        }
        let bodies: Vec<Vec<u8>> = tx.prepare("SELECT body_json FROM corporate_action_applications WHERE owner=?1 AND account=?2")
            .map_err(err)?.query_map(rusqlite::params![actor, request.scope.context.account], |row| row.get(0)).map_err(err)?
            .collect::<std::result::Result<_, _>>().map_err(err)?;
        for bytes in bodies {
            let body: serde_json::Value = serde_json::from_slice(&bytes).map_err(crate::parser_feedback::readback).map_err(err)?;
            if body.get("record").and_then(|v| v.get("body")).and_then(|v| v.get("cash_root")).and_then(|v| v.as_str()).is_some_and(|r|roots.iter().any(|root|root==r)) {
                return Err("dividend_cash_already_associated_with_corporate_action".into());
            }
        }
        if let Some(command)=posting {
            for event in &command.events {
                if let Some(fact)=event.action.fact() {
                    if !crate::broker_economic_events::cash_order_compatible(tx,&command.context,fact.effective_ms,receipt.recorded_ms,&fact.order_domain).map_err(err)? {
                        return Err("BROKER_CASH_ORDER_DOMAIN_REVIEW_REQUIRED".into());
                    }
                }
            }
            for binding in source_bindings {
                if crate::broker_economic_events::cash_source_claimed(tx,&binding.context.owner,&binding.natural_key).map_err(err)? {
                    return Err("BROKER_CASH_SOURCE_ALREADY_CLAIMED".into());
                }
            }
            events::append_tx(tx,command,||Ok(receipt.recorded_ms)).map_err(err)?;
        }
        let journal = events::load(tx, &request.scope.context).map_err(err)?;
        check_cash(&journal, &request, receipt, entitlement)?;
        events::bind_source_tx(tx, &events::CashSourceBinding {
            context: request.scope.context.clone(), source: SOURCE.into(), natural_key: receipt.application_id.clone(),
            event_id: receipt.cash_root.clone(), evidence: Evidence { source: SOURCE.into(), natural_key: receipt.application_id.clone(),
                version: "1".into(), raw: serde_json::to_vec(receipt).map_err(err)? }, recorded_ms: receipt.recorded_ms,
        }).map_err(err)?;
        for binding in source_bindings { events::bind_source_tx(tx, binding).map_err(err)?; }
        Ok(())
    }).map_err(err)
}

fn check_cash(journal: &Journal, request: &ActionRequest, receipt: &Receipt,
    entitlement: &nanfeng_core::action_application::DividendEntitlement) -> Result<()> {
    let active = journal.active_at(request.known_ms).map_err(err)?;
    if !receipt.cash_roots.is_empty(){
        let mut sum=entitlement.net.checked_sub_exact(entitlement.net).map_err(err)?;
        for root in &receipt.cash_roots{
            let cash=active.iter().find(|r|&r.root==root&&r.event.id==*root).ok_or("dividend_cash_not_active")?;
            let fact=cash.event.action.fact().ok_or("dividend_cash_not_a_fact")?;
            if cash.revision!=1||cash.recorded_ms!=receipt.recorded_ms||fact.currency!=entitlement.currency||fact.effective_ms<entitlement.payable_ms||fact.effective_ms>request.business_ms||!crate::broker_dividend_legs::matches_associated_cash(cash,receipt){return Err("dividend_source_cash_leg_invalid".into())}
            sum=sum.checked_add_exact(fact.amount).map_err(err)?;
        }
        if sum!=entitlement.net||!entitlement.net.is_positive(){return Err("dividend_source_cash_legs_net_invalid".into())}
        return Ok(())
    }
    let cash = active.iter().find(|r| r.root == receipt.cash_root && r.event.id == receipt.cash_root).ok_or("dividend_cash_not_active")?;
    let fact = cash.event.action.fact().ok_or("dividend_cash_not_a_fact")?;
    if cash.revision != 1 || cash.recorded_ms > receipt.recorded_ms || fact.currency != entitlement.currency
        || fact.currency != request.scope.context.currency || fact.amount != entitlement.net || !fact.amount.is_positive()
        || fact.effective_ms < entitlement.payable_ms || fact.effective_ms > request.business_ms {
        return Err("dividend_cash_currency_amount_or_date_invalid".into());
    }
    Ok(())
}

/// Verified cash associations at precisely the caller's frozen financial prefix.
/// Shared by valuation and analysis; a later association cannot repair an old read.
pub(crate) fn booked_receipts_at(db: &EncryptedDatabase, request: &ActionRequest, prefix: &FinancialPrefix, report: &ActionReport) -> Result<Vec<(Receipt, nanfeng_core::action_application::DividendEntitlement)>> {
    let (Some(bindings), Some(cash_end)) = (prefix.dividend_bindings, prefix.dividend_cash) else { return Ok(vec![]); };
    if report.dividends.is_empty() { return Ok(vec![]); }
    db.read_domain(|cn| {
        let current = FinancialPrefix::capture(cn).map_err(err)?;
        if bindings < 0 || cash_end < 0 || current.dividend_bindings.is_none_or(|n| bindings > n)
            || current.dividend_cash.is_none_or(|n| cash_end > n) { return Err("dividend_receipt_prefix_invalid".into()); }
        let all = events::source_bindings(cn).map_err(err)?;
        let journal = events::load(cn, &request.scope.context).map_err(err)?;
        let journal = Journal::from_records(request.scope.context.clone(), journal.records().iter().filter(|r| r.seq <= cash_end).cloned().collect()).map_err(err)?;
        let mut paid = Vec::new();
        for binding in all.iter().filter(|b| b.source == SOURCE && b.context == request.scope.context && b.recorded_ms <= request.known_ms) {
            let row: i64 = cn.query_row("SELECT rowid FROM cash_source_bindings WHERE owner=?1 AND account=?2 AND source=?3 AND natural_key=?4",
                rusqlite::params![binding.context.owner, binding.context.account, SOURCE, binding.natural_key], |r| r.get(0)).map_err(err)?;
            if row > bindings { continue; }
            let receipt: Receipt = serde_json::from_slice(&binding.evidence.raw).map_err(crate::parser_feedback::readback).map_err(err)?;
            if receipt.application_id != binding.natural_key || receipt.cash_root != binding.event_id || !receipt.dividend_income_confirmed
                || receipt.request.scope != request.scope || receipt.recorded_ms != binding.recorded_ms
                || receipt.recorded_ms < receipt.request.known_ms || receipt.request.business_ms > receipt.recorded_ms {
                return Err("dividend_receipt_binding_invalid".into());
            }
            if let Some(entitlement) = report.dividends.iter().find(|e| e.application_id == receipt.application_id) {
                // due is time-dependent; the immutable entitlement identity is not.
                let mut original = entitlement.clone(); original.cash_booked = false; original.due = receipt.request.business_ms >= original.payable_ms;
                if fingerprint(&original) != receipt.entitlement_fingerprint { return Err("dividend_receipt_entitlement_invalid".into()); }
                if check_cash(&journal, request, &receipt, entitlement).is_ok() { paid.push((receipt,entitlement.clone())); }
            }
        }
        Ok(paid)
    })
}

pub(crate) fn mark_booked(db: &EncryptedDatabase, request: &ActionRequest, prefix: &FinancialPrefix, report: &mut ActionReport) -> Result<()> {
    for (receipt, _) in booked_receipts_at(db, request, prefix, report)? {
        if let Some(entitlement) = report.dividends.iter_mut().find(|e|e.application_id==receipt.application_id) { entitlement.cash_booked=true; }
    }
    Ok(())
}
