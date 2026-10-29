CREATE TABLE financial_source_files(id TEXT PRIMARY KEY,owner TEXT NOT NULL,name TEXT NOT NULL,raw BLOB NOT NULL,raw_sha256 TEXT NOT NULL,normalized BLOB NOT NULL,normalized_sha256 TEXT NOT NULL);
CREATE TABLE financial_file_reviews(id TEXT PRIMARY KEY,file_id TEXT NOT NULL REFERENCES financial_source_files(id),review BLOB NOT NULL,review_sha256 TEXT NOT NULL);
CREATE TABLE financial_file_commits(file_id TEXT PRIMARY KEY REFERENCES financial_source_files(id),review_id TEXT NOT NULL REFERENCES financial_file_reviews(id),receipt BLOB NOT NULL,receipt_sha256 TEXT NOT NULL);
CREATE TABLE financial_trade_sources(trade_id TEXT PRIMARY KEY REFERENCES trade_executions(id),file_id TEXT NOT NULL REFERENCES financial_source_files(id),batch_id TEXT NOT NULL,source_line INTEGER NOT NULL,canonical_id TEXT NOT NULL);
CREATE TRIGGER financial_files_immutable_update BEFORE UPDATE ON financial_source_files BEGIN SELECT RAISE(ABORT,'immutable file'); END;
CREATE TRIGGER financial_files_immutable_delete BEFORE DELETE ON financial_source_files BEGIN SELECT RAISE(ABORT,'immutable file'); END;
CREATE TRIGGER financial_reviews_immutable_update BEFORE UPDATE ON financial_file_reviews BEGIN SELECT RAISE(ABORT,'immutable review'); END;
CREATE TRIGGER financial_reviews_immutable_delete BEFORE DELETE ON financial_file_reviews BEGIN SELECT RAISE(ABORT,'immutable review'); END;
CREATE TRIGGER financial_commits_immutable_update BEFORE UPDATE ON financial_file_commits BEGIN SELECT RAISE(ABORT,'immutable commit'); END;
CREATE TRIGGER financial_commits_immutable_delete BEFORE DELETE ON financial_file_commits BEGIN SELECT RAISE(ABORT,'immutable commit'); END;
CREATE TRIGGER financial_sources_immutable_update BEFORE UPDATE ON financial_trade_sources BEGIN SELECT RAISE(ABORT,'immutable source'); END;
CREATE TRIGGER financial_sources_immutable_delete BEFORE DELETE ON financial_trade_sources BEGIN SELECT RAISE(ABORT,'immutable source'); END;

CREATE TABLE financial_cash_checks(id TEXT PRIMARY KEY,file_id TEXT NOT NULL REFERENCES financial_source_files(id),report BLOB NOT NULL,report_sha256 TEXT NOT NULL);
CREATE TRIGGER financial_source_files_no_replace BEFORE INSERT ON financial_source_files WHEN EXISTS(SELECT 1 FROM financial_source_files WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable record'); END;
CREATE TRIGGER financial_file_reviews_no_replace BEFORE INSERT ON financial_file_reviews WHEN EXISTS(SELECT 1 FROM financial_file_reviews WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable record'); END;
CREATE TRIGGER financial_file_commits_no_replace BEFORE INSERT ON financial_file_commits WHEN EXISTS(SELECT 1 FROM financial_file_commits WHERE file_id=NEW.file_id) BEGIN SELECT RAISE(ABORT,'immutable record'); END;
CREATE TRIGGER financial_trade_sources_no_replace BEFORE INSERT ON financial_trade_sources WHEN EXISTS(SELECT 1 FROM financial_trade_sources WHERE trade_id=NEW.trade_id) BEGIN SELECT RAISE(ABORT,'immutable record'); END;
CREATE TRIGGER financial_cash_checks_no_replace BEFORE INSERT ON financial_cash_checks WHEN EXISTS(SELECT 1 FROM financial_cash_checks WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable record'); END;

CREATE TRIGGER financial_checks_immutable_update BEFORE UPDATE ON financial_cash_checks BEGIN SELECT RAISE(ABORT,'immutable check'); END;
CREATE TRIGGER financial_checks_immutable_delete BEFORE DELETE ON financial_cash_checks BEGIN SELECT RAISE(ABORT,'immutable check'); END;
