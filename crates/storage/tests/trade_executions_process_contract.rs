use nanfeng_core::{accounts::AccountState, securities::*};
use nanfeng_storage::{
    accounts::*, declared_cash_balances, import_sessions, position_projection, securities::*,
    trade_cash_effects, trade_executions, trade_ledger, vault::*,
};
use std::process::Command;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn setup(path: &std::path::Path) {
    let mut db = EncryptedDatabase::create(path, Some(&DatabaseKey::from_bytes([9; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "events",
            sql: nanfeng_storage::events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "securities",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "projection",
            sql: position_projection::SCHEMA,
        },
        Migration {
            version: 6,
            name: "trade cash effects",
            sql: trade_cash_effects::SCHEMA,
        },
        Migration {
            version: 7,
            name: "declared balances",
            sql: declared_cash_balances::SCHEMA,
        },
        Migration {
            version: 8,
            name: "trade ledger",
            sql: trade_ledger::SCHEMA,
        },
        Migration {
            version: 9,
            name: "import sessions",
            sql: import_sessions::SCHEMA,
        },
    ])
    .unwrap();
    register_currency(&mut db, &id(1), "USD", 2, 1).unwrap();
    set_currency_enabled(&mut db, &id(1), "USD", 1, true, 2).unwrap();
    open_account(&mut db, &id(1), &id(2), "USD", 3).unwrap();
    set_account_state(&mut db, &id(1), &id(2), 1, AccountState::Active, 4).unwrap();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(3),
            label: "local".into(),
        },
    )
    .unwrap();
    save_evidence(
        &mut db,
        IdentityEvidence {
            catalog: id(3),
            id: id(4),
            source: "synthetic".into(),
            record_key: "process".into(),
            source_version: "v1".into(),
            raw: vec![1],
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_instrument(
        &mut db,
        Instrument {
            catalog: id(3),
            id: id(5),
            kind: InstrumentKind::Stock,
            name: "synthetic".into(),
            evidence: id(4),
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_listing(
        &mut db,
        ListingVersion {
            catalog: id(3),
            id: id(6),
            instrument: id(5),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: "Asia/Shanghai".into(),
            revision: 1,
            periods: vec![SymbolPeriod {
                symbol: "SYN".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(4),
            reason: "fixture".into(),
            recorded_ms: 2,
        },
    )
    .unwrap();
}
#[test]
fn crash_rolls_back_and_commit_reopens_trade_execution() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("trade.db");
    setup(&p);
    let x = env!("CARGO_BIN_EXE_trade-executions-process-probe");
    for (mode, code) in [("before", 103), ("after", 104)] {
        assert_eq!(
            Command::new(x).arg(mode).arg(&p).status().unwrap().code(),
            Some(code)
        );
        let o = Command::new(x).arg("read").arg(&p).output().unwrap();
        assert_eq!(
            String::from_utf8(o.stdout).unwrap().trim(),
            if mode == "before" { "0:0:0" } else { "2:1:1" }
        );
    }
}

#[test]
fn import_confirmation_crash_rolls_back_and_reopen_is_idempotent() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("import.db");
    setup(&p);
    let x = env!("CARGO_BIN_EXE_trade-executions-process-probe");
    assert_eq!(
        Command::new(x)
            .arg("import-before")
            .arg(&p)
            .status()
            .unwrap()
            .code(),
        Some(105)
    );
    let out = Command::new(x).arg("import-read").arg(&p).output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "0:0");
    assert_eq!(
        Command::new(x)
            .arg("import-after")
            .arg(&p)
            .status()
            .unwrap()
            .code(),
        Some(106)
    );
    let out = Command::new(x).arg("import-read").arg(&p).output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "1:2");
    assert_eq!(
        Command::new(x)
            .arg("import-after")
            .arg(&p)
            .status()
            .unwrap()
            .code(),
        Some(106)
    );
}
