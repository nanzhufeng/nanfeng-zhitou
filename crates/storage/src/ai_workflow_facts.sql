CREATE TABLE ai_workflow_facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0),id TEXT NOT NULL UNIQUE,task_id TEXT NOT NULL,
    owner TEXT NOT NULL,catalog TEXT NOT NULL REFERENCES security_catalogs(id),entity TEXT NOT NULL,
    kind TEXT NOT NULL CHECK(kind IN ('task','attempt','finished','stage','retry','cost','review','cancelled')),
    recorded_ms INTEGER NOT NULL,dedup_key TEXT NOT NULL,fact_json BLOB NOT NULL,
    fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64),UNIQUE(task_id,kind,dedup_key)
);
CREATE TRIGGER ai_workflow_facts_no_update BEFORE UPDATE ON ai_workflow_facts
BEGIN SELECT RAISE(ABORT,'immutable AI workflow fact'); END;
CREATE TRIGGER ai_workflow_facts_no_delete BEFORE DELETE ON ai_workflow_facts
BEGIN SELECT RAISE(ABORT,'immutable AI workflow fact'); END;
CREATE TRIGGER ai_workflow_facts_no_replace BEFORE INSERT ON ai_workflow_facts
WHEN EXISTS(SELECT 1 FROM ai_workflow_facts WHERE seq=NEW.seq OR id=NEW.id OR
    (task_id=NEW.task_id AND kind=NEW.kind AND dedup_key=NEW.dedup_key))
BEGIN SELECT RAISE(ABORT,'immutable AI workflow fact'); END;
