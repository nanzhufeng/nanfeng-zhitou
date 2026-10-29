CREATE TABLE market_intake_facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0),id TEXT NOT NULL UNIQUE,
    owner TEXT NOT NULL,catalog TEXT NOT NULL,listing TEXT NOT NULL,listing_revision INTEGER NOT NULL,
    kind TEXT NOT NULL CHECK(kind IN ('input','snapshot')),recorded_ms INTEGER NOT NULL,
    fact_json BLOB NOT NULL,fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),
    FOREIGN KEY(catalog,listing,listing_revision) REFERENCES listing_versions(catalog,listing,revision)
);
CREATE INDEX market_intake_scope ON market_intake_facts(owner,catalog,listing,listing_revision,seq);
CREATE TRIGGER market_intake_facts_no_update BEFORE UPDATE ON market_intake_facts
BEGIN SELECT RAISE(ABORT,'immutable market intake fact'); END;
CREATE TRIGGER market_intake_facts_no_delete BEFORE DELETE ON market_intake_facts
BEGIN SELECT RAISE(ABORT,'immutable market intake fact'); END;
CREATE TRIGGER market_intake_facts_no_replace BEFORE INSERT ON market_intake_facts
WHEN EXISTS(SELECT 1 FROM market_intake_facts WHERE seq=NEW.seq OR id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable market intake fact'); END;
