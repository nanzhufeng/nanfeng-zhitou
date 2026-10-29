//! Versioned single-account interpretation of cash facts and supplied valuations.
//! Valuations never enter the cash ledger. Missing evidence never becomes zero.
use crate::{
    cash_projection::*,
    decimal::{DecimalOverflow, DecimalValue},
    events::{EventError, Evidence, Journal, valid_id},
    xirr::{self, DatedCashFlow, XirrError, XirrResult},
};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};
pub const CASH_ANALYSIS_VERSION: &str = "cash-analysis-v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowKind {
    External,
    Internal,
    Uncertain,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowExplanation {
    pub event_id: String,
    pub kind: FlowKind,
    pub evidence: Evidence,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ValuationRole {
    Opening,
    Closing,
    BeforeFlow { event_id: String },
    AfterFlow { event_id: String },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValuationPoint {
    pub id: String,
    pub role: ValuationRole,
    pub at: BusinessPoint,
    pub value: DecimalValue,
    pub confirmed: bool,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub evidence: Evidence,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashAnalysisSpec {
    pub id: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
    pub balance: CashBalanceSpec,
    pub flows: Vec<FlowExplanation>,
    pub valuations: Vec<ValuationPoint>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReturnProblem {
    UncertainFlowBoundary,
    MissingBoundaryValuation,
    MissingFlowValuation,
    EstimatedValuation,
    NonPositiveCapital,
    FlowValuationMismatch,
    NumericLimit,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum TwrStatus {
    Computed { rate: DecimalValue },
    Unavailable { reason: ReturnProblem },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashAnalysis {
    pub algorithm: String,
    pub input_id: String,
    pub value_basis: String,
    pub cash: CashProjection,
    pub external_flow_total: Option<DecimalValue>,
    pub money_pnl: Option<DecimalValue>,
    pub twr: TwrStatus,
    pub xirr: Option<XirrResult>,
    pub xirr_unavailable: Option<ReturnProblem>,
}
#[derive(Debug, thiserror::Error)]
pub enum CashAnalysisError {
    #[error(transparent)]
    Projection(#[from] CashCalculationError),
    #[error(transparent)]
    Event(#[from] EventError),
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
    #[error(transparent)]
    Xirr(#[from] XirrError),
    #[error("计算输入、引用或估值时点无效")]
    InvalidInput,
}
impl CashAnalysisSpec {
    /// Identity/size validation is separate from domain evaluation so a stored
    /// request remains a bounded immutable input, never a second ledger.
    pub(crate) fn validate(&self) -> Result<(), CashAnalysisError> {
        if !valid_id(&self.id)
            || !(0..=253_402_300_799_999).contains(&self.recorded_ms)
            || self.flows.len() > 1024
            || self.valuations.len() > 2050
        {
            return Err(CashAnalysisError::InvalidInput);
        }
        let bytes = self
            .flows
            .iter()
            .map(|f| f.evidence.raw.len())
            .chain(self.valuations.iter().map(|v| v.evidence.raw.len()))
            .sum::<usize>();
        if bytes > 8 * 1024 * 1024 {
            return Err(CashAnalysisError::InvalidInput);
        }
        Ok(())
    }
}
fn unavailable(problem: ReturnProblem) -> TwrStatus {
    TwrStatus::Unavailable { reason: problem }
}
pub fn analyze_cash(
    journal: &Journal,
    spec: &CashAnalysisSpec,
) -> Result<CashAnalysis, CashAnalysisError> {
    spec.validate()?;
    let cash = project_cash(journal, &spec.balance)?;
    let steps: BTreeMap<_, _> = cash.steps.iter().map(|s| (&s.event_id, s)).collect();
    let mut meanings = BTreeMap::new();
    for flow in &spec.flows {
        flow.evidence.validate()?;
        if !steps.contains_key(&flow.event_id)
            || meanings.insert(flow.event_id.clone(), &flow.kind).is_some()
        {
            return Err(CashAnalysisError::InvalidInput);
        }
    }
    let mut values = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for value in &spec.valuations {
        value.evidence.validate()?;
        if !valid_id(&value.id)
            || !(0..=253_402_300_799_999).contains(&value.recorded_ms)
            || !ids.insert(&value.id)
            || values.insert(value.role.clone(), value).is_some()
        {
            return Err(CashAnalysisError::InvalidInput);
        }
        let expected = match &value.role {
            ValuationRole::Opening => &spec.balance.from,
            ValuationRole::Closing => &spec.balance.to,
            ValuationRole::BeforeFlow { event_id } | ValuationRole::AfterFlow { event_id } => {
                &steps
                    .get(event_id)
                    .ok_or(CashAnalysisError::InvalidInput)?
                    .at
            }
        };
        if value.at.compare(expected)? != Ordering::Equal {
            return Err(CashAnalysisError::InvalidInput);
        }
    }
    let mut out = CashAnalysis {
        algorithm: CASH_ANALYSIS_VERSION.into(),
        input_id: spec.id.clone(),
        value_basis: "supplied_net_values_single_account".into(),
        cash,
        external_flow_total: None,
        money_pnl: None,
        twr: unavailable(ReturnProblem::UncertainFlowBoundary),
        xirr: None,
        xirr_unavailable: Some(ReturnProblem::UncertainFlowBoundary),
    };
    if out.cash.steps.iter().any(|s| {
        !matches!(
            meanings.get(&s.event_id),
            Some(FlowKind::External | FlowKind::Internal)
        )
    }) {
        return Ok(out);
    }
    let external: Vec<_> = out
        .cash
        .steps
        .iter()
        .filter(|s| meanings.get(&s.event_id) == Some(&&FlowKind::External))
        .collect();
    let zero = DecimalValue::from_decimal(Decimal::ZERO);
    let net =
        DecimalValue::checked_sum_exact(&external.iter().map(|s| s.amount).collect::<Vec<_>>())?;
    out.external_flow_total = Some(net);
    let (Some(start), Some(end)) = (
        values.get(&ValuationRole::Opening),
        values.get(&ValuationRole::Closing),
    ) else {
        out.twr = unavailable(ReturnProblem::MissingBoundaryValuation);
        out.xirr_unavailable = Some(ReturnProblem::MissingBoundaryValuation);
        return Ok(out);
    };
    if !start.confirmed || !end.confirmed {
        out.twr = unavailable(ReturnProblem::EstimatedValuation);
        out.xirr_unavailable = Some(ReturnProblem::EstimatedValuation);
        return Ok(out);
    }
    out.money_pnl = Some(DecimalValue::checked_sum_exact(&[
        end.value,
        DecimalValue::from_decimal(-start.value.decimal()),
        DecimalValue::from_decimal(-net.decimal()),
    ])?);
    if start.value.decimal() <= Decimal::ZERO || end.value.decimal() <= Decimal::ZERO {
        out.twr = unavailable(ReturnProblem::NonPositiveCapital);
        out.xirr_unavailable = Some(ReturnProblem::NonPositiveCapital);
        return Ok(out);
    }
    let mut flows = vec![DatedCashFlow {
        day: spec.balance.from.effective_ms / 86_400_000,
        amount: zero.checked_sub_exact(start.value)?,
    }];
    for step in &external {
        flows.push(DatedCashFlow {
            day: step.at.effective_ms / 86_400_000,
            amount: zero.checked_sub_exact(step.amount)?,
        });
    }
    flows.push(DatedCashFlow {
        day: spec.balance.to.effective_ms / 86_400_000,
        amount: end.value,
    });
    out.xirr = Some(xirr::solve_xirr(&flows)?);
    out.xirr_unavailable = None;
    out.twr = calculate_twr(start, end, &external, &values)?;
    Ok(out)
}
fn calculate_twr(
    start: &ValuationPoint,
    end: &ValuationPoint,
    flows: &[&CashStep],
    values: &BTreeMap<ValuationRole, &ValuationPoint>,
) -> Result<TwrStatus, CashAnalysisError> {
    let mut factor = Decimal::ONE;
    let mut previous = start.value.decimal();
    for step in flows {
        let before = values.get(&ValuationRole::BeforeFlow {
            event_id: step.event_id.clone(),
        });
        let after = values.get(&ValuationRole::AfterFlow {
            event_id: step.event_id.clone(),
        });
        let (Some(before), Some(after)) = (before, after) else {
            return Ok(unavailable(ReturnProblem::MissingFlowValuation));
        };
        if !before.confirmed || !after.confirmed {
            return Ok(unavailable(ReturnProblem::EstimatedValuation));
        }
        if before.value.decimal() <= Decimal::ZERO || after.value.decimal() <= Decimal::ZERO {
            return Ok(unavailable(ReturnProblem::NonPositiveCapital));
        }
        if before.value.checked_add_exact(step.amount)? != after.value
            || (after.at == end.at && after.value != end.value)
        {
            return Ok(unavailable(ReturnProblem::FlowValuationMismatch));
        }
        let Some(next) = chain_factor(factor, before.value.decimal(), previous) else {
            return Ok(unavailable(ReturnProblem::NumericLimit));
        };
        factor = next;
        previous = after.value.decimal();
    }
    let Some(factor) = chain_factor(factor, end.value.decimal(), previous) else {
        return Ok(unavailable(ReturnProblem::NumericLimit));
    };
    let rate = DecimalValue::from_decimal(factor)
        .checked_sub_exact(DecimalValue::from_decimal(Decimal::ONE))?;
    Ok(TwrStatus::Computed {
        rate: DecimalValue::from_decimal(
            rate.decimal()
                .round_dp_with_strategy(12, RoundingStrategy::MidpointNearestEven),
        ),
    })
}
fn chain_factor(factor: Decimal, numerator: Decimal, denominator: Decimal) -> Option<Decimal> {
    let limit = Decimal::from(1_000_000);
    let ratio = numerator
        .checked_div(denominator)?
        .round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven);
    if ratio <= Decimal::ZERO || ratio > limit {
        return None;
    }
    let next = factor
        .checked_mul(ratio)?
        .round_dp_with_strategy(16, RoundingStrategy::MidpointNearestEven);
    if next <= Decimal::ZERO || next > limit {
        return None;
    }
    Some(next)
}
