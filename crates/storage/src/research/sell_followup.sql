CREATE TABLE sell_followups(id TEXT PRIMARY KEY,owner TEXT NOT NULL,root TEXT NOT NULL,version INTEGER NOT NULL,trade_id TEXT UNIQUE,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(root,version));
CREATE TRIGGER sell_followups_no_update BEFORE UPDATE ON sell_followups BEGIN SELECT RAISE(ABORT,'immutable sell followup'); END;
CREATE TRIGGER sell_followups_no_delete BEFORE DELETE ON sell_followups BEGIN SELECT RAISE(ABORT,'immutable sell followup'); END;
CREATE TRIGGER sell_followups_no_replace BEFORE INSERT ON sell_followups WHEN EXISTS(SELECT 1 FROM sell_followups WHERE id=NEW.id OR (root=NEW.root AND version=NEW.version) OR (trade_id IS NOT NULL AND trade_id=NEW.trade_id)) BEGIN SELECT RAISE(ABORT,'immutable sell followup'); END;
