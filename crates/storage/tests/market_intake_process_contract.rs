use std::{path::Path, process::Command};
#[path = "../test-support/market_intake_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_market-intake-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_market-intake-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn canonical_observations_snapshot_and_cache_remain_atomic_across_process_crashes() {
    let (dir, db) = fixture::database();
    let path = dir.path().join("market.db");
    drop(db);
    let empty = inspect(&path);
    exit("archive-before", &path, 121);
    assert_eq!(inspect(&path), empty);
    exit("archive-after", &path, 122);
    let raw = inspect(&path);
    assert_eq!(raw["counts"], serde_json::json!([2, 0, 0, 0, 0, 0]));
    exit("archive-after", &path, 122);
    assert_eq!(inspect(&path), raw);
    exit("cache-before", &path, 130);
    assert_eq!(inspect(&path), raw);
    exit("cache-after", &path, 131);
    let reviewed = inspect(&path);
    exit("confirm-between", &path, 123);
    assert_eq!(inspect(&path), reviewed);
    exit("confirm-before", &path, 124);
    assert_eq!(inspect(&path), reviewed);
    exit("confirm-after", &path, 125);
    let confirmed = inspect(&path);
    assert_eq!(confirmed["counts"], serde_json::json!([3, 1, 1, 0, 0, 0]));
    assert_eq!(confirmed["loaded"], confirmed["snapshot"]["view"]);
    exit("confirm-after", &path, 125);
    assert_eq!(inspect(&path), confirmed);
    exit("late", &path, 126);
    let late = inspect(&path);
    assert!(late["loaded"].is_null());
    assert_eq!(late["snapshot"], confirmed["snapshot"]);
    exit("cache-before", &path, 130);
    assert_eq!(inspect(&path), late);
    exit("cache-after", &path, 131);
    let finished = inspect(&path);
    assert_eq!(finished["raw"], finished["loaded"]);
    assert_eq!(finished["loaded"]["quality"], "conflict");
    assert_eq!(finished["snapshot"], confirmed["snapshot"]);
}
