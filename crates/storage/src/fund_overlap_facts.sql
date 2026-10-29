CREATE TABLE fund_overlap_facts (
    id TEXT PRIMARY KEY NOT NULL,
    kind TEXT NOT NULL CHECK(kind IN ('disclosure','direct')),
    catalog TEXT NOT NULL REFERENCES security_catalogs(id),
    scope TEXT NOT NULL, as_of_ms INTEGER NOT NULL,
    source TEXT NOT NULL, record_key TEXT NOT NULL,
    fact_json BLOB NOT NULL, fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),
    UNIQUE(kind,catalog,scope,source,record_key)
);
CREATE TRIGGER fund_overlap_facts_no_update BEFORE UPDATE ON fund_overlap_facts
BEGIN SELECT RAISE(ABORT,'immutable overlap fact'); END;
CREATE TRIGGER fund_overlap_facts_no_delete BEFORE DELETE ON fund_overlap_facts
BEGIN SELECT RAISE(ABORT,'immutable overlap fact'); END;
CREATE TRIGGER fund_overlap_facts_no_replace BEFORE INSERT ON fund_overlap_facts
WHEN EXISTS(SELECT 1 FROM fund_overlap_facts WHERE id=NEW.id OR
    (kind=NEW.kind AND catalog=NEW.catalog AND scope=NEW.scope AND source=NEW.source AND record_key=NEW.record_key))
BEGIN SELECT RAISE(ABORT,'immutable overlap fact'); END;
