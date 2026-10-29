CREATE TABLE corporate_action_applications (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, account TEXT NOT NULL,
 catalog TEXT NOT NULL, instrument TEXT NOT NULL, recorded_ms INTEGER NOT NULL,
 authorization_id TEXT UNIQUE, target TEXT UNIQUE, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER action_application_no_update BEFORE UPDATE ON corporate_action_applications BEGIN SELECT RAISE(ABORT,'immutable action application'); END;
CREATE TRIGGER action_application_no_delete BEFORE DELETE ON corporate_action_applications BEGIN SELECT RAISE(ABORT,'immutable action application'); END;
CREATE TRIGGER action_application_no_replace BEFORE INSERT ON corporate_action_applications WHEN EXISTS(SELECT 1 FROM corporate_action_applications WHERE id=NEW.id OR (NEW.authorization_id IS NOT NULL AND authorization_id=NEW.authorization_id) OR (NEW.target IS NOT NULL AND target=NEW.target)) BEGIN SELECT RAISE(ABORT,'duplicate action application'); END;
CREATE TABLE successor_position_effects (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, account TEXT NOT NULL, catalog TEXT NOT NULL,
 instrument TEXT NOT NULL, listing TEXT NOT NULL, listing_revision INTEGER NOT NULL, recorded_ms INTEGER NOT NULL,
 body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER successor_position_effect_no_update BEFORE UPDATE ON successor_position_effects BEGIN SELECT RAISE(ABORT,'immutable successor position effect'); END;
CREATE TRIGGER successor_position_effect_no_delete BEFORE DELETE ON successor_position_effects BEGIN SELECT RAISE(ABORT,'immutable successor position effect'); END;
CREATE TRIGGER successor_position_effect_no_replace BEFORE INSERT ON successor_position_effects WHEN EXISTS(SELECT 1 FROM successor_position_effects WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate successor position effect'); END;
CREATE TABLE action_projection_snapshots (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, account TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER action_snapshot_no_update BEFORE UPDATE ON action_projection_snapshots BEGIN SELECT RAISE(ABORT,'immutable action snapshot'); END;
CREATE TRIGGER action_snapshot_no_delete BEFORE DELETE ON action_projection_snapshots BEGIN SELECT RAISE(ABORT,'immutable action snapshot'); END;
CREATE TRIGGER action_snapshot_no_replace BEFORE INSERT ON action_projection_snapshots WHEN EXISTS(SELECT 1 FROM action_projection_snapshots WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate action snapshot'); END;
