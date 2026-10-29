CREATE TABLE ordinary_estimate_snapshots(
 id TEXT PRIMARY KEY NOT NULL,
 owner TEXT NOT NULL,catalog TEXT NOT NULL,entity TEXT NOT NULL,
 source_record TEXT NOT NULL,observed_ms INTEGER NOT NULL,recorded_ms INTEGER NOT NULL,
 snapshot_json BLOB NOT NULL,snapshot_sha256 TEXT NOT NULL
);
CREATE TRIGGER ordinary_estimates_no_update BEFORE UPDATE ON ordinary_estimate_snapshots
BEGIN SELECT RAISE(ABORT,'immutable estimate snapshot'); END;
CREATE TRIGGER ordinary_estimates_no_delete BEFORE DELETE ON ordinary_estimate_snapshots
BEGIN SELECT RAISE(ABORT,'immutable estimate snapshot'); END;
CREATE TRIGGER ordinary_estimates_no_replace BEFORE INSERT ON ordinary_estimate_snapshots
WHEN EXISTS(SELECT 1 FROM ordinary_estimate_snapshots WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable estimate snapshot'); END;
