-- Only metadata for a future provider attempt is retained.  Summary bodies,
-- financial values, identity/session material and rejected bodies never enter
-- this table.
CREATE TABLE cloud_privacy_records(
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  outcome TEXT NOT NULL CHECK(outcome IN ('permitted','denied')),
  data_class TEXT NOT NULL,
  policy_id TEXT,
  summary_sha256 TEXT,
  redaction_version INTEGER,
  decided_ms INTEGER NOT NULL CHECK(decided_ms BETWEEN 0 AND 253402300799999),
  CHECK((outcome='permitted' AND data_class='sanitized_research_summary' AND length(policy_id)=32 AND policy_id NOT GLOB '*[^0-9a-f]*' AND length(summary_sha256)=64 AND summary_sha256 NOT GLOB '*[^0-9a-f]*' AND redaction_version BETWEEN 1 AND 65535) OR (outcome='denied' AND policy_id IS NULL AND summary_sha256 IS NULL AND redaction_version IS NULL))
);
CREATE TRIGGER cloud_privacy_records_no_update BEFORE UPDATE ON cloud_privacy_records BEGIN SELECT RAISE(ABORT,'immutable cloud privacy audit'); END;
CREATE TRIGGER cloud_privacy_records_no_delete BEFORE DELETE ON cloud_privacy_records BEGIN SELECT RAISE(ABORT,'immutable cloud privacy audit'); END;
CREATE TRIGGER cloud_privacy_records_no_replace BEFORE INSERT ON cloud_privacy_records WHEN EXISTS(SELECT 1 FROM cloud_privacy_records WHERE seq=NEW.seq) BEGIN SELECT RAISE(ABORT,'immutable cloud privacy audit'); END;
