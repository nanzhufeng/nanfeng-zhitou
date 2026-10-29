CREATE TABLE market_price_observations(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 catalog TEXT NOT NULL, listing TEXT NOT NULL, listing_revision INTEGER NOT NULL,
 currency TEXT NOT NULL CHECK(length(currency)=3 AND currency NOT GLOB '*[^A-Z]*'),
 interval TEXT NOT NULL CHECK(interval IN ('tick','minute1','daily')),
 effective_ms INTEGER NOT NULL CHECK(effective_ms BETWEEN 0 AND 253402300799999),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN effective_ms AND 253402300799999),
 source TEXT NOT NULL, semantic_version TEXT NOT NULL,
 status TEXT NOT NULL CHECK(status IN ('official_realtime','official_delayed','derived_estimate','last_known','stale','missing','market_closed','halted')),
 observation_json BLOB NOT NULL, observation_sha256 TEXT NOT NULL CHECK(length(observation_sha256)=64 AND observation_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(catalog,listing,listing_revision) REFERENCES listing_versions(catalog,listing,revision)
);
CREATE INDEX market_price_observations_order ON market_price_observations(catalog,listing,listing_revision,effective_ms,recorded_ms,id);
CREATE TRIGGER market_price_observations_no_update BEFORE UPDATE ON market_price_observations BEGIN SELECT RAISE(ABORT,'immutable market price observation'); END;
CREATE TRIGGER market_price_observations_no_delete BEFORE DELETE ON market_price_observations BEGIN SELECT RAISE(ABORT,'immutable market price observation'); END;
CREATE TRIGGER market_price_observations_no_replace BEFORE INSERT ON market_price_observations WHEN EXISTS(SELECT 1 FROM market_price_observations WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable market price key'); END;
