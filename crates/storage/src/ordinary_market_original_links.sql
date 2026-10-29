CREATE TABLE ordinary_market_original_links (
 id TEXT PRIMARY KEY,
 insight_id TEXT NOT NULL REFERENCES market_insights(id),
 original_id TEXT NOT NULL,
 catalog TEXT NOT NULL,
 entity TEXT NOT NULL,
 body_json BLOB NOT NULL,
 body_sha256 TEXT NOT NULL,
 UNIQUE(insight_id,catalog,entity,original_id)
);
CREATE TRIGGER ordinary_market_links_no_update BEFORE UPDATE ON ordinary_market_original_links BEGIN SELECT RAISE(ABORT,'ordinary original links are immutable'); END;
CREATE TRIGGER ordinary_market_links_no_delete BEFORE DELETE ON ordinary_market_original_links BEGIN SELECT RAISE(ABORT,'ordinary original links are immutable'); END;
