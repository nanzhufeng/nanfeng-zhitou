CREATE TABLE research_facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0), id TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL CHECK(kind IN ('original','evidence','candidate','publication','decision')),
    owner TEXT NOT NULL, catalog TEXT NOT NULL REFERENCES security_catalogs(id), entity TEXT NOT NULL,
    recorded_ms INTEGER NOT NULL, dedup_key TEXT NOT NULL, fact_json BLOB NOT NULL,
    fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),
    UNIQUE(owner,catalog,entity,kind,dedup_key)
);
CREATE TRIGGER research_facts_no_update BEFORE UPDATE ON research_facts
BEGIN SELECT RAISE(ABORT,'immutable research fact'); END;
CREATE TRIGGER research_facts_no_delete BEFORE DELETE ON research_facts
BEGIN SELECT RAISE(ABORT,'immutable research fact'); END;
CREATE TRIGGER research_facts_no_replace BEFORE INSERT ON research_facts
WHEN EXISTS(SELECT 1 FROM research_facts WHERE seq=NEW.seq OR id=NEW.id OR
    (owner=NEW.owner AND catalog=NEW.catalog AND entity=NEW.entity AND kind=NEW.kind AND dedup_key=NEW.dedup_key))
BEGIN SELECT RAISE(ABORT,'immutable research fact'); END;
