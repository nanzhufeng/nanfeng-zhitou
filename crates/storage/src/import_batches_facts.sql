CREATE TABLE import_batch_facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0),id TEXT NOT NULL UNIQUE,batch_id TEXT NOT NULL,
    owner TEXT NOT NULL,account TEXT NOT NULL,kind TEXT NOT NULL CHECK(kind IN ('batch','commit')),
    recorded_ms INTEGER NOT NULL,raw_sha256 TEXT NOT NULL CHECK(length(raw_sha256)=64),
    fact_json BLOB NOT NULL,fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),UNIQUE(batch_id,kind)
);
CREATE TRIGGER import_batch_facts_no_update BEFORE UPDATE ON import_batch_facts
BEGIN SELECT RAISE(ABORT,'immutable import batch fact'); END;
CREATE TRIGGER import_batch_facts_no_delete BEFORE DELETE ON import_batch_facts
BEGIN SELECT RAISE(ABORT,'immutable import batch fact'); END;
CREATE TRIGGER import_batch_facts_no_replace BEFORE INSERT ON import_batch_facts
WHEN EXISTS(SELECT 1 FROM import_batch_facts WHERE seq=NEW.seq OR id=NEW.id OR (batch_id=NEW.batch_id AND kind=NEW.kind))
BEGIN SELECT RAISE(ABORT,'immutable import batch fact'); END;
