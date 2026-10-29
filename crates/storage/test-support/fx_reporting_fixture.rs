#![allow(dead_code, unused_imports, clippy::duplicate_mod)]
#[path = "../../core/tests/support/action_application_fixture.rs"]
mod action_fixture;
#[path = "../../core/tests/support/fx_reporting_fixture.rs"]
mod core_fixture;
#[path = "market_intake_fixture.rs"]
mod market_fixture;
pub use core_fixture::*;
use nanfeng_core::{
    accounts::AccountState,
    events::{AccountContext, Command},
    fx_reporting::*,
    portfolio_projection::ProjectionActor,
    research::bytes_hash,
};
use nanfeng_storage::{
    accounts, action_application, corporate_actions, events, fx_rates, fx_reporting as store,
    market_intake, portfolio_projection, securities, strict_returns, trade_executions,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn human() -> ProjectionActor {
    ProjectionActor::Human { user_id: id(15000) }
}
pub fn ready(db: &mut EncryptedDatabase, c: &AccountContext) {
    let v = accounts::register_currency(db, &c.owner, &c.currency, 2, 100).unwrap();
    if !v.enabled {
        accounts::set_currency_enabled(db, &c.owner, &c.currency, v.revision, true, 100).unwrap();
    }
    let a = accounts::open_account(db, &c.owner, &c.account, &c.currency, 100).unwrap();
    if a.state == AccountState::Draft {
        accounts::set_account_state(
            db,
            &c.owner,
            &c.account,
            a.revision,
            AccountState::Active,
            100,
        )
        .unwrap();
    }
}
pub fn prepare_native(db: &mut EncryptedDatabase) {
    for (offset, currency) in [(200000, "USD"), (300000, "EUR")] {
        let b = book(offset, currency);
        securities::create_catalog(db, b.catalog).unwrap();
        for v in b.evidence {
            securities::save_evidence(db, v).unwrap();
        }
        for v in b.instruments {
            securities::save_instrument(db, v).unwrap();
        }
        for v in b.listing_versions {
            securities::save_listing(db, v).unwrap();
        }
        let s = holding(offset, currency);
        ready(db, &s.command.request.context);
        for t in &s.report.inputs.trades {
            trade_executions::save(db, t).unwrap();
        }
        let m = s.report.inputs.market.as_ref().unwrap();
        for r in &m.view.records {
            market_intake::archive_input(db, &r.request, &r.raw).unwrap();
        }
        market_intake::confirm_snapshot(
            db,
            &m.command,
            &nanfeng_core::market_intake::MarketActor::Human { user_id: id(15000) },
        )
        .unwrap();
        let actual = portfolio_projection::inspect(db, &s.command.request).unwrap();
        let mut cmd = s.command.clone();
        cmd.expected_fingerprint = actual.input_fingerprint;
        portfolio_projection::save_snapshot(db, &cmd, &human()).unwrap();
    }
    for c in request().cash {
        ready(db, &c.context);
    }
}
pub fn prepare_fx(db: &mut EncryptedDatabase) {
    for r in fx().rates {
        fx_rates::save(db, &r).unwrap();
    }
    for c in fx().contexts {
        store::save_context(db, &c, &human()).unwrap();
    }
}
pub fn prepare_path(db: &mut EncryptedDatabase) {
    prepare_native(db);
    for rate in path_fx().rates {
        fx_rates::save(db, &rate).unwrap();
    }
    for context in path_fx().contexts {
        store::save_context(db, &context, &human()).unwrap();
    }
}
pub fn shanghai_fx() -> FxInputs {
    let mut input = fx();
    for (rate, context) in input.rates.iter().zip(&mut input.contexts) {
        context.timezone = "Asia/Shanghai".into();
        context.utc_offset_minutes = 480;
        context.market_date = nanfeng_core::market_sessions::market_date_at(
            rate.effective_ms,
            context.utc_offset_minutes,
        )
        .unwrap();
        context.evidence = "Human confirmed synthetic Shanghai fixed-offset market date".into();
    }
    input
}
pub fn prepare_shanghai(db: &mut EncryptedDatabase) {
    prepare_native(db);
    for r in shanghai_fx().rates {
        fx_rates::save(db, &r).unwrap();
    }
    for c in shanghai_fx().contexts {
        store::save_context(db, &c, &human()).unwrap();
    }
}
pub fn conflicting_utc_context(db: &mut EncryptedDatabase) {
    let rate = fx().rates.remove(0);
    let mut context = context(&rate, 22013);
    context.recorded_ms = DAY + 900;
    context.evidence = "Human supplied a conflicting UTC market-date declaration".into();
    store::save_context(db, &context, &human()).unwrap();
}
pub fn prepare(db: &mut EncryptedDatabase) {
    prepare_native(db);
    prepare_fx(db);
}
pub fn prepare_action_market_value(db: &mut EncryptedDatabase) {
    let mut action_migrations = migrations();
    action_migrations.extend([
        Migration {
            version: 18,
            name: "action application facts for FX binding",
            sql: action_application::FACT_SCHEMA,
        },
        Migration {
            version: 19,
            name: "action application cache for FX binding",
            sql: action_application::CACHE_SCHEMA,
        },
    ]);
    db.migrate(&action_migrations).unwrap();
    let mut inputs = action_market_value_inputs();
    let source = inputs.action_market_values.remove(0);
    let book = action_fixture::book();
    securities::create_catalog(db, book.catalog).unwrap();
    for value in book.evidence {
        securities::save_evidence(db, value).unwrap();
    }
    for value in book.instruments {
        securities::save_instrument(db, value).unwrap();
    }
    for value in book.listing_versions {
        securities::save_listing(db, value).unwrap();
    }
    ready(db, &source.action_snapshot.request.scope.context);
    let action_inputs = action_fixture::inputs();
    for trade in &action_inputs.trades {
        trade_executions::save(db, trade).unwrap();
    }
    for observation in &action_inputs.observations {
        corporate_actions::save(db, observation).unwrap();
    }
    let action_request = action_fixture::request();
    let candidate = nanfeng_core::action_application::preview(
        &action_request,
        &action_inputs,
        &action_fixture::id(19101),
        &action_fixture::details(DAY + 50),
    )
    .unwrap()
    .1
    .unwrap();
    let apply = action_fixture::command(&candidate, 1);
    action_application::apply(db, &apply, &action_fixture::human()).unwrap();
    let mut action_snapshot_request = action_request;
    action_snapshot_request.known_ms = DAY + 600;
    let action_report = action_application::inspect(db, &action_snapshot_request).unwrap();
    let action_snapshot = action_application::SaveSnapshot {
        id: id(19500),
        request: action_snapshot_request,
        expected_fingerprint: action_report.input_fingerprint,
        confirmed_ms: DAY + 700,
        reason: "synthetic confirmed action projection".into(),
    };
    action_application::save_snapshot(db, &action_snapshot, &human()).unwrap();
    for record in &source.market_snapshot.view.records {
        market_intake::archive_input(db, &record.request, &record.raw).unwrap();
    }
    market_intake::confirm_snapshot(
        db,
        &source.market_snapshot.command,
        &nanfeng_core::market_intake::MarketActor::Human { user_id: id(15000) },
    )
    .unwrap();
    for rate in fx().rates {
        fx_rates::save(db, &rate).unwrap();
    }
    for context in fx().contexts {
        store::save_context(db, &context, &human()).unwrap();
    }
}
pub fn command(db: &EncryptedDatabase, q: &FxReportRequest, n: u32) -> store::SaveSnapshot {
    store::SaveSnapshot {
        id: id(n),
        request: q.clone(),
        expected_fingerprint: store::inspect(db, q).unwrap().input_fingerprint,
        confirmed_ms: q.known_ms + 1,
        reason: "Human reviewed synthetic FX report".into(),
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> store::FxSnapshot {
    prepare(db);
    let c = command(db, &request(), 22700);
    store::save_snapshot(db, &c, &human()).unwrap()
}
pub fn late(db: &mut EncryptedDatabase) {
    let mut r = fx().rates.remove(0);
    r.id = id(22011);
    r.rate = Some("0.8".parse().unwrap());
    r.recorded_ms = DAY + 900;
    let c = context(&r, 22012);
    fx_rates::save(db, &r).unwrap();
    store::save_context(db, &c, &human()).unwrap();
}
pub fn late_path_conflict(db: &mut EncryptedDatabase) {
    let mut rate = edge_rate(22121, "USD", "GBP", DAY + 200, "0.7");
    rate.recorded_ms = DAY + 900;
    let mut context = context(&rate, 22131);
    context.timezone = "Asia/Shanghai".into();
    context.utc_offset_minutes = 480;
    context.market_date = nanfeng_core::market_sessions::market_date_at(
        rate.effective_ms,
        context.utc_offset_minutes,
    )
    .unwrap();
    context.evidence = "Human confirmed a conflicting synthetic path edge".into();
    fx_rates::save(db, &rate).unwrap();
    store::save_context(db, &context, &human()).unwrap();
}
pub fn prepare_return(db: &mut EncryptedDatabase) -> FxReportRequest {
    let r = return_source();
    let c = r.spec.analysis.balance.context.clone();
    ready(db, &c);
    let mut s = r.spec.clone();
    for record in &r.records {
        let receipt = events::append(
            db,
            &Command {
                context: c.clone(),
                id: id(22600 + record.seq as u32),
                events: vec![record.event.clone()],
            },
            || Ok(record.recorded_ms),
        )
        .unwrap();
        s.analysis.balance.known_seq = receipt.sequences.last().unwrap().parse().unwrap();
    }
    strict_returns::save(db, &s).unwrap();
    for r in return_inputs().fx.rates {
        fx_rates::save(db, &r).unwrap();
    }
    for c in return_inputs().fx.contexts {
        store::save_context(db, &c, &human()).unwrap();
    }
    return_request()
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM trade_executions),(SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM fx_reporting_contexts),(SELECT COUNT(*) FROM fx_reporting_snapshots)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?]))).unwrap()
}
pub fn migrations() -> Vec<Migration<'static>> {
    let mut m = market_fixture::migrations();
    m.extend([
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
            name: "portfolio snapshots",
            sql: portfolio_projection::FACT_SCHEMA,
        },
        Migration {
            version: 13,
            name: "portfolio cache",
            sql: portfolio_projection::CACHE_SCHEMA,
        },
        Migration {
            version: 14,
            name: "strict returns",
            sql: strict_returns::FACT_SCHEMA,
        },
        Migration {
            version: 15,
            name: "strict return cache",
            sql: strict_returns::CACHE_SCHEMA,
        },
        Migration {
            version: 16,
            name: "FX reports",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 17,
            name: "FX report cache",
            sql: store::CACHE_SCHEMA,
        },
    ]);
    m
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("fx.db"),
        Some(&DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    db.migrate(&migrations()).unwrap();
    (dir, db)
}
#[derive(serde::Serialize, serde::Deserialize)]
struct CursorWire {
    fx: i64,
    contexts: i64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SnapshotWire {
    cursor: CursorWire,
    snapshot: store::FxSnapshot,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct CacheWire {
    cursor: CursorWire,
    id: String,
    report: FxReport,
}
pub fn forge(db: &mut EncryptedDatabase, kind: &str) {
    db.write(|tx| {
        let (table, trigger) = match kind {
            "cache" => ("fx_reporting_cache", ""),
            "context" => ("fx_reporting_contexts", "fx_context_no_update"),
            _ => ("fx_reporting_snapshots", "fx_report_no_update"),
        };
        let id = if kind == "context" {
            id(22002)
        } else if kind == "cache" {
            id(22750)
        } else {
            id(22700)
        };
        let b: Vec<u8> = tx.query_row(
            &format!("SELECT body_json FROM {table} WHERE id=?1"),
            [&id],
            |r| r.get(0),
        )?;
        let b = if kind == "context" {
            let mut v: FxContext = serde_json::from_slice(&b).unwrap();
            v.observation_id = format!("{:032x}", 999999);
            serde_json::to_vec(&v).unwrap()
        } else if kind == "cache" {
            let mut v: CacheWire = serde_json::from_slice(&b).unwrap();
            v.report.holding_total = Some("999".parse().unwrap());
            serde_json::to_vec(&v).unwrap()
        } else {
            let mut v: SnapshotWire = serde_json::from_slice(&b).unwrap();
            assert!(!v.snapshot.report.inputs.fx.rates.is_empty());
            if kind == "omission" {
                let mut i = v.snapshot.report.inputs.clone();
                i.fx.rates.clear();
                i.fx.contexts.clear();
                let report =
                    nanfeng_core::fx_reporting::report(&v.snapshot.command.request, &i).unwrap();
                v.snapshot.command.expected_fingerprint = report.input_fingerprint.clone();
                v.snapshot.report = report;
            } else {
                v.snapshot.report.cash_total = Some("999".parse().unwrap());
            }
            serde_json::to_vec(&v).unwrap()
        };
        let ddl = if trigger.is_empty() {
            None
        } else {
            let ddl: String = tx.query_row(
                "SELECT sql FROM sqlite_schema WHERE name=?1",
                [trigger],
                |r| r.get(0),
            )?;
            tx.execute_batch(&format!("DROP TRIGGER {trigger}"))?;
            Some(ddl)
        };
        tx.execute(
            &format!("UPDATE {table} SET body_json=?1,body_sha256=?2 WHERE id=?3"),
            rusqlite::params![b, bytes_hash(&b), id],
        )?;
        if let Some(ddl) = ddl {
            tx.execute_batch(&ddl)?;
        }
        Ok(())
    })
    .unwrap();
}
