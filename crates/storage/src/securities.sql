-- Local evidence catalog. No account/owner confers global market authority.
CREATE TABLE security_catalogs(id TEXT PRIMARY KEY NOT NULL,label TEXT NOT NULL,authority TEXT NOT NULL CHECK(authority='local_evidence'));
CREATE TABLE identity_evidence(catalog TEXT NOT NULL,id TEXT NOT NULL,source TEXT NOT NULL,record_key TEXT NOT NULL,source_version TEXT NOT NULL,raw BLOB NOT NULL CHECK(length(raw) BETWEEN 1 AND 1048576),raw_sha BLOB NOT NULL CHECK(length(raw_sha)=32),recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),PRIMARY KEY(catalog,id),UNIQUE(catalog,source,record_key,source_version),FOREIGN KEY(catalog) REFERENCES security_catalogs(id));
CREATE TABLE instruments(catalog TEXT NOT NULL,id TEXT NOT NULL,kind TEXT NOT NULL CHECK(kind IN ('stock','etf','fund_unit','bond','depositary_receipt','cash','other')),name TEXT NOT NULL,evidence TEXT NOT NULL,recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),PRIMARY KEY(catalog,id),FOREIGN KEY(catalog,evidence) REFERENCES identity_evidence(catalog,id));
CREATE TABLE listings(catalog TEXT NOT NULL,id TEXT NOT NULL,instrument TEXT NOT NULL,venue TEXT NOT NULL CHECK(length(venue)=4 AND venue NOT GLOB '*[^A-Z0-9]*'),currency TEXT NOT NULL CHECK(length(currency) BETWEEN 3 AND 12 AND currency NOT GLOB '*[^A-Z0-9]*'),timezone TEXT NOT NULL,PRIMARY KEY(catalog,id),FOREIGN KEY(catalog,instrument) REFERENCES instruments(catalog,id));
CREATE TABLE listing_versions(catalog TEXT NOT NULL,listing TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 4294967295),evidence TEXT NOT NULL,reason TEXT NOT NULL CHECK(length(reason)>0),recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),PRIMARY KEY(catalog,listing,revision),FOREIGN KEY(catalog,listing) REFERENCES listings(catalog,id),FOREIGN KEY(catalog,evidence) REFERENCES identity_evidence(catalog,id));
CREATE TABLE listing_periods(catalog TEXT NOT NULL,listing TEXT NOT NULL,revision INTEGER NOT NULL,ordinal INTEGER NOT NULL CHECK(ordinal BETWEEN 0 AND 127),symbol TEXT NOT NULL CHECK(length(symbol)>0),from_ms INTEGER NOT NULL CHECK(from_ms BETWEEN 0 AND 253402300799999),to_ms INTEGER CHECK(to_ms IS NULL OR (to_ms>from_ms AND to_ms<=253402300799999)),PRIMARY KEY(catalog,listing,revision,ordinal),FOREIGN KEY(catalog,listing,revision) REFERENCES listing_versions(catalog,listing,revision));
CREATE TABLE listing_commits(seq INTEGER PRIMARY KEY CHECK(seq>0),catalog TEXT NOT NULL,listing TEXT NOT NULL,revision INTEGER NOT NULL,period_count INTEGER NOT NULL CHECK(period_count BETWEEN 1 AND 128),periods_sha BLOB NOT NULL CHECK(length(periods_sha)=32),UNIQUE(catalog,listing,revision),FOREIGN KEY(catalog,listing,revision) REFERENCES listing_versions(catalog,listing,revision));
CREATE TABLE identity_mappings(catalog TEXT NOT NULL,id TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 4294967295),left_id TEXT NOT NULL,right_id TEXT NOT NULL CHECK(left_id<>right_id),relation TEXT NOT NULL CHECK(relation IN ('same_issuer','depositary_underlying','fund_share_class','equivalent_instrument')),evidence TEXT NOT NULL,confidence TEXT NOT NULL CHECK(confidence IN ('unknown','low','medium','high')),state TEXT NOT NULL CHECK(state IN ('pending','confirmed','rejected','revoked')),reviewer TEXT,reason TEXT,reviewed_ms INTEGER,created_ms INTEGER NOT NULL CHECK(created_ms BETWEEN 0 AND 253402300799999),PRIMARY KEY(catalog,id,revision),FOREIGN KEY(catalog,left_id) REFERENCES instruments(catalog,id),FOREIGN KEY(catalog,right_id) REFERENCES instruments(catalog,id),FOREIGN KEY(catalog,evidence) REFERENCES identity_evidence(catalog,id),CHECK((revision=1 AND state='pending' AND reviewer IS NULL AND reason IS NULL AND reviewed_ms IS NULL) OR (revision>1 AND state<>'pending' AND reviewer IS NOT NULL AND reason IS NOT NULL AND reviewed_ms IS NOT NULL AND length(reviewer)=32 AND reviewer NOT GLOB '*[^0-9a-f]*' AND length(reason)>0 AND reviewed_ms BETWEEN 0 AND 253402300799999)));
CREATE UNIQUE INDEX mapping_proposal_key ON identity_mappings(catalog,relation,evidence,CASE WHEN relation='depositary_underlying' THEN left_id ELSE min(left_id,right_id) END,CASE WHEN relation='depositary_underlying' THEN right_id ELSE max(left_id,right_id) END) WHERE revision=1;

