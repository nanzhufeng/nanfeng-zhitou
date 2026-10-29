//! Read-only scenario comparisons. Persisted valuation facts and report bytes stay unchanged.
use super::*;
use crate::certified_math::Rat;
use serde::{Deserialize, Serialize};

pub const PRICE_COMPARISON_VERSION: &str = "valuation-price-comparison-v1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceComparisonRate {
    /// Exact signed ratio; percent is only its six-decimal display value.
    pub numerator: String,
    pub denominator: String,
    pub percent: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceComparisonScenario {
    pub value: D,
    /// (Scenario value - observed price) / scenario value; may be negative.
    pub safety_margin: PriceComparisonRate,
    /// (Scenario value - observed price) / observed price; may be negative.
    pub price_change: PriceComparisonRate,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceComparisonValues {
    pub price: D,
    pub currency: String,
    /// Bear, Base, Bull, in that order; all values are from the published calculation.
    pub scenarios: [PriceComparisonScenario; 3],
    pub upside_to_bull: PriceComparisonRate,
    pub drawdown_to_bear: PriceComparisonRate,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "details", rename_all = "snake_case")]
pub enum PriceComparisonStatus {
    Computed(Box<PriceComparisonValues>),
    Unavailable(String),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityPriceComparison {
    pub version: String,
    pub observation_id: String,
    pub observed_ms: i64,
    pub valuation: VersionAnchor,
    pub price_evidence: Option<EvidenceAnchor>,
    pub report_fingerprint: String,
    pub status: PriceComparisonStatus,
}

fn rate(value: Rat) -> std::result::Result<PriceComparisonRate, &'static str> {
    // Round a percentage once, midpoint away from zero, without f64 or Decimal division.
    let scaled = value.abs().mul(&Rat::int(100_000_000))?;
    let whole = scaled.n / scaled.d;
    let remainder = scaled.n % scaled.d;
    let rounded = whole.checked_add(i128::from(remainder >= scaled.d - remainder))
        .ok_or("arithmetic_capacity")?;
    let signed = if value.sign() < 0 { -rounded } else { rounded };
    Ok(PriceComparisonRate {
        numerator: value.n.to_string(),
        denominator: value.d.to_string(),
        percent: D::from_decimal(Decimal::try_from_i128_with_scale(signed, 6)
            .map_err(|_| "arithmetic_capacity")?),
    })
}
fn compute(report: &OpportunityReport) -> std::result::Result<PriceComparisonValues, &'static str> {
    let gate = |name: &str| report.gates.iter().find(|gate| gate.name == name).map(|gate| gate.state);
    if !matches!(gate("price"), Some(GateState::Pass | GateState::Fail)) {
        return Err("sourced_price_required");
    }
    if gate("freshness") != Some(GateState::Pass) {
        return Err("price_or_valuation_expired");
    }
    if gate("version_review") != Some(GateState::Pass) {
        return Err("version_review_required");
    }
    let CalculationStatus::Computed(values) = &report.calculation.status else {
        return Err("valuation_unavailable");
    };
    let observation = &report.observation;
    let price = observation.price.filter(|price| positive(*price)).ok_or("sourced_price_required")?;
    if observation.price_evidence.is_none() || observation.currency.as_ref() != Some(&values.currency) {
        return Err("sourced_price_required");
    }
    let p = Rat::decimal(price);
    let scenario = |value: D| -> std::result::Result<PriceComparisonScenario, &'static str> {
        if !positive(value) { return Err("positive_scenario_required"); }
        let v = Rat::decimal(value);
        let difference = v.sub(&p)?;
        Ok(PriceComparisonScenario {
            value,
            safety_margin: rate(difference.div(&v)?)?,
            price_change: rate(difference.div(&p)?)?,
        })
    };
    let scenarios = [scenario(values.scenarios[0])?, scenario(values.scenarios[1])?, scenario(values.scenarios[2])?];
    let nonnegative = |ratio: Rat| if ratio.sign() < 0 { Rat::int(0) } else { ratio };
    Ok(PriceComparisonValues {
        price,
        currency: values.currency.clone(),
        scenarios,
        upside_to_bull: rate(nonnegative(Rat::decimal(values.scenarios[2]).sub(&p)?.div(&p)?))?,
        drawdown_to_bear: rate(nonnegative(p.sub(&Rat::decimal(values.scenarios[0]))?.div(&p)?))?,
    })
}
impl OpportunityReport {
    /// Derived presentation for an already validated report, never a new publication.
    pub fn price_comparison(&self) -> OpportunityPriceComparison {
        let status = match compute(self) {
            Ok(values) => PriceComparisonStatus::Computed(Box::new(values)),
            Err(reason) => PriceComparisonStatus::Unavailable(reason.into()),
        };
        OpportunityPriceComparison {
            version: PRICE_COMPARISON_VERSION.into(),
            observation_id: self.observation.id.clone(),
            observed_ms: self.observation.observed_ms,
            valuation: self.valuation.clone(),
            price_evidence: self.observation.price_evidence.clone(),
            report_fingerprint: self.input_fingerprint.clone(),
            status,
        }
    }
}
pub fn price_comparison(
    history: &[ValuationFact], research: &[ResearchFact], book: &IdentitySnapshot, query: &OpportunityRequest,
) -> Result<OpportunityPriceComparison> {
    Ok(report(history, research, book, query)?.price_comparison())
}
