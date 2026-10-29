-- First integration of the previously unregistered V05 prototype.
CREATE TABLE fund_statement_snapshots (
    id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, account TEXT NOT NULL,
    catalog TEXT NOT NULL, fund TEXT NOT NULL, currency TEXT NOT NULL,
    profile_id TEXT NOT NULL REFERENCES fund_platform_profiles(id),
    source TEXT NOT NULL, source_dedup TEXT NOT NULL,
    snapshot_json BLOB NOT NULL,
    snapshot_sha256 TEXT NOT NULL CHECK(length(snapshot_sha256)=64),
    UNIQUE(owner,account,profile_id,source,source_dedup)
);
CREATE TRIGGER fund_statement_snapshots_no_update BEFORE UPDATE ON fund_statement_snapshots
BEGIN SELECT RAISE(ABORT,'immutable fund statement'); END;
CREATE TRIGGER fund_statement_snapshots_no_delete BEFORE DELETE ON fund_statement_snapshots
BEGIN SELECT RAISE(ABORT,'immutable fund statement'); END;
CREATE TRIGGER fund_statement_snapshots_no_replace BEFORE INSERT ON fund_statement_snapshots
WHEN EXISTS (SELECT 1 FROM fund_statement_snapshots WHERE id=NEW.id OR
    (owner=NEW.owner AND account=NEW.account AND profile_id=NEW.profile_id
     AND source=NEW.source AND source_dedup=NEW.source_dedup))
BEGIN SELECT RAISE(ABORT,'immutable fund statement'); END;
