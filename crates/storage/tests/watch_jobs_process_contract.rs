use std::{path::Path, process::Command};
#[path = "../test-support/watch_jobs_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_watch-jobs-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_watch-jobs-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn notification_bundle_and_cache_survive_crash_before_and_after_commit() {
    let (dir, db) = fixture::database();
    let path = dir.path().join("watch.db");
    drop(db);
    let empty = inspect(&path);
    exit("job-before", &path, 61);
    assert_eq!(inspect(&path), empty);
    exit("job-after", &path, 62);
    assert_eq!(inspect(&path)["count"], 1);
    exit("baseline", &path, 0);
    let baseline = inspect(&path);
    assert_eq!(baseline["count"], 4);
    exit("run-before", &path, 63);
    assert_eq!(inspect(&path), baseline);
    exit("run-after", &path, 64);
    let opened = inspect(&path);
    assert_eq!(opened["count"], 5);
    exit("run-after", &path, 64);
    assert_eq!(inspect(&path), opened);
    exit("start-before", &path, 65);
    assert_eq!(inspect(&path), opened);
    exit("start-after", &path, 66);
    let started = inspect(&path);
    assert_eq!(started["count"], 6);
    exit("start-after", &path, 66);
    assert_eq!(inspect(&path), started);
    exit("finish-between", &path, 67);
    assert_eq!(inspect(&path), started);
    exit("finish-before", &path, 68);
    assert_eq!(inspect(&path), started);
    exit("finish-after", &path, 69);
    let finished = inspect(&path);
    assert_eq!(finished["count"], 8);
    exit("finish-after", &path, 69);
    assert_eq!(inspect(&path), finished);
    exit("cache-before", &path, 70);
    assert_eq!(inspect(&path), finished);
    exit("cache-after", &path, 71);
    let cached = inspect(&path);
    assert_eq!(cached["loaded"], cached["raw"]);
    assert_eq!(
        cached["loaded"]["notifications"].as_array().unwrap().len(),
        1
    );
    exit("cancel", &path, 0);
    let cancelled = inspect(&path);
    assert!(cancelled["loaded"].is_null());
    assert_eq!(cancelled["raw"], cached["raw"]);
    exit("cache-before", &path, 70);
    assert_eq!(inspect(&path), cancelled);
    exit("cache-after", &path, 71);
    assert_eq!(inspect(&path)["loaded"]["state"], "cancelled");
}
