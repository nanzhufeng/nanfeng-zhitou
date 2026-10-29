CREATE TABLE portfolio_transfer_approvals (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL,
 debit_account TEXT NOT NULL, debit_event TEXT NOT NULL,
 credit_account TEXT NOT NULL, credit_event TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER portfolio_transfer_no_update BEFORE UPDATE ON portfolio_transfer_approvals BEGIN SELECT RAISE(ABORT,'immutable portfolio transfer'); END;
CREATE TRIGGER portfolio_transfer_no_delete BEFORE DELETE ON portfolio_transfer_approvals BEGIN SELECT RAISE(ABORT,'immutable portfolio transfer'); END;
CREATE TRIGGER portfolio_transfer_no_replace BEFORE INSERT ON portfolio_transfer_approvals WHEN EXISTS(SELECT 1 FROM portfolio_transfer_approvals WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate portfolio transfer'); END;
CREATE TABLE portfolio_return_snapshots (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, currency TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL, body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
CREATE TRIGGER portfolio_return_no_update BEFORE UPDATE ON portfolio_return_snapshots BEGIN SELECT RAISE(ABORT,'immutable portfolio return'); END;
CREATE TRIGGER portfolio_return_no_delete BEFORE DELETE ON portfolio_return_snapshots BEGIN SELECT RAISE(ABORT,'immutable portfolio return'); END;
CREATE TRIGGER portfolio_return_no_replace BEFORE INSERT ON portfolio_return_snapshots WHEN EXISTS(SELECT 1 FROM portfolio_return_snapshots WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'duplicate portfolio return'); END;
