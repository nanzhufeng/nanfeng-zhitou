CREATE TABLE fund_reconciliation_cache (
    snapshot_id TEXT PRIMARY KEY NOT NULL REFERENCES fund_statement_snapshots(id),
    report_json BLOB NOT NULL,
    report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
