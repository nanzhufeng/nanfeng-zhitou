CREATE TABLE term_deposit_terms (
 id TEXT PRIMARY KEY, owner TEXT NOT NULL, account TEXT NOT NULL,
 currency TEXT NOT NULL, opened_ms INTEGER NOT NULL, maturity_ms INTEGER NOT NULL,
 funding_cash_root TEXT NOT NULL UNIQUE,
 terms_json BLOB NOT NULL, terms_sha256 TEXT NOT NULL,
 FOREIGN KEY(owner,account,funding_cash_root) REFERENCES cash_events(owner,account,id)
);
CREATE TABLE term_deposit_settlements (
 id TEXT PRIMARY KEY, deposit_id TEXT NOT NULL UNIQUE,
 receipt_cash_root TEXT NOT NULL UNIQUE, settled_ms INTEGER NOT NULL,
 settlement_json BLOB NOT NULL, settlement_sha256 TEXT NOT NULL,
 FOREIGN KEY(deposit_id) REFERENCES term_deposit_terms(id)
);
