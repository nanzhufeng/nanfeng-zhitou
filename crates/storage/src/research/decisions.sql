CREATE TABLE investment_decisions(id TEXT PRIMARY KEY,owner TEXT NOT NULL,root TEXT NOT NULL,version INTEGER NOT NULL,parent TEXT UNIQUE,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(root,version));
CREATE TRIGGER investment_decisions_no_update BEFORE UPDATE ON investment_decisions BEGIN SELECT RAISE(ABORT,'immutable decision'); END;
CREATE TRIGGER investment_decisions_no_delete BEFORE DELETE ON investment_decisions BEGIN SELECT RAISE(ABORT,'immutable decision'); END;
CREATE TRIGGER investment_decisions_no_replace BEFORE INSERT ON investment_decisions WHEN EXISTS(SELECT 1 FROM investment_decisions WHERE id=NEW.id OR (root=NEW.root AND version=NEW.version) OR (parent IS NOT NULL AND parent=NEW.parent)) BEGIN SELECT RAISE(ABORT,'immutable decision'); END;
CREATE TABLE investment_execution_links(id TEXT PRIMARY KEY,owner TEXT NOT NULL,decision_id TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER investment_execution_links_no_update BEFORE UPDATE ON investment_execution_links BEGIN SELECT RAISE(ABORT,'immutable association'); END;
CREATE TRIGGER investment_execution_links_no_delete BEFORE DELETE ON investment_execution_links BEGIN SELECT RAISE(ABORT,'immutable association'); END;
CREATE TRIGGER investment_execution_links_no_replace BEFORE INSERT ON investment_execution_links WHEN EXISTS(SELECT 1 FROM investment_execution_links WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable association'); END;
