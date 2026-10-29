use nanfeng_core::securities::*;
use nanfeng_storage::{market_sessions, securities::*, vault::*};
use std::process::Command;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn setup(path: &std::path::Path) {
    let mut db = EncryptedDatabase::create(path, Some(&DatabaseKey::from_bytes([4; 32]))).unwrap();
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
            timezone: "America/New_York".into(),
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
}
#[test]
fn crash_rolls_back_and_commit_reopens_market_session() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("s.db");
    setup(&p);
    let x = env!("CARGO_BIN_EXE_market-sessions-process-probe");
    for (mode, code) in [("before", 99), ("after", 100)] {
        assert_eq!(
            Command::new(x).arg(mode).arg(&p).status().unwrap().code(),
            Some(code)
        );
        let out = Command::new(x).arg("read").arg(&p).output().unwrap();
        let expected = if mode == "before" { "0" } else { "1" };
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), expected)
    }
}
