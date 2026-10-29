CREATE TABLE liability_history_events(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 owner TEXT NOT NULL, account TEXT NOT NULL, currency TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),
 action_kind TEXT NOT NULL CHECK(action_kind IN ('declare','revise','withdraw')),
 flat_effective_ms INTEGER, flat_order INTEGER, order_domain TEXT, target TEXT UNIQUE,
 event_json BLOB NOT NULL,
 event_sha256 TEXT NOT NULL CHECK(length(event_sha256)=64 AND event_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account),
 CHECK(
  (action_kind='declare' AND flat_effective_ms IS NOT NULL AND flat_order IS NOT NULL AND order_domain IS NOT NULL AND target IS NULL)
  OR
  (action_kind='revise' AND flat_effective_ms IS NOT NULL AND flat_order IS NOT NULL AND order_domain IS NOT NULL AND target IS NOT NULL)
  OR
  (action_kind='withdraw' AND flat_effective_ms IS NULL AND flat_order IS NULL AND order_domain IS NULL AND target IS NOT NULL)
 )
);
CREATE INDEX liability_history_scope_order ON liability_history_events(owner,account,currency,recorded_ms,id);
CREATE TRIGGER liability_history_no_update BEFORE UPDATE ON liability_history_events BEGIN SELECT RAISE(ABORT,'immutable liability history event'); END;
CREATE TRIGGER liability_history_no_delete BEFORE DELETE ON liability_history_events BEGIN SELECT RAISE(ABORT,'immutable liability history event'); END;
CREATE TRIGGER liability_history_no_replace BEFORE INSERT ON liability_history_events WHEN EXISTS(SELECT 1 FROM liability_history_events WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable liability history event key'); END;
