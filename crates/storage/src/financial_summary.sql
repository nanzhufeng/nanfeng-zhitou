CREATE TABLE financial_summary_snapshots(id TEXT PRIMARY KEY NOT NULL,owner TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER financial_summary_update BEFORE UPDATE ON financial_summary_snapshots BEGIN SELECT RAISE(ABORT,'immutable summary'); END;
CREATE TRIGGER financial_summary_delete BEFORE DELETE ON financial_summary_snapshots BEGIN SELECT RAISE(ABORT,'immutable summary'); END;
CREATE TRIGGER financial_summary_replace BEFORE INSERT ON financial_summary_snapshots WHEN EXISTS(SELECT 1 FROM financial_summary_snapshots WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable summary'); END;
