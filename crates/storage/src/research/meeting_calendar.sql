CREATE TABLE meeting_calendars(id TEXT PRIMARY KEY,owner TEXT NOT NULL,root TEXT NOT NULL,version INTEGER NOT NULL,schedule_key TEXT UNIQUE,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(root,version));
CREATE TRIGGER meeting_calendars_no_update BEFORE UPDATE ON meeting_calendars BEGIN SELECT RAISE(ABORT,'immutable meeting'); END;
CREATE TRIGGER meeting_calendars_no_delete BEFORE DELETE ON meeting_calendars BEGIN SELECT RAISE(ABORT,'immutable meeting'); END;
CREATE TRIGGER meeting_calendars_no_replace BEFORE INSERT ON meeting_calendars WHEN EXISTS(SELECT 1 FROM meeting_calendars WHERE id=NEW.id OR (root=NEW.root AND version=NEW.version) OR (schedule_key IS NOT NULL AND schedule_key=NEW.schedule_key)) BEGIN SELECT RAISE(ABORT,'immutable meeting'); END;
