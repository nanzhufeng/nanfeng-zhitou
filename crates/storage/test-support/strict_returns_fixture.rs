#![allow(dead_code, unused_imports)]
#[path = "../../core/tests/support/strict_returns_fixture.rs"]
mod core_fixture;
#[path = "registry_fixture.rs"]
mod registry;
pub use core_fixture::*;
use nanfeng_core::{events::*, strict_returns::*};
use nanfeng_storage::{
    accounts, events, strict_returns as store,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn prepare(db: &mut EncryptedDatabase) -> StrictReturnSpec {
    registry::ready_account(db, &context()).unwrap();
    let mut spec = fixture().1;
    for r in fixture().0.records() {
        let receipt = events::append(
            db,
            &Command {
                context: context(),
                id: id(r.seq as u32 + 18100),
                events: vec![r.event.clone()],
            },
            || Ok(r.recorded_ms),
        )
        .unwrap();
        spec.analysis.balance.known_seq = receipt.sequences.last().unwrap().parse().unwrap();
    }
    spec
}
pub fn populate(db: &mut EncryptedDatabase) -> StrictReturnReport {
    let spec = prepare(db);
    store::save(db, &spec).unwrap()
}
pub fn correct(db: &mut EncryptedDatabase) -> StrictReturnSpec {
    let mut e = event(17120, 364, "150");
    e.action = Action::Revise {
        target: id(17100),
        fact: e.action.fact().unwrap().clone(),
        reason: "synthetic correction".into(),
    };
    let receipt = events::append(
        db,
        &Command {
            context: context(),
            id: id(18120),
            events: vec![e],
        },
        || Ok(730 * DAY + 15),
    )
    .unwrap();
    let mut s = fixture().1;
    s.analysis.id = id(17301);
    s.analysis.balance.known_seq = receipt.sequences.last().unwrap().parse().unwrap();
    s.analysis.flows[0].event_id = id(17120);
    s
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM cash_commands),(SELECT COUNT(*) FROM strict_return_reports)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?]))).unwrap()
}
pub fn forge(db: &mut EncryptedDatabase, kind: &str) {
    use nanfeng_core::research::bytes_hash;
    let mut report = store::load(db, &context(), &id(17300)).unwrap();
    assert_eq!(
        report.records.len(),
        3,
        "forge an actual cash-backed report"
    );
    assert!(matches!(report.twr, StrictTwrStatus::Certified { .. }));
    if kind == "records" {
        report.records.remove(0);
    } else {
        report.twr = StrictTwrStatus::Certified {
            numerator: "999".into(),
            denominator: "1".into(),
            interval: nanfeng_core::strict_xirr::RateInterval {
                lower: "999".parse().unwrap(),
                upper: "999".parse().unwrap(),
            },
            subperiods: 2,
        };
    }
    let b = serde_json::to_vec(&report).unwrap();
    db.write(|tx| {
        if kind == "cache" {
            tx.execute(
                "UPDATE strict_return_cache SET report_json=?1,report_sha256=?2",
                rusqlite::params![b, bytes_hash(&b)],
            )?;
        } else {
            let trigger: String = tx.query_row(
                "SELECT sql FROM sqlite_schema WHERE name='strict_return_reports_no_update'",
                [],
                |r| r.get(0),
            )?;
            tx.execute_batch("DROP TRIGGER strict_return_reports_no_update")?;
            tx.execute(
                "UPDATE strict_return_reports SET report_json=?1,report_sha256=?2",
                rusqlite::params![b, bytes_hash(&b)],
            )?;
            tx.execute_batch(&trigger)?;
        }
        Ok(())
    })
    .unwrap();
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("returns.db"),
        Some(&DatabaseKey::from_bytes([27; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "strict returns",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 4,
            name: "return cache",
            sql: store::CACHE_SCHEMA,
        },
    ])
    .unwrap();
    (dir, db)
}
