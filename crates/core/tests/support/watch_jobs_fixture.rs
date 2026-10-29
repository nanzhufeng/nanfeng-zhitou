#![allow(dead_code, unused_imports)]
#[path = "valuation_fixture.rs"]
pub mod valuation_fixture;
use nanfeng_core::{
    ai_workflow::{CostRecord, CostStatus},
    market_sessions::*,
    securities::*,
    watch_jobs::*,
};
pub use valuation_fixture::research_fixture;
pub use valuation_fixture::{d, human, id, scope};
pub fn listing() -> ListingVersion {
    ListingVersion {
        catalog: scope().catalog,
        id: id(7100),
        instrument: scope().entity,
        venue: "XSYN".into(),
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        revision: 1,
        periods: vec![SymbolPeriod {
            symbol: "SYN".into(),
            from_ms: 1,
            to_ms: None,
        }],
        evidence: id(7004),
        reason: "synthetic calendar identity".into(),
        recorded_ms: 2,
    }
}
pub fn book() -> IdentitySnapshot {
    let mut b = valuation_fixture::book();
    b.listing_versions.push(listing());
    b
}
pub fn calendar() -> MarketSessionObservation {
    MarketSessionObservation {
        id: id(7200),
        catalog: scope().catalog,
        listing: id(7100),
        listing_revision: 1,
        timezone: "Etc/UTC".into(),
        utc_offset_minutes: 0,
        market_date: "1970-01-01".into(),
        effective_ms: 1,
        recorded_ms: 2,
        source: "synthetic calendar".into(),
        semantic_version: "v1".into(),
        tzdb_ruleset: nanfeng_core::market_sessions::CURRENT_TZDB_RULESET.into(),
        status: MarketSessionStatus::Trading,
    }
}
pub fn job() -> WatchJob {
    WatchJob {
        local_schedule: false,
        source_decision: None,
        id: id(10001),
        scope: scope(),
        task_key: "synthetic/research-watch/v1".into(),
        roots: vec![id(10)],
        opportunity_observation: None,
        calendar: CalendarBinding {
            listing: id(7100),
            revision: 1,
            timezone: "Etc/UTC".into(),
            utc_offset_minutes: 0,
        },
        first_due_ms: 100,
        interval_ms: 100,
        cutoff_lag_ms: 10,
        backoff: Backoff {
            initial_ms: 10,
            maximum_ms: 40,
            max_attempts: 3,
        },
        privacy: WatchPrivacy {
            local_only: true,
            allow_evaluation: true,
            version: "local-watch-v1".into(),
        },
        budget: WatchBudget {
            currency: "USD".into(),
            limit: d("10"),
            reservation: d("1"),
            version: "watch-budget-v1".into(),
            price_version: "synthetic-free-local-v1".into(),
        },
        cancellable: true,
        created_ms: 50,
        created_by: scope().owner,
    }
}
pub fn sources() -> WatchSources {
    WatchSources {
        research: valuation_fixture::research(),
        valuations: vec![],
        calendar: vec![calendar()],
    }
}
pub fn open(n: u32) -> OpenRun {
    OpenRun {
        id: id(10100 + n),
        job_id: job().id,
        scheduled_ms: 100 + n as i64 * 100,
        triggered_ms: 100 + n as i64 * 100,
    }
}
pub fn start(n: u32) -> StartWatchAttempt {
    StartWatchAttempt {
        id: id(10200 + n),
        run_id: id(10100 + n),
        request_id: id(10300 + n),
        started_ms: 101 + n as i64 * 100,
    }
}
pub fn finish(a: &WatchAttempt) -> FinishWatchAttempt {
    FinishWatchAttempt {
        id: id(10000 + u32::from_str_radix(&a.id[24..], 16).unwrap()),
        attempt_id: a.id.clone(),
        runtime: RuntimeState::Ready,
        finished_ms: a.started_ms + 4,
        retry_after_ms: None,
        cost: CostRecord {
            status: CostStatus::Reported(d("0")),
            currency: "USD".into(),
            price_version: "synthetic-free-local-v1".into(),
            source: "local simulation no API cost".into(),
        },
        detail: "local fixture".into(),
    }
}
pub fn run_success(h: &mut Vec<WatchFact>, n: u32, s: WatchSources) {
    let r = open_run(h, &s, &book(), &open(n)).unwrap();
    h.push(WatchFact::Run(Box::new(r)));
    let a = start_attempt(h, &book(), &start(n)).unwrap();
    h.push(WatchFact::Attempt(a.clone()));
    let mut cmd = finish(&a);
    cmd.id = id(10400 + n);
    h.extend(finish_attempt(h, &book(), &cmd).unwrap());
}
