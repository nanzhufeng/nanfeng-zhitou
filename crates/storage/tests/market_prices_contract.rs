use nanfeng_core::market_prices::{Interval, PriceObservation, PriceStatus};
use nanfeng_core::securities::*;
use nanfeng_storage::{
    market_prices::{self, list, save},
    securities::*,
    vault::*,
};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn source() -> IdentityEvidence {
    IdentityEvidence {
        catalog: id(1),
        id: id(2),
        source: "synthetic".into(),
        record_key: "reference-1".into(),
        source_version: "1".into(),
        raw: vec![0, 255, 16, 128],
        recorded_ms: 100,
    }
}
fn instrument(n: u32, kind: InstrumentKind) -> Instrument {
    Instrument {
        catalog: id(1),
        id: id(n),
        kind,
        name: format!("Synthetic {n}"),
        evidence: id(2),
        recorded_ms: 100,
    }
}
fn listing(n: u32, inst: u32) -> ListingVersion {
    ListingVersion {
        catalog: id(1),
        id: id(n),
        instrument: id(inst),
        venue: "XSYN".into(),
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        revision: 1,
        periods: vec![SymbolPeriod {
            symbol: "SYN".into(),
            from_ms: 100,
            to_ms: None,
        }],
        evidence: id(2),
        reason: "fixture".into(),
        recorded_ms: 200,
    }
}
fn fixture() -> (tempfile::TempDir, DatabaseKey, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("identity.db"), Some(&key)).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "security_identity",
        sql: SCHEMA,
    }])
    .unwrap();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(1),
            label: "Local evidence only".into(),
        },
    )
    .unwrap();
    save_evidence(&mut db, source()).unwrap();
    save_instrument(&mut db, instrument(10, InstrumentKind::Stock)).unwrap();
    save_instrument(&mut db, instrument(11, InstrumentKind::DepositaryReceipt)).unwrap();
    (dir, key, db)
}
fn observation(id_number: u32, status: PriceStatus, price: Option<&str>) -> PriceObservation {
    PriceObservation {
        id: id(id_number),
        catalog: id(1),
        listing: id(20),
        listing_revision: 1,
        currency: "USD".into(),
        interval: Interval::Daily,
        effective_ms: 300,
        recorded_ms: 400,
        source: "synthetic-market".into(),
        semantic_version: "v1".into(),
        raw_unadjusted_price: price.map(|v| v.parse().unwrap()),
        adjustment_factor_version: None,
        status,
    }
}
#[test]
fn immutable_observations_preserve_conflicts_and_non_trading_absence() {
    let (_dir, _key, mut db) = fixture();
    save_listing(&mut db, listing(20, 10)).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "security_identity",
            sql: SCHEMA,
        },
        Migration {
            version: 2,
            name: "market",
            sql: market_prices::SCHEMA,
        },
    ])
    .unwrap();
    let official = observation(30, PriceStatus::OfficialDelayed, Some("12.3456"));
    assert!(save(&mut db, &official).unwrap());
    assert!(!save(&mut db, &official).unwrap());
    let conflicting = observation(31, PriceStatus::OfficialDelayed, Some("12.0000"));
    assert!(save(&mut db, &conflicting).unwrap());
    let halted = observation(32, PriceStatus::Halted, None);
    assert!(save(&mut db, &halted).unwrap());
    assert!(save(&mut db, &observation(33, PriceStatus::Missing, Some("0"))).is_err());
    assert!(
        db.write(|tx| tx.execute("UPDATE market_price_observations SET status='stale'", []))
            .is_err()
    );
    let read = list(&db, &id(1), &id(20), 1).unwrap();
    assert_eq!(
        read.iter().map(|v| &v.id).collect::<Vec<_>>(),
        vec![&id(30), &id(31), &id(32)]
    );
}
