//! Exact liability principal/interest replay from immutable, human-confirmed facts.
//! Cash effects are derived for reconciliation; this module never writes cash facts.
use crate::{
    cash_projection::BusinessPoint,
    decimal::{DecimalOverflow, DecimalValue},
    events::{valid_id, AccountContext, Evidence},
    research::fingerprint,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const LIABILITY_PROJECTION_VERSION: &str = "liability-projection-v1";
const MAX_TIME_MS: i64 = 253_402_300_799_999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiabilityKind {
    Borrow,
    PrincipalRepayment,
    InterestAccrual,
    InterestPayment,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityFact {
    pub kind: LiabilityKind,
    pub amount: DecimalValue,
    pub at: BusinessPoint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LiabilityAction {
    Record { fact: LiabilityFact },
    Reverse { target: String, reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityEvent {
    pub id: String,
    pub context: AccountContext,
    pub evidence: Evidence,
    pub action: LiabilityAction,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityHistory {
    pub flat_at: BusinessPoint,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LiabilityHistoryAction {
    Declare {
        history: LiabilityHistory,
    },
    Revise {
        target: String,
        history: LiabilityHistory,
        reason: String,
    },
    Withdraw {
        target: String,
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityHistoryEvent {
    pub id: String,
    pub context: AccountContext,
    pub evidence: Evidence,
    pub action: LiabilityHistoryAction,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilitySpec {
    pub context: AccountContext,
    pub history: Option<LiabilityHistory>,
    pub to: BusinessPoint,
    #[serde(with = "crate::integer_text")]
    pub known_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityStep {
    pub event_id: String,
    pub kind: LiabilityKind,
    pub amount: DecimalValue,
    pub at: BusinessPoint,
    pub outstanding_principal: DecimalValue,
    pub accrued_interest: DecimalValue,
    pub interest_expense: DecimalValue,
    pub cash_effect: DecimalValue,
    pub cumulative_cash_effect: DecimalValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityProjection {
    pub algorithm: String,
    pub spec: LiabilitySpec,
    pub outstanding_principal: DecimalValue,
    pub accrued_interest: DecimalValue,
    pub interest_expense: DecimalValue,
    pub cash_effect: DecimalValue,
    pub steps: Vec<LiabilityStep>,
    pub input_fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProjectionError {
    #[error("负债事件或范围无效")]
    Invalid,
    #[error("缺少明确的零负债历史起点")]
    MissingHistory,
    #[error("负债事件冲销目标无效")]
    InvalidTarget,
    #[error("零负债历史声明的修订或撤回目标无效")]
    InvalidHistoryTarget,
    #[error("同一业务时点缺少共同的明确顺序")]
    AmbiguousOrder,
    #[error("偿还本金超过当时未偿本金")]
    PrincipalUnderflow,
    #[error("支付利息超过当时应计利息")]
    InterestUnderflow,
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
}

fn validate_history(history: &LiabilityHistory, recorded_ms: i64) -> Result<(), ProjectionError> {
    history
        .flat_at
        .validate()
        .map_err(|_| ProjectionError::Invalid)?;
    history
        .evidence
        .validate()
        .map_err(|_| ProjectionError::Invalid)?;
    if history.recorded_ms != recorded_ms
        || history.flat_at.effective_ms > recorded_ms
        || !(0..=MAX_TIME_MS).contains(&history.recorded_ms)
    {
        return Err(ProjectionError::Invalid);
    }
    Ok(())
}

impl LiabilityHistoryEvent {
    pub fn validate(&self) -> Result<(), ProjectionError> {
        self.context
            .validate()
            .map_err(|_| ProjectionError::Invalid)?;
        self.evidence
            .validate()
            .map_err(|_| ProjectionError::Invalid)?;
        if !valid_id(&self.id) || !(0..=MAX_TIME_MS).contains(&self.recorded_ms) {
            return Err(ProjectionError::Invalid);
        }
        match &self.action {
            LiabilityHistoryAction::Declare { history } => {
                validate_history(history, self.recorded_ms)?;
            }
            LiabilityHistoryAction::Revise {
                target,
                history,
                reason,
            } => {
                if !valid_id(target) || target == &self.id || !text(reason) {
                    return Err(ProjectionError::Invalid);
                }
                validate_history(history, self.recorded_ms)?;
            }
            LiabilityHistoryAction::Withdraw { target, reason } => {
                if !valid_id(target) || target == &self.id || !text(reason) {
                    return Err(ProjectionError::Invalid);
                }
            }
        }
        Ok(())
    }
}

pub fn resolve_history(
    events: &[LiabilityHistoryEvent],
    context: &AccountContext,
    known_ms: i64,
) -> Result<Option<LiabilityHistory>, ProjectionError> {
    context.validate().map_err(|_| ProjectionError::Invalid)?;
    if !(0..=MAX_TIME_MS).contains(&known_ms) {
        return Err(ProjectionError::Invalid);
    }
    let mut ids = BTreeSet::new();
    for event in events {
        event.validate()?;
        if &event.context != context || !ids.insert(&event.id) {
            return Err(ProjectionError::Invalid);
        }
    }
    let mut known: Vec<_> = events
        .iter()
        .filter(|event| event.recorded_ms <= known_ms)
        .collect();
    known.sort_by_key(|event| (event.recorded_ms, &event.id));

    let mut evidence = BTreeSet::new();
    let mut active: Option<(&str, &LiabilityHistory, i64)> = None;
    for event in known {
        let key = (
            event.evidence.source.as_str(),
            event.evidence.natural_key.as_str(),
            event.evidence.version.as_str(),
        );
        if !evidence.insert(key) {
            return Err(ProjectionError::Invalid);
        }
        match &event.action {
            LiabilityHistoryAction::Declare { history } => {
                if active.is_some() {
                    return Err(ProjectionError::InvalidHistoryTarget);
                }
                active = Some((&event.id, history, event.recorded_ms));
            }
            LiabilityHistoryAction::Revise {
                target, history, ..
            } => {
                let Some((active_id, _, active_recorded_ms)) = active else {
                    return Err(ProjectionError::InvalidHistoryTarget);
                };
                if active_id != target || active_recorded_ms >= event.recorded_ms {
                    return Err(ProjectionError::InvalidHistoryTarget);
                }
                active = Some((&event.id, history, event.recorded_ms));
            }
            LiabilityHistoryAction::Withdraw { target, .. } => {
                let Some((active_id, _, active_recorded_ms)) = active else {
                    return Err(ProjectionError::InvalidHistoryTarget);
                };
                if active_id != target || active_recorded_ms >= event.recorded_ms {
                    return Err(ProjectionError::InvalidHistoryTarget);
                }
                active = None;
            }
        }
    }
    Ok(active.map(|(_, history, _)| history.clone()))
}

fn text(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

impl LiabilityEvent {
    pub fn validate(&self) -> Result<(), ProjectionError> {
        self.context
            .validate()
            .map_err(|_| ProjectionError::Invalid)?;
        self.evidence
            .validate()
            .map_err(|_| ProjectionError::Invalid)?;
        if !valid_id(&self.id) || !(0..=MAX_TIME_MS).contains(&self.recorded_ms) {
            return Err(ProjectionError::Invalid);
        }
        match &self.action {
            LiabilityAction::Record { fact } => {
                fact.at.validate().map_err(|_| ProjectionError::Invalid)?;
                if fact.amount.decimal() <= rust_decimal::Decimal::ZERO {
                    return Err(ProjectionError::Invalid);
                }
            }
            LiabilityAction::Reverse { target, reason } => {
                if !valid_id(target) || target == &self.id || !text(reason) {
                    return Err(ProjectionError::Invalid);
                }
            }
        }
        Ok(())
    }
}

fn recorded_fact(event: &LiabilityEvent) -> &LiabilityFact {
    match &event.action {
        LiabilityAction::Record { fact } => fact,
        LiabilityAction::Reverse { .. } => unreachable!(),
    }
}

fn known_active<'a>(
    events: &'a [LiabilityEvent],
    spec: &LiabilitySpec,
) -> Result<(Vec<&'a LiabilityEvent>, Vec<&'a LiabilityEvent>), ProjectionError> {
    let mut ids = BTreeSet::new();
    for event in events {
        event.validate()?;
        if event.context != spec.context || !ids.insert(&event.id) {
            return Err(ProjectionError::Invalid);
        }
    }
    let mut known: Vec<_> = events
        .iter()
        .filter(|event| event.recorded_ms <= spec.known_ms)
        .collect();
    known.sort_by_key(|event| (event.recorded_ms, &event.id));

    let mut records = BTreeMap::new();
    let mut reversed = BTreeSet::new();
    let mut evidence = BTreeSet::new();
    for event in &known {
        let key = (
            event.evidence.source.as_str(),
            event.evidence.natural_key.as_str(),
            event.evidence.version.as_str(),
        );
        if !evidence.insert(key) {
            return Err(ProjectionError::Invalid);
        }
        match &event.action {
            LiabilityAction::Record { .. } => {
                records.insert(event.id.as_str(), *event);
            }
            LiabilityAction::Reverse { target, .. } => {
                let Some(original) = records.get(target.as_str()) else {
                    return Err(ProjectionError::InvalidTarget);
                };
                if original.recorded_ms >= event.recorded_ms || !reversed.insert(target.as_str()) {
                    return Err(ProjectionError::InvalidTarget);
                }
            }
        }
    }
    let active = records
        .into_iter()
        .filter_map(|(id, event)| (!reversed.contains(id)).then_some(event))
        .collect();
    Ok((known, active))
}

pub fn project(
    events: &[LiabilityEvent],
    spec: &LiabilitySpec,
) -> Result<LiabilityProjection, ProjectionError> {
    spec.context
        .validate()
        .map_err(|_| ProjectionError::Invalid)?;
    spec.to.validate().map_err(|_| ProjectionError::Invalid)?;
    if !(0..=MAX_TIME_MS).contains(&spec.known_ms) {
        return Err(ProjectionError::Invalid);
    }
    let history = spec
        .history
        .as_ref()
        .ok_or(ProjectionError::MissingHistory)?;
    history
        .flat_at
        .validate()
        .map_err(|_| ProjectionError::Invalid)?;
    history
        .evidence
        .validate()
        .map_err(|_| ProjectionError::Invalid)?;
    if !(0..=spec.known_ms).contains(&history.recorded_ms)
        || history
            .flat_at
            .compare(&spec.to)
            .map_err(|_| ProjectionError::AmbiguousOrder)?
            != std::cmp::Ordering::Less
    {
        return Err(ProjectionError::Invalid);
    }

    let (known, active) = known_active(events, spec)?;
    let mut ordered = Vec::new();
    for event in active {
        let LiabilityAction::Record { fact } = &event.action else {
            unreachable!();
        };
        if fact
            .at
            .compare(&history.flat_at)
            .map_err(|_| ProjectionError::AmbiguousOrder)?
            != std::cmp::Ordering::Greater
        {
            return Err(ProjectionError::Invalid);
        }
        if fact
            .at
            .compare(&spec.to)
            .map_err(|_| ProjectionError::AmbiguousOrder)?
            != std::cmp::Ordering::Greater
        {
            ordered.push(event);
        }
    }
    ordered.sort_by(|left_event, right_event| {
        let left = recorded_fact(left_event);
        let right = recorded_fact(right_event);
        (
            left.at.effective_ms,
            &left.at.order_domain,
            left.at.order,
            &left_event.id,
        )
            .cmp(&(
                right.at.effective_ms,
                &right.at.order_domain,
                right.at.order,
                &right_event.id,
            ))
    });
    for pair in ordered.windows(2) {
        let left = recorded_fact(pair[0]);
        let right = recorded_fact(pair[1]);
        if left.at.effective_ms == right.at.effective_ms
            && (left.at.order_domain != right.at.order_domain || left.at.order == right.at.order)
        {
            return Err(ProjectionError::AmbiguousOrder);
        }
    }

    let zero: DecimalValue = "0".parse().expect("valid zero");
    let mut principal = zero;
    let mut accrued = zero;
    let mut expense = zero;
    let mut cash = zero;
    let mut steps = Vec::with_capacity(ordered.len());
    for event in ordered {
        let LiabilityAction::Record { fact } = &event.action else {
            unreachable!();
        };
        let step_cash = match fact.kind {
            LiabilityKind::Borrow => {
                principal = principal.checked_add_exact(fact.amount)?;
                fact.amount
            }
            LiabilityKind::PrincipalRepayment => {
                if fact.amount.decimal() > principal.decimal() {
                    return Err(ProjectionError::PrincipalUnderflow);
                }
                principal = principal.checked_sub_exact(fact.amount)?;
                zero.checked_sub_exact(fact.amount)?
            }
            LiabilityKind::InterestAccrual => {
                accrued = accrued.checked_add_exact(fact.amount)?;
                expense = expense.checked_add_exact(fact.amount)?;
                zero
            }
            LiabilityKind::InterestPayment => {
                if fact.amount.decimal() > accrued.decimal() {
                    return Err(ProjectionError::InterestUnderflow);
                }
                accrued = accrued.checked_sub_exact(fact.amount)?;
                zero.checked_sub_exact(fact.amount)?
            }
        };
        cash = cash.checked_add_exact(step_cash)?;
        steps.push(LiabilityStep {
            event_id: event.id.clone(),
            kind: fact.kind,
            amount: fact.amount,
            at: fact.at.clone(),
            outstanding_principal: principal,
            accrued_interest: accrued,
            interest_expense: expense,
            cash_effect: step_cash,
            cumulative_cash_effect: cash,
        });
    }

    Ok(LiabilityProjection {
        algorithm: LIABILITY_PROJECTION_VERSION.into(),
        spec: spec.clone(),
        outstanding_principal: principal,
        accrued_interest: accrued,
        interest_expense: expense,
        cash_effect: cash,
        steps,
        input_fingerprint: fingerprint(&(LIABILITY_PROJECTION_VERSION, spec, known)),
    })
}
