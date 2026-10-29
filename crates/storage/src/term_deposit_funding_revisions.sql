CREATE TABLE term_deposit_funding_revisions (
 id TEXT PRIMARY KEY,
 deposit_id TEXT NOT NULL,
 previous_revision TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL,
 revision_json BLOB NOT NULL,
 revision_sha256 TEXT NOT NULL,
 UNIQUE(deposit_id, previous_revision),
 UNIQUE(id, deposit_id),
 FOREIGN KEY(deposit_id) REFERENCES term_deposit_terms(id)
);
CREATE INDEX term_deposit_funding_revisions_by_deposit
 ON term_deposit_funding_revisions(deposit_id, recorded_ms);
