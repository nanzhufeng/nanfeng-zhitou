use nanfeng_core::securities::*;
use nanfeng_storage::{corporate_action_proposals, corporate_actions, securities::*, vault::*};
use std::process::Command;
fn id(value: u32) -> String {
    format!("{value:032x}")
}
fn setup(path: &std::path::Path) {
    let mut db = EncryptedDatabase::create(path, Some(&DatabaseKey::from_bytes([7; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "security",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 2,
            name: "corporate actions",
            sql: corporate_actions::SCHEMA,
        },
        Migration {
            version: 3,
            name: "proposal cache",
            sql: corporate_action_proposals::SCHEMA,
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
            record_key: "corporate-action".into(),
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
            timezone: "Asia/Shanghai".into(),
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
fn crash_rolls_back_and_commit_reopens_corporate_action() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("actions.db");
    setup(&path);
    let binary = env!("CARGO_BIN_EXE_corporate-actions-process-probe");
    for (mode, code) in [("before", 101), ("after", 102)] {
        assert_eq!(
            Command::new(binary)
                .arg(mode)
                .arg(&path)
                .status()
                .unwrap()
                .code(),
            Some(code)
        );
        let output = Command::new(binary)
            .arg("read")
            .arg(&path)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            if mode == "before" { "0" } else { "1" }
        );
    }
    for mode in ["stale-position", "stale-action"] {
        let output = Command::new(binary).arg(mode).arg(&path).output().unwrap();
        assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "1");
    }
}
