#![allow(dead_code, unused_imports, clippy::duplicate_mod)]
#[path = "../../core/tests/support/portfolio_projection_fixture.rs"]
mod core_fixture;
#[path = "market_intake_fixture.rs"]
mod market_fixture;
#[path = "registry_fixture.rs"]
mod registry;
pub use core_fixture::*;
use nanfeng_core::portfolio_projection::*;
use nanfeng_storage::{
    corporate_actions, fx_rates, portfolio_projection as store, trade_executions,
    vault::{EncryptedDatabase, Migration},
};
#[derive(serde::Serialize, serde::Deserialize)]
struct CursorWire {
    trades: i64,
    actions: i64,
    fx: i64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SnapshotWire {
    cursor: CursorWire,
    snapshot: ProjectionSnapshot,
}
pub fn forge_omission(db: &mut EncryptedDatabase) {
    db.write(|tx| {
        let b: Vec<u8> = tx.query_row(
            "SELECT snapshot_json FROM portfolio_projection_snapshots",
            [],
            |r| r.get(0),
        )?;
        let mut wire: SnapshotWire = serde_json::from_slice(&b).unwrap();
        let mut input = wire.snapshot.report.inputs.clone();
        input.trades.remove(2);
        let report =
            nanfeng_core::portfolio_projection::replay(&wire.snapshot.command.request, &input)
                .unwrap();
        wire.snapshot.command.expected_fingerprint = report.input_fingerprint.clone();
        wire.snapshot.report = report;
        let b = serde_json::to_vec(&wire).unwrap();
        let trigger: String = tx.query_row(
            "SELECT sql FROM sqlite_schema WHERE name='portfolio_projection_no_update'",
            [],
            |r| r.get(0),
        )?;
        tx.execute_batch("DROP TRIGGER portfolio_projection_no_update")?;
        tx.execute(
            "UPDATE portfolio_projection_snapshots SET snapshot_json=?1,snapshot_sha256=?2",
            rusqlite::params![b, nanfeng_core::research::bytes_hash(&b)],
        )?;
        tx.execute_batch(&trigger)
    })
    .unwrap();
}
pub fn populate_account(db: &mut EncryptedDatabase) {
    registry::ready_account(db, &request().context).unwrap();
}
pub fn prepare(db: &mut EncryptedDatabase) {
    for t in trades() {
        trade_executions::save(db, &t).unwrap();
    }
    for f in inputs().fx {
        fx_rates::save(db, &f).unwrap();
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> ProjectionSnapshot {
    prepare(db);
    let r = store::inspect(db, &request()).unwrap();
    store::save_snapshot(db, &command(&r), &human()).unwrap()
}
pub fn correct(db: &mut EncryptedDatabase) {
    let old = trades().remove(2);
    let mut r = old.clone();
    r.id = id(16180);
    r.dedup_id = "reverse-sell".into();
    r.recorded_ms = DAY + 450;
    r.reverses = Some(old.id);
    trade_executions::save(db, &r).unwrap();
    let mut fixed = trades().remove(2);
    fixed.id = id(16181);
    fixed.dedup_id = "corrected-sell".into();
    fixed.quantity = "40".parse().unwrap();
    fixed.recorded_ms = DAY + 451;
    trade_executions::save(db, &fixed).unwrap();
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM trade_executions),(SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM portfolio_projection_snapshots)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?]))).unwrap()
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let (dir, mut db) = market_fixture::database();
    let mut catalog = market_fixture::migrations();
    catalog.extend([
        Migration {
            version: 10,
            name: "actions",
            sql: corporate_actions::SCHEMA,
        },
        Migration {
            version: 11,
            name: "fx",
            sql: fx_rates::SCHEMA,
        },
        Migration {
            version: 12,
            name: "portfolio snapshot",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 13,
            name: "portfolio cache",
            sql: store::CACHE_SCHEMA,
        },
    ]);
    db.migrate(&catalog).unwrap();
    populate_account(&mut db);
    market_fixture::populate(&mut db);
    (dir, db)
}
