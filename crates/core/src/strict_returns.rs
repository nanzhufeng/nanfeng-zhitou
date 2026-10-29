//! Strict single-currency, unlevered return interpretation of confirmed cash facts.
use crate::{
    cash_analysis::{CashAnalysisSpec, FlowKind, ValuationPoint, ValuationRole},
    cash_projection::{CashProjection, CashStep, project_cash},
    certified_math::Rat,
    decimal::DecimalValue as D,
    events::{Journal, RecordedEvent},
    research::fingerprint,
    strict_xirr::{self, RateInterval, StrictXirrResult, StrictXirrStatus},
    xirr::DatedCashFlow,
};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};
pub const VERSION: &str = "strict-cash-return-v1-rational";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapitalRegime {
    LongOnlyUnlevered,
    Leveraged,
    Short,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrictReturnSpec {
    pub analysis: CashAnalysisSpec,
    pub capital_regime: CapitalRegime,
    pub valuation_currency: String,
    pub report_currency: String,
    pub fees_taxes_in_values_confirmed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum StrictTwrStatus {
    Certified {
        numerator: String,
        denominator: String,
        interval: RateInterval,
        subperiods: u32,
    },
    NotAvailable {
        reason: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrictReturnReport {
    pub algorithm: String,
    pub spec: StrictReturnSpec,
    pub records: Vec<RecordedEvent>,
    pub cash: Option<CashProjection>,
    pub money_pnl: Option<D>,
    pub external_flow_total: Option<D>,
    pub twr: StrictTwrStatus,
    pub xirr: StrictXirrResult,
    pub input_fingerprint: String,
    pub writes_financial_facts: bool,
}
#[derive(Debug, thiserror::Error)]
#[error("invalid strict return request or source journal")]
pub struct StrictReturnError;
fn zero() -> D {
    "0".parse().unwrap()
}
fn unavailable(r: &mut StrictReturnReport, why: &str) {
    r.twr = StrictTwrStatus::NotAvailable { reason: why.into() };
    r.xirr.status = StrictXirrStatus::NotAvailable { reason: why.into() };
}
pub fn analyze(
    journal: &Journal,
    spec: &StrictReturnSpec,
) -> Result<StrictReturnReport, StrictReturnError> {
    let s = &spec.analysis;
    s.validate().map_err(|_| StrictReturnError)?;
    if journal.context() != &s.balance.context
        || s.balance.known_seq < 0
        || s.balance.known_seq > journal.records().last().map_or(0, |r| r.seq)
    {
        return Err(StrictReturnError);
    }
    let records: Vec<_> = journal
        .records()
        .iter()
        .filter(|r| r.seq <= s.balance.known_seq)
        .cloned()
        .collect();
    let fp = fingerprint(&(VERSION, spec, &records));
    let mut out = StrictReturnReport {
        algorithm: VERSION.into(),
        spec: spec.clone(),
        records,
        cash: None,
        money_pnl: None,
        external_flow_total: None,
        twr: StrictTwrStatus::NotAvailable {
            reason: "unvalidated".into(),
        },
        xirr: strict_xirr::solve(&[]),
        input_fingerprint: fp,
        writes_financial_facts: false,
    };
    if s.recorded_ms < s.balance.to.effective_ms
        || out.records.iter().any(|r| r.recorded_ms > s.recorded_ms)
    {
        unavailable(&mut out, "future_knowledge");
        return Ok(out);
    }
    let cash = match project_cash(journal, &s.balance) {
        Ok(v) => v,
        Err(_) => {
            unavailable(&mut out, "cash_projection_or_opening_unavailable");
            return Ok(out);
        }
    };
    out.cash = Some(cash.clone());
    if spec.capital_regime != CapitalRegime::LongOnlyUnlevered {
        unavailable(&mut out, "capital_regime_unsupported");
        return Ok(out);
    }
    if spec.valuation_currency != s.balance.context.currency
        || spec.report_currency != s.balance.context.currency
    {
        unavailable(&mut out, "consistent_currency_or_fx_unavailable");
        return Ok(out);
    }
    if !spec.fees_taxes_in_values_confirmed {
        unavailable(&mut out, "fee_tax_value_basis_unconfirmed");
        return Ok(out);
    }
    let steps: BTreeMap<_, _> = cash.steps.iter().map(|v| (&v.event_id, v)).collect();
    let mut meanings = BTreeMap::new();
    for f in &s.flows {
        if f.evidence.validate().is_err()
            || !steps.contains_key(&f.event_id)
            || meanings.insert(&f.event_id, &f.kind).is_some()
        {
            unavailable(&mut out, "flow_explanation_invalid");
            return Ok(out);
        }
    }
    if cash.steps.iter().any(|v| {
        !matches!(
            meanings.get(&v.event_id),
            Some(FlowKind::External | FlowKind::Internal)
        )
    }) {
        unavailable(&mut out, "uncertain_flow_boundary");
        return Ok(out);
    }
    let mut values = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for v in &s.valuations {
        let at = match &v.role {
            ValuationRole::Opening => Some(&s.balance.from),
            ValuationRole::Closing => Some(&s.balance.to),
            ValuationRole::BeforeFlow { event_id } | ValuationRole::AfterFlow { event_id } => {
                steps.get(event_id).map(|s| &s.at)
            }
        };
        if !crate::identity::valid_id(&v.id)
            || !ids.insert(&v.id)
            || values.insert(v.role.clone(), v).is_some()
            || v.evidence.validate().is_err()
            || at.is_none_or(|at| v.at.compare(at) != Ok(Ordering::Equal))
        {
            unavailable(&mut out, "valuation_role_or_date_invalid");
            return Ok(out);
        }
        if !v.confirmed {
            unavailable(&mut out, "estimated_valuation");
            return Ok(out);
        }
        if v.recorded_ms < v.at.effective_ms || v.recorded_ms > s.recorded_ms {
            unavailable(&mut out, "valuation_not_known_at_snapshot");
            return Ok(out);
        }
    }
    let (Some(start), Some(end)) = (
        values.get(&ValuationRole::Opening),
        values.get(&ValuationRole::Closing),
    ) else {
        unavailable(&mut out, "boundary_valuation_missing");
        return Ok(out);
    };
    if start.value.decimal() <= rust_decimal::Decimal::ZERO
        || end.value.decimal() < rust_decimal::Decimal::ZERO
    {
        unavailable(&mut out, "nonpositive_start_or_negative_capital");
        return Ok(out);
    }
    let external: Vec<_> = cash
        .steps
        .iter()
        .filter(|v| meanings.get(&v.event_id) == Some(&&FlowKind::External))
        .collect();
    let net = match D::checked_sum_exact(&external.iter().map(|v| v.amount).collect::<Vec<_>>()) {
        Ok(v) => v,
        Err(_) => {
            unavailable(&mut out, "decimal_amount_limit");
            return Ok(out);
        }
    };
    out.external_flow_total = Some(net);
    out.money_pnl = D::checked_sum_exact(&[
        end.value,
        zero()
            .checked_sub_exact(start.value)
            .map_err(|_| StrictReturnError)?,
        zero()
            .checked_sub_exact(net)
            .map_err(|_| StrictReturnError)?,
    ])
    .ok();
    if out.money_pnl.is_none() {
        unavailable(&mut out, "decimal_amount_limit");
        return Ok(out);
    }
    let mut investor = vec![DatedCashFlow {
        day: s.balance.from.effective_ms / 86_400_000,
        amount: zero()
            .checked_sub_exact(start.value)
            .map_err(|_| StrictReturnError)?,
    }];
    for flow in &external {
        investor.push(DatedCashFlow {
            day: flow.at.effective_ms / 86_400_000,
            amount: zero()
                .checked_sub_exact(flow.amount)
                .map_err(|_| StrictReturnError)?,
        });
    }
    investor.push(DatedCashFlow {
        day: s.balance.to.effective_ms / 86_400_000,
        amount: end.value,
    });
    out.xirr = strict_xirr::solve(&investor);
    if end.value == zero()
        && investor
            .iter()
            .all(|f| f.amount.decimal() <= rust_decimal::Decimal::ZERO)
    {
        out.xirr.status = StrictXirrStatus::NotAvailable {
            reason: "complete_loss_rate_minus_one_boundary".into(),
        };
    }
    out.twr = exact_twr(start.value, end, &external, &values);
    Ok(out)
}
/// Shared value-only calculation; callers validate provenance and conversion before this seam.
pub(crate) fn exact_twr(
    start: D,
    end: &ValuationPoint,
    external: &[&CashStep],
    values: &BTreeMap<ValuationRole, &ValuationPoint>,
) -> StrictTwrStatus {
    let twr = (|| -> crate::certified_math::Result<StrictTwrStatus> {
        if external.len() > 64 {
            return Err("subperiod_limit");
        }
        let mut factor = Rat::int(1);
        let mut previous = Rat::decimal(start);
        let mut subperiods = 0;
        for flow in external {
            let before = values
                .get(&ValuationRole::BeforeFlow {
                    event_id: flow.event_id.clone(),
                })
                .ok_or("flow_valuation_missing")?;
            let after = values
                .get(&ValuationRole::AfterFlow {
                    event_id: flow.event_id.clone(),
                })
                .ok_or("flow_valuation_missing")?;
            if before.value.decimal() < rust_decimal::Decimal::ZERO
                || after.value.decimal() < rust_decimal::Decimal::ZERO
                || previous.sign() <= 0
            {
                return Err("zero_or_negative_subperiod_capital");
            }
            if before
                .value
                .checked_add_exact(flow.amount)
                .map_err(|_| "decimal_amount_limit")?
                != after.value
            {
                return Err("flow_valuation_mismatch");
            }
            factor = factor.mul(&Rat::decimal(before.value).div(&previous)?)?;
            previous = Rat::decimal(after.value);
            subperiods += 1;
            if after.at == end.at && after.value != end.value {
                return Err("closing_flow_valuation_mismatch");
            }
        }
        let ends_after_flow = external.last().is_some_and(|f| f.at == end.at);
        if !ends_after_flow {
            if previous.sign() <= 0 {
                return Err("zero_capital_gap");
            }
            factor = factor.mul(&Rat::decimal(end.value).div(&previous)?)?;
            subperiods += 1;
        }
        let rate = factor.sub(&Rat::int(1))?;
        Ok(StrictTwrStatus::Certified {
            numerator: rate.n.to_string(),
            denominator: rate.d.to_string(),
            interval: rate.interval()?,
            subperiods,
        })
    })();
    twr.unwrap_or_else(|reason| StrictTwrStatus::NotAvailable {
        reason: reason.into(),
    })
}
