CREATE TABLE liability_cash_binding_events(
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 owner TEXT NOT NULL, account TEXT NOT NULL, currency TEXT NOT NULL,
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999),
 action_kind TEXT NOT NULL CHECK(action_kind IN ('pair','revoke')),
 liability_event TEXT, cash_root TEXT, target TEXT UNIQUE,
 event_json BLOB NOT NULL,
 event_sha256 TEXT NOT NULL CHECK(length(event_sha256)=64 AND event_sha256 NOT GLOB '*[^0-9a-f]*'),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account),
 FOREIGN KEY(liability_event) REFERENCES liability_events(id),
 FOREIGN KEY(owner,account,cash_root) REFERENCES cash_events(owner,account,id),
 CHECK(
  (action_kind='pair' AND liability_event IS NOT NULL AND cash_root IS NOT NULL AND target IS NULL)
  OR
  (action_kind='revoke' AND liability_event IS NULL AND cash_root IS NULL AND target IS NOT NULL)
 )
);
CREATE INDEX liability_cash_binding_scope_order ON liability_cash_binding_events(owner,account,currency,recorded_ms,id);
CREATE TRIGGER liability_cash_binding_no_update BEFORE UPDATE ON liability_cash_binding_events BEGIN SELECT RAISE(ABORT,'immutable liability cash binding'); END;
CREATE TRIGGER liability_cash_binding_no_delete BEFORE DELETE ON liability_cash_binding_events BEGIN SELECT RAISE(ABORT,'immutable liability cash binding'); END;
CREATE TRIGGER liability_cash_binding_no_replace BEFORE INSERT ON liability_cash_binding_events WHEN EXISTS(SELECT 1 FROM liability_cash_binding_events WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable liability cash binding key'); END;
