CREATE TABLE business_alert_handling (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    id TEXT NOT NULL UNIQUE,
    owner TEXT NOT NULL,
    review_id TEXT NOT NULL,
    action_id TEXT NOT NULL,
    handled_ms INTEGER NOT NULL,
    fact_json BLOB NOT NULL,
    fact_sha256 TEXT NOT NULL
);
CREATE INDEX business_alert_handling_owner ON business_alert_handling(owner, review_id, action_id, seq);
