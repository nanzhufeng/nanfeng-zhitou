CREATE TABLE investment_fund_execution_links(id TEXT PRIMARY KEY,owner TEXT NOT NULL,decision_id TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER investment_fund_execution_links_no_update BEFORE UPDATE ON investment_fund_execution_links BEGIN SELECT RAISE(ABORT,'immutable fund association'); END;
CREATE TRIGGER investment_fund_execution_links_no_delete BEFORE DELETE ON investment_fund_execution_links BEGIN SELECT RAISE(ABORT,'immutable fund association'); END;
CREATE TRIGGER investment_fund_execution_links_no_replace BEFORE INSERT ON investment_fund_execution_links WHEN EXISTS(SELECT 1 FROM investment_fund_execution_links WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable fund association'); END;
