use std::{path::Path, process::Command};
#[path = "../test-support/valuation_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_valuation-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_valuation-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn candidate_publication_observation_and_cache_survive_process_boundaries() {
    let (dir, db) = fixture::database();
    let path = dir.path().join("valuation.db");
    drop(db);
    let base = inspect(&path);
    assert_eq!(base["count"], 1);
    exit("candidate-before", &path, 231);
    assert_eq!(inspect(&path), base);
    exit("candidate-after", &path, 232);
    let drafted = inspect(&path);
    assert_eq!(drafted["count"], 2);
    exit("publish-before", &path, 233);
    assert_eq!(inspect(&path), drafted);
    exit("publish-after", &path, 234);
    let published = inspect(&path);
    assert_eq!(published["count"], 3);
    assert_eq!(published["publication"]["value"]["version"], 1);
    exit("observation-before", &path, 235);
    assert_eq!(inspect(&path), published);
    exit("observation-after", &path, 236);
    let observed = inspect(&path);
    assert_eq!(observed["count"], 4);
    exit("cache-before", &path, 237);
    assert_eq!(inspect(&path), observed);
    exit("cache-after", &path, 238);
    let cached = inspect(&path);
    assert_eq!(cached["loaded"], cached["raw"]);
    assert_eq!(cached["loaded"]["status"], "ready_for_review");
    exit("news", &path, 0);
    let stale = inspect(&path);
    assert!(stale["loaded"].is_null());
    assert_eq!(stale["raw"], cached["raw"]);
    exit("cache-before", &path, 237);
    assert_eq!(inspect(&path), stale);
    exit("cache-after", &path, 238);
    let refreshed = inspect(&path);
    assert_eq!(refreshed["loaded"]["status"], "review");
    assert_eq!(refreshed["publication"], published["publication"]);
    assert_eq!(refreshed["candidate"], base["candidate"]);
    exit("candidate-after", &path, 232);
    exit("observation-after", &path, 236);
    assert_eq!(inspect(&path), refreshed);
}
