CREATE TABLE ordinary_financial_supplements(
 id TEXT PRIMARY KEY NOT NULL,
 owner TEXT NOT NULL,catalog TEXT NOT NULL,entity TEXT NOT NULL,
 cash_snapshot_id TEXT NOT NULL,previous_id TEXT,recorded_ms INTEGER NOT NULL,
 supplement_json BLOB NOT NULL,supplement_sha256 TEXT NOT NULL,
 FOREIGN KEY(cash_snapshot_id) REFERENCES ordinary_cash_snapshots(id),
 FOREIGN KEY(previous_id) REFERENCES ordinary_financial_supplements(id)
);
CREATE TRIGGER ordinary_financial_no_update BEFORE UPDATE ON ordinary_financial_supplements
BEGIN SELECT RAISE(ABORT,'immutable financial supplement'); END;
CREATE TRIGGER ordinary_financial_no_delete BEFORE DELETE ON ordinary_financial_supplements
BEGIN SELECT RAISE(ABORT,'immutable financial supplement'); END;
CREATE TRIGGER ordinary_financial_no_replace BEFORE INSERT ON ordinary_financial_supplements
WHEN EXISTS(SELECT 1 FROM ordinary_financial_supplements WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable financial supplement'); END;
