use std::{path::Path, process::Command};
#[path = "../test-support/fund_overlap_fixture.rs"]
mod fixture;
use fixture::*;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_fund-overlap-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_fund-overlap-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn disclosure_direct_and_cache_precommit_crashes_roll_back_and_postcommit_reopens() {
    let (dir, db) = database();
    let p = dir.path().join("overlap.db");
    drop(db);
    let base = inspect(&p);
    assert_eq!(base["facts"], 3);
    assert!(base["raw"].is_null());
    exit("cache-before", &p, 215);
    assert_eq!(inspect(&p), base);
    exit("cache-after", &p, 216);
    let initial = inspect(&p);
    assert_eq!(initial["loaded"]["status"], "comparable");
    assert_eq!(initial["raw"], initial["loaded"]);
    exit("disclosure-before", &p, 211);
    assert_eq!(inspect(&p), initial);
    exit("disclosure-after", &p, 212);
    let disclosure_added = inspect(&p);
    assert_eq!(disclosure_added["facts"], 4);
    assert_eq!(disclosure_added["loaded"]["status"], "comparable");
    assert_eq!(disclosure_added["raw"], disclosure_added["loaded"]);
    assert_ne!(
        disclosure_added["loaded"]["input_fingerprint"],
        initial["loaded"]["input_fingerprint"]
    );
    assert_eq!(
        disclosure_added["disclosure"],
        serde_json::json!(disclosure(102, 10, 100))
    );
    exit("direct-before", &p, 213);
    assert_eq!(inspect(&p), disclosure_added);
    exit("direct-after", &p, 214);
    let added = inspect(&p);
    assert_eq!(added["facts"], 5);
    assert_eq!(added["loaded"]["status"], "comparable");
    assert_eq!(added["raw"], added["loaded"]);
    exit("cache-before", &p, 215);
    assert_eq!(inspect(&p), added); // Existing cache UPDATE also rolls back.
    exit("cache-after", &p, 216);
    let final_state = inspect(&p);
    assert_eq!(final_state["loaded"]["status"], "comparable");
    assert_ne!(
        final_state["loaded"]["input_fingerprint"],
        initial["loaded"]["input_fingerprint"]
    );
    assert_eq!(final_state["original_direct"], base["original_direct"]);
    assert_eq!(
        final_state["original_disclosure"],
        base["original_disclosure"]
    );
    exit("disclosure-after", &p, 212);
    exit("direct-after", &p, 214);
    assert_eq!(inspect(&p), final_state); // Retry does not append duplicates.
}
