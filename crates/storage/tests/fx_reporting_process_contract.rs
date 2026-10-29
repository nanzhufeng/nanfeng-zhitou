#[path = "../test-support/fx_reporting_fixture.rs"]
mod fixture;
use std::{path::Path, process::Command};
fn exit(mode: &str, path: &Path, expected: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_fx-reporting-process-probe"))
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
    inspect_mode("inspect", path)
}
fn inspect_mode(mode: &str, path: &Path) -> serde_json::Value {
    let o = Command::new(env!("CARGO_BIN_EXE_fx-reporting-process-probe"))
        .arg(mode)
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn explicit_path_snapshot_and_cache_commit_atomically_and_reopen_the_same_ordered_legs() {
    let (dir, mut db) = fixture::database();
    fixture::prepare_path(&mut db);
    let path = dir.path().join("fx.db");
    drop(db);
    let before = inspect_mode("path-inspect", &path);
    assert_eq!(
        before["current"]["version"],
        nanfeng_core::fx_reporting::PATH_VERSION
    );
    assert_eq!(before["current"]["status"], "ready");
    exit("path-snapshot-before", &path, 173);
    assert_eq!(inspect_mode("path-inspect", &path), before);
    exit("path-snapshot-after", &path, 174);
    let frozen = inspect_mode("path-inspect", &path);
    assert_eq!(frozen["counts"], serde_json::json!([6, 0, 2, 1]));
    assert_eq!(
        frozen["old"]["report"]["version"],
        nanfeng_core::fx_reporting::PATH_VERSION
    );
    exit("path-cache-before", &path, 175);
    assert_eq!(inspect_mode("path-inspect", &path), frozen);
    exit("path-cache-after", &path, 176);
    let cached = inspect_mode("path-inspect", &path);
    assert_eq!(cached["cache"], cached["current"]);
    exit("path-late", &path, 177);
    let stale = inspect_mode("path-inspect", &path);
    assert!(stale["cache"].is_null());
    assert_eq!(stale["current"]["status"], "partial");
    assert_eq!(stale["old"], frozen["old"]);
}
#[test]
fn shanghai_context_snapshot_cache_crashes_preserve_native_facts_and_old_fx_report() {
    let (dir, mut db) = fixture::database();
    fixture::prepare_native(&mut db);
    for r in fixture::fx().rates {
        nanfeng_storage::fx_rates::save(&mut db, &r).unwrap();
    }
    let path = dir.path().join("fx.db");
    drop(db);
    let before = inspect(&path);
    exit("context-before", &path, 171);
    assert_eq!(inspect(&path), before);
    exit("context-after", &path, 172);
    let confirmed = inspect(&path);
    assert_eq!(confirmed["current"]["holding_total"], "3562.5");
    exit("context-after", &path, 172);
    assert_eq!(inspect(&path), confirmed);
    exit("snapshot-before", &path, 173);
    assert_eq!(inspect(&path), confirmed);
    exit("snapshot-after", &path, 174);
    let frozen = inspect(&path);
    assert_eq!(frozen["counts"], serde_json::json!([6, 0, 1, 1]));
    exit("snapshot-after", &path, 174);
    assert_eq!(inspect(&path), frozen);
    exit("cache-before", &path, 175);
    assert_eq!(inspect(&path), frozen);
    exit("cache-after", &path, 176);
    let cached = inspect(&path);
    assert_eq!(cached["cache"], cached["current"]);
    exit("late", &path, 177);
    let late = inspect(&path);
    assert!(late["cache"].is_null());
    assert_eq!(late["current"]["status"], "partial");
    assert_eq!(late["old"], frozen["old"]);
    assert_eq!(late["counts"], serde_json::json!([6, 0, 2, 1]));
    exit("cache-before", &path, 175);
    assert_eq!(inspect(&path), late);
    exit("cache-after", &path, 176);
    let rebuilt = inspect(&path);
    assert_eq!(rebuilt["cache"], rebuilt["current"]);
    assert_eq!(rebuilt["old"], frozen["old"]);
    exit("damage-cache", &path, 178);
    let damaged = inspect(&path);
    exit("cache-before", &path, 175);
    assert_eq!(inspect(&path), damaged);
    exit("cache-after", &path, 176);
    assert_eq!(inspect(&path), rebuilt);
}
