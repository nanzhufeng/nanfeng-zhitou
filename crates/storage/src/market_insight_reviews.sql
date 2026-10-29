CREATE TABLE market_insight_reviews (
 id TEXT PRIMARY KEY,
 insight_id TEXT NOT NULL REFERENCES market_insights(id),
 owner TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL,
 body_json BLOB NOT NULL,
 body_sha256 TEXT NOT NULL
);
CREATE INDEX market_insight_reviews_by_owner ON market_insight_reviews(owner,insight_id,recorded_ms,id);
