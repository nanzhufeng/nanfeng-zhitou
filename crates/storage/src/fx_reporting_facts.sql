CREATE TABLE fx_reporting_contexts (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, observation_id TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER fx_context_no_update BEFORE UPDATE ON fx_reporting_contexts BEGIN SELECT RAISE(ABORT,'immutable FX context'); END;
CREATE TRIGGER fx_context_no_delete BEFORE DELETE ON fx_reporting_contexts BEGIN SELECT RAISE(ABORT,'immutable FX context'); END;
CREATE TRIGGER fx_context_no_replace BEFORE INSERT ON fx_reporting_contexts WHEN EXISTS(SELECT 1 FROM fx_reporting_contexts WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate FX context'); END;
CREATE TABLE fx_reporting_snapshots (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, currency TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER fx_report_no_update BEFORE UPDATE ON fx_reporting_snapshots BEGIN SELECT RAISE(ABORT,'immutable FX report'); END;
CREATE TRIGGER fx_report_no_delete BEFORE DELETE ON fx_reporting_snapshots BEGIN SELECT RAISE(ABORT,'immutable FX report'); END;
CREATE TRIGGER fx_report_no_replace BEFORE INSERT ON fx_reporting_snapshots WHEN EXISTS(SELECT 1 FROM fx_reporting_snapshots WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate FX report'); END;
