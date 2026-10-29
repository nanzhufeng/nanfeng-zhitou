CREATE TABLE market_intake_preview_cache (
    query_key TEXT PRIMARY KEY NOT NULL,query_json BLOB NOT NULL,
    report_json BLOB NOT NULL,report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
