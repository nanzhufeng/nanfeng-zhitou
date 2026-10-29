//! Read-only reconciliation between derived liability cash effects and confirmed cash facts.
//! Pairing never creates, revises, or reverses a cash event.
use crate::{
    decimal::DecimalValue,
    events::{valid_id, AccountContext, Evidence, Journal},
    liabilities::LiabilityProjection,
    research::fingerprint,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_TIME_MS: i64 = 253_402_300_799_999;
pub const LIABILITY_CASH_RECONCILIATION_VERSION: &str = "liability-cash-reconciliation-v1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BindingAction {
    Pair {
        liability_event: String,
        cash_root: String,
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
    EffectiveTimeMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub liability_event: String,
    pub expected_cash: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub effective_ms: i64,
    pub binding_event: Option<String>,
    pub cash_root: Option<String>,
    pub cash_event: Option<String>,
    pub actual_cash: Option<DecimalValue>,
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
    #[error("负债现金配对字段无效")]
    Invalid,
    #[error("负债现金配对撤回目标无效")]
    InvalidTarget,
    #[error("同一负债或现金事实被重复配对")]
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
                liability_event,
                cash_root,
            } if valid_id(liability_event) && valid_id(cash_root) => Ok(()),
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
            BindingAction::Pair { .. } => {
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
    let mut liabilities = BTreeSet::new();
    let mut cash_roots = BTreeSet::new();
    for binding in active {
        let BindingAction::Pair {
            liability_event,
            cash_root,
        } = &binding.action
        else {
            unreachable!();
        };
        if !liabilities.insert(liability_event) || !cash_roots.insert(cash_root) {
            return Err(ReconciliationError::DuplicatePair);
        }
    }
    Ok(())
}

pub fn reconcile(
    projection: &LiabilityProjection,
    cash: &Journal,
    bindings: &[BindingEvent],
    cash_sequence: i64,
    known_ms: i64,
) -> Result<Report, ReconciliationError> {
    if projection.spec.context != *cash.context() || cash_sequence < 0 {
        return Err(ReconciliationError::Invalid);
    }
    let active = active_bindings(bindings, cash.context(), known_ms)?;
    let mut by_liability = BTreeMap::new();
    let mut cash_roots = BTreeSet::new();
    for binding in active {
        let BindingAction::Pair {
            liability_event,
            cash_root,
        } = &binding.action
        else {
            unreachable!();
        };
        if by_liability
            .insert(liability_event.as_str(), binding)
            .is_some()
            || !cash_roots.insert(cash_root.as_str())
        {
            return Err(ReconciliationError::DuplicatePair);
        }
    }
    let heads = cash.heads_at(cash_sequence);
    let expected: BTreeSet<_> = projection
        .steps
        .iter()
        .filter(|step| step.cash_effect.decimal() != rust_decimal::Decimal::ZERO)
        .map(|step| step.event_id.as_str())
        .collect();
    let orphaned_bindings: Vec<String> = by_liability
        .iter()
        .filter_map(|(liability, binding)| {
            (!expected.contains(liability)).then_some(binding.id.clone())
        })
        .collect();
    let mut items = Vec::with_capacity(expected.len());
    for step in projection
        .steps
        .iter()
        .filter(|step| step.cash_effect.decimal() != rust_decimal::Decimal::ZERO)
    {
        let Some(binding) = by_liability.get(step.event_id.as_str()) else {
            items.push(Item {
                liability_event: step.event_id.clone(),
                expected_cash: step.cash_effect,
                effective_ms: step.at.effective_ms,
                binding_event: None,
                cash_root: None,
                cash_event: None,
                actual_cash: None,
                status: Status::Missing,
            });
            continue;
        };
        let BindingAction::Pair { cash_root, .. } = &binding.action else {
            unreachable!();
        };
        let head = heads.get(cash_root.as_str()).copied();
        let fact = head.and_then(|record| record.event.action.fact());
        let status = match (head, fact) {
            (None, _) | (_, None) => Status::CashRevisedOrReversed,
            (Some(_), Some(fact)) if fact.amount != step.cash_effect => Status::AmountMismatch,
            (Some(_), Some(fact)) if fact.effective_ms != step.at.effective_ms => {
                Status::EffectiveTimeMismatch
            }
            (Some(record), Some(_)) if record.revision > 1 => Status::CashRevisedOrReversed,
            _ => Status::Exact,
        };
        items.push(Item {
            liability_event: step.event_id.clone(),
            expected_cash: step.cash_effect,
            effective_ms: step.at.effective_ms,
            binding_event: Some(binding.id.clone()),
            cash_root: Some(cash_root.clone()),
            cash_event: head.map(|record| record.event.id.clone()),
            actual_cash: fact.map(|value| value.amount),
            status,
        });
    }
    let exact = items.iter().filter(|item| item.status == Status::Exact).count() as u64;
    let unpaired = items
        .iter()
        .filter(|item| item.status == Status::Missing)
        .count() as u64;
    let review_required = items.len() as u64 - exact - unpaired + orphaned_bindings.len() as u64;
    Ok(Report {
        version: LIABILITY_CASH_RECONCILIATION_VERSION.into(),
        context: cash.context().clone(),
        input_fingerprint: fingerprint(&(
            LIABILITY_CASH_RECONCILIATION_VERSION,
            projection,
            cash.records(),
            bindings,
            cash_sequence,
            known_ms,
        )),
        items,
        exact,
        unpaired,
        review_required,
        orphaned_bindings,
    })
}
