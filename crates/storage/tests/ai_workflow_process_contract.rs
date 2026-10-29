use std::{path::Path, process::Command};
#[path = "../test-support/ai_workflow_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_ai-workflow-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_ai-workflow-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn completion_and_candidate_are_atomic_across_process_exit_and_review_refresh() {
    let (dir, db) = fixture::database();
    let path = dir.path().join("workflow.db");
    drop(db);
    let empty = inspect(&path);
    assert_eq!(empty["count"], 0);
    exit("task-before", &path, 241);
    assert_eq!(inspect(&path), empty);
    exit("task-after", &path, 242);
    let queued = inspect(&path);
    assert_eq!(queued["count"], 1);
    exit("start-before", &path, 243);
    assert_eq!(inspect(&path), queued);
    exit("start-after", &path, 244);
    let started = inspect(&path);
    assert_eq!(started["count"], 2);
    exit("start-after", &path, 244);
    assert_eq!(inspect(&path), started);
    exit("finish-between", &path, 245);
    assert_eq!(inspect(&path), started);
    exit("finish-before", &path, 246);
    assert_eq!(inspect(&path), started);
    exit("finish-after", &path, 247);
    let finished = inspect(&path);
    assert_eq!(finished["count"], 4);
    exit("finish-after", &path, 247);
    assert_eq!(inspect(&path), finished);
    exit("complete-rest", &path, 0);
    let complete = inspect(&path);
    assert_eq!(complete["count"], 10);
    exit("cache-before", &path, 250);
    assert_eq!(inspect(&path), complete);
    exit("cache-after", &path, 251);
    let cached = inspect(&path);
    assert_eq!(cached["raw"], cached["loaded"]);
    assert_eq!(cached["loaded"]["state"], "awaiting_human_review");
    exit("review-before", &path, 248);
    assert_eq!(inspect(&path), cached);
    exit("review-after", &path, 249);
    let reviewed = inspect(&path);
    assert_eq!(reviewed["count"], 11);
    assert!(reviewed["loaded"].is_null());
    assert_eq!(reviewed["raw"], cached["raw"]);
    exit("cache-before", &path, 250);
    assert_eq!(inspect(&path), reviewed);
    exit("cache-after", &path, 251);
    let final_state = inspect(&path);
    assert_eq!(final_state["loaded"]["state"], "reviewed_candidate");
    assert_eq!(final_state["loaded"]["known_cost"], "3");
}
