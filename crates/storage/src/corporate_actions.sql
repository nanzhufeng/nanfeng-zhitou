CREATE TABLE corporate_action_observations(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 catalog TEXT NOT NULL, instrument TEXT NOT NULL, listing TEXT NOT NULL,
 listing_revision INTEGER NOT NULL CHECK(listing_revision BETWEEN 1 AND 4294967295),
 kind TEXT NOT NULL CHECK(kind IN ('cash_dividend','stock_dividend','split','reverse_split','rights','spin_off','merger_acquisition','symbol_exchange_change','adr_ratio','fund_distribution','fund_split')),
 state TEXT NOT NULL CHECK(state IN ('pending','conflict','unknown')),
 effective_ms INTEGER NOT NULL CHECK(effective_ms BETWEEN 0 AND 253402300799999),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN effective_ms AND 253402300799999),
 source TEXT NOT NULL CHECK(length(source) BETWEEN 1 AND 128), semantic_version TEXT NOT NULL CHECK(length(semantic_version) BETWEEN 1 AND 128),
 raw BLOB NOT NULL, raw_sha256 TEXT NOT NULL CHECK(length(raw_sha256)=64 AND raw_sha256 NOT GLOB '*[^0-9a-f]*'),
 observation_json BLOB NOT NULL, observation_sha256 TEXT NOT NULL CHECK(length(observation_sha256)=64 AND observation_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(catalog,instrument) REFERENCES instruments(catalog,id),
 FOREIGN KEY(catalog,listing,listing_revision) REFERENCES listing_versions(catalog,listing,revision)
);
CREATE INDEX corporate_action_observations_order ON corporate_action_observations(catalog,instrument,listing,listing_revision,kind,effective_ms,recorded_ms,id);
CREATE TRIGGER corporate_action_observations_no_update BEFORE UPDATE ON corporate_action_observations BEGIN SELECT RAISE(ABORT,'immutable corporate action observation'); END;
CREATE TRIGGER corporate_action_observations_no_delete BEFORE DELETE ON corporate_action_observations BEGIN SELECT RAISE(ABORT,'immutable corporate action observation'); END;
CREATE TRIGGER corporate_action_observations_no_replace BEFORE INSERT ON corporate_action_observations WHEN EXISTS(SELECT 1 FROM corporate_action_observations WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable corporate action key'); END;
