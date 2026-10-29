CREATE TABLE fx_rate_observations(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 base_currency TEXT NOT NULL CHECK(length(base_currency)=3 AND base_currency NOT GLOB '*[^A-Z]*'),
 quote_currency TEXT NOT NULL CHECK(length(quote_currency)=3 AND quote_currency NOT GLOB '*[^A-Z]*' AND quote_currency<>base_currency),
 effective_ms INTEGER NOT NULL CHECK(effective_ms BETWEEN 0 AND 253402300799999),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN effective_ms AND 253402300799999),
 source TEXT NOT NULL CHECK(length(source) BETWEEN 1 AND 128),
 semantic_version TEXT NOT NULL CHECK(length(semantic_version) BETWEEN 1 AND 128),
 status TEXT NOT NULL CHECK(status IN ('official','delayed','derived','last_known','stale','missing')),
 observation_json BLOB NOT NULL,
 observation_sha256 TEXT NOT NULL CHECK(length(observation_sha256)=64 AND observation_sha256 NOT GLOB '*[^0-9a-f]*')
);
CREATE INDEX fx_rate_observations_order ON fx_rate_observations(base_currency,quote_currency,effective_ms,recorded_ms,id);
CREATE TRIGGER fx_rate_observations_no_update BEFORE UPDATE ON fx_rate_observations BEGIN SELECT RAISE(ABORT,'immutable fx rate observation'); END;
CREATE TRIGGER fx_rate_observations_no_delete BEFORE DELETE ON fx_rate_observations BEGIN SELECT RAISE(ABORT,'immutable fx rate observation'); END;
CREATE TRIGGER fx_rate_observations_no_replace BEFORE INSERT ON fx_rate_observations WHEN EXISTS(SELECT 1 FROM fx_rate_observations WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable fx rate key'); END;
