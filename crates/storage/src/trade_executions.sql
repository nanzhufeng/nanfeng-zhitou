CREATE TABLE trade_executions(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 owner TEXT NOT NULL CHECK(length(owner)=32 AND owner NOT GLOB '*[^0-9a-f]*'),
 account TEXT NOT NULL CHECK(length(account)=32 AND account NOT GLOB '*[^0-9a-f]*'),
 catalog TEXT NOT NULL, instrument TEXT NOT NULL, listing TEXT NOT NULL,
 listing_revision INTEGER NOT NULL CHECK(listing_revision BETWEEN 1 AND 4294967295),
 side TEXT NOT NULL CHECK(side IN ('buy','sell')),
 quantity TEXT NOT NULL, execution_price TEXT NOT NULL, fee TEXT NOT NULL, tax TEXT NOT NULL,
 currency TEXT NOT NULL CHECK(length(currency) BETWEEN 3 AND 12 AND currency NOT GLOB '*[^A-Z0-9]*'),
 trade_ms INTEGER NOT NULL CHECK(trade_ms BETWEEN 0 AND 253402300799999),
 settlement_ms INTEGER NOT NULL CHECK(settlement_ms BETWEEN trade_ms AND 253402300799999),
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN trade_ms AND 253402300799999),
 source TEXT NOT NULL CHECK(length(source) BETWEEN 1 AND 128), dedup_id TEXT NOT NULL CHECK(length(dedup_id) BETWEEN 1 AND 256), source_version TEXT NOT NULL CHECK(length(source_version) BETWEEN 1 AND 128),
 reverses TEXT, execution_json BLOB NOT NULL, execution_sha256 TEXT NOT NULL CHECK(length(execution_sha256)=64 AND execution_sha256 NOT GLOB '*[^0-9a-f]*'),
 UNIQUE(owner,account,source,dedup_id),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account),
 FOREIGN KEY(catalog,instrument) REFERENCES instruments(catalog,id),
 FOREIGN KEY(catalog,listing,listing_revision) REFERENCES listing_versions(catalog,listing,revision),
 FOREIGN KEY(reverses) REFERENCES trade_executions(id)
);
CREATE INDEX trade_executions_order ON trade_executions(owner,account,instrument,trade_ms,recorded_ms,id);
CREATE TRIGGER trade_executions_no_update BEFORE UPDATE ON trade_executions BEGIN SELECT RAISE(ABORT,'immutable trade execution'); END;
CREATE TRIGGER trade_executions_no_delete BEFORE DELETE ON trade_executions BEGIN SELECT RAISE(ABORT,'immutable trade execution'); END;
CREATE TRIGGER trade_executions_no_replace BEFORE INSERT ON trade_executions WHEN EXISTS(SELECT 1 FROM trade_executions WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable trade execution key'); END;
