CREATE TABLE fund_settlement_receipts_v2(id TEXT PRIMARY KEY NOT NULL,owner TEXT NOT NULL,order_id TEXT NOT NULL REFERENCES fund_orders(id),confirmation_id TEXT NOT NULL REFERENCES fund_order_confirmations(id),source TEXT NOT NULL,source_ref TEXT NOT NULL,cash_event_id TEXT NOT NULL UNIQUE REFERENCES cash_events(id),body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(owner,source,source_ref));
INSERT INTO fund_settlement_receipts_v2(rowid,id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) SELECT rowid,id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256 FROM fund_settlement_receipts ORDER BY rowid;
DROP TABLE fund_settlement_receipts;
ALTER TABLE fund_settlement_receipts_v2 RENAME TO fund_settlement_receipts;
CREATE TRIGGER fund_settlement_receipts_no_replace BEFORE INSERT ON fund_settlement_receipts WHEN EXISTS(SELECT 1 FROM fund_settlement_receipts WHERE id=NEW.id OR cash_event_id=NEW.cash_event_id OR (owner=NEW.owner AND source=NEW.source AND source_ref=NEW.source_ref)) BEGIN SELECT RAISE(ABORT,'immutable settlement binding');END;
CREATE TRIGGER fund_settlement_receipts_no_update BEFORE UPDATE ON fund_settlement_receipts BEGIN SELECT RAISE(ABORT,'immutable settlement');END;
CREATE TRIGGER fund_settlement_receipts_no_delete BEFORE DELETE ON fund_settlement_receipts BEGIN SELECT RAISE(ABORT,'immutable settlement');END;
