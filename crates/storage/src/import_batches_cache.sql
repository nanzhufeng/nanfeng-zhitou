CREATE TABLE import_batch_report_cache (
    batch_id TEXT PRIMARY KEY NOT NULL,
    report_json BLOB NOT NULL,report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
