CREATE TABLE portfolio_projection_snapshots (
 id TEXT PRIMARY KEY NOT NULL,owner TEXT NOT NULL,account TEXT NOT NULL,catalog TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL,snapshot_json BLOB NOT NULL,snapshot_sha256 TEXT NOT NULL CHECK(length(snapshot_sha256)=64)
);
CREATE TRIGGER portfolio_projection_no_update BEFORE UPDATE ON portfolio_projection_snapshots
BEGIN SELECT RAISE(ABORT,'immutable projection snapshot'); END;
CREATE TRIGGER portfolio_projection_no_delete BEFORE DELETE ON portfolio_projection_snapshots
BEGIN SELECT RAISE(ABORT,'immutable projection snapshot'); END;
CREATE TRIGGER portfolio_projection_no_replace BEFORE INSERT ON portfolio_projection_snapshots
WHEN EXISTS(SELECT 1 FROM portfolio_projection_snapshots WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable projection snapshot'); END;
