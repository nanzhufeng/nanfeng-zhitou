CREATE TABLE active_identity(singleton INTEGER PRIMARY KEY CHECK(singleton=1),authority TEXT NOT NULL,principal TEXT NOT NULL);
CREATE TABLE active_events(seq INTEGER PRIMARY KEY,id TEXT NOT NULL UNIQUE,previous_hash TEXT NOT NULL,record BLOB NOT NULL,record_sha256 TEXT NOT NULL);
CREATE TRIGGER active_identity_update BEFORE UPDATE ON active_identity BEGIN SELECT RAISE(ABORT,'immutable identity'); END;
CREATE TRIGGER active_identity_delete BEFORE DELETE ON active_identity BEGIN SELECT RAISE(ABORT,'immutable identity'); END;
CREATE TRIGGER active_identity_replace BEFORE INSERT ON active_identity WHEN EXISTS(SELECT 1 FROM active_identity) BEGIN SELECT RAISE(ABORT,'immutable identity'); END;
CREATE TRIGGER active_events_update BEFORE UPDATE ON active_events BEGIN SELECT RAISE(ABORT,'immutable active history'); END;
CREATE TRIGGER active_events_delete BEFORE DELETE ON active_events BEGIN SELECT RAISE(ABORT,'immutable active history'); END;
CREATE TRIGGER active_events_replace BEFORE INSERT ON active_events WHEN EXISTS(SELECT 1 FROM active_events WHERE seq=NEW.seq OR id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable active history'); END;
