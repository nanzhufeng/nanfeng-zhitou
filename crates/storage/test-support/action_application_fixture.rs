#![allow(dead_code, unused_imports, clippy::duplicate_mod)]
#[path = "../../core/tests/support/action_application_fixture.rs"]
mod core_fixture;
#[path = "market_intake_fixture.rs"]
mod market;
#[path = "registry_fixture.rs"]
mod registry;
pub use core_fixture::*;
use nanfeng_core::action_application::*;
use nanfeng_storage::{
    action_application as store, corporate_actions, fx_rates, fx_reporting, trade_executions,
    vault::{EncryptedDatabase, Migration},
};
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let (dir, mut db) = market::database();
    let mut m = market::migrations();
    m.extend([
        Migration {
            version: 10,
            name: "corporate actions",
            sql: corporate_actions::SCHEMA,
        },
        Migration {
            version: 11,
            name: "action applications",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 12,
            name: "action cache",
            sql: store::CACHE_SCHEMA,
        },
        Migration { version: 13, name: "fx rates", sql: fx_rates::SCHEMA },
        Migration { version: 14, name: "fx reporting facts", sql: fx_reporting::FACT_SCHEMA },
    ]);
    db.migrate(&m).unwrap();
    (dir, db)
}
pub fn prepare_inputs(db: &mut EncryptedDatabase, input: &ActionInputs) {
    let b = book();
    nanfeng_storage::securities::create_catalog(db, b.catalog).unwrap();
    for e in b.evidence {
        nanfeng_storage::securities::save_evidence(db, e).unwrap();
    }
    for i in b.instruments {
        let value = if i.id == input.instrument.id {
            input.instrument.clone()
        } else {
            i
        };
        nanfeng_storage::securities::save_instrument(db, value).unwrap();
    }
    for l in b.listing_versions {
        nanfeng_storage::securities::save_listing(db, l).unwrap();
    }
    registry::ready_account(db, &request().scope.context).unwrap();
    for t in input.trades.clone() {
        trade_executions::save(db, &t).unwrap();
    }
    for a in input.observations.clone() {
        corporate_actions::save(db, &a).unwrap();
    }
}
pub fn prepare(db: &mut EncryptedDatabase) {
    prepare_inputs(db, &inputs());
}
pub fn current_request() -> ActionRequest {
    let mut q = request();
    q.known_ms = DAY + 600;
    q
}
pub fn apply_command(db: &EncryptedDatabase) -> ApplyAction {
    let (_, c) = store::preview(db, &request(), &id(19101), &details(DAY + 50)).unwrap();
    command(&c.unwrap(), 1)
}
pub fn snapshot_command(db: &EncryptedDatabase, q: &ActionRequest, n: u32) -> store::SaveSnapshot {
    let r = store::inspect(db, q).unwrap();
    store::SaveSnapshot {
        id: id(19600 + n),
        request: q.clone(),
        expected_fingerprint: r.input_fingerprint,
        confirmed_ms: q.known_ms + 10,
        reason: "human reviewed synthetic action position".into(),
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> store::ActionSnapshot {
    prepare(db);
    let c = apply_command(db);
    store::apply(db, &c, &human()).unwrap();
    let c = snapshot_command(db, &current_request(), 1);
    store::save_snapshot(db, &c, &human()).unwrap()
}
pub fn revoke_command() -> store::RevokeAction {
    store::RevokeAction {
        id: id(19701),
        request: current_request(),
        target: id(19401),
        recorded_ms: DAY + 650,
        reason: "explicit synthetic application reversal".into(),
    }
}
pub fn revoked_request() -> ActionRequest {
    let mut q = current_request();
    q.known_ms = DAY + 700;
    q
}
pub fn correct(db: &mut EncryptedDatabase) {
    let t = inputs().trades.remove(0);
    let mut reverse = t.clone();
    reverse.id = id(19801);
    reverse.dedup_id = "reverse-action-buy".into();
    reverse.recorded_ms = DAY + 800;
    reverse.reverses = Some(t.id);
    trade_executions::save(db, &reverse).unwrap();
    let mut fixed = inputs().trades.remove(0);
    fixed.id = id(19802);
    fixed.dedup_id = "fixed-action-buy".into();
    fixed.execution_price = "120".parse().unwrap();
    fixed.recorded_ms = DAY + 801;
    trade_executions::save(db, &fixed).unwrap();
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM trade_executions),(SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM corporate_action_applications),(SELECT COUNT(*) FROM action_projection_snapshots)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?]))).unwrap()
}
pub fn forge(db: &mut EncryptedDatabase, kind: &str) {
    let (table, trigger, column_id) = match kind {
        "cache" => ("action_projection_cache", None, id(19650)),
        "record" => (
            "corporate_action_applications",
            Some("action_application_no_update"),
            id(19401),
        ),
        _ => (
            "action_projection_snapshots",
            Some("action_snapshot_no_update"),
            id(19601),
        ),
    };
    db.write(|tx| {
        let b: Vec<u8> = tx.query_row(
            &format!("SELECT body_json FROM {table} WHERE id=?1"),
            [&column_id],
            |r| r.get(0),
        )?;
        let mut v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        if kind == "record" {
            v["record"]["body"]["candidate"]["before"]["projection"]["book_cost"] =
                serde_json::json!("999");
        } else if kind == "records" {
            let trades = v["snapshot"]["report"]["inputs"]["trades"]
                .as_array_mut()
                .unwrap();
            assert_eq!(trades.len(), 2);
            trades.remove(0);
        } else if kind == "cache" {
            v["report"]["position"]["book_cost"] = serde_json::json!("999");
        } else {
            v["snapshot"]["report"]["position"]["book_cost"] = serde_json::json!("999");
        }
        // Re-serialize with the production field order by replacing typed JSON bytes in place.
        // serde_json Value order differs, so deserialize/re-encode is performed by a local wire below.
        let b = canonical_wire(kind, v);
        let old = trigger.map(|name| {
            tx.query_row("SELECT sql FROM sqlite_schema WHERE name=?1", [name], |r| {
                r.get::<_, String>(0)
            })
            .unwrap()
        });
        if let Some(name) = trigger {
            tx.execute_batch(&format!("DROP TRIGGER {name}"))?;
        }
        tx.execute(
            &format!("UPDATE {table} SET body_json=?1,body_sha256=?2 WHERE id=?3"),
            rusqlite::params![b, nanfeng_core::research::bytes_hash(&b), column_id],
        )?;
        if let Some(sql) = old {
            tx.execute_batch(&sql)?;
        }
        Ok(())
    })
    .unwrap();
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Cursor {
    trades: i64,
    observations: i64,
    records: i64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct StoredRecord {
    cursor: Cursor,
    request: ActionRequest,
    command: Option<ApplyAction>,
    record: ActionRecord,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct StoredSnapshot {
    cursor: Cursor,
    snapshot: store::ActionSnapshot,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Cache {
    cursor: Cursor,
    id: String,
    report: ActionReport,
}
fn canonical_wire(kind: &str, v: serde_json::Value) -> Vec<u8> {
    match kind {
        "record" => {
            serde_json::to_vec(&serde_json::from_value::<StoredRecord>(v).unwrap()).unwrap()
        }
        "cache" => serde_json::to_vec(&serde_json::from_value::<Cache>(v).unwrap()).unwrap(),
        _ => serde_json::to_vec(&serde_json::from_value::<StoredSnapshot>(v).unwrap()).unwrap(),
    }
}
