//! Source-backed corporate-action facts. This module never changes positions, cost, cash, or ledger state.
use crate::{decimal::DecimalValue, identity::valid_id};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorporateActionKind {
    CashDividend,
    StockDividend,
    Split,
    ReverseSplit,
    Rights,
    SpinOff,
    MergerAcquisition,
    SymbolExchangeChange,
    AdrRatio,
    FundDistribution,
    FundSplit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorporateActionState {
    Pending,
    Conflict,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorTerms {
    pub instrument: String,
    pub ratio_numerator: DecimalValue,
    pub ratio_denominator: DecimalValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorporateActionTerms {
    pub ratio_numerator: Option<DecimalValue>,
    pub ratio_denominator: Option<DecimalValue>,
    pub cash_per_unit: Option<DecimalValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_in_lieu_per_fractional_successor_unit: Option<DecimalValue>,
    pub successor_instrument: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successors: Vec<SuccessorTerms>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorporateActionObservation {
    pub id: String,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub kind: CorporateActionKind,
    pub terms: CorporateActionTerms,
    pub state: CorporateActionState,
    pub effective_ms: i64,
    pub recorded_ms: i64,
    pub source: String,
    pub semantic_version: String,
    pub raw: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum CorporateActionResolution {
    Pending(Box<CorporateActionObservation>),
    Conflict,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CorporateActionError {
    #[error("公司行为观察字段无效")]
    Invalid,
    #[error("公司行为条款相互矛盾")]
    Conflict,
}

fn text(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

fn positive(value: &DecimalValue) -> bool {
    value
        .to_string()
        .parse::<rust_decimal::Decimal>()
        .is_ok_and(|number| number > rust_decimal::Decimal::ZERO)
}

impl CorporateActionObservation {
    pub fn validate(&self) -> Result<(), CorporateActionError> {
        let terms = &self.terms;
        if !valid_id(&self.id)
            || !valid_id(&self.catalog)
            || !valid_id(&self.instrument)
            || !valid_id(&self.listing)
            || self.listing_revision == 0
            || !(0..=253_402_300_799_999).contains(&self.effective_ms)
            || !(self.effective_ms..=253_402_300_799_999).contains(&self.recorded_ms)
            || !text(&self.source, 128)
            || !text(&self.semantic_version, 128)
            || self.raw.is_empty()
            || self.raw.len() > 1_048_576
            || terms
                .ratio_numerator
                .as_ref()
                .is_some_and(|value| !positive(value))
            || terms
                .ratio_denominator
                .as_ref()
                .is_some_and(|value| !positive(value))
            || terms
                .cash_per_unit
                .as_ref()
                .is_some_and(|value| !positive(value))
            || terms
                .cash_in_lieu_per_fractional_successor_unit
                .as_ref()
                .is_some_and(|value| !positive(value))
            || terms
                .successor_instrument
                .as_ref()
                .is_some_and(|id| !valid_id(id))
            || terms.successors.len() > 16
            || terms.successors.iter().any(|successor| {
                !valid_id(&successor.instrument)
                    || !positive(&successor.ratio_numerator)
                    || !positive(&successor.ratio_denominator)
            })
        {
            return Err(CorporateActionError::Invalid);
        }
        let ratio = terms.ratio_numerator.is_some() || terms.ratio_denominator.is_some();
        if ratio != (terms.ratio_numerator.is_some() && terms.ratio_denominator.is_some()) {
            return Err(CorporateActionError::Invalid);
        }
        if self.state != CorporateActionState::Pending {
            return Ok(());
        }
        let cash = terms.cash_per_unit.is_some();
        let cash_in_lieu = terms.cash_in_lieu_per_fractional_successor_unit.is_some();
        let successor = terms.successor_instrument.is_some();
        let multi_successor = !terms.successors.is_empty();
        if multi_successor
            && (successor
                || ratio
                || (cash_in_lieu && self.kind != CorporateActionKind::MergerAcquisition)
                || (cash && self.kind != CorporateActionKind::MergerAcquisition)
                || !matches!(
                    self.kind,
                    CorporateActionKind::SpinOff | CorporateActionKind::MergerAcquisition
                )
                || terms
                    .successors
                    .iter()
                    .map(|value| &value.instrument)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    != terms.successors.len())
        {
            return Err(CorporateActionError::Invalid);
        }
        let valid = match self.kind {
            CorporateActionKind::CashDividend | CorporateActionKind::FundDistribution => {
                cash && !ratio && !successor
            }
            CorporateActionKind::StockDividend
            | CorporateActionKind::Split
            | CorporateActionKind::ReverseSplit
            | CorporateActionKind::AdrRatio
            | CorporateActionKind::FundSplit => ratio && !cash && !successor,
            CorporateActionKind::Rights => ratio && cash && successor,
            CorporateActionKind::SpinOff => multi_successor || (successor && (ratio || cash)),
            CorporateActionKind::MergerAcquisition => {
                multi_successor
                    || (successor && ratio && cash_in_lieu)
                    || (successor && (ratio || cash) && !cash_in_lieu)
                    || (cash && !ratio && !successor && !cash_in_lieu)
            }
            CorporateActionKind::SymbolExchangeChange => successor && !ratio && !cash,
        };
        valid.then_some(()).ok_or(CorporateActionError::Invalid)
    }
}

/// Resolve a single action identity at one effective time. Conflict or unknown
/// source facts are deliberately surfaced; this function never selects a winner
/// for mutually inconsistent pending terms.
pub fn resolve(
    observations: &[CorporateActionObservation],
) -> Result<CorporateActionResolution, CorporateActionError> {
    let Some(first) = observations.first() else {
        return Ok(CorporateActionResolution::Unknown);
    };
    for value in observations {
        value.validate()?;
        if (
            &value.catalog,
            &value.instrument,
            &value.listing,
            value.listing_revision,
            value.kind,
            value.effective_ms,
        ) != (
            &first.catalog,
            &first.instrument,
            &first.listing,
            first.listing_revision,
            first.kind,
            first.effective_ms,
        ) {
            return Err(CorporateActionError::Invalid);
        }
    }
    if observations
        .iter()
        .any(|value| value.state == CorporateActionState::Conflict)
    {
        return Ok(CorporateActionResolution::Conflict);
    }
    if observations
        .iter()
        .any(|value| value.state == CorporateActionState::Unknown)
    {
        return Ok(CorporateActionResolution::Unknown);
    }
    if observations.iter().any(|value| value.terms != first.terms) {
        return Ok(CorporateActionResolution::Conflict);
    }
    let selected = observations
        .iter()
        .max_by_key(|value| (value.recorded_ms, &value.id))
        .expect("nonempty observations")
        .clone();
    Ok(CorporateActionResolution::Pending(Box::new(selected)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(kind: CorporateActionKind) -> CorporateActionObservation {
        CorporateActionObservation {
            id: format!("{:032x}", 1),
            catalog: format!("{:032x}", 2),
            instrument: format!("{:032x}", 3),
            listing: format!("{:032x}", 4),
            listing_revision: 1,
            kind,
            terms: CorporateActionTerms {
                ratio_numerator: Some("2".parse().unwrap()),
                ratio_denominator: Some("1".parse().unwrap()),
                cash_per_unit: None,
                cash_in_lieu_per_fractional_successor_unit: None,
                successor_instrument: None,
                successors: vec![],
            },
            state: CorporateActionState::Pending,
            effective_ms: 10,
            recorded_ms: 20,
            source: "synthetic".into(),
            semantic_version: "v1".into(),
            raw: vec![1],
        }
    }

    #[test]
    fn pending_terms_are_kind_specific_and_positive() {
        let mut split = action(CorporateActionKind::Split);
        assert!(split.validate().is_ok());
        split.terms.ratio_denominator = Some("0".parse().unwrap());
        assert!(split.validate().is_err());

        let mut cash = action(CorporateActionKind::CashDividend);
        cash.terms.ratio_numerator = None;
        cash.terms.ratio_denominator = None;
        cash.terms.cash_per_unit = Some("0.01".parse().unwrap());
        assert!(cash.validate().is_ok());
        cash.terms.cash_per_unit = None;
        assert!(cash.validate().is_err());

        let mut merger = action(CorporateActionKind::MergerAcquisition);
        merger.terms.successor_instrument = Some(format!("{:032x}", 5));
        assert!(merger.validate().is_ok());
        merger.terms.successor_instrument = None;
        assert!(merger.validate().is_err());

        merger.terms.ratio_numerator = None;
        merger.terms.ratio_denominator = None;
        merger.terms.cash_per_unit = Some("0.01".parse().unwrap());
        assert!(merger.validate().is_ok());
    }

    #[test]
    fn conflicts_are_explicit_and_never_mechanically_resolved() {
        let first = action(CorporateActionKind::Split);
        let mut conflicting = first.clone();
        conflicting.id = format!("{:032x}", 2);
        conflicting.terms.ratio_numerator = Some("3".parse().unwrap());
        assert_eq!(
            resolve(&[first, conflicting]).unwrap(),
            CorporateActionResolution::Conflict
        );

        let mut unknown = action(CorporateActionKind::CashDividend);
        unknown.state = CorporateActionState::Unknown;
        unknown.terms.ratio_numerator = None;
        unknown.terms.ratio_denominator = None;
        unknown.terms.cash_per_unit = None;
        assert_eq!(
            resolve(&[unknown]).unwrap(),
            CorporateActionResolution::Unknown
        );
    }
}
