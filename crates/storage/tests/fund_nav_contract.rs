use nanfeng_core::fund_nav::{FundNavKind, FundNavObservation, FundNavResolution, resolve};
use nanfeng_storage::{fund_nav, vault::*};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn observation(n: u32, kind: FundNavKind, nav: &str) -> FundNavObservation {
    FundNavObservation {
        id: id(n),
        catalog: id(1),
        fund: id(2),
        currency: "CNY".into(),
        kind,
        nav: nav.parse().unwrap(),
        nav_date_ms: matches!(kind, FundNavKind::OfficialDisclosed).then_some(10),
        disclosure_date_ms: matches!(kind, FundNavKind::OfficialDisclosed).then_some(20),
        collected_ms: i64::from(n),
        qdii: true,
        source: "fixture".into(),
        raw_fingerprint: "a".repeat(64),
        confidence: "source".into(),
    }
}

fn database() -> EncryptedDatabase {
    let path = tempfile::tempdir().unwrap().keep().join("fund-nav.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([3; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "fund nav",
            sql: fund_nav::SCHEMA,
        },
        Migration {
            version: 2,
            name: "fund nav resolution",
            sql: fund_nav::RESOLUTION_SCHEMA,
        },
    ])
    .unwrap();
    db
}

#[test]
fn immutable_nav_rejects_mutation_and_cache_rejects_tampering_or_staleness() {
    let mut db = database();
    let official = observation(30, FundNavKind::OfficialDisclosed, "1");
    fund_nav::save(&mut db, &official).unwrap();
    fund_nav::save(&mut db, &observation(31, FundNavKind::Estimate, "2")).unwrap();
    assert!(
        db.write(|t| t.execute("UPDATE fund_nav_observations SET currency='USD'", []))
            .is_err()
    );
    let rows = fund_nav::list(&db, &id(1), &id(2), "CNY").unwrap();
    assert!(matches!(
        resolve(&rows, &id(1), &id(2), "CNY", 50),
        FundNavResolution::Official { .. }
    ));
    let cached = fund_nav::refresh_resolution(&mut db, &id(1), &id(2), "CNY", 50).unwrap();
    assert_eq!(
        fund_nav::load_resolution(&db, &id(1), &id(2), "CNY", 50).unwrap(),
        cached
    );
    fund_nav::save(
        &mut db,
        &FundNavObservation {
            id: id(32),
            nav: "3".parse().unwrap(),
            nav_date_ms: Some(40),
            disclosure_date_ms: Some(45),
            collected_ms: 46,
            ..official.clone()
        },
    )
    .unwrap();
    assert!(fund_nav::load_resolution(&db, &id(1), &id(2), "CNY", 50).is_err());
    fund_nav::refresh_resolution(&mut db, &id(1), &id(2), "CNY", 50).unwrap();
    db.write(|t| {
        t.execute(
            "UPDATE fund_nav_resolution_cache SET resolution_json=X'7B7D' WHERE catalog=?1",
            [&id(1)],
        )
    })
    .unwrap();
    assert!(fund_nav::load_resolution(&db, &id(1), &id(2), "CNY", 50).is_err());
}

#[test]
fn conflicting_official_nav_is_never_resolved_from_a_cache() {
    let mut db = database();
    let first = observation(40, FundNavKind::OfficialDisclosed, "1");
    fund_nav::save(&mut db, &first).unwrap();
    assert!(matches!(
        fund_nav::refresh_resolution(&mut db, &id(1), &id(2), "CNY", 50).unwrap(),
        FundNavResolution::Official { .. }
    ));
    fund_nav::save(
        &mut db,
        &FundNavObservation {
            id: id(41),
            nav: "2".parse().unwrap(),
            ..first
        },
    )
    .unwrap();
    assert!(fund_nav::load_resolution(&db, &id(1), &id(2), "CNY", 50).is_err());
    assert!(matches!(
        fund_nav::refresh_resolution(&mut db, &id(1), &id(2), "CNY", 50).unwrap(),
        FundNavResolution::Unknown { .. }
    ));
}
