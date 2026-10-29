use nanfeng_core::{
    market_sessions::{MarketSessionObservation, MarketSessionStatus},
    securities::*,
};
use nanfeng_storage::{
    market_sessions::{self, list, save},
    securities::*,
    vault::*,
};
use rusqlite::params;
use sha2::{Digest, Sha256};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn fixture() -> (tempfile::TempDir, EncryptedDatabase) {
    fixture_with_timezone("Asia/Shanghai")
}
fn fixture_with_timezone(timezone: &str) -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("s.db"),
        Some(&DatabaseKey::from_bytes([3; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "security",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 2,
            name: "sessions",
            sql: market_sessions::SCHEMA,
        },
    ])
    .unwrap();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(1),
            label: "local".into(),
        },
    )
    .unwrap();
    save_evidence(
        &mut db,
        IdentityEvidence {
            catalog: id(1),
            id: id(2),
            source: "synthetic".into(),
            record_key: "calendar".into(),
            source_version: "1".into(),
            raw: vec![1],
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_instrument(
        &mut db,
        Instrument {
            catalog: id(1),
            id: id(3),
            kind: InstrumentKind::Stock,
            name: "synthetic".into(),
            evidence: id(2),
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_listing(
        &mut db,
        ListingVersion {
            catalog: id(1),
            id: id(4),
            instrument: id(3),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: timezone.into(),
            revision: 1,
            periods: vec![SymbolPeriod {
                symbol: "SYN".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(2),
            reason: "fixture".into(),
            recorded_ms: 2,
        },
    )
    .unwrap();
    (dir, db)
}
fn observation(n: u32, status: MarketSessionStatus) -> MarketSessionObservation {
    MarketSessionObservation {
        id: id(n),
        catalog: id(1),
        listing: id(4),
        listing_revision: 1,
        timezone: "Asia/Shanghai".into(),
        utc_offset_minutes: 480,
        market_date: "2026-09-04".into(),
        effective_ms: 1_788_451_200_000,
        recorded_ms: 1_788_451_300_000,
        source: "synthetic".into(),
        semantic_version: "v1".into(),
        tzdb_ruleset: nanfeng_core::market_sessions::CURRENT_TZDB_RULESET.into(),
        status,
    }
}
#[test]
fn sessions_are_immutable_and_listing_timezone_is_required() {
    let (_dir, mut db) = fixture();
    let holiday = observation(10, MarketSessionStatus::Holiday);
    assert!(save(&mut db, &holiday).unwrap());
    assert!(!save(&mut db, &holiday).unwrap());
    let mut mismatch = observation(11, MarketSessionStatus::Trading);
    mismatch.timezone = "Etc/UTC".into();
    assert!(save(&mut db, &mismatch).is_err());
    assert!(
        db.write(|tx| tx.execute(
            "UPDATE market_session_observations SET status='trading'",
            []
        ))
        .is_err()
    );
    assert_eq!(list(&db, &id(1), &id(4), 1).unwrap(), vec![holiday]);
}
#[test]
fn rehashed_json_with_changed_relational_field_is_rejected() {
    let (_dir, mut db) = fixture();
    save(&mut db, &observation(12, MarketSessionStatus::Holiday)).unwrap();
    db.write(|tx| {
        tx.execute("DROP TRIGGER market_session_observations_no_update", [])?;
        tx.execute(
            "UPDATE market_session_observations SET timezone='Etc/UTC'",
            [],
        )
    })
    .unwrap();
    assert!(list(&db, &id(1), &id(4), 1).is_err());
}
#[test]
fn mismatched_local_date_is_rejected_before_an_observation_is_persisted() {
    let (_dir, mut db) = fixture();
    let mut invalid = observation(13, MarketSessionStatus::Trading);
    invalid.market_date = "2026-09-03".into();

    assert!(save(&mut db, &invalid).is_err());
    assert!(list(&db, &id(1), &id(4), 1).unwrap().is_empty());
}
#[test]
fn named_iana_dst_observation_rejects_stale_offset_and_reopens_with_derived_offset() {
    let (dir, mut db) = fixture_with_timezone("America/New_York");
    let mut value = observation(14, MarketSessionStatus::Trading);
    value.timezone = "America/New_York".into();
    value.effective_ms = 1_772_953_200_000;
    value.recorded_ms = 1_772_953_201_000;
    value.market_date = "2026-03-08".into();
    value.utc_offset_minutes = -300;

    assert!(save(&mut db, &value).is_err());
    assert!(list(&db, &id(1), &id(4), 1).unwrap().is_empty());

    value.utc_offset_minutes = -240;
    assert!(save(&mut db, &value).unwrap());
    drop(db);

    let reopened = EncryptedDatabase::open(
        &dir.path().join("s.db"),
        Some(&DatabaseKey::from_bytes([3; 32])),
    )
    .unwrap();
    assert_eq!(list(&reopened, &id(1), &id(4), 1).unwrap(), vec![value]);
}

#[test]
fn named_iana_dst_fall_back_rejects_summer_offset_and_reopens_standard_offset() {
    let (dir, mut db) = fixture_with_timezone("America/New_York");
    let mut value = observation(15, MarketSessionStatus::Trading);
    value.timezone = "America/New_York".into();
    value.effective_ms = 1_793_512_800_000;
    value.recorded_ms = 1_793_512_801_000;
    value.market_date = "2026-11-01".into();
    value.utc_offset_minutes = -240;

    assert!(save(&mut db, &value).is_err());
    assert!(list(&db, &id(1), &id(4), 1).unwrap().is_empty());

    value.utc_offset_minutes = -300;
    assert!(save(&mut db, &value).unwrap());
    drop(db);

    let reopened = EncryptedDatabase::open(
        &dir.path().join("s.db"),
        Some(&DatabaseKey::from_bytes([3; 32])),
    )
    .unwrap();
    assert_eq!(list(&reopened, &id(1), &id(4), 1).unwrap(), vec![value]);
}

#[test]
fn named_iana_half_hour_dst_transition_rejects_stale_offset_and_reopens() {
    let (dir, mut db) = fixture_with_timezone("Australia/Lord_Howe");
    let mut value = observation(16, MarketSessionStatus::Trading);
    value.timezone = "Australia/Lord_Howe".into();
    value.effective_ms = 1_791_041_400_000;
    value.recorded_ms = 1_791_041_401_000;
    value.market_date = "2026-10-04".into();
    value.utc_offset_minutes = 630;

    assert!(save(&mut db, &value).is_err());
    assert!(list(&db, &id(1), &id(4), 1).unwrap().is_empty());

    value.utc_offset_minutes = 660;
    assert!(save(&mut db, &value).unwrap());
    drop(db);

    let reopened = EncryptedDatabase::open(
        &dir.path().join("s.db"),
        Some(&DatabaseKey::from_bytes([3; 32])),
    )
    .unwrap();
    assert_eq!(list(&reopened, &id(1), &id(4), 1).unwrap(), vec![value]);
}

#[test]
fn named_iana_three_quarter_hour_dst_transition_rejects_stale_offset_and_reopens() {
    let (dir, mut db) = fixture_with_timezone("Pacific/Chatham");
    let mut value = observation(17, MarketSessionStatus::Trading);
    value.timezone = "Pacific/Chatham".into();
    value.effective_ms = 1_790_431_200_000;
    value.recorded_ms = 1_790_431_200_001;
    value.market_date = "2026-09-27".into();
    value.utc_offset_minutes = 765;

    assert!(save(&mut db, &value).is_err());
    assert!(list(&db, &id(1), &id(4), 1).unwrap().is_empty());

    value.utc_offset_minutes = 825;
    assert!(save(&mut db, &value).unwrap());
    drop(db);

    let reopened = EncryptedDatabase::open(
        &dir.path().join("s.db"),
        Some(&DatabaseKey::from_bytes([3; 32])),
    )
    .unwrap();
    assert_eq!(list(&reopened, &id(1), &id(4), 1).unwrap(), vec![value]);
}

#[test]
fn legacy_unversioned_json_reopens_without_current_tzdb_reinterpretation() {
    let (dir, mut db) = fixture_with_timezone("America/New_York");
    let mut value = observation(18, MarketSessionStatus::Trading);
    value.timezone = "America/New_York".into();
    value.effective_ms = 1_772_953_200_000;
    value.recorded_ms = 1_772_953_201_000;
    value.market_date = "2026-03-08".into();
    value.utc_offset_minutes = -300;
    value.tzdb_ruleset = nanfeng_core::market_sessions::LEGACY_UNVERSIONED_TZDB_RULESET.into();
    assert!(value.validate_archived().is_ok());
    assert!(save(&mut db, &value).is_err());
    let bytes = serde_json::to_vec(&value).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("tzdb_ruleset"));
    let hash = format!("{:x}", Sha256::digest(&bytes));
    db.write(|tx| {
        tx.execute(
            "INSERT INTO market_session_observations VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,'trading',?12,?13)",
            params![value.id,value.catalog,value.listing,value.listing_revision,value.timezone,value.utc_offset_minutes,value.market_date,value.effective_ms,value.recorded_ms,value.source,value.semantic_version,bytes,hash],
        )
    })
    .unwrap();
    drop(db);
    let reopened = EncryptedDatabase::open(
        &dir.path().join("s.db"),
        Some(&DatabaseKey::from_bytes([3; 32])),
    )
    .unwrap();
    assert_eq!(list(&reopened, &id(1), &id(4), 1).unwrap(), vec![value]);
}
