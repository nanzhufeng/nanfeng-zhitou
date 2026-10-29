CREATE TABLE identity_portfolio_return_reports(id TEXT PRIMARY KEY,owner TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER identity_returns_no_update BEFORE UPDATE ON identity_portfolio_return_reports BEGIN SELECT RAISE(ABORT,'immutable return'); END;
CREATE TRIGGER identity_returns_no_delete BEFORE DELETE ON identity_portfolio_return_reports BEGIN SELECT RAISE(ABORT,'immutable return'); END;
CREATE TRIGGER identity_returns_no_replace BEFORE INSERT ON identity_portfolio_return_reports WHEN EXISTS(SELECT 1 FROM identity_portfolio_return_reports WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable return'); END;
