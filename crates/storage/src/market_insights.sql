CREATE TABLE market_insights (
 id TEXT PRIMARY KEY,
 owner TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL,
 body_json BLOB NOT NULL,
 body_sha256 TEXT NOT NULL
);
CREATE INDEX market_insights_by_owner ON market_insights(owner,recorded_ms DESC,id);
