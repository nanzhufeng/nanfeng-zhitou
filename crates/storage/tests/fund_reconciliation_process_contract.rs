use nanfeng_storage::fund_orders;
use std::{
    path::Path,
    process::{Command, Output},
};
#[path = "../test-support/fund_reconciliation_fixture.rs"]
mod fixture;
use fixture::*;
fn run(mode: &str, path: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fund-reconciliation-process-probe"))
        .arg(mode)
        .arg(path)
        .output()
        .unwrap()
}
fn exit(mode: &str, path: &Path, code: i32) {
    let o = run(mode, path);
    assert_eq!(
        o.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
}
fn inspect(path: &Path) -> serde_json::Value {
    let o = run("inspect", path);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn process_crashes_roll_back_inserts_and_updates_commits_reopen_without_fact_writes() {
    let (dir, mut db) = database();
    let path = dir.path().join("fund.db");
    fund_orders::save_order(&mut db, &order(20)).unwrap();
    fund_orders::confirm(&mut db, &confirmation(20)).unwrap();
    drop(db);
    let base = inspect(&path);
    exit("snapshot-before", &path, 201);
    assert_eq!(inspect(&path), base);
    exit("snapshot-after", &path, 202);
    let saved = inspect(&path);
    assert_eq!(saved["statements"], serde_json::json!([snapshot()]));
    assert_eq!(saved["orders"], base["orders"]);
    assert_eq!(saved["confirmations"], base["confirmations"]);
    assert!(saved["raw"].is_null());
    exit("cache-before", &path, 203);
    assert_eq!(inspect(&path), saved);
    exit("cache-after", &path, 204);
    let committed = inspect(&path);
    assert_eq!(committed["loaded"]["result"], "matched");
    assert_eq!(committed["raw"], committed["loaded"]);
    assert_eq!(committed["orders"], base["orders"]);
    assert_eq!(committed["confirmations"], base["confirmations"]);
    assert_eq!(committed["statements"], saved["statements"]);
    // Exact snapshot retry does not create another fact.
    exit("snapshot-after", &path, 202);
    assert_eq!(inspect(&path), committed);
    exit("pending", &path, 0);
    let stale = inspect(&path);
    assert!(stale["loaded"].is_null());
    assert_eq!(stale["raw"], committed["raw"]);
    exit("cache-before", &path, 203);
    assert_eq!(inspect(&path), stale); // INSERT ... ON CONFLICT UPDATE rolled back, too.
    exit("cache-after", &path, 204);
    let refreshed = inspect(&path);
    assert_eq!(refreshed["loaded"]["result"], "matched");
    assert_ne!(
        refreshed["loaded"]["input_fingerprint"],
        committed["loaded"]["input_fingerprint"]
    );
    assert_eq!(refreshed["orders"], stale["orders"]);
    assert_eq!(refreshed["confirmations"], stale["confirmations"]);
    assert_eq!(refreshed["statements"], saved["statements"]);
}
