CREATE TABLE investment_reviews(id TEXT PRIMARY KEY,owner TEXT NOT NULL,root TEXT NOT NULL,version INTEGER NOT NULL,parent TEXT UNIQUE,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(root,version));
CREATE TRIGGER investment_reviews_no_update BEFORE UPDATE ON investment_reviews BEGIN SELECT RAISE(ABORT,'immutable review'); END;
CREATE TRIGGER investment_reviews_no_delete BEFORE DELETE ON investment_reviews BEGIN SELECT RAISE(ABORT,'immutable review'); END;
CREATE TRIGGER investment_reviews_no_replace BEFORE INSERT ON investment_reviews WHEN EXISTS(SELECT 1 FROM investment_reviews WHERE id=NEW.id OR (root=NEW.root AND version=NEW.version) OR (parent IS NOT NULL AND parent=NEW.parent)) BEGIN SELECT RAISE(ABORT,'immutable review'); END;
