#[path = "../test-support/action_application_fixture.rs"]
mod fixture;
use std::{path::Path, process::Command};
fn exit(mode: &str, path: &Path, expected: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_action-application-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_action-application-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn application_revocation_and_cache_crash_boundaries_preserve_frozen_snapshot() {
    let (dir, mut db) = fixture::database();
    fixture::prepare(&mut db);
    let path = dir.path().join("market.db");
    drop(db);
    let before = inspect(&path);
    exit("apply-before", &path, 161);
    assert_eq!(inspect(&path), before);
    exit("apply-after", &path, 162);
    let applied = inspect(&path);
    assert_eq!(applied["counts"], serde_json::json!([2, 0, 1, 0]));
    exit("apply-after", &path, 162);
    assert_eq!(inspect(&path), applied);
    exit("snapshot", &path, 0);
    let frozen = inspect(&path);
    assert_eq!(frozen["counts"], serde_json::json!([2, 0, 1, 1]));
    assert_eq!(frozen["old"]["report"]["position"]["book_cost"], "8008");
    exit("cache-before", &path, 163);
    assert_eq!(inspect(&path), frozen);
    exit("cache-after", &path, 164);
    let cached = inspect(&path);
    assert_eq!(cached["cache"], cached["current"]);
    exit("revoke-before", &path, 165);
    assert_eq!(inspect(&path), cached);
    exit("revoke-after", &path, 166);
    let revoked = inspect(&path);
    assert_eq!(revoked["counts"], serde_json::json!([2, 0, 2, 1]));
    assert_eq!(revoked["old"], frozen["old"]);
    assert_eq!(revoked["current"]["status"], "blocked");
    assert!(revoked["cache"].is_null());
    exit("revoke-after", &path, 166);
    assert_eq!(inspect(&path), revoked);
    exit("cache-before", &path, 163);
    assert_eq!(inspect(&path), revoked);
    exit("cache-after", &path, 164);
    let rebuilt = inspect(&path);
    assert_eq!(rebuilt["cache"], rebuilt["current"]);
    assert_eq!(rebuilt["old"], frozen["old"]);
    exit("damage-cache", &path, 167);
    let damaged = inspect(&path);
    exit("cache-before", &path, 163);
    assert_eq!(inspect(&path), damaged);
    exit("cache-after", &path, 164);
    assert_eq!(inspect(&path), rebuilt);
}
