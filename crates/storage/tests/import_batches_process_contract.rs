use std::{path::Path, process::Command};
#[path = "../test-support/import_batches_fixture.rs"]
mod fixture;
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_import-batches-process-probe"))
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
    let o = Command::new(env!("CARGO_BIN_EXE_import-batches-process-probe"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
#[test]
fn imported_trades_and_human_receipt_are_atomic_across_process_crashes() {
    let (dir, db) = fixture::database();
    let path = dir.path().join("import.db");
    drop(db);
    let empty = inspect(&path);
    exit("archive-before", &path, 81);
    assert_eq!(inspect(&path), empty);
    exit("archive-after", &path, 82);
    let archived = inspect(&path);
    assert_eq!(archived["counts"], serde_json::json!([1, 0, 0]));
    exit("archive-after", &path, 82);
    assert_eq!(inspect(&path), archived);
    exit("cache-before", &path, 90);
    assert_eq!(inspect(&path), archived);
    exit("cache-after", &path, 91);
    let reviewed = inspect(&path);
    assert!(reviewed["receipt"].is_null());
    assert_eq!(reviewed["counts"], serde_json::json!([1, 0, 0]));
    exit("confirm-between", &path, 83);
    assert_eq!(inspect(&path), reviewed);
    exit("confirm-before", &path, 84);
    assert_eq!(inspect(&path), reviewed);
    exit("confirm-after", &path, 85);
    let confirmed = inspect(&path);
    assert_eq!(confirmed["counts"], serde_json::json!([2, 2, 0]));
    assert!(confirmed["loaded"].is_null());
    assert_eq!(
        confirmed["receipt"]["imported"].as_array().unwrap().len(),
        2
    );
    exit("confirm-after", &path, 85);
    assert_eq!(inspect(&path), confirmed);
    exit("cache-before", &path, 90);
    assert_eq!(inspect(&path), confirmed);
    exit("cache-after", &path, 91);
    let finished = inspect(&path);
    assert_eq!(finished["raw"], finished["loaded"]);
    assert_eq!(finished["loaded"]["commit"], finished["receipt"]);
}
