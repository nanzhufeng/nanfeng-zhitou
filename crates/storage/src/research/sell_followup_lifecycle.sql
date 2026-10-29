ALTER TABLE sell_followups RENAME TO sell_followups_m36;
CREATE TABLE sell_followups(id TEXT PRIMARY KEY,owner TEXT NOT NULL,root TEXT NOT NULL,version INTEGER NOT NULL,trade_id TEXT,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(root,version));
INSERT INTO sell_followups(rowid,id,owner,root,version,trade_id,body,sha256) SELECT rowid,id,owner,root,version,trade_id,body,sha256 FROM sell_followups_m36 ORDER BY rowid;
DROP TABLE sell_followups_m36;
CREATE INDEX sell_followups_trade_id ON sell_followups(trade_id);
CREATE TRIGGER sell_followups_no_update BEFORE UPDATE ON sell_followups BEGIN SELECT RAISE(ABORT,'immutable sell followup'); END;
CREATE TRIGGER sell_followups_no_delete BEFORE DELETE ON sell_followups BEGIN SELECT RAISE(ABORT,'immutable sell followup'); END;
CREATE TRIGGER sell_followups_no_replace BEFORE INSERT ON sell_followups WHEN EXISTS(SELECT 1 FROM sell_followups WHERE id=NEW.id OR (root=NEW.root AND version=NEW.version)) BEGIN SELECT RAISE(ABORT,'immutable sell followup'); END;
