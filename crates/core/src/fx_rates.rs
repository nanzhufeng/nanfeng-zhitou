use crate::decimal::DecimalValue;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxStatus {
    Official,
    Delayed,
    Derived,
    LastKnown,
    Stale,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxRateObservation {
    pub id: String,
    pub base_currency: String,
    pub quote_currency: String,
    /// `1 base_currency = rate quote_currency`.
    pub rate: Option<DecimalValue>,
    pub effective_ms: i64,
    pub recorded_ms: i64,
    pub source: String,
    pub semantic_version: String,
    pub status: FxStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FxResolution {
    Direct {
        observation_id: String,
        /// The recorded rate is already `1 requested_base = factor requested_quote`.
        factor: DecimalValue,
        status: FxStatus,
    },
    Inverse {
        observation_id: String,
        /// The immutable source rate remains `1 requested_quote = source_rate requested_base`.
        /// This layer declares direction only: later monetary conversion must use its own
        /// explicit Decimal precision and rounding contract.
        source_rate: DecimalValue,
        status: FxStatus,
    },
    /// Latest effective-time candidates disagree on rate, direction, or status.
    Conflict {
        observation_ids: Vec<String>,
    },
    Missing,
}

impl FxRateObservation {
    pub fn validate(&self) -> bool {
        let iso = |v: &str| v.len() == 3 && v.bytes().all(|b| b.is_ascii_uppercase());
        let id = self.id.len() == 32
            && self
                .id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase());
        let text = |value: &str| !value.is_empty() && value.len() <= 128;
        let positive = self.rate.as_ref().is_some_and(|v| {
            v.to_string()
                .parse::<rust_decimal::Decimal>()
                .is_ok_and(|d| d > rust_decimal::Decimal::ZERO)
        });
        id && iso(&self.base_currency)
            && iso(&self.quote_currency)
            && self.base_currency != self.quote_currency
            && self.effective_ms >= 0
            && self.recorded_ms >= self.effective_ms
            && text(&self.source)
            && text(&self.semantic_version)
            && match self.status {
                FxStatus::Missing => self.rate.is_none(),
                _ => positive,
            }
    }
}

/// Resolves a source observation only. It never applies FX arithmetic or invents
/// an identity rate. Candidates are grouped by latest effective time, rather than
/// silently preferring a later record or ID. Any latest-time disagreement returns
/// every candidate ID. Equal facts may use recorded time and then ID only as a
/// deterministic representation tie-breaker.
pub fn resolve(
    observations: &[FxRateObservation],
    base: &str,
    quote: &str,
    as_of: i64,
) -> FxResolution {
    if base == quote {
        return FxResolution::Missing;
    }
    let candidates: Vec<(&FxRateObservation, bool)> = observations
        .iter()
        .filter_map(|observation| {
            if !observation.validate()
                || observation.status == FxStatus::Missing
                || observation.effective_ms > as_of
            {
                return None;
            }
            if observation.base_currency == base && observation.quote_currency == quote {
                Some((observation, false))
            } else if observation.base_currency == quote && observation.quote_currency == base {
                Some((observation, true))
            } else {
                None
            }
        })
        .collect();
    let Some(latest_effective_ms) = candidates.iter().map(|(o, _)| o.effective_ms).max() else {
        return FxResolution::Missing;
    };
    let latest: Vec<(&FxRateObservation, bool)> = candidates
        .into_iter()
        .filter(|(o, _)| o.effective_ms == latest_effective_ms)
        .collect();
    let reference = latest[0];
    if latest.iter().any(|(o, inverse)| {
        *inverse != reference.1 || o.rate != reference.0.rate || o.status != reference.0.status
    }) {
        let mut observation_ids = latest
            .into_iter()
            .map(|(o, _)| o.id.clone())
            .collect::<Vec<_>>();
        observation_ids.sort();
        observation_ids.dedup();
        return FxResolution::Conflict { observation_ids };
    }
    let selected = latest
        .into_iter()
        .max_by(|(left, _), (right, _)| {
            left.recorded_ms
                .cmp(&right.recorded_ms)
                .then_with(|| right.id.cmp(&left.id))
        })
        .expect("latest candidate exists");
    let rate = selected.0.rate.expect("valid non-missing rate");
    if selected.1 {
        FxResolution::Inverse {
            observation_id: selected.0.id.clone(),
            source_rate: rate,
            status: selected.0.status,
        }
    } else {
        FxResolution::Direct {
            observation_id: selected.0.id.clone(),
            factor: rate,
            status: selected.0.status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(
        id: u32,
        base: &str,
        quote: &str,
        rate: &str,
        effective_ms: i64,
    ) -> FxRateObservation {
        FxRateObservation {
            id: format!("{id:032x}"),
            base_currency: base.into(),
            quote_currency: quote.into(),
            rate: Some(rate.parse().unwrap()),
            effective_ms,
            recorded_ms: effective_ms + 1,
            source: "fixture".into(),
            semantic_version: "v1".into(),
            status: FxStatus::Official,
        }
    }

    #[test]
    fn resolves_direct_as_of_observation() {
        let old = observation(1, "EUR", "USD", "1.2", 10);
        let current = observation(2, "EUR", "USD", "1.3", 20);
        assert_eq!(
            resolve(&[old, current.clone()], "EUR", "USD", 20),
            FxResolution::Direct {
                observation_id: current.id,
                factor: "1.3".parse().unwrap(),
                status: FxStatus::Official,
            }
        );
    }

    #[test]
    fn inverse_keeps_source_rate_and_never_labels_it_a_factor() {
        let source = observation(3, "EUR", "USD", "1.25", 10);
        assert_eq!(
            resolve(std::slice::from_ref(&source), "USD", "EUR", 10),
            FxResolution::Inverse {
                observation_id: source.id,
                source_rate: "1.25".parse().unwrap(),
                status: FxStatus::Official,
            }
        );
    }

    #[test]
    fn future_or_unrelated_observations_are_missing_as_of() {
        assert_eq!(
            resolve(&[observation(4, "EUR", "USD", "1.2", 11)], "EUR", "USD", 10),
            FxResolution::Missing
        );
    }

    #[test]
    fn conflicting_latest_business_time_never_chooses_by_id_or_recorded_time() {
        let left = observation(5, "EUR", "USD", "1.2", 10);
        let mut right = observation(6, "EUR", "USD", "1.3", 10);
        right.recorded_ms = 99;
        assert_eq!(
            resolve(&[left.clone(), right.clone()], "EUR", "USD", 10),
            FxResolution::Conflict {
                observation_ids: vec![left.id, right.id],
            }
        );
    }

    #[test]
    fn opposing_directions_at_latest_business_time_are_a_conflict() {
        let direct = observation(7, "EUR", "USD", "1.2", 10);
        let inverse = observation(8, "USD", "EUR", "0.8", 10);
        assert!(matches!(
            resolve(&[direct, inverse], "EUR", "USD", 10),
            FxResolution::Conflict { .. }
        ));
    }
}
