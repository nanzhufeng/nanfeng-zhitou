use std::{path::Path, process::Command};
#[path = "../test-support/research_fixture.rs"]
mod fixture;
use fixture::*;
fn exit(mode: &str, path: &Path, expected: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_research-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_research-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn evidence_publication_decision_and_cache_crashes_preserve_atomic_history() {
    let (dir, db) = database();
    let p = dir.path().join("research.db");
    drop(db);
    let base = inspect(&p);
    assert_eq!(base["count"], 3);
    exit("evidence-before", &p, 221);
    assert_eq!(inspect(&p), base);
    exit("evidence-after", &p, 222);
    let evidence_added = inspect(&p);
    assert_eq!(evidence_added["count"], 4);
    assert_eq!(evidence_added["candidate"], base["candidate"]);
    exit("publish-before", &p, 223);
    assert_eq!(inspect(&p), evidence_added);
    exit("publish-after", &p, 224);
    let published = inspect(&p);
    assert_eq!(published["count"], 5);
    assert_eq!(published["publication"]["fact"]["version"], 1);
    exit("cache-before", &p, 225);
    assert_eq!(inspect(&p), published);
    exit("cache-after", &p, 226);
    let cached = inspect(&p);
    assert_eq!(cached["raw"], cached["loaded"]);
    exit("decision-before", &p, 227);
    assert_eq!(inspect(&p), cached);
    exit("decision-after", &p, 228);
    let decided = inspect(&p);
    assert_eq!(decided["count"], 6);
    assert!(decided["loaded"].is_null());
    assert_eq!(decided["raw"], cached["raw"]);
    exit("cache-before", &p, 225);
    assert_eq!(inspect(&p), decided);
    exit("cache-after", &p, 226);
    let final_state = inspect(&p);
    assert_ne!(
        final_state["loaded"]["input_fingerprint"],
        cached["loaded"]["input_fingerprint"]
    );
    assert_eq!(final_state["publication"], published["publication"]);
    assert_eq!(final_state["candidate"], base["candidate"]);
    exit("evidence-after", &p, 222);
    exit("decision-after", &p, 228);
    assert_eq!(inspect(&p), final_state);
}