CREATE TRIGGER listing_version_sequence BEFORE INSERT ON listing_versions
 WHEN NEW.revision<>(SELECT COALESCE(MAX(revision),0)+1 FROM listing_commits WHERE catalog=NEW.catalog AND listing=NEW.listing)
 BEGIN SELECT RAISE(ABORT,'invalid listing revision'); END;
CREATE TRIGGER listing_period_sealed BEFORE INSERT ON listing_periods
 WHEN EXISTS(SELECT 1 FROM listing_commits WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision)
 BEGIN SELECT RAISE(ABORT,'sealed listing history'); END;
CREATE TRIGGER listing_commit_shape BEFORE INSERT ON listing_commits
 WHEN NEW.seq<=(SELECT COALESCE(MAX(seq),0) FROM listing_commits)
 OR NEW.revision<>(SELECT COALESCE(MAX(revision),0)+1 FROM listing_commits WHERE catalog=NEW.catalog AND listing=NEW.listing)
 OR NEW.period_count<>(SELECT COUNT(*) FROM listing_periods WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision)
 OR (SELECT MIN(ordinal) FROM listing_periods WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision)<>0
 OR (SELECT MAX(ordinal) FROM listing_periods WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision)<>NEW.period_count-1
 OR EXISTS(SELECT 1 FROM listing_periods a JOIN listing_periods b ON a.catalog=b.catalog AND a.listing=b.listing AND a.revision=b.revision AND a.ordinal<b.ordinal WHERE a.catalog=NEW.catalog AND a.listing=NEW.listing AND a.revision=NEW.revision AND (a.to_ms IS NULL OR a.to_ms>b.from_ms))
 BEGIN SELECT RAISE(ABORT,'invalid listing commit'); END;
CREATE TRIGGER listing_commit_no_collision BEFORE INSERT ON listing_commits
 WHEN EXISTS (
 SELECT 1 FROM listing_periods a JOIN listings current ON current.catalog=a.catalog AND current.id=a.listing
 JOIN listings other ON other.catalog=current.catalog AND other.id<>current.id AND other.venue=current.venue AND other.currency=current.currency
 JOIN listing_commits head ON head.catalog=other.catalog AND head.listing=other.id AND head.revision=(SELECT MAX(revision) FROM listing_commits WHERE catalog=other.catalog AND listing=other.id)
 JOIN listing_periods b ON b.catalog=head.catalog AND b.listing=head.listing AND b.revision=head.revision AND b.symbol=a.symbol
 WHERE a.catalog=NEW.catalog AND a.listing=NEW.listing AND a.revision=NEW.revision AND a.from_ms<COALESCE(b.to_ms,9223372036854775807) AND b.from_ms<COALESCE(a.to_ms,9223372036854775807))
 BEGIN SELECT RAISE(ABORT,'ambiguous listing code'); END;
CREATE TRIGGER mapping_revision BEFORE INSERT ON identity_mappings
 WHEN NEW.revision>1 AND NOT EXISTS(SELECT 1 FROM identity_mappings p WHERE p.catalog=NEW.catalog AND p.id=NEW.id AND p.revision=NEW.revision-1 AND p.left_id=NEW.left_id AND p.right_id=NEW.right_id AND p.relation=NEW.relation AND p.evidence=NEW.evidence AND p.confidence=NEW.confidence AND p.created_ms=NEW.created_ms AND ((p.state='pending' AND NEW.state IN ('confirmed','rejected')) OR (p.state='confirmed' AND NEW.state='revoked')))
 BEGIN SELECT RAISE(ABORT,'invalid manual mapping transition'); END;
