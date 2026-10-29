CREATE TABLE market_session_observations(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 catalog TEXT NOT NULL, listing TEXT NOT NULL, listing_revision INTEGER NOT NULL CHECK(listing_revision BETWEEN 1 AND 4294967295),
 timezone TEXT NOT NULL, utc_offset_minutes INTEGER NOT NULL CHECK(utc_offset_minutes BETWEEN -840 AND 840),
 market_date TEXT NOT NULL CHECK(length(market_date)=10),
 effective_ms INTEGER NOT NULL CHECK(effective_ms BETWEEN 0 AND 253402300799999),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN effective_ms AND 253402300799999),
 source TEXT NOT NULL CHECK(length(source) BETWEEN 1 AND 128), semantic_version TEXT NOT NULL CHECK(length(semantic_version) BETWEEN 1 AND 128),
 status TEXT NOT NULL CHECK(status IN ('trading','holiday','closed','halted','unknown')),
 observation_json BLOB NOT NULL, observation_sha256 TEXT NOT NULL CHECK(length(observation_sha256)=64 AND observation_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(catalog,listing,listing_revision) REFERENCES listing_versions(catalog,listing,revision)
);
CREATE INDEX market_session_observations_order ON market_session_observations(catalog,listing,listing_revision,market_date,effective_ms,recorded_ms,id);
CREATE TRIGGER market_session_observations_no_update BEFORE UPDATE ON market_session_observations BEGIN SELECT RAISE(ABORT,'immutable market session observation'); END;
CREATE TRIGGER market_session_observations_no_delete BEFORE DELETE ON market_session_observations BEGIN SELECT RAISE(ABORT,'immutable market session observation'); END;
CREATE TRIGGER market_session_observations_no_replace BEFORE INSERT ON market_session_observations WHEN EXISTS(SELECT 1 FROM market_session_observations WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable market session key'); END;
