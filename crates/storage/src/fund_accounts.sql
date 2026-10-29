CREATE TABLE identity_fund_accounts(id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, platform TEXT NOT NULL, body BLOB NOT NULL, sha256 TEXT NOT NULL);
CREATE TRIGGER identity_fund_accounts_no_update BEFORE UPDATE ON identity_fund_accounts BEGIN SELECT RAISE(ABORT,'immutable fund account'); END;
CREATE TRIGGER identity_fund_accounts_no_delete BEFORE DELETE ON identity_fund_accounts BEGIN SELECT RAISE(ABORT,'immutable fund account'); END;
CREATE TRIGGER identity_fund_accounts_no_replace BEFORE INSERT ON identity_fund_accounts WHEN EXISTS(SELECT 1 FROM identity_fund_accounts WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate fund account'); END;
