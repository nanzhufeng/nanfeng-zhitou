//! Identity scope adapter owned by portfolio_returns; source validation belongs to storage.
use crate::{
    decimal::DecimalValue as D,
    fx_reporting::Conversion,
    portfolio_returns::TransferFeeTaxLegs,
    strict_returns::StrictTwrStatus,
    strict_xirr::{self, StrictXirrResult},
    xirr::XirrResult,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub flow_id: String,
    pub before: D,
    pub after: D,
    pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    pub id: String,
    pub at_ms: i64,
    pub amount: Option<D>,
    pub external: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeeTaxProof {
    pub debit_id: String,
    pub credit_id: String,
    pub fee_tax_legs: TransferFeeTaxLegs,
    pub fee_tax_reporting_fx: Conversion,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub from_ms: i64,
    pub to_ms: i64,
    pub opening: Option<D>,
    pub closing: Option<D>,
    pub flows: Vec<Flow>,
    pub points: Vec<Point>,
    pub reviewed: bool,
    pub approximate_requested: bool,
    pub issues: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fee_tax_proofs: Vec<FeeTaxProof>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Result {
    pub version: String,
    pub money_pnl: Option<D>,
    pub external_total: Option<D>,
    pub twr: StrictTwrStatus,
    pub xirr: StrictXirrResult,
    pub approximate: Option<XirrResult>,
    pub issues: Vec<String>,
}
pub fn calculate(i: &Input) -> Result {
    calculate_versioned(i, strict_xirr::solve_current)
}
/// Read-only account series use v4; previously frozen v1-v3 retain replay identity.
pub fn calculate_account_v4(i: &Input) -> Result {
    let mut result = calculate_versioned(i, strict_xirr::solve_account_v4);
    result.version = "identity-scope-account-return-v4".into();
    result
}
pub fn calculate_legacy_xirr(i: &Input) -> Result {
    calculate_versioned(i, strict_xirr::solve_legacy)
}
pub fn calculate_endpoints_v2(i: &Input) -> Result {
    calculate_versioned(i, strict_xirr::solve_endpoints_v2)
}
fn calculate_versioned(i: &Input, solve: fn(&[crate::xirr::DatedCashFlow]) -> StrictXirrResult) -> Result {
    use crate::{
        cash_analysis::{ValuationPoint, ValuationRole},
        cash_projection::{BusinessPoint, CashStep},
        events::Evidence,
        strict_xirr::StrictXirrStatus,
        xirr::{self, DatedCashFlow},
    };
    use std::collections::{BTreeMap, BTreeSet};
    let zero: D = "0".parse().unwrap();
    let mut out = Result {
        version: if i.fee_tax_proofs.is_empty() {
            "identity-scope-return-v1".into()
        } else {
            "identity-scope-return-v2-fee-tax".into()
        },
        money_pnl: None,
        external_total: None,
        twr: StrictTwrStatus::NotAvailable {
            reason: "unvalidated".into(),
        },
        xirr: solve(&[]),
        approximate: None,
        issues: i.issues.clone(),
    };
    let fail = |o: &mut Result, why: &str| {
        o.issues.push(why.into());
        o.twr = StrictTwrStatus::NotAvailable { reason: why.into() };
        o.xirr.status = StrictXirrStatus::NotAvailable { reason: why.into() };
    };
    if !i.issues.is_empty() {
        fail(&mut out, "source_incomplete");
        return out;
    }
    if !i.reviewed {
        fail(&mut out, "valuation_fee_and_flow_basis_unreviewed");
        return out;
    }
    if i.from_ms < 0 || i.to_ms <= i.from_ms || i.to_ms > 253402300799999 || i.flows.len() > 512 {
        fail(&mut out, "invalid_interval_or_flow_limit");
        return out;
    }
    let (Some(start), Some(end)) = (i.opening, i.closing) else {
        fail(&mut out, "boundary_valuation_missing");
        return out;
    };
    let mut ids = BTreeSet::new();
    if i.flows.iter().any(|f| {
        f.id.is_empty()
            || !ids.insert(&f.id)
            || f.at_ms <= i.from_ms
            || f.at_ms > i.to_ms
            || f.external.is_none()
    }) {
        fail(&mut out, "flow_boundary_incomplete");
        return out;
    }
    let mut fee_tax_ids = BTreeSet::new();
    if i.fee_tax_proofs.iter().any(|p| {
        p.debit_id.is_empty()
            || p.credit_id.is_empty()
            || !fee_tax_ids.insert(&p.debit_id)
            || !fee_tax_ids.insert(&p.credit_id)
            || p.fee_tax_legs.debit_fee_tax == zero
            || p.fee_tax_reporting_fx.native_amount != p.fee_tax_legs.debit_fee_tax
            || p.fee_tax_reporting_fx.amount.is_none()
            || !i.flows.iter().any(|f| f.id == p.debit_id && f.external == Some(false))
            || !i.flows.iter().any(|f| f.id == p.credit_id && f.external == Some(false))
    }) {
        fail(&mut out, "fee_tax_proof_invalid");
        return out;
    }
    let mut external: Vec<_> = i
        .flows
        .iter()
        .filter(|f| f.external == Some(true))
        .collect();
    external.sort_by_key(|f| f.at_ms);
    let amounts: Option<Vec<D>> = external.iter().map(|f| f.amount).collect();
    let Some(amounts) = amounts else {
        fail(&mut out, "external_flow_fx_missing");
        return out;
    };
    let net = D::checked_sum_exact(&amounts).ok();
    let Some(net) = net else {
        fail(&mut out, "decimal_amount_limit");
        return out;
    };
    let negative = |v: D| zero.checked_sub_exact(v).ok();
    let (Some(ns), Some(nn)) = (negative(start), negative(net)) else {
        fail(&mut out, "decimal_amount_limit");
        return out;
    };
    out.external_total = Some(net);
    out.money_pnl = D::checked_sum_exact(&[end, ns, nn]).ok();
    if out.money_pnl.is_none() {
        fail(&mut out, "decimal_amount_limit");
        return out;
    }
    if start.decimal() <= zero.decimal() || end.decimal() < zero.decimal() {
        fail(&mut out, "nonpositive_start_or_negative_capital");
        return out;
    }
    let mut investor = vec![DatedCashFlow {
        day: i.from_ms / 86400000,
        amount: ns,
    }];
    for f in &external {
        let Some(amount) = negative(f.amount.unwrap()) else {
            fail(&mut out, "decimal_amount_limit");
            return out;
        };
        investor.push(DatedCashFlow {
            day: f.at_ms / 86400000,
            amount,
        });
    }
    investor.push(DatedCashFlow {
        day: i.to_ms / 86400000,
        amount: end,
    });
    out.xirr = solve(&investor);
    let approximate_allowed = matches!(&out.xirr.status,StrictXirrStatus::NotAvailable{reason} if matches!(reason.as_str(),"integer_capacity_limit"|"irregular_date_polynomial_degree_limit"|"evaluation_limit"|"isolation_iteration_limit"|"rate_or_boundary_iteration_limit"));
    if i.approximate_requested && approximate_allowed {
        match xirr::solve_xirr(&investor) {
            Ok(result) => out.approximate = Some(result),
            Err(e) => out.issues.push(format!("approximate_solver_failed:{e}")),
        };
    }
    let at = |ms| BusinessPoint {
        effective_ms: ms,
        order: 1,
        order_domain: "identity-scope-return-v1".into(),
    };
    let value = |id: String, role, ms, value, evidence: &str| ValuationPoint {
        id: id.clone(),
        role,
        at: at(ms),
        value,
        confirmed: true,
        recorded_ms: i.to_ms,
        evidence: Evidence {
            source: "human-scope-valuation".into(),
            natural_key: id,
            version: out.version.clone(),
            raw: evidence.as_bytes().to_vec(),
        },
    };
    let end_point = value(
        "closing".into(),
        ValuationRole::Closing,
        i.to_ms,
        end,
        "source-linked boundary",
    );
    let mut values = BTreeMap::new();
    values.insert(ValuationRole::Closing, end_point.clone());
    let mut seen = BTreeSet::new();
    let mut grid_issue = None;
    for p in &i.points {
        let Some(f) = external.iter().find(|f| f.id == p.flow_id) else {
            grid_issue = Some("valuation_flow_unknown");
            break;
        };
        if !seen.insert(&p.flow_id) || p.evidence.trim().is_empty() || p.evidence.len() > 2048 {
            grid_issue = Some("valuation_evidence_or_duplicate");
            break;
        }
        for (prefix, role, v) in [
            (
                "before",
                ValuationRole::BeforeFlow {
                    event_id: f.id.clone(),
                },
                p.before,
            ),
            (
                "after",
                ValuationRole::AfterFlow {
                    event_id: f.id.clone(),
                },
                p.after,
            ),
        ] {
            values.insert(
                role.clone(),
                value(format!("{prefix}-{}", f.id), role, f.at_ms, v, &p.evidence),
            );
        }
    }
    if external.windows(2).any(|v| v[0].at_ms == v[1].at_ms) {
        grid_issue = Some("simultaneous_external_flow_order_unavailable")
    }
    let steps: Vec<_> = external
        .iter()
        .enumerate()
        .map(|(n, f)| CashStep {
            event_id: f.id.clone(),
            event_seq: n as i64 + 1,
            at: at(f.at_ms),
            amount: f.amount.unwrap(),
            balance: zero,
        })
        .collect();
    out.twr = if let Some(reason) = grid_issue {
        StrictTwrStatus::NotAvailable {
            reason: reason.into(),
        }
    } else {
        let refs = values.iter().map(|(k, v)| (k.clone(), v)).collect();
        crate::strict_returns::exact_twr(
            start,
            &end_point,
            &steps.iter().collect::<Vec<_>>(),
            &refs,
        )
    };
    out
}
