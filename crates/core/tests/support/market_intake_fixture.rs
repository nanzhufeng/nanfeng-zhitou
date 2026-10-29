#![allow(dead_code)]
use nanfeng_core::{
    market_intake::*,
    market_prices::{Interval, PriceStatus},
    market_sessions::MarketSessionStatus,
    securities::*,
};
pub const DAY: i64 = 86_400_000;
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn book() -> IdentitySnapshot {
    let mut b = IdentityBook::new(LocalCatalog {
        id: id(15001),
        label: "synthetic market identity".into(),
    })
    .unwrap();
    b.add_evidence(IdentityEvidence {
        catalog: id(15001),
        id: id(15004),
        source: "synthetic".into(),
        record_key: "market-ref".into(),
        source_version: "v1".into(),
        raw: b"synthetic market identity".to_vec(),
        recorded_ms: 1,
    })
    .unwrap();
    b.add_instrument(Instrument {
        catalog: id(15001),
        id: id(15002),
        kind: InstrumentKind::Etf,
        name: "Synthetic ETF".into(),
        evidence: id(15004),
        recorded_ms: 1,
    })
    .unwrap();
    b.put_listing(ListingVersion {
        catalog: id(15001),
        id: id(15003),
        instrument: id(15002),
        venue: "XSYN".into(),
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        revision: 1,
        periods: vec![SymbolPeriod {
            symbol: "SYN".into(),
            from_ms: 1,
            to_ms: None,
        }],
        evidence: id(15004),
        reason: "synthetic market fixture".into(),
        recorded_ms: 2,
    })
    .unwrap();
    b.snapshot()
}
pub fn input(n: u32, kind: DataKind) -> InputRequest {
    InputRequest {
        id: id(n),
        owner: id(15000),
        catalog: id(15001),
        instrument: id(15002),
        listing: id(15003),
        listing_revision: 1,
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        utc_offset_minutes: 0,
        market_date: "1970-01-02".into(),
        received_ms: DAY + 200,
        source: SourceContract {
            name: "synthetic-local-market".into(),
            version: "fixture-v1".into(),
            kind,
            permission: Permission::LocalUseDeclared,
            allows_cache: true,
            allows_display: true,
            coverage: Coverage::Complete,
            from_ms: 0,
            to_ms: DAY * 2,
            delay_ms: Some(50),
        },
    }
}
pub fn quote() -> WireObservation {
    WireObservation::Quote {
        effective_ms: DAY + 100,
        price: Some("12.5".parse().unwrap()),
        status: PriceStatus::OfficialDelayed,
        interval: Interval::Tick,
    }
}
pub fn record(req: &InputRequest, wire: &WireObservation) -> MarketRecord {
    ingest(req, &serde_json::to_vec(wire).unwrap()).unwrap()
}
pub fn records() -> Vec<MarketRecord> {
    let q = record(&input(15100, DataKind::Quote), &quote());
    let mut req = input(15101, DataKind::Session);
    req.received_ms = DAY + 50;
    req.source.delay_ms = None;
    vec![
        record(
            &req,
            &WireObservation::Session {
                effective_ms: DAY,
                status: MarketSessionStatus::Trading,
            },
        ),
        q,
    ]
}
pub fn query() -> MarketQuery {
    MarketQuery {
        input_ids: None,
        owner: id(15000),
        catalog: id(15001),
        listing: id(15003),
        listing_revision: 1,
        currency: "USD".into(),
        kind: DataKind::Quote,
        target_ms: DAY + 250,
        known_at_ms: DAY + 300,
        timezone: "Etc/UTC".into(),
        utc_offset_minutes: 0,
        market_date: "1970-01-02".into(),
        max_age_ms: 1000,
    }
}
pub fn human() -> MarketActor {
    MarketActor::Human { user_id: id(15000) }
}
pub fn command(v: &MarketView) -> ConfirmMarket {
    ConfirmMarket {
        id: id(15200),
        query: v.query.clone(),
        expected_fingerprint: v.input_fingerprint.clone(),
        confirmed_by: id(15000),
        confirmed_ms: DAY + 400,
        quote_action_basis: Default::default(),
        reason: "reviewed synthetic local market snapshot".into(),
    }
}
