-- Explicit new isolated catalog only. Stored inputs reference cash facts;
-- computed balances and floating-point solver results are never ledger rows.
CREATE TABLE cash_analysis_requests(
 owner TEXT NOT NULL,account TEXT NOT NULL,id TEXT NOT NULL CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 known_seq INTEGER NOT NULL CHECK(known_seq>=0),algorithm TEXT NOT NULL CHECK(algorithm='cash-analysis-v1'),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),
 payload BLOB NOT NULL CHECK(length(payload) BETWEEN 1 AND 8388608),payload_sha BLOB NOT NULL CHECK(length(payload_sha)=32),
 PRIMARY KEY(owner,account,id),FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account)
);
CREATE TABLE cash_analysis_refs(
 owner TEXT NOT NULL,account TEXT NOT NULL,analysis TEXT NOT NULL,event_id TEXT NOT NULL,event_seq INTEGER NOT NULL,
 PRIMARY KEY(owner,account,analysis,event_id),UNIQUE(owner,account,analysis,event_seq),
 FOREIGN KEY(owner,account,analysis) REFERENCES cash_analysis_requests(owner,account,id),
 FOREIGN KEY(owner,account,event_id) REFERENCES cash_events(owner,account,id),FOREIGN KEY(event_seq) REFERENCES cash_events(seq)
);
CREATE TABLE cash_analysis_commits(
 owner TEXT NOT NULL,account TEXT NOT NULL,analysis TEXT NOT NULL,event_count INTEGER NOT NULL CHECK(event_count BETWEEN 0 AND 1024),refs_sha BLOB NOT NULL CHECK(length(refs_sha)=32),
 PRIMARY KEY(owner,account,analysis),FOREIGN KEY(owner,account,analysis) REFERENCES cash_analysis_requests(owner,account,id)
);
CREATE TRIGGER cash_analysis_known_seq BEFORE INSERT ON cash_analysis_requests
 WHEN NEW.known_seq>COALESCE((SELECT MAX(seq) FROM cash_events WHERE owner=NEW.owner AND account=NEW.account),0)
 BEGIN SELECT RAISE(ABORT,'future analysis knowledge'); END;
CREATE TRIGGER cash_analysis_reference BEFORE INSERT ON cash_analysis_refs
 WHEN NOT EXISTS(SELECT 1 FROM cash_events e JOIN cash_analysis_requests r ON r.owner=e.owner AND r.account=e.account WHERE e.owner=NEW.owner AND e.account=NEW.account AND e.id=NEW.event_id AND e.seq=NEW.event_seq AND r.id=NEW.analysis AND e.seq<=r.known_seq)
 BEGIN SELECT RAISE(ABORT,'invalid analysis event reference'); END;
CREATE TRIGGER cash_analysis_refs_sealed BEFORE INSERT ON cash_analysis_refs
 WHEN EXISTS(SELECT 1 FROM cash_analysis_commits WHERE owner=NEW.owner AND account=NEW.account AND analysis=NEW.analysis)
 BEGIN SELECT RAISE(ABORT,'sealed analysis'); END;
CREATE TRIGGER cash_analysis_commit_shape BEFORE INSERT ON cash_analysis_commits
 WHEN NEW.event_count<>(SELECT COUNT(*) FROM cash_analysis_refs WHERE owner=NEW.owner AND account=NEW.account AND analysis=NEW.analysis)
 BEGIN SELECT RAISE(ABORT,'incomplete analysis references'); END;
CREATE TRIGGER cash_analysis_requests_no_update BEFORE UPDATE ON cash_analysis_requests BEGIN SELECT RAISE(ABORT,'immutable calculation input'); END;
CREATE TRIGGER cash_analysis_requests_no_delete BEFORE DELETE ON cash_analysis_requests BEGIN SELECT RAISE(ABORT,'immutable calculation input'); END;
CREATE TRIGGER cash_analysis_requests_no_replace BEFORE INSERT ON cash_analysis_requests WHEN EXISTS(SELECT 1 FROM cash_analysis_requests WHERE owner=NEW.owner AND account=NEW.account AND id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable calculation key'); END;
CREATE TRIGGER cash_analysis_refs_no_update BEFORE UPDATE ON cash_analysis_refs BEGIN SELECT RAISE(ABORT,'immutable calculation reference'); END;
CREATE TRIGGER cash_analysis_refs_no_delete BEFORE DELETE ON cash_analysis_refs BEGIN SELECT RAISE(ABORT,'immutable calculation reference'); END;
CREATE TRIGGER cash_analysis_refs_no_replace BEFORE INSERT ON cash_analysis_refs WHEN EXISTS(SELECT 1 FROM cash_analysis_refs WHERE owner=NEW.owner AND account=NEW.account AND analysis=NEW.analysis AND (event_id=NEW.event_id OR event_seq=NEW.event_seq)) BEGIN SELECT RAISE(ABORT,'immutable calculation reference'); END;
CREATE TRIGGER cash_analysis_commits_no_update BEFORE UPDATE ON cash_analysis_commits BEGIN SELECT RAISE(ABORT,'immutable calculation seal'); END;
CREATE TRIGGER cash_analysis_commits_no_delete BEFORE DELETE ON cash_analysis_commits BEGIN SELECT RAISE(ABORT,'immutable calculation seal'); END;
CREATE TRIGGER cash_analysis_commits_no_replace BEFORE INSERT ON cash_analysis_commits WHEN EXISTS(SELECT 1 FROM cash_analysis_commits WHERE owner=NEW.owner AND account=NEW.account AND analysis=NEW.analysis) BEGIN SELECT RAISE(ABORT,'immutable calculation seal'); END;
