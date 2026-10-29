CREATE TABLE market_insight_original_links (
 id TEXT PRIMARY KEY,
 insight_id TEXT NOT NULL REFERENCES market_insights(id),
 original_id TEXT NOT NULL,
 owner TEXT NOT NULL,
 linked_ms INTEGER NOT NULL,
 body_json BLOB NOT NULL,
 body_sha256 TEXT NOT NULL,
 UNIQUE(insight_id,original_id)
);
CREATE INDEX market_insight_original_links_by_owner ON market_insight_original_links(owner,insight_id,linked_ms,id);
