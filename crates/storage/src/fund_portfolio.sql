CREATE TABLE fund_portfolio_scopes(id TEXT PRIMARY KEY NOT NULL,owner TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER fund_portfolio_scopes_no_update BEFORE UPDATE ON fund_portfolio_scopes BEGIN SELECT RAISE(ABORT,'immutable portfolio scope'); END;
CREATE TRIGGER fund_portfolio_scopes_no_delete BEFORE DELETE ON fund_portfolio_scopes BEGIN SELECT RAISE(ABORT,'immutable portfolio scope'); END;
CREATE TRIGGER fund_portfolio_scopes_no_replace BEFORE INSERT ON fund_portfolio_scopes WHEN EXISTS(SELECT 1 FROM fund_portfolio_scopes WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate portfolio scope'); END;
