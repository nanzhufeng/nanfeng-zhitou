CREATE TABLE ordinary_cash_snapshots(
 id TEXT PRIMARY KEY NOT NULL,
 owner TEXT NOT NULL,catalog TEXT NOT NULL,entity TEXT NOT NULL,
 source_record TEXT NOT NULL,observed_ms INTEGER NOT NULL,recorded_ms INTEGER NOT NULL,
 snapshot_json BLOB NOT NULL,snapshot_sha256 TEXT NOT NULL
);
CREATE TRIGGER ordinary_cash_no_update BEFORE UPDATE ON ordinary_cash_snapshots
BEGIN SELECT RAISE(ABORT,'immutable company cash snapshot'); END;
CREATE TRIGGER ordinary_cash_no_delete BEFORE DELETE ON ordinary_cash_snapshots
BEGIN SELECT RAISE(ABORT,'immutable company cash snapshot'); END;
CREATE TRIGGER ordinary_cash_no_replace BEFORE INSERT ON ordinary_cash_snapshots
WHEN EXISTS(SELECT 1 FROM ordinary_cash_snapshots WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable company cash snapshot'); END;
