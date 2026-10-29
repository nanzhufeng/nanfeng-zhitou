use std::{path::Path, process::Command};
#[path = "../test-support/portfolio_projection_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_portfolio-projection-process-probe"))
        .arg(mode)
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
}
fn inspect(path: &Path) -> serde_json::Value {
    let o = Command::new(env!("CARGO_BIN_EXE_portfolio-projection-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn snapshot_and_cache_crashes_do_not_mutate_financial_facts_or_old_cost_history() {
    let (dir, mut db) = fixture::database();
    fixture::prepare(&mut db);
    let path = dir.path().join("market.db");
    drop(db);
    let first = inspect(&path);
    exit("snapshot-before", &path, 141);
    assert_eq!(inspect(&path), first);
    exit("snapshot-after", &path, 142);
    let saved = inspect(&path);
    assert_eq!(saved["counts"], serde_json::json!([3, 0, 1]));
    exit("snapshot-after", &path, 142);
    assert_eq!(inspect(&path), saved);
    exit("cache-before", &path, 143);
    assert_eq!(inspect(&path), saved);
    exit("cache-after", &path, 144);
    let cached = inspect(&path);
    assert_eq!(cached["loaded"], cached["snapshot"]["report"]);
    exit("correct", &path, 145);
    let changed = inspect(&path);
    assert!(changed["loaded"].is_null());
    assert_eq!(changed["snapshot"], saved["snapshot"]);
    exit("cache-before", &path, 143);
    assert_eq!(inspect(&path), changed);
    exit("cache-after", &path, 144);
    let final_state = inspect(&path);
    assert_eq!(final_state["counts"], serde_json::json!([5, 0, 1]));
    assert_eq!(final_state["loaded"]["position"]["book_cost"], "17616");
    assert_eq!(final_state["loaded"], final_state["raw"]);
    assert_eq!(final_state["snapshot"], saved["snapshot"]);
}
