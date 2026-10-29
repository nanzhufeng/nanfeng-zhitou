CREATE TABLE valuation_report_cache (
    request_key TEXT PRIMARY KEY NOT NULL CHECK(length(request_key)=64),
    request_json BLOB NOT NULL, report_json BLOB NOT NULL,
    report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
