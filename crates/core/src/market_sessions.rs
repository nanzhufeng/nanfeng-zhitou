//! Local source-backed market-session observations. No exchange calendar or host timezone is used.
use crate::identity::valid_id;
use serde::{Deserialize, Serialize};

const MAX_TIME_MS: i64 = 253_402_300_799_999;
const DAY_MS: i64 = 86_400_000;
pub const CURRENT_TZDB_RULESET: &str = "jiff-0.2.35+jiff-tzdb-0.1.8";
pub const LEGACY_UNVERSIONED_TZDB_RULESET: &str = "legacy-unversioned-v1";
fn legacy_tzdb_ruleset() -> String {
    LEGACY_UNVERSIONED_TZDB_RULESET.into()
}
fn is_legacy_tzdb_ruleset(value: &String) -> bool {
    value == LEGACY_UNVERSIONED_TZDB_RULESET
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketSessionStatus {
    Trading,
    Holiday,
    Closed,
    Halted,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketSessionObservation {
    pub id: String,
    pub catalog: String,
    pub listing: String,
    pub listing_revision: u32,
    /// Exact IANA zone identifier reviewed by this source observation and its ListingVersion.
    pub timezone: String,
    /// Source-declared fixed offset for this observation; it must match the IANA-derived offset
    /// at `effective_ms` and remains stored for replay/audit.
    pub utc_offset_minutes: i16,
    /// ISO-8601 market-local date, never a host-local date.
    pub market_date: String,
    pub effective_ms: i64,
    pub recorded_ms: i64,
    pub source: String,
    pub semantic_version: String,
    /// Bundled rule identity used for a new derivation. Old JSON omits this field and is replayed
    /// from its already-frozen date/offset rather than being silently reinterpreted.
    #[serde(default = "legacy_tzdb_ruleset", skip_serializing_if = "is_legacy_tzdb_ruleset")]
    pub tzdb_ruleset: String,
    pub status: MarketSessionStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MarketSessionError {
    #[error("市场时段观察字段无效")]
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarketSessionResolution {
    Observed {
        observation_id: String,
        market_date: String,
        status: MarketSessionStatus,
    },
    /// No source fact was known at as_of; this never means trading.
    Unknown { market_date: String },
    Conflict {
        market_date: String,
        observation_ids: Vec<String>,
    },
}

fn text(value: &str, maximum: usize) -> bool {
    !value.is_empty()
        && value.len() <= maximum
        && value.trim() == value
        && !value.chars().any(char::is_control)
}
pub(crate) fn days_from_civil(mut year: i32, month: i32, day: i32) -> i64 {
    year -= i32::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    i64::from(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}
pub(crate) fn civil_from_days(days: i64) -> (i32, i32, i32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year as i32, month as i32, day as i32)
}
pub(crate) fn valid_date(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    };
    let part = |from, len| {
        std::str::from_utf8(&b[from..from + len])
            .ok()
            .and_then(|s| s.parse::<i32>().ok())
    };
    let (Some(y), Some(m), Some(d)) = (part(0, 4), part(5, 2), part(8, 2)) else {
        return false;
    };
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || d < 1 {
        return false;
    };
    civil_from_days(days_from_civil(y, m, d)) == (y, m, d)
}

impl MarketSessionObservation {
    pub fn validate_archived(&self) -> Result<(), MarketSessionError> {
        if !valid_id(&self.id)
            || !valid_id(&self.catalog)
            || !valid_id(&self.listing)
            || self.listing_revision == 0
            || !text(&self.timezone, 128)
            || !(-840..=840).contains(&self.utc_offset_minutes)
            || !valid_date(&self.market_date)
            || !(0..=MAX_TIME_MS).contains(&self.effective_ms)
            || !(self.effective_ms..=MAX_TIME_MS).contains(&self.recorded_ms)
            || !text(&self.source, 128)
            || !text(&self.semantic_version, 128)
            || (self.tzdb_ruleset != CURRENT_TZDB_RULESET
                && self.tzdb_ruleset != LEGACY_UNVERSIONED_TZDB_RULESET)
        {
            return Err(MarketSessionError::Invalid);
        }
        if market_date_at(self.effective_ms, self.utc_offset_minutes)? != self.market_date {
            return Err(MarketSessionError::Invalid);
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), MarketSessionError> {
        self.validate_archived()?;
        if self.tzdb_ruleset != CURRENT_TZDB_RULESET {
            return Err(MarketSessionError::Invalid);
        }
        let (derived_date, derived_offset) =
            iana_market_date_at(self.effective_ms, &self.timezone)?;
        if derived_date != self.market_date || derived_offset != self.utc_offset_minutes {
            return Err(MarketSessionError::Invalid);
        }
        Ok(())
    }
}

/// Deterministically converts UTC milliseconds with a source-provided offset; no host timezone is read.
pub fn market_date_at(
    instant_ms: i64,
    utc_offset_minutes: i16,
) -> Result<String, MarketSessionError> {
    if !(0..=MAX_TIME_MS).contains(&instant_ms) || !(-840..=840).contains(&utc_offset_minutes) {
        return Err(MarketSessionError::Invalid);
    }
    let day = (instant_ms + i64::from(utc_offset_minutes) * 60_000).div_euclid(DAY_MS);
    let (y, m, d) = civil_from_days(day);
    Ok(format!("{y:04}-{m:02}-{d:02}"))
}

/// Derives a market-local date and offset from a named IANA zone at one UTC instant.
/// The bundled tzdb is used rather than the host timezone or a caller-provided fixed offset.
pub fn iana_market_date_at(
    instant_ms: i64,
    timezone: &str,
) -> Result<(String, i16), MarketSessionError> {
    if !(0..=MAX_TIME_MS).contains(&instant_ms) || !text(timezone, 128) {
        return Err(MarketSessionError::Invalid);
    }
    let instant =
        jiff::Timestamp::from_millisecond(instant_ms).map_err(|_| MarketSessionError::Invalid)?;
    let zoned = instant
        .in_tz(timezone)
        .map_err(|_| MarketSessionError::Invalid)?;
    if zoned.time_zone().iana_name().is_none() {
        return Err(MarketSessionError::Invalid);
    }
    let seconds = zoned.offset().seconds();
    if seconds % 60 != 0 {
        return Err(MarketSessionError::Invalid);
    }
    let offset = i16::try_from(seconds / 60).map_err(|_| MarketSessionError::Invalid)?;
    if !(-840..=840).contains(&offset) {
        return Err(MarketSessionError::Invalid);
    }
    Ok((
        format!(
            "{:04}-{:02}-{:02}",
            zoned.year(),
            zoned.month(),
            zoned.day()
        ),
        offset,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarketSessionQuery<'a> {
    pub catalog: &'a str,
    pub listing: &'a str,
    pub listing_revision: u32,
    pub timezone: &'a str,
    pub utc_offset_minutes: i16,
    pub instant_ms: i64,
    pub as_of: i64,
}
/// Resolves source-backed state at a knowledge boundary. Missing data is Unknown, not Trading.
pub fn resolve(
    observations: &[MarketSessionObservation],
    query: MarketSessionQuery<'_>,
) -> Result<MarketSessionResolution, MarketSessionError> {
    if !(0..=MAX_TIME_MS).contains(&query.as_of)
        || query.listing_revision == 0
        || !text(query.timezone, 128)
    {
        return Err(MarketSessionError::Invalid);
    }
    let (market_date, derived_offset) = iana_market_date_at(query.instant_ms, query.timezone)?;
    if query.utc_offset_minutes != derived_offset {
        return Err(MarketSessionError::Invalid);
    }
    resolve_for_date(observations, query, market_date, false)
}

/// Source state effective at the sampled instant; legacy `resolve` remains replay-only.
pub fn resolve_at_instant(
    observations: &[MarketSessionObservation],
    query: MarketSessionQuery<'_>,
) -> Result<MarketSessionResolution, MarketSessionError> {
    if !(0..=MAX_TIME_MS).contains(&query.as_of)
        || query.listing_revision == 0
        || !text(query.timezone, 128)
    {
        return Err(MarketSessionError::Invalid);
    }
    let (market_date, offset) = iana_market_date_at(query.instant_ms, query.timezone)?;
    if offset != query.utc_offset_minutes { return Err(MarketSessionError::Invalid); }
    resolve_for_date(observations, query, market_date, true)
}

/// Replays an already-frozen local date/offset without applying a later tzdb bundle.
pub fn resolve_frozen(
    observations: &[MarketSessionObservation],
    query: MarketSessionQuery<'_>,
) -> Result<MarketSessionResolution, MarketSessionError> {
    if !(0..=MAX_TIME_MS).contains(&query.as_of)
        || query.listing_revision == 0
        || !text(query.timezone, 128)
    {
        return Err(MarketSessionError::Invalid);
    }
    let market_date = market_date_at(query.instant_ms, query.utc_offset_minutes)?;
    resolve_for_date(observations, query, market_date, false)
}

fn resolve_for_date(
    observations: &[MarketSessionObservation],
    query: MarketSessionQuery<'_>,
    market_date: String,
    at_instant: bool,
) -> Result<MarketSessionResolution, MarketSessionError> {
    let candidates: Vec<_> = observations
        .iter()
        .filter(|o| {
            o.validate_archived().is_ok()
                && o.catalog == query.catalog
                && o.listing == query.listing
                && o.listing_revision == query.listing_revision
                && o.timezone == query.timezone
                && if at_instant {
                    o.effective_ms <= query.instant_ms && o.validate().is_ok()
                } else {
                    o.utc_offset_minutes == query.utc_offset_minutes
                }
                && o.market_date == market_date
                && o.recorded_ms <= query.as_of
        })
        .collect();
    let Some(effective) = candidates.iter().map(|o| o.effective_ms).max() else {
        return Ok(MarketSessionResolution::Unknown { market_date });
    };
    let latest: Vec<_> = candidates
        .into_iter()
        .filter(|o| o.effective_ms == effective)
        .collect();
    if latest.iter().any(|o| o.status != latest[0].status) {
        let mut ids = latest.iter().map(|o| o.id.clone()).collect::<Vec<_>>();
        ids.sort();
        ids.dedup();
        return Ok(MarketSessionResolution::Conflict {
            market_date,
            observation_ids: ids,
        });
    };
    let selected = latest
        .into_iter()
        .max_by(|a, b| {
            a.recorded_ms
                .cmp(&b.recorded_ms)
                .then_with(|| b.id.cmp(&a.id))
        })
        .expect("latest exists");
    Ok(MarketSessionResolution::Observed {
        observation_id: selected.id.clone(),
        market_date,
        status: selected.status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn observation(id: u32, status: MarketSessionStatus) -> MarketSessionObservation {
        MarketSessionObservation {
            id: format!("{id:032x}"),
            catalog: format!("{:032x}", 1),
            listing: format!("{:032x}", 2),
            listing_revision: 1,
            timezone: "Asia/Shanghai".into(),
            utc_offset_minutes: 480,
            market_date: "2026-09-04".into(),
            effective_ms: 1_788_451_200_000,
            recorded_ms: 1_788_451_300_000,
            source: "synthetic".into(),
            semantic_version: "v1".into(),
            tzdb_ruleset: CURRENT_TZDB_RULESET.into(),
            status,
        }
    }
    #[test]
    fn new_york_session_at_local_midnight_accepts_its_own_offset() {
        let mut row = observation(1, MarketSessionStatus::Trading);
        row.timezone = "America/New_York".into();
        row.utc_offset_minutes = -240;
        row.market_date = "2026-09-27".into();
        row.effective_ms = 1_790_481_660_000;
        row.recorded_ms = row.effective_ms + 1_000;
        assert_eq!(iana_market_date_at(row.effective_ms, &row.timezone).unwrap(), (row.market_date.clone(), row.utc_offset_minutes));
        row.validate().unwrap();
    }
    #[test]
    fn non_utc_market_date_is_deterministic_not_host_local() {
        assert_eq!(
            market_date_at(1_788_451_200_000, 480).unwrap(),
            "2026-09-04"
        );
        assert_eq!(market_date_at(1_788_451_200_000, 0).unwrap(), "2026-09-03")
    }
    #[test]
    fn missing_does_not_imply_trading() {
        let catalog = format!("{:032x}", 1);
        let listing = format!("{:032x}", 2);
        assert!(matches!(
            resolve(
                &[],
                MarketSessionQuery {
                    catalog: &catalog,
                    listing: &listing,
                    listing_revision: 1,
                    timezone: "Asia/Shanghai",
                    utc_offset_minutes: 480,
                    instant_ms: 1_788_451_200_000,
                    as_of: MAX_TIME_MS
                }
            )
            .unwrap(),
            MarketSessionResolution::Unknown { .. }
        ));
    }
    #[test]
    fn holiday_and_halted_are_explicit() {
        for status in [MarketSessionStatus::Holiday, MarketSessionStatus::Halted] {
            let o = observation(1, status);
            assert!(
                matches!(resolve(std::slice::from_ref(&o),MarketSessionQuery{catalog:&o.catalog,listing:&o.listing,listing_revision:1,timezone:"Asia/Shanghai",utc_offset_minutes:480,instant_ms:1_788_451_200_000,as_of:MAX_TIME_MS}).unwrap(),MarketSessionResolution::Observed{status:s,..} if s==status)
            );
        }
    }
    #[test]
    fn latest_disagreement_is_conflict() {
        let a = observation(3, MarketSessionStatus::Holiday);
        let mut b = observation(4, MarketSessionStatus::Trading);
        b.recorded_ms += 1;
        assert!(matches!(
            resolve(
                &[a, b],
                MarketSessionQuery {
                    catalog: &format!("{:032x}", 1),
                    listing: &format!("{:032x}", 2),
                    listing_revision: 1,
                    timezone: "Asia/Shanghai",
                    utc_offset_minutes: 480,
                    instant_ms: 1_788_451_200_000,
                    as_of: MAX_TIME_MS
                }
            )
            .unwrap(),
            MarketSessionResolution::Conflict { .. }
        ));
    }
    #[test]
    fn declared_local_date_must_match_the_instant_and_source_offset() {
        let mut o = observation(5, MarketSessionStatus::Trading);
        o.market_date = "2026-09-03".into();

        assert_eq!(o.validate(), Err(MarketSessionError::Invalid));
    }
    #[test]
    fn named_iana_zone_derives_dst_dates_and_rejects_unknown_or_inconsistent_offsets() {
        assert_eq!(
            iana_market_date_at(1_772_953_199_000, "America/New_York").unwrap(),
            ("2026-03-08".into(), -300)
        );
        assert_eq!(
            iana_market_date_at(1_772_953_200_000, "America/New_York").unwrap(),
            ("2026-03-08".into(), -240)
        );
        assert!(iana_market_date_at(1_772_953_200_000, "Not/AZone").is_err());

        // The local date stays the same while the UTC offset moves back at the
        // autumn transition. A fixed offset must not be silently reused here.
        assert_eq!(
            iana_market_date_at(1_793_512_799_000, "America/New_York").unwrap(),
            ("2026-11-01".into(), -240)
        );
        assert_eq!(
            iana_market_date_at(1_793_512_800_000, "America/New_York").unwrap(),
            ("2026-11-01".into(), -300)
        );

        // Lord Howe has a half-hour DST transition, so an implementation may
        // not assume that every IANA offset change is a whole hour.
        assert_eq!(
            iana_market_date_at(1_791_041_399_000, "Australia/Lord_Howe").unwrap(),
            ("2026-10-04".into(), 630)
        );
        assert_eq!(
            iana_market_date_at(1_791_041_400_000, "Australia/Lord_Howe").unwrap(),
            ("2026-10-04".into(), 660)
        );

        let mut observation = observation(6, MarketSessionStatus::Trading);
        observation.timezone = "America/New_York".into();
        observation.effective_ms = 1_772_953_200_000;
        observation.recorded_ms = 1_772_953_201_000;
        observation.market_date = "2026-03-08".into();
        observation.utc_offset_minutes = -240;
        assert!(observation.validate().is_ok());
        assert!(matches!(
            resolve(
                std::slice::from_ref(&observation),
                MarketSessionQuery {
                    catalog: &observation.catalog,
                    listing: &observation.listing,
                    listing_revision: observation.listing_revision,
                    timezone: "America/New_York",
                    utc_offset_minutes: -240,
                    instant_ms: 1_772_953_200_000,
                    as_of: MAX_TIME_MS,
                },
            )
            .unwrap(),
            MarketSessionResolution::Observed { .. }
        ));

        observation.utc_offset_minutes = -300;
        assert_eq!(observation.validate(), Err(MarketSessionError::Invalid));
        assert_eq!(
            resolve(
                &[],
                MarketSessionQuery {
                    catalog: &format!("{:032x}", 1),
                    listing: &format!("{:032x}", 2),
                    listing_revision: 1,
                    timezone: "America/New_York",
                    utc_offset_minutes: -300,
                    instant_ms: 1_772_953_200_000,
                    as_of: MAX_TIME_MS,
                },
            ),
            Err(MarketSessionError::Invalid)
        );
    }

    #[test]
    fn named_iana_three_quarter_hour_offsets_and_dst_transitions_are_exact() {
        assert_eq!(
            iana_market_date_at(1_780_272_000_000, "Pacific/Chatham").unwrap(),
            ("2026-06-01".into(), 765)
        );
        assert_eq!(
            iana_market_date_at(1_775_311_199_999, "Pacific/Chatham").unwrap(),
            ("2026-04-05".into(), 825)
        );
        assert_eq!(
            iana_market_date_at(1_775_311_200_000, "Pacific/Chatham").unwrap(),
            ("2026-04-05".into(), 765)
        );
        assert_eq!(
            iana_market_date_at(1_790_431_199_999, "Pacific/Chatham").unwrap(),
            ("2026-09-27".into(), 765)
        );
        assert_eq!(
            iana_market_date_at(1_790_431_200_000, "Pacific/Chatham").unwrap(),
            ("2026-09-27".into(), 825)
        );
    }

    #[test]
    fn versioned_tzdb_write_and_frozen_legacy_replay_are_separate() {
        assert_eq!(CURRENT_TZDB_RULESET, "jiff-0.2.35+jiff-tzdb-0.1.8");
        let lock = include_str!("../../../Cargo.lock");
        let package = |name: &str| {
            lock.split("[[package]]")
                .find(|block| block.contains(&format!("name = \"{name}\"")))
                .expect("locked timezone dependency must exist")
        };
        assert!(package("jiff").contains("version = \"0.2.35\""));
        assert!(package("jiff-tzdb").contains("version = \"0.1.8\""));
        let mut archived = observation(7, MarketSessionStatus::Trading);
        archived.timezone = "America/New_York".into();
        archived.effective_ms = 1_772_953_200_000;
        archived.recorded_ms = 1_772_953_201_000;
        archived.market_date = "2026-03-08".into();
        archived.utc_offset_minutes = -300;
        archived.tzdb_ruleset = LEGACY_UNVERSIONED_TZDB_RULESET.into();
        assert!(archived.validate_archived().is_ok());
        assert!(archived.validate().is_err());
        assert!(matches!(
            resolve_frozen(
                std::slice::from_ref(&archived),
                MarketSessionQuery {
                    catalog: &archived.catalog,
                    listing: &archived.listing,
                    listing_revision: 1,
                    timezone: &archived.timezone,
                    utc_offset_minutes: -300,
                    instant_ms: archived.effective_ms,
                    as_of: MAX_TIME_MS,
                }
            )
            .unwrap(),
            MarketSessionResolution::Observed { .. }
        ));
        assert!(resolve(
            std::slice::from_ref(&archived),
            MarketSessionQuery {
                catalog: &archived.catalog,
                listing: &archived.listing,
                listing_revision: 1,
                timezone: &archived.timezone,
                utc_offset_minutes: -300,
                instant_ms: archived.effective_ms,
                as_of: MAX_TIME_MS,
            }
        )
        .is_err());
    }
}
