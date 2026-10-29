CREATE TABLE market_input_decisions(seq INTEGER PRIMARY KEY AUTOINCREMENT,id TEXT NOT NULL UNIQUE,input_id TEXT NOT NULL,decision_json BLOB NOT NULL,decision_sha256 TEXT NOT NULL,FOREIGN KEY(input_id) REFERENCES market_intake_facts(id));
CREATE TRIGGER market_input_decisions_update BEFORE UPDATE ON market_input_decisions BEGIN SELECT RAISE(ABORT,'immutable review decision'); END;
CREATE TRIGGER market_input_decisions_delete BEFORE DELETE ON market_input_decisions BEGIN SELECT RAISE(ABORT,'immutable review decision'); END;
CREATE TRIGGER market_input_decisions_replace BEFORE INSERT ON market_input_decisions WHEN EXISTS(SELECT 1 FROM market_input_decisions WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable review decision'); END;
