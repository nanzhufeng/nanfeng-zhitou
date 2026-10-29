CREATE TABLE identity_fund_institutions(id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, body BLOB NOT NULL, sha256 TEXT NOT NULL);
CREATE TRIGGER identity_fund_institutions_no_update BEFORE UPDATE ON identity_fund_institutions BEGIN SELECT RAISE(ABORT,'immutable fund institution'); END;
CREATE TRIGGER identity_fund_institutions_no_delete BEFORE DELETE ON identity_fund_institutions BEGIN SELECT RAISE(ABORT,'immutable fund institution'); END;
CREATE TRIGGER identity_fund_institutions_no_replace BEFORE INSERT ON identity_fund_institutions WHEN EXISTS(SELECT 1 FROM identity_fund_institutions WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate fund institution'); END;
