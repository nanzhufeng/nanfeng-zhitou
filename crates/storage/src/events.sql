-- An explicit migration fragment, not attached to any existing app catalog.
CREATE TABLE cash_accounts (
 owner TEXT NOT NULL, account TEXT NOT NULL, currency TEXT NOT NULL,
 PRIMARY KEY(owner,account)
);
CREATE TABLE cash_commands (
 owner TEXT NOT NULL, account TEXT NOT NULL, id TEXT NOT NULL,
 command BLOB NOT NULL, receipt BLOB NOT NULL,
 PRIMARY KEY(owner,account,id),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account)
);
CREATE TABLE cash_events (
 seq INTEGER PRIMARY KEY CHECK(seq>0),
 owner TEXT NOT NULL, account TEXT NOT NULL, id TEXT NOT NULL UNIQUE,
 command_id TEXT NOT NULL, root TEXT NOT NULL,
 root_source TEXT NOT NULL, root_key TEXT NOT NULL,
 revision INTEGER NOT NULL CHECK(revision>0),
 source TEXT NOT NULL, natural_key TEXT NOT NULL, source_version TEXT NOT NULL,
 target TEXT, amount TEXT, currency TEXT, effective_ms INTEGER,
 business_order INTEGER, order_domain TEXT,
 recorded_ms INTEGER NOT NULL CHECK(recorded_ms>=0),
 payload BLOB NOT NULL, payload_sha BLOB NOT NULL CHECK(length(payload_sha)=32),
 UNIQUE(owner,account,id),
 UNIQUE(owner,account,source,natural_key,source_version),
 UNIQUE(owner,account,root,revision),
 UNIQUE(owner,account,target),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account),
 FOREIGN KEY(owner,account,command_id) REFERENCES cash_commands(owner,account,id),
 FOREIGN KEY(owner,account,target) REFERENCES cash_events(owner,account,id),
 FOREIGN KEY(owner,account,root) REFERENCES cash_events(owner,account,id),
 CHECK((revision=1 AND target IS NULL AND root=id) OR (revision>1 AND target IS NOT NULL)),
 CHECK((amount IS NULL AND currency IS NULL AND effective_ms IS NULL AND business_order IS NULL AND order_domain IS NULL AND target IS NOT NULL)
 OR (typeof(amount)='text' AND currency IS NOT NULL AND effective_ms>=0 AND business_order>0 AND order_domain IS NOT NULL))
);
CREATE UNIQUE INDEX cash_root_natural_key ON cash_events(owner,account,root_source,root_key) WHERE revision=1;
-- INSERT OR REPLACE can bypass DELETE triggers unless recursive triggers are on.
-- Refuse every immutable-key collision before SQLite conflict resolution.
CREATE TRIGGER cash_events_no_replace BEFORE INSERT ON cash_events
 WHEN NEW.seq <= COALESCE((SELECT MAX(seq) FROM cash_events),0) OR EXISTS (
 SELECT 1 FROM cash_events e WHERE e.id=NEW.id OR (e.owner=NEW.owner AND e.account=NEW.account AND (
 (e.source=NEW.source AND e.natural_key=NEW.natural_key AND e.source_version=NEW.source_version)
 OR (e.root=NEW.root AND e.revision=NEW.revision)
 OR (NEW.target IS NOT NULL AND e.target=NEW.target)
 OR (NEW.revision=1 AND e.revision=1 AND e.root_source=NEW.root_source AND e.root_key=NEW.root_key))))
 BEGIN SELECT RAISE(ABORT,'immutable cash key'); END;
CREATE TRIGGER cash_commands_no_replace BEFORE INSERT ON cash_commands
 WHEN EXISTS(SELECT 1 FROM cash_commands WHERE owner=NEW.owner AND account=NEW.account AND id=NEW.id)
 BEGIN SELECT RAISE(ABORT,'immutable command key'); END;
CREATE TRIGGER cash_accounts_no_replace BEFORE INSERT ON cash_accounts
 WHEN EXISTS(SELECT 1 FROM cash_accounts WHERE owner=NEW.owner AND account=NEW.account AND currency<>NEW.currency)
 BEGIN SELECT RAISE(ABORT,'immutable account currency'); END;
CREATE TRIGGER cash_events_valid_parent BEFORE INSERT ON cash_events
 WHEN NEW.target IS NOT NULL AND NOT EXISTS (
 SELECT 1 FROM cash_events p WHERE p.owner=NEW.owner AND p.account=NEW.account AND p.id=NEW.target
 AND p.amount IS NOT NULL AND p.root=NEW.root AND p.root_source=NEW.root_source AND p.root_key=NEW.root_key
 AND p.revision+1=NEW.revision AND p.seq<NEW.seq
 AND NOT EXISTS(SELECT 1 FROM cash_events child WHERE child.owner=p.owner AND child.account=p.account AND child.target=p.id))
 BEGIN SELECT RAISE(ABORT,'invalid cash parent'); END;
CREATE TABLE cash_heads (
 owner TEXT NOT NULL, account TEXT NOT NULL, root TEXT NOT NULL, id TEXT NOT NULL,
 effective_ms INTEGER, business_order INTEGER, order_domain TEXT,
 PRIMARY KEY(owner,account,root),
 UNIQUE(owner,account,effective_ms,business_order),
 FOREIGN KEY(owner,account,id) REFERENCES cash_events(owner,account,id)
);
CREATE TRIGGER cash_events_no_update BEFORE UPDATE ON cash_events BEGIN SELECT RAISE(ABORT,'immutable cash event'); END;
CREATE TRIGGER cash_events_no_delete BEFORE DELETE ON cash_events BEGIN SELECT RAISE(ABORT,'immutable cash event'); END;
CREATE TRIGGER cash_commands_no_update BEFORE UPDATE ON cash_commands BEGIN SELECT RAISE(ABORT,'immutable cash command'); END;
CREATE TRIGGER cash_commands_no_delete BEFORE DELETE ON cash_commands BEGIN SELECT RAISE(ABORT,'immutable cash command'); END;
CREATE TRIGGER cash_accounts_no_update BEFORE UPDATE ON cash_accounts BEGIN SELECT RAISE(ABORT,'immutable cash context'); END;
CREATE TRIGGER cash_accounts_no_delete BEFORE DELETE ON cash_accounts BEGIN SELECT RAISE(ABORT,'immutable cash context'); END;
CREATE TRIGGER cash_heads_order BEFORE INSERT ON cash_heads
 WHEN NEW.effective_ms IS NOT NULL AND EXISTS(SELECT 1 FROM cash_heads WHERE owner=NEW.owner AND account=NEW.account AND effective_ms=NEW.effective_ms AND order_domain<>NEW.order_domain)
 BEGIN SELECT RAISE(ABORT,'ambiguous order domain'); END;
