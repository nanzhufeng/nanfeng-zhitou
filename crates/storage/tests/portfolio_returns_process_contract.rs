#[path = "../test-support/portfolio_returns_fixture.rs"]
mod fixture;
use std::{path::Path, process::Command};
fn exit(mode: &str, path: &Path, code: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_portfolio-returns-process-probe"))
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
fn inspect_mode(mode: &str, path: &Path) -> serde_json::Value {
    let o = Command::new(env!("CARGO_BIN_EXE_portfolio-returns-process-probe"))
        .arg(mode)
        .arg(path)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}
fn inspect(path: &Path) -> serde_json::Value {
    inspect_mode("inspect", path)
}
fn inspect_cross(path: &Path) -> serde_json::Value {
    inspect_mode("cross-inspect", path)
}
fn inspect_revised(path: &Path) -> serde_json::Value {
    inspect_mode("revised-inspect", path)
}
fn inspect_fee(path: &Path) -> serde_json::Value {
    inspect_mode("fee-inspect", path)
}
fn inspect_fee_revised(path: &Path) -> serde_json::Value {
    inspect_mode("fee-revised-inspect", path)
}

#[test]
fn fee_tax_v4_reopens_across_processes_with_one_active_cost() {
    let (dir, mut db) = fixture::database();
    fixture::prepare_fee_tax(&mut db);
    let path = dir.path().join("fx.db");
    drop(db);
    assert_eq!(inspect_fee(&path)["current"]["status"], "not_available");
    exit("fee-transfer-before", &path, 191);
    exit("fee-transfer-after", &path, 192);
    let approved = inspect_fee(&path);
    assert_eq!(approved["current"]["status"], "certified");
    assert_eq!(
        approved["current"]["version"],
        "strict-matched-portfolio-return-v4-fee-tax"
    );
    assert_eq!(approved["current"]["money_pnl"], "725");
    exit("fee-snapshot-after", &path, 194);
    let frozen = inspect_fee(&path);
    exit("fee-revised-revision-after", &path, 201);
    assert_eq!(inspect_fee(&path)["current"]["status"], "not_available");
    let revised = inspect_fee_revised(&path);
    assert_eq!(revised["current"]["status"], "certified");
    assert_eq!(revised["current"]["money_pnl"], "725");
    assert_eq!(revised["old"], frozen["old"]);
    exit("fee-revised-cache-after", &path, 196);
    assert_eq!(
        inspect_fee_revised(&path)["cache"],
        inspect_fee_revised(&path)["current"]
    );
}

#[test]
fn transfer_revision_is_atomic_and_reopens_with_only_the_replacement_active() {
    let (dir, mut db) = fixture::database();
    fixture::prepare(&mut db);
    let original = fixture::transfer_command(&db);
    nanfeng_storage::portfolio_returns::confirm_transfer(&mut db, &original, &fixture::human())
        .unwrap();
    let path = dir.path().join("fx.db");
    drop(db);
    let before = inspect(&path);
    assert_eq!(before["current"]["status"], "certified");
    exit("revised-revision-before", &path, 200);
    assert_eq!(inspect(&path), before);
    exit("revised-revision-after", &path, 201);
    let revised = inspect_revised(&path);
    assert_eq!(revised["current"]["status"], "certified");
    assert_eq!(
        revised["current"]["version"],
        "strict-matched-portfolio-return-v3-revisions"
    );
    assert_eq!(revised["current"]["money_pnl"], "720");
    assert_eq!(inspect(&path)["current"]["status"], "not_available");
    exit("revised-snapshot-after", &path, 194);
    exit("revised-cache-after", &path, 196);
    let reopened = inspect_revised(&path);
    assert_eq!(reopened["cache"], reopened["current"]);
    assert_eq!(reopened["old"]["report"], reopened["current"]);
}

#[test]
fn cross_day_transit_survives_independent_process_crashes_and_reopen() {
    let (dir, mut db) = fixture::database();
    fixture::prepare_cross_day(&mut db);
    let path = dir.path().join("fx.db");
    drop(db);
    let before = inspect_cross(&path);
    assert_eq!(before["current"]["status"], "not_available");
    exit("cross-transfer-before", &path, 191);
    assert_eq!(inspect_cross(&path), before);
    exit("cross-transfer-after", &path, 192);
    let approved = inspect_cross(&path);
    assert_eq!(approved["current"]["status"], "certified");
    assert_eq!(
        approved["current"]["version"],
        "strict-matched-portfolio-return-v2-transit"
    );
    exit("cross-snapshot-after", &path, 194);
    let frozen = inspect_cross(&path);
    assert_eq!(frozen["old"]["report"]["money_pnl"], "720");
    exit("cross-cache-after", &path, 196);
    let cached = inspect_cross(&path);
    assert_eq!(cached["cache"], cached["current"]);
    exit("cross-fx", &path, 198);
    let stale = inspect_cross(&path);
    assert!(stale["cache"].is_null());
    assert_eq!(stale["current"]["status"], "not_available");
    assert_eq!(stale["old"], frozen["old"]);
    assert_eq!(stale["approval"], approved["approval"]);
}
#[test]
fn matched_transfer_and_portfolio_survive_crashes_retries_and_stale_cache_rebuild() {
    let (dir, mut db) = fixture::database();
    fixture::prepare(&mut db);
    let path = dir.path().join("fx.db");
    drop(db);
    let before = inspect(&path);
    assert_eq!(before["current"]["status"], "not_available");
    exit("transfer-before", &path, 191);
    assert_eq!(inspect(&path), before);
    exit("transfer-after", &path, 192);
    let approved = inspect(&path);
    assert_eq!(approved["current"]["status"], "certified");
    exit("transfer-after", &path, 192);
    assert_eq!(inspect(&path), approved);
    exit("snapshot-before", &path, 193);
    assert_eq!(inspect(&path), approved);
    exit("snapshot-after", &path, 194);
    let frozen = inspect(&path);
    assert_eq!(frozen["counts"], serde_json::json!([0, 7, 2, 1, 1]));
    assert_eq!(frozen["old"]["report"]["money_pnl"], "720");
    exit("snapshot-after", &path, 194);
    assert_eq!(inspect(&path), frozen);
    exit("cache-before", &path, 195);
    assert_eq!(inspect(&path), frozen);
    exit("cache-after", &path, 196);
    let cached = inspect(&path);
    assert_eq!(cached["cache"], cached["current"]);
    exit("account", &path, 197);
    let added = inspect(&path);
    assert!(added["cache"].is_null());
    assert_eq!(added["current"], cached["current"]);
    assert_eq!(added["old"], frozen["old"]);
    exit("cache-after", &path, 196);
    exit("fx", &path, 198);
    let late = inspect(&path);
    assert!(late["cache"].is_null());
    assert_eq!(late["current"]["status"], "not_available");
    assert_eq!(late["old"], frozen["old"]);
    assert_eq!(late["approval"], approved["approval"]);
    exit("cache-before", &path, 195);
    assert_eq!(inspect(&path), late);
    exit("cache-after", &path, 196);
    let rebuilt = inspect(&path);
    assert_eq!(rebuilt["cache"], rebuilt["current"]);
    exit("damage", &path, 199);
    let damaged = inspect(&path);
    exit("cache-before", &path, 195);
    assert_eq!(inspect(&path), damaged);
    exit("cache-after", &path, 196);
    assert_eq!(inspect(&path), rebuilt);
}
