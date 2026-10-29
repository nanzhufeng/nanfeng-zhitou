ALTER TABLE meeting_calendars RENAME TO meeting_calendars_m35;
CREATE TABLE meeting_calendars(id TEXT PRIMARY KEY,owner TEXT NOT NULL,root TEXT NOT NULL,version INTEGER NOT NULL,schedule_key TEXT,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(root,version));
INSERT INTO meeting_calendars(rowid,id,owner,root,version,schedule_key,body,sha256) SELECT rowid,id,owner,root,version,schedule_key,body,sha256 FROM meeting_calendars_m35 ORDER BY rowid;
DROP TABLE meeting_calendars_m35;
CREATE INDEX meeting_calendars_schedule_key ON meeting_calendars(schedule_key);
CREATE TRIGGER meeting_calendars_no_update BEFORE UPDATE ON meeting_calendars BEGIN SELECT RAISE(ABORT,'immutable meeting'); END;
CREATE TRIGGER meeting_calendars_no_delete BEFORE DELETE ON meeting_calendars BEGIN SELECT RAISE(ABORT,'immutable meeting'); END;
CREATE TRIGGER meeting_calendars_no_replace BEFORE INSERT ON meeting_calendars WHEN EXISTS(SELECT 1 FROM meeting_calendars WHERE id=NEW.id OR (root=NEW.root AND version=NEW.version)) BEGIN SELECT RAISE(ABORT,'immutable meeting'); END;
