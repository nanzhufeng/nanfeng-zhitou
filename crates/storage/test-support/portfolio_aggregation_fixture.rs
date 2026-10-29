#![allow(dead_code, unused_imports, clippy::duplicate_mod)]
#[path = "../../core/tests/support/portfolio_aggregation_fixture.rs"]
mod core_fixture;
#[path = "fx_reporting_fixture.rs"]
mod fx_fixture;
pub use core_fixture::*;
use nanfeng_core::{
    events::AccountContext, portfolio_aggregation::*, portfolio_projection::ProjectionActor,
    research::bytes_hash,
};
use nanfeng_storage::{
    accounts, fx_rates, fx_reporting, market_intake, portfolio_aggregation as store,
    portfolio_projection, securities, strict_returns, trade_executions,
    vault::{EncryptedDatabase, Migration},
};
pub fn human() -> ProjectionActor {
    ProjectionActor::Human { user_id: id(15000) }
}
pub fn prepare(db: &mut EncryptedDatabase) {
    for r in fx().rates {
        fx_rates::save(db, &r).unwrap();
    }
    for c in fx().contexts {
        fx_reporting::save_context(db, &c, &human()).unwrap();
    }
    for n in 0..2 {
        let b = book(n);
        securities::create_catalog(db, b.catalog).unwrap();
        for e in b.evidence {
            securities::save_evidence(db, e).unwrap();
        }
        for v in b.instruments {
            securities::save_instrument(db, v).unwrap();
        }
        for v in b.listing_versions {
            securities::save_listing(db, v).unwrap();
        }
        fx_fixture::ready(db, &context(n));
        let h = holding(n);
        for t in &h.report.inputs.trades {
            trade_executions::save(db, t).unwrap();
        }
        let m = h.report.inputs.market.as_ref().unwrap();
        for r in &m.view.records {
            market_intake::archive_input(db, &r.request, &r.raw).unwrap();
        }
        market_intake::confirm_snapshot(
            db,
            &m.command,
            &nanfeng_core::market_intake::MarketActor::Human { user_id: id(15000) },
        )
        .unwrap();
        let mut command = h.command;
        command.expected_fingerprint = portfolio_projection::inspect(db, &command.request)
            .unwrap()
            .input_fingerprint;
        portfolio_projection::save_snapshot(db, &command, &human()).unwrap();
        strict_returns::save(db, &returns(n).spec).unwrap();
        let q = account_report(n).request;
        let r = fx_reporting::inspect(db, &q).unwrap();
        assert_eq!(r.status, nanfeng_core::fx_reporting::FxReportStatus::Ready);
        fx_reporting::save_snapshot(
            db,
            &fx_reporting::SaveSnapshot {
                id: id(31001 + n),
                request: q,
                expected_fingerprint: r.input_fingerprint,
                confirmed_ms: KNOWN + 1,
                reason: "Human confirmed complete synthetic account snapshot".into(),
            },
            &human(),
        )
        .unwrap();
    }
}
pub fn command(db: &EncryptedDatabase, q: &AggregateRequest, n: u32) -> store::SaveSnapshot {
    store::SaveSnapshot {
        id: id(n),
        request: q.clone(),
        expected_fingerprint: store::inspect(db, q).unwrap().input_fingerprint,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed explicit synthetic account set and transfer boundary".into(),
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> store::AggregateSnapshot {
    prepare(db);
    let c = command(db, &request(), 31400);
    store::save_snapshot(db, &c, &human()).unwrap()
}
pub fn late_fx(db: &mut EncryptedDatabase) {
    let mut r = fx().rates.remove(1);
    r.id = id(31350);
    r.rate = Some("0.8".parse().unwrap());
    r.recorded_ms = KNOWN - 1;
    let c = fx_fixture::context(&r, 31351);
    fx_rates::save(db, &r).unwrap();
    fx_reporting::save_context(db, &c, &human()).unwrap();
}
pub fn append_account(db: &mut EncryptedDatabase) {
    fx_fixture::ready(
        db,
        &AccountContext {
            owner: id(15000),
            account: id(31999),
            currency: "USD".into(),
        },
    );
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM trade_executions),(SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM fx_reporting_snapshots),(SELECT COUNT(*) FROM portfolio_aggregate_snapshots)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?]))).unwrap()
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let (dir, mut db) = fx_fixture::database();
    let mut m = fx_fixture::migrations();
    m.extend([
        Migration {
            version: 18,
            name: "aggregate snapshots",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 19,
            name: "aggregate cache",
            sql: store::CACHE_SCHEMA,
        },
    ]);
    db.migrate(&m).unwrap();
    (dir, db)
}
#[derive(serde::Serialize, serde::Deserialize)]
struct CursorWire {
    accounts: i64,
    currencies: i64,
    fx: i64,
    contexts: i64,
    snapshots: i64,
    trades: i64,
    cash: i64,
    positions: i64,
    returns: i64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SnapshotWire {
    cursor: CursorWire,
    snapshot: store::AggregateSnapshot,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct CacheWire {
    cursor: CursorWire,
    id: String,
    report: AggregateReport,
}
pub fn forge(db: &mut EncryptedDatabase, kind: &str) {
    db.write(|tx| {
        let table = if kind == "cache" {
            "portfolio_aggregate_cache"
        } else {
            "portfolio_aggregate_snapshots"
        };
        let key = id(if kind == "cache" { 31450 } else { 31400 });
        let b: Vec<u8> = tx.query_row(
            &format!("SELECT body_json FROM {table} WHERE id=?1"),
            [&key],
            |r| r.get(0),
        )?;
        let b = if kind == "cache" {
            let mut v: CacheWire = serde_json::from_slice(&b).unwrap();
            v.report.holding_total = Some("999".parse().unwrap());
            serde_json::to_vec(&v).unwrap()
        } else {
            let mut v: SnapshotWire = serde_json::from_slice(&b).unwrap();
            assert_eq!(v.snapshot.report.inputs.members.len(), 2);
            if kind == "omission" {
                let mut i = v.snapshot.report.inputs.clone();
                i.members.remove(1);
                let r =
                    nanfeng_core::portfolio_aggregation::aggregate(&v.snapshot.command.request, &i)
                        .unwrap();
                v.snapshot.command.expected_fingerprint = r.input_fingerprint.clone();
                v.snapshot.report = r;
            } else if kind == "member" {
                v.snapshot.report.inputs.members[0]
                    .snapshot
                    .as_mut()
                    .unwrap()
                    .id = id(99999);
            } else {
                v.snapshot.report.money_pnl = Some("999".parse().unwrap());
            }
            serde_json::to_vec(&v).unwrap()
        };
        let ddl = if kind == "cache" {
            None
        } else {
            let ddl: String = tx.query_row(
                "SELECT sql FROM sqlite_schema WHERE name='portfolio_aggregate_no_update'",
                [],
                |r| r.get(0),
            )?;
            tx.execute_batch("DROP TRIGGER portfolio_aggregate_no_update")?;
            Some(ddl)
        };
        tx.execute(
            &format!("UPDATE {table} SET body_json=?1,body_sha256=?2 WHERE id=?3"),
            rusqlite::params![b, bytes_hash(&b), key],
        )?;
        if let Some(ddl) = ddl {
            tx.execute_batch(&ddl)?;
        }
        Ok(())
    })
    .unwrap();
}
