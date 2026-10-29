CREATE TABLE watch_job_facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0),id TEXT NOT NULL UNIQUE,job_id TEXT NOT NULL,
    owner TEXT NOT NULL,catalog TEXT NOT NULL REFERENCES security_catalogs(id),entity TEXT NOT NULL,
    task_key TEXT NOT NULL,
    kind TEXT NOT NULL CHECK(kind IN ('job','run','attempt','completion','notification','retry','cost','cancel')),
    recorded_ms INTEGER NOT NULL,dedup_key TEXT NOT NULL,fact_json BLOB NOT NULL,
    fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),UNIQUE(job_id,kind,dedup_key)
);
CREATE UNIQUE INDEX watch_job_unique_task ON watch_job_facts(owner,catalog,entity,task_key) WHERE kind='job';
CREATE TRIGGER watch_job_facts_no_update BEFORE UPDATE ON watch_job_facts
BEGIN SELECT RAISE(ABORT,'immutable watch job fact'); END;
CREATE TRIGGER watch_job_facts_no_delete BEFORE DELETE ON watch_job_facts
BEGIN SELECT RAISE(ABORT,'immutable watch job fact'); END;
CREATE TRIGGER watch_job_facts_no_replace BEFORE INSERT ON watch_job_facts
WHEN EXISTS(SELECT 1 FROM watch_job_facts WHERE seq=NEW.seq OR id=NEW.id OR
    (job_id=NEW.job_id AND kind=NEW.kind AND dedup_key=NEW.dedup_key) OR
    (kind='job' AND NEW.kind='job' AND owner=NEW.owner AND catalog=NEW.catalog AND entity=NEW.entity AND task_key=NEW.task_key))
BEGIN SELECT RAISE(ABORT,'immutable watch job fact'); END;
