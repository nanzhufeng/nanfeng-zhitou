CREATE TABLE strict_return_cache (
 report_id TEXT PRIMARY KEY NOT NULL,owner TEXT NOT NULL,account TEXT NOT NULL,
 report_json BLOB NOT NULL,report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
