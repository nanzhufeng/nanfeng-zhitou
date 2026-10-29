//! Read-only reconciliation between derived settled trade cash effects and confirmed cash facts.
//! Pairing never creates, revises, or reverses a trade or cash event.
use crate::{
    accounts::valid_currency_code,
    decimal::DecimalValue,
    events::{AccountContext, Evidence, Journal, valid_id},
    fx_reporting::{
        self, Conversion, ConversionRequest, ConversionStatus, ExplicitFxPath, FxInputs,
    },
    research::fingerprint,
    trade_cash_effects,
    trade_executions::TradeExecution,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_TIME_MS: i64 = 253_402_300_799_999;
pub const TRADE_CASH_RECONCILIATION_VERSION: &str = "trade-cash-reconciliation-v2-fx-proof";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BindingAction {
    Pair {
        trade_event: String,
        cash_root: String,
    },
    PairFx {
        trade_event: String,
        cash_root: String,
        #[serde(with = "crate::integer_text")]
        max_age_ms: i64,
        currency_path: Vec<String>,
    },
    Revoke {
        target: String,
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindingEvent {
    pub id: String,
    pub context: AccountContext,
    pub evidence: Evidence,
    pub action: BindingAction,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Exact,
    Missing,
    CashRevisedOrReversed,
    AmountMismatch,
    SettlementTimeMismatch,
    FxSelectionRequired,
    FxUnavailable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub trade_event: String,
    pub expected_trade_cash: DecimalValue,
    pub trade_currency: String,
    pub cash_currency: String,
    pub expected_cash: Option<DecimalValue>,
    #[serde(with = "crate::integer_text")]
    pub settlement_ms: i64,
    pub binding_event: Option<String>,
    pub cash_root: Option<String>,
    pub cash_event: Option<String>,
    pub actual_cash: Option<DecimalValue>,
    pub fx: Option<Conversion>,
    pub fx_issue: Option<String>,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub version: String,
    pub context: AccountContext,
    pub items: Vec<Item>,
    pub exact: u64,
    pub unpaired: u64,
    pub review_required: u64,
    pub orphaned_bindings: Vec<String>,
    pub input_fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReconciliationError {
    #[error("成交现金配对字段无效")]
    Invalid,
    #[error("成交现金配对撤回目标无效")]
    InvalidTarget,
    #[error("同一成交或现金事实被重复配对")]
    DuplicatePair,
}

fn text(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

impl BindingEvent {
    pub fn validate(&self) -> Result<(), ReconciliationError> {
        self.context
            .validate()
            .map_err(|_| ReconciliationError::Invalid)?;
        self.evidence
            .validate()
            .map_err(|_| ReconciliationError::Invalid)?;
        if !valid_id(&self.id) || !(0..=MAX_TIME_MS).contains(&self.recorded_ms) {
            return Err(ReconciliationError::Invalid);
        }
        match &self.action {
            BindingAction::Pair {
                trade_event,
                cash_root,
            } if valid_id(trade_event) && valid_id(cash_root) => Ok(()),
            BindingAction::PairFx {
                trade_event,
                cash_root,
                max_age_ms,
                currency_path,
            } if valid_id(trade_event)
                && valid_id(cash_root)
                && (0..=86_400_000).contains(max_age_ms)
                && (2..=4).contains(&currency_path.len())
                && currency_path.iter().all(|value| valid_currency_code(value))
                && currency_path.iter().collect::<BTreeSet<_>>().len() == currency_path.len()
                && currency_path.last() == Some(&self.context.currency) =>
            {
                Ok(())
            }
            BindingAction::Revoke { target, reason }
                if valid_id(target) && target != &self.id && text(reason) =>
            {
                Ok(())
            }
            _ => Err(ReconciliationError::Invalid),
        }
    }
}

fn active_bindings<'a>(
    events: &'a [BindingEvent],
    context: &AccountContext,
    known_ms: i64,
) -> Result<Vec<&'a BindingEvent>, ReconciliationError> {
    if !(0..=MAX_TIME_MS).contains(&known_ms) {
        return Err(ReconciliationError::Invalid);
    }
    let mut ids = BTreeSet::new();
    for event in events {
        event.validate()?;
        if &event.context != context || !ids.insert(&event.id) {
            return Err(ReconciliationError::Invalid);
        }
    }
    let mut known: Vec<_> = events
        .iter()
        .filter(|event| event.recorded_ms <= known_ms)
        .collect();
    known.sort_by_key(|event| (event.recorded_ms, &event.id));
    let mut pairs = BTreeMap::new();
    let mut revoked = BTreeSet::new();
    let mut evidence = BTreeSet::new();
    for event in known {
        let key = (
            event.evidence.source.as_str(),
            event.evidence.natural_key.as_str(),
            event.evidence.version.as_str(),
        );
        if !evidence.insert(key) {
            return Err(ReconciliationError::Invalid);
        }
        match &event.action {
            BindingAction::Pair { .. } | BindingAction::PairFx { .. } => {
                pairs.insert(event.id.as_str(), event);
            }
            BindingAction::Revoke { target, .. } => {
                let Some(original) = pairs.get(target.as_str()) else {
                    return Err(ReconciliationError::InvalidTarget);
                };
                if original.recorded_ms >= event.recorded_ms || !revoked.insert(target.as_str()) {
                    return Err(ReconciliationError::InvalidTarget);
                }
            }
        }
    }
    Ok(pairs
        .into_iter()
        .filter_map(|(id, event)| (!revoked.contains(id)).then_some(event))
        .collect())
}

pub fn validate_bindings(
    events: &[BindingEvent],
    context: &AccountContext,
    known_ms: i64,
) -> Result<(), ReconciliationError> {
    let active = active_bindings(events, context, known_ms)?;
    let mut trades = BTreeSet::new();
    let mut cash_roots = BTreeSet::new();
    for binding in active {
        let (trade_event, cash_root) = match &binding.action {
            BindingAction::Pair {
                trade_event,
                cash_root,
            }
            | BindingAction::PairFx {
                trade_event,
                cash_root,
                ..
            } => (trade_event, cash_root),
            BindingAction::Revoke { .. } => unreachable!(),
        };
        if !trades.insert(trade_event) || !cash_roots.insert(cash_root) {
            return Err(ReconciliationError::DuplicatePair);
        }
    }
    Ok(())
}

pub fn reconcile(
    trades: &[TradeExecution],
    cash: &Journal,
    bindings: &[BindingEvent],
    cash_sequence: i64,
    business_ms: i64,
    known_ms: i64,
) -> Result<Report, ReconciliationError> {
    reconcile_with_fx(
        trades,
        cash,
        bindings,
        &FxInputs {
            rates: vec![],
            contexts: vec![],
        },
        cash_sequence,
        business_ms,
        known_ms,
    )
}

pub fn reconcile_with_fx(
    trades: &[TradeExecution],
    cash: &Journal,
    bindings: &[BindingEvent],
    fx_inputs: &FxInputs,
    cash_sequence: i64,
    business_ms: i64,
    known_ms: i64,
) -> Result<Report, ReconciliationError> {
    if cash_sequence < 0
        || !(0..=MAX_TIME_MS).contains(&business_ms)
        || !(0..=MAX_TIME_MS).contains(&known_ms)
    {
        return Err(ReconciliationError::Invalid);
    }
    if trades
        .iter()
        .any(|trade| trade.owner != cash.context().owner || trade.account != cash.context().account)
    {
        return Err(ReconciliationError::Invalid);
    }
    let amounts = trade_cash_effects::amounts_at(trades, business_ms, known_ms)
        .map_err(|_| ReconciliationError::Invalid)?;
    let expected: Vec<_> = amounts
        .into_iter()
        .filter(|amount| {
            amount.effective_by_cutoff && amount.amount.decimal() != rust_decimal::Decimal::ZERO
        })
        .collect();
    let expected_ids: BTreeSet<_> = expected
        .iter()
        .map(|amount| amount.trade_id.as_str())
        .collect();
    let currencies: BTreeMap<_, _> = trades
        .iter()
        .map(|trade| (trade.id.as_str(), trade.currency.as_str()))
        .collect();
    let active = active_bindings(bindings, cash.context(), known_ms)?;
    let mut by_trade = BTreeMap::new();
    let mut cash_roots = BTreeSet::new();
    for binding in active {
        let (trade_event, cash_root) = match &binding.action {
            BindingAction::Pair {
                trade_event,
                cash_root,
            }
            | BindingAction::PairFx {
                trade_event,
                cash_root,
                ..
            } => (trade_event, cash_root),
            BindingAction::Revoke { .. } => unreachable!(),
        };
        if by_trade.insert(trade_event.as_str(), binding).is_some()
            || !cash_roots.insert(cash_root.as_str())
        {
            return Err(ReconciliationError::DuplicatePair);
        }
    }
    let orphaned_bindings: Vec<String> = by_trade
        .iter()
        .filter_map(|(trade, binding)| {
            (!expected_ids.contains(trade)).then_some(binding.id.clone())
        })
        .collect();
    let heads = cash.heads_at(cash_sequence);
    let mut items = Vec::with_capacity(expected.len());
    for amount in expected {
        let trade_currency = currencies
            .get(amount.trade_id.as_str())
            .ok_or(ReconciliationError::Invalid)?
            .to_string();
        let cash_currency = cash.context().currency.clone();
        let Some(binding) = by_trade.get(amount.trade_id.as_str()) else {
            let native = trade_currency == cash_currency;
            items.push(Item {
                trade_event: amount.trade_id,
                expected_trade_cash: amount.amount,
                trade_currency,
                cash_currency,
                expected_cash: native.then_some(amount.amount),
                settlement_ms: amount.settlement_ms,
                binding_event: None,
                cash_root: None,
                cash_event: None,
                actual_cash: None,
                fx: None,
                fx_issue: (!native).then(|| "fx_selection_required".into()),
                status: if native {
                    Status::Missing
                } else {
                    Status::FxSelectionRequired
                },
            });
            continue;
        };
        let (cash_root, conversion, fx_issue, expected_cash, fx_ready) = match &binding.action {
            BindingAction::Pair { cash_root, .. } => {
                let ready = trade_currency == cash_currency;
                (
                    cash_root,
                    None,
                    (!ready).then(|| "fx_selection_required".into()),
                    ready.then_some(amount.amount),
                    ready,
                )
            }
            BindingAction::PairFx {
                cash_root,
                max_age_ms,
                currency_path,
                ..
            } => {
                let request = ConversionRequest {
                    owner: cash.context().owner.clone(),
                    base: trade_currency.clone(),
                    quote: cash_currency.clone(),
                    amount: amount.amount,
                    at_ms: amount.settlement_ms,
                    known_ms: binding.recorded_ms,
                    max_age_ms: *max_age_ms,
                };
                let value = if currency_path.len() == 2 {
                    if currency_path.first() != Some(&trade_currency)
                        || currency_path.last() != Some(&cash_currency)
                    {
                        let mut invalid = fx_reporting::convert(
                            &FxInputs {
                                rates: vec![],
                                contexts: vec![],
                            },
                            &request,
                        );
                        invalid.issue = Some("fx_currency_path_mismatch".into());
                        invalid
                    } else {
                        fx_reporting::convert(fx_inputs, &request)
                    }
                } else {
                    fx_reporting::convert_path(
                        fx_inputs,
                        &request,
                        &ExplicitFxPath {
                            currencies: currency_path.clone(),
                        },
                    )
                };
                let ready = matches!(
                    value.status,
                    ConversionStatus::Direct | ConversionStatus::ExplicitPath
                ) && value.amount.is_some();
                let issue = value.issue.clone();
                let converted = value.amount;
                (cash_root, Some(value), issue, converted, ready)
            }
            BindingAction::Revoke { .. } => unreachable!(),
        };
        let head = heads.get(cash_root.as_str()).copied();
        let fact = head.and_then(|record| record.event.action.fact());
        let status = if !fx_ready {
            if matches!(binding.action, BindingAction::PairFx { .. }) {
                Status::FxUnavailable
            } else {
                Status::FxSelectionRequired
            }
        } else {
            let expected_cash = expected_cash.expect("ready conversion has amount");
            match (head, fact) {
                (None, _) | (_, None) => Status::CashRevisedOrReversed,
                (Some(_), Some(fact)) if fact.amount != expected_cash => Status::AmountMismatch,
                (Some(_), Some(fact)) if fact.effective_ms != amount.settlement_ms => {
                    Status::SettlementTimeMismatch
                }
                (Some(record), Some(_)) if record.revision > 1 => Status::CashRevisedOrReversed,
                _ => Status::Exact,
            }
        };
        items.push(Item {
            trade_event: amount.trade_id,
            expected_trade_cash: amount.amount,
            trade_currency,
            cash_currency,
            expected_cash,
            settlement_ms: amount.settlement_ms,
            binding_event: Some(binding.id.clone()),
            cash_root: Some(cash_root.clone()),
            cash_event: head.map(|record| record.event.id.clone()),
            actual_cash: fact.map(|value| value.amount),
            fx: conversion,
            fx_issue,
            status,
        });
    }
    let exact = items
        .iter()
        .filter(|item| item.status == Status::Exact)
        .count() as u64;
    let unpaired = items
        .iter()
        .filter(|item| matches!(item.status, Status::Missing | Status::FxSelectionRequired))
        .count() as u64;
    let review_required = items.len() as u64 - exact - unpaired + orphaned_bindings.len() as u64;
    Ok(Report {
        version: TRADE_CASH_RECONCILIATION_VERSION.into(),
        context: cash.context().clone(),
        input_fingerprint: fingerprint(&(
            TRADE_CASH_RECONCILIATION_VERSION,
            trades,
            cash.records(),
            bindings,
            fx_inputs,
            cash_sequence,
            business_ms,
            known_ms,
        )),
        items,
        exact,
        unpaired,
        review_required,
        orphaned_bindings,
    })
}
