CREATE TABLE portfolio_aggregate_snapshots (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, currency TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER portfolio_aggregate_no_update BEFORE UPDATE ON portfolio_aggregate_snapshots BEGIN SELECT RAISE(ABORT,'immutable portfolio aggregate'); END;
CREATE TRIGGER portfolio_aggregate_no_delete BEFORE DELETE ON portfolio_aggregate_snapshots BEGIN SELECT RAISE(ABORT,'immutable portfolio aggregate'); END;
CREATE TRIGGER portfolio_aggregate_no_replace BEFORE INSERT ON portfolio_aggregate_snapshots WHEN EXISTS(SELECT 1 FROM portfolio_aggregate_snapshots WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate portfolio aggregate'); END;
