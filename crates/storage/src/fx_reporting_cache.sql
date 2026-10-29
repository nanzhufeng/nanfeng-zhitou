CREATE TABLE fx_reporting_cache (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, currency TEXT NOT NULL,
 body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
