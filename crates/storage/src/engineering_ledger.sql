-- Independent Windows engineering catalog only. Never append to the probe catalog.
CREATE TABLE engineering_workspace(singleton INTEGER PRIMARY KEY CHECK(singleton=1), owner TEXT NOT NULL);
CREATE TABLE engineering_confirm_attempts(token TEXT PRIMARY KEY);
CREATE TABLE engineering_trade_sources(token TEXT PRIMARY KEY REFERENCES trade_executions(id), evidence TEXT NOT NULL);
CREATE TRIGGER engineering_trade_sources_no_update BEFORE UPDATE ON engineering_trade_sources BEGIN SELECT RAISE(ABORT,'immutable source'); END;
CREATE TRIGGER engineering_trade_sources_no_delete BEFORE DELETE ON engineering_trade_sources BEGIN SELECT RAISE(ABORT,'immutable source'); END;
CREATE TRIGGER engineering_trade_sources_no_replace BEFORE INSERT ON engineering_trade_sources WHEN EXISTS(SELECT 1 FROM engineering_trade_sources WHERE token=NEW.token) BEGIN SELECT RAISE(ABORT,'immutable source'); END;
CREATE TABLE engineering_accounts(id TEXT PRIMARY KEY, label TEXT NOT NULL, opening TEXT NOT NULL,
 opening_ms INTEGER NOT NULL, evidence TEXT NOT NULL, request BLOB NOT NULL);
CREATE TRIGGER engineering_workspace_no_update BEFORE UPDATE ON engineering_workspace BEGIN SELECT RAISE(ABORT,'immutable workspace'); END;
CREATE TRIGGER engineering_workspace_no_delete BEFORE DELETE ON engineering_workspace BEGIN SELECT RAISE(ABORT,'immutable workspace'); END;
CREATE TRIGGER engineering_accounts_no_update BEFORE UPDATE ON engineering_accounts BEGIN SELECT RAISE(ABORT,'immutable opening'); END;
CREATE TRIGGER engineering_accounts_no_delete BEFORE DELETE ON engineering_accounts BEGIN SELECT RAISE(ABORT,'immutable opening'); END;
