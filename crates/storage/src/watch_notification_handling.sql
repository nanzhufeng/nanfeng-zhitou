CREATE TABLE watch_notification_handling (
    seq INTEGER PRIMARY KEY AUTOINCREMENT CHECK(seq>0),
    id TEXT NOT NULL UNIQUE,
    job_id TEXT NOT NULL,
    owner TEXT NOT NULL,
    notification_id TEXT NOT NULL REFERENCES watch_job_facts(id),
    handled_ms INTEGER NOT NULL,
    fact_json BLOB NOT NULL,
    fact_sha256 TEXT NOT NULL CHECK(length(fact_sha256)=64)
);
CREATE INDEX watch_notification_handling_owner ON watch_notification_handling(owner,seq);
CREATE TRIGGER watch_notification_handling_no_update BEFORE UPDATE ON watch_notification_handling
BEGIN SELECT RAISE(ABORT,'immutable watch notification handling'); END;
CREATE TRIGGER watch_notification_handling_no_delete BEFORE DELETE ON watch_notification_handling
BEGIN SELECT RAISE(ABORT,'immutable watch notification handling'); END;
CREATE TRIGGER watch_notification_handling_no_replace BEFORE INSERT ON watch_notification_handling
WHEN EXISTS(SELECT 1 FROM watch_notification_handling WHERE seq=NEW.seq OR id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable watch notification handling'); END;
