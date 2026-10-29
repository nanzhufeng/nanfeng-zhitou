CREATE TABLE identity_fund_order_facts(id TEXT PRIMARY KEY,owner TEXT NOT NULL,kind TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER identity_fund_order_facts_no_update BEFORE UPDATE ON identity_fund_order_facts BEGIN SELECT RAISE(ABORT,'immutable fund workflow'); END;
CREATE TRIGGER identity_fund_order_facts_no_delete BEFORE DELETE ON identity_fund_order_facts BEGIN SELECT RAISE(ABORT,'immutable fund workflow'); END;
CREATE TRIGGER identity_fund_order_facts_no_replace BEFORE INSERT ON identity_fund_order_facts WHEN EXISTS(SELECT 1 FROM identity_fund_order_facts WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable fund workflow'); END;
