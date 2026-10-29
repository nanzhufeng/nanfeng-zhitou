CREATE TABLE liability_events(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 owner TEXT NOT NULL, account TEXT NOT NULL, currency TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),
 action_kind TEXT NOT NULL CHECK(action_kind IN ('record','reverse')),
 effective_ms INTEGER, business_order INTEGER, order_domain TEXT, amount TEXT, target TEXT UNIQUE,
 event_json BLOB NOT NULL,
 event_sha256 TEXT NOT NULL CHECK(length(event_sha256)=64 AND event_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account),
 CHECK(
  (action_kind='record' AND effective_ms IS NOT NULL AND business_order IS NOT NULL AND order_domain IS NOT NULL AND amount IS NOT NULL AND target IS NULL)
  OR
  (action_kind='reverse' AND effective_ms IS NULL AND business_order IS NULL AND order_domain IS NULL AND amount IS NULL AND target IS NOT NULL)
 )
);
CREATE INDEX liability_events_scope_order ON liability_events(owner,account,currency,recorded_ms,id);
CREATE TRIGGER liability_events_no_update BEFORE UPDATE ON liability_events BEGIN SELECT RAISE(ABORT,'immutable liability event'); END;
CREATE TRIGGER liability_events_no_delete BEFORE DELETE ON liability_events BEGIN SELECT RAISE(ABORT,'immutable liability event'); END;
CREATE TRIGGER liability_events_no_replace BEFORE INSERT ON liability_events WHEN EXISTS(SELECT 1 FROM liability_events WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable liability event key'); END;
