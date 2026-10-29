CREATE TABLE strict_return_reports (
 id TEXT PRIMARY KEY NOT NULL,owner TEXT NOT NULL,account TEXT NOT NULL,currency TEXT NOT NULL,
 known_seq INTEGER NOT NULL,recorded_ms INTEGER NOT NULL,report_json BLOB NOT NULL,
 report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
CREATE TRIGGER strict_return_reports_no_update BEFORE UPDATE ON strict_return_reports
BEGIN SELECT RAISE(ABORT,'immutable strict return report'); END;
CREATE TRIGGER strict_return_reports_no_delete BEFORE DELETE ON strict_return_reports
BEGIN SELECT RAISE(ABORT,'immutable strict return report'); END;
CREATE TRIGGER strict_return_reports_no_replace BEFORE INSERT ON strict_return_reports
WHEN EXISTS(SELECT 1 FROM strict_return_reports WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable strict return report'); END;
