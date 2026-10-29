#[path = "../test-support/portfolio_aggregation_fixture.rs"]
mod fixture;
use std::{path::Path, process::Command};
fn exit(mode: &str, path: &Path, expected: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_portfolio-aggregation-process-probe"))
        .arg(mode)
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(expected),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
}
fn inspect(path: &Path) -> serde_json::Value {
    let o = Command::new(env!("CARGO_BIN_EXE_portfolio-aggregation-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn frozen_membership_and_totals_survive_process_crashes_and_source_appends() {
    let (dir, mut db) = fixture::database();
    fixture::prepare(&mut db);
    let path = dir.path().join("fx.db");
    drop(db);
    let before = inspect(&path);
    exit("snapshot-before", &path, 181);
    assert_eq!(inspect(&path), before);
    exit("snapshot-after", &path, 182);
    let frozen = inspect(&path);
    assert_eq!(frozen["counts"], serde_json::json!([6, 0, 2, 1]));
    assert_eq!(frozen["old"]["report"]["money_pnl"], "352.5");
    exit("snapshot-after", &path, 182);
    assert_eq!(inspect(&path), frozen);
    exit("cache-before", &path, 183);
    assert_eq!(inspect(&path), frozen);
    exit("cache-after", &path, 184);
    let cached = inspect(&path);
    assert_eq!(cached["cache"], cached["current"]);
    exit("account", &path, 185);
    let added = inspect(&path);
    assert_eq!(added["accounts"], 3);
    assert!(added["cache"].is_null());
    assert_eq!(added["current"], cached["current"]);
    assert_eq!(added["old"], frozen["old"]);
    exit("cache-before", &path, 183);
    assert_eq!(inspect(&path), added);
    exit("cache-after", &path, 184);
    exit("fx", &path, 186);
    let late = inspect(&path);
    assert!(late["cache"].is_null());
    assert_eq!(late["current"]["status"], "blocked");
    assert!(late["current"]["holding_total"].is_null());
    assert_eq!(late["old"], frozen["old"]);
    exit("cache-before", &path, 183);
    assert_eq!(inspect(&path), late);
    exit("cache-after", &path, 184);
    let rebuilt = inspect(&path);
    assert_eq!(rebuilt["cache"], rebuilt["current"]);
    exit("damage", &path, 187);
    let damaged = inspect(&path);
    exit("cache-before", &path, 183);
    assert_eq!(inspect(&path), damaged);
    exit("cache-after", &path, 184);
    assert_eq!(inspect(&path), rebuilt);
}
