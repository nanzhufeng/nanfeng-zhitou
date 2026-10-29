CREATE TABLE valuation_facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0), id TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL CHECK(kind IN ('candidate','publication','observation')),
    owner TEXT NOT NULL, catalog TEXT NOT NULL REFERENCES security_catalogs(id), entity TEXT NOT NULL,
    recorded_ms INTEGER NOT NULL, dedup_key TEXT NOT NULL, fact_json BLOB NOT NULL,
    fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),
    UNIQUE(owner,catalog,entity,kind,dedup_key)
);
CREATE TRIGGER valuation_facts_no_update BEFORE UPDATE ON valuation_facts
BEGIN SELECT RAISE(ABORT,'immutable valuation fact'); END;
CREATE TRIGGER valuation_facts_no_delete BEFORE DELETE ON valuation_facts
BEGIN SELECT RAISE(ABORT,'immutable valuation fact'); END;
CREATE TRIGGER valuation_facts_no_replace BEFORE INSERT ON valuation_facts
WHEN EXISTS(SELECT 1 FROM valuation_facts WHERE seq=NEW.seq OR id=NEW.id OR
    (owner=NEW.owner AND catalog=NEW.catalog AND entity=NEW.entity AND kind=NEW.kind AND dedup_key=NEW.dedup_key))
BEGIN SELECT RAISE(ABORT,'immutable valuation fact'); END;
