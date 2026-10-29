use std::{path::Path, process::Command};
#[path = "../test-support/strict_returns_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_strict-returns-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_strict-returns-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn report_and_cache_commit_boundaries_preserve_facts_and_frozen_return_history() {
    let (dir, mut db) = fixture::database();
    fixture::prepare(&mut db);
    let path = dir.path().join("returns.db");
    drop(db);
    let first = inspect(&path);
    exit("save-before", &path, 151);
    assert_eq!(inspect(&path), first);
    exit("save-after", &path, 152);
    let saved = inspect(&path);
    assert_eq!(saved["counts"], serde_json::json!([3, 3, 1]));
    exit("save-after", &path, 152);
    assert_eq!(inspect(&path), saved);
    exit("cache-before", &path, 153);
    assert_eq!(inspect(&path), saved);
    exit("cache-after", &path, 154);
    let cached = inspect(&path);
    assert_eq!(cached["cached"], saved["old"]);
    exit("correct", &path, 155);
    let later = inspect(&path);
    assert_eq!(later["counts"], serde_json::json!([4, 4, 2]));
    assert_eq!(later["old"], saved["old"]);
    assert_eq!(later["cached"], saved["old"]);
    exit("damage-cache", &path, 156);
    let damaged = inspect(&path);
    assert!(damaged["cached"].is_null());
    exit("cache-before", &path, 153);
    assert_eq!(inspect(&path), damaged);
    exit("cache-after", &path, 154);
    let final_state = inspect(&path);
    assert_eq!(final_state["cached"], saved["old"]);
    assert_eq!(final_state["raw"], final_state["cached"]);
    assert_eq!(final_state["counts"], serde_json::json!([4, 4, 2]));
}
