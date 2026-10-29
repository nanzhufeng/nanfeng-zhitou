CREATE TABLE holding_source_files(id TEXT PRIMARY KEY,name TEXT NOT NULL,raw BLOB NOT NULL,raw_sha256 TEXT NOT NULL,document BLOB NOT NULL,document_sha256 TEXT NOT NULL,cutoff_ms INTEGER NOT NULL,offset_minutes INTEGER NOT NULL);
CREATE TABLE holding_checks(id TEXT PRIMARY KEY,file_id TEXT NOT NULL REFERENCES holding_source_files(id),report BLOB NOT NULL,report_sha256 TEXT NOT NULL);
CREATE TRIGGER holding_files_update BEFORE UPDATE ON holding_source_files BEGIN SELECT RAISE(ABORT,'immutable holding source'); END;
CREATE TRIGGER holding_files_delete BEFORE DELETE ON holding_source_files BEGIN SELECT RAISE(ABORT,'immutable holding source'); END;
CREATE TRIGGER holding_files_replace BEFORE INSERT ON holding_source_files WHEN EXISTS(SELECT 1 FROM holding_source_files WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable holding source'); END;
CREATE TRIGGER holding_checks_update BEFORE UPDATE ON holding_checks BEGIN SELECT RAISE(ABORT,'immutable holding check'); END;
CREATE TRIGGER holding_checks_delete BEFORE DELETE ON holding_checks BEGIN SELECT RAISE(ABORT,'immutable holding check'); END;
CREATE TRIGGER holding_checks_replace BEFORE INSERT ON holding_checks WHEN EXISTS(SELECT 1 FROM holding_checks WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable holding check'); END;
