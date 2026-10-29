CREATE TABLE term_deposit_settled_cash_corrections (
 id TEXT PRIMARY KEY,
 deposit_id TEXT NOT NULL,
 previous_revision TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL,
 correction_json BLOB NOT NULL,
 correction_sha256 TEXT NOT NULL,
 UNIQUE(deposit_id, previous_revision),
 FOREIGN KEY(deposit_id) REFERENCES term_deposit_terms(id)
);
CREATE INDEX term_deposit_settled_cash_corrections_by_deposit
 ON term_deposit_settled_cash_corrections(deposit_id, recorded_ms);
