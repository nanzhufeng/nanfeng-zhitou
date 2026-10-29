CREATE TABLE connector_capability_facts(
 id TEXT PRIMARY KEY NOT NULL CHECK(length(id)=32),
 capability_json BLOB NOT NULL,
 capability_sha256 TEXT NOT NULL CHECK(length(capability_sha256)=64),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms>=0)
);
CREATE TRIGGER connector_capability_facts_no_update BEFORE UPDATE ON connector_capability_facts BEGIN SELECT RAISE(ABORT,'immutable connector capability'); END;
CREATE TRIGGER connector_capability_facts_no_delete BEFORE DELETE ON connector_capability_facts BEGIN SELECT RAISE(ABORT,'immutable connector capability'); END;