CREATE TRIGGER mapping_instrument_kinds BEFORE INSERT ON identity_mappings
 WHEN (NEW.relation='depositary_underlying' AND NOT EXISTS(SELECT 1 FROM instruments WHERE catalog=NEW.catalog AND id=NEW.left_id AND kind='depositary_receipt'))
 OR (NEW.relation='fund_share_class' AND (SELECT COUNT(*) FROM instruments WHERE catalog=NEW.catalog AND id IN (NEW.left_id,NEW.right_id) AND kind='fund_unit')<>2)
 BEGIN SELECT RAISE(ABORT,'invalid mapping references'); END;
CREATE TRIGGER evidence_source_no_replace BEFORE INSERT ON identity_evidence
 WHEN EXISTS(SELECT 1 FROM identity_evidence WHERE catalog=NEW.catalog AND source=NEW.source AND record_key=NEW.record_key AND source_version=NEW.source_version)
 BEGIN SELECT RAISE(ABORT,'immutable evidence key'); END;
CREATE TRIGGER mapping_proposal_no_replace BEFORE INSERT ON identity_mappings
 WHEN NEW.revision=1 AND EXISTS(SELECT 1 FROM identity_mappings m WHERE m.revision=1 AND m.catalog=NEW.catalog AND m.relation=NEW.relation AND m.evidence=NEW.evidence AND ((m.left_id=NEW.left_id AND m.right_id=NEW.right_id) OR (NEW.relation<>'depositary_underlying' AND m.left_id=NEW.right_id AND m.right_id=NEW.left_id)))
 BEGIN SELECT RAISE(ABORT,'immutable mapping proposal'); END;

CREATE TRIGGER security_catalogs_no_update BEFORE UPDATE ON security_catalogs BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER security_catalogs_no_delete BEFORE DELETE ON security_catalogs BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER security_catalogs_no_replace BEFORE INSERT ON security_catalogs WHEN EXISTS(SELECT 1 FROM security_catalogs WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER identity_evidence_no_update BEFORE UPDATE ON identity_evidence BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER identity_evidence_no_delete BEFORE DELETE ON identity_evidence BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER identity_evidence_no_replace BEFORE INSERT ON identity_evidence WHEN EXISTS(SELECT 1 FROM identity_evidence WHERE catalog=NEW.catalog AND id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER instruments_no_update BEFORE UPDATE ON instruments BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER instruments_no_delete BEFORE DELETE ON instruments BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER instruments_no_replace BEFORE INSERT ON instruments WHEN EXISTS(SELECT 1 FROM instruments WHERE catalog=NEW.catalog AND id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER listings_no_update BEFORE UPDATE ON listings BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listings_no_delete BEFORE DELETE ON listings BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listings_no_replace BEFORE INSERT ON listings WHEN EXISTS(SELECT 1 FROM listings WHERE catalog=NEW.catalog AND id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER listing_versions_no_update BEFORE UPDATE ON listing_versions BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listing_versions_no_delete BEFORE DELETE ON listing_versions BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listing_versions_no_replace BEFORE INSERT ON listing_versions WHEN EXISTS(SELECT 1 FROM listing_versions WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER listing_periods_no_update BEFORE UPDATE ON listing_periods BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listing_periods_no_delete BEFORE DELETE ON listing_periods BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listing_periods_no_replace BEFORE INSERT ON listing_periods WHEN EXISTS(SELECT 1 FROM listing_periods WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision AND ordinal=NEW.ordinal) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER listing_commits_no_update BEFORE UPDATE ON listing_commits BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listing_commits_no_delete BEFORE DELETE ON listing_commits BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER listing_commits_no_replace BEFORE INSERT ON listing_commits WHEN EXISTS(SELECT 1 FROM listing_commits WHERE catalog=NEW.catalog AND listing=NEW.listing AND revision=NEW.revision) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;

CREATE TRIGGER identity_mappings_no_update BEFORE UPDATE ON identity_mappings BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER identity_mappings_no_delete BEFORE DELETE ON identity_mappings BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;
CREATE TRIGGER identity_mappings_no_replace BEFORE INSERT ON identity_mappings WHEN EXISTS(SELECT 1 FROM identity_mappings WHERE catalog=NEW.catalog AND id=NEW.id AND revision=NEW.revision) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;
