CREATE TABLE declared_cash_balances(
 id TEXT PRIMARY KEY, owner TEXT NOT NULL, account TEXT NOT NULL, currency TEXT NOT NULL, amount TEXT NOT NULL,
 effective_ms INTEGER NOT NULL CHECK(effective_ms BETWEEN 0 AND 253402300799999), recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999), confidence TEXT NOT NULL CHECK(confidence IN ('confirmed','estimated','conflict')),
 payload BLOB NOT NULL, payload_sha256 TEXT NOT NULL CHECK(length(payload_sha256)=64 AND payload_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account)
);
CREATE UNIQUE INDEX declared_cash_balance_evidence ON declared_cash_balances(owner,account,effective_ms,recorded_ms,id);
CREATE TRIGGER declared_cash_balances_no_update BEFORE UPDATE ON declared_cash_balances BEGIN SELECT RAISE(ABORT,'immutable declared balance'); END;
CREATE TRIGGER declared_cash_balances_no_delete BEFORE DELETE ON declared_cash_balances BEGIN SELECT RAISE(ABORT,'immutable declared balance'); END;
