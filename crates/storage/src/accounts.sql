-- Explicit second migration for a NEW, EMPTY isolated cash catalog only.
-- Legacy string contexts require a future, explicitly reviewed mapping.
CREATE TABLE __nf_registry_guard(n INTEGER NOT NULL CHECK(n=0));
INSERT INTO __nf_registry_guard SELECT (SELECT COUNT(*) FROM cash_accounts)+(SELECT COUNT(*) FROM cash_commands)+(SELECT COUNT(*) FROM cash_events)+(SELECT COUNT(*) FROM cash_heads);
DROP TABLE __nf_registry_guard;
DROP TABLE cash_accounts;
CREATE TABLE currency_registry (
 owner TEXT NOT NULL CHECK(length(owner)=32 AND owner NOT GLOB '*[^0-9a-f]*'),
 code TEXT NOT NULL CHECK(length(code) BETWEEN 3 AND 12 AND code NOT GLOB '*[^A-Z0-9]*'),
 minor_unit INTEGER NOT NULL CHECK(minor_unit BETWEEN 0 AND 28),
 enabled INTEGER NOT NULL CHECK(enabled IN (0,1)),
 revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 4294967295),
 changed_ms INTEGER NOT NULL CHECK(changed_ms BETWEEN 0 AND 253402300799999),
 PRIMARY KEY(owner,code)
);
CREATE TABLE currency_history (
 owner TEXT NOT NULL,code TEXT NOT NULL,minor_unit INTEGER NOT NULL,enabled INTEGER NOT NULL,
 revision INTEGER NOT NULL,changed_ms INTEGER NOT NULL,
 PRIMARY KEY(owner,code,revision),FOREIGN KEY(owner,code) REFERENCES currency_registry(owner,code)
);
CREATE TABLE cash_accounts (
 owner TEXT NOT NULL CHECK(length(owner)=32 AND owner NOT GLOB '*[^0-9a-f]*'),
 account TEXT NOT NULL CHECK(length(account)=32 AND account NOT GLOB '*[^0-9a-f]*'),
 currency TEXT NOT NULL,state TEXT NOT NULL CHECK(state IN ('draft','active','closed')),
 revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 4294967295),
 currency_revision INTEGER NOT NULL CHECK(currency_revision BETWEEN 1 AND 4294967295),
 changed_ms INTEGER NOT NULL CHECK(changed_ms BETWEEN 0 AND 253402300799999),
 PRIMARY KEY(owner,account),FOREIGN KEY(owner,currency) REFERENCES currency_registry(owner,code),
 FOREIGN KEY(owner,currency,currency_revision) REFERENCES currency_history(owner,code,revision)
);
CREATE TABLE account_history (
 owner TEXT NOT NULL,account TEXT NOT NULL,currency TEXT NOT NULL,state TEXT NOT NULL,
 revision INTEGER NOT NULL,currency_revision INTEGER NOT NULL,changed_ms INTEGER NOT NULL,
 PRIMARY KEY(owner,account,revision),FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account),
 FOREIGN KEY(owner,currency,currency_revision) REFERENCES currency_history(owner,code,revision)
);
ALTER TABLE cash_events ADD COLUMN account_revision INTEGER;
ALTER TABLE cash_events ADD COLUMN currency_revision INTEGER;

CREATE TRIGGER currency_insert BEFORE INSERT ON currency_registry
 WHEN NEW.revision<>1 OR NEW.enabled<>0 OR EXISTS(SELECT 1 FROM currency_registry WHERE owner=NEW.owner AND code=NEW.code)
 BEGIN SELECT RAISE(ABORT,'invalid currency registration'); END;
CREATE TRIGGER currency_update BEFORE UPDATE ON currency_registry
 WHEN NEW.owner<>OLD.owner OR NEW.code<>OLD.code OR NEW.minor_unit<>OLD.minor_unit OR NEW.revision<>OLD.revision+1 OR NEW.enabled=OLD.enabled
 BEGIN SELECT RAISE(ABORT,'invalid currency transition'); END;
CREATE TRIGGER currency_no_delete BEFORE DELETE ON currency_registry BEGIN SELECT RAISE(ABORT,'currency history retained'); END;
CREATE TRIGGER currency_insert_history AFTER INSERT ON currency_registry BEGIN
 INSERT INTO currency_history VALUES(NEW.owner,NEW.code,NEW.minor_unit,NEW.enabled,NEW.revision,NEW.changed_ms); END;
CREATE TRIGGER currency_update_history AFTER UPDATE ON currency_registry BEGIN
 INSERT INTO currency_history VALUES(NEW.owner,NEW.code,NEW.minor_unit,NEW.enabled,NEW.revision,NEW.changed_ms); END;
CREATE TRIGGER currency_history_no_update BEFORE UPDATE ON currency_history BEGIN SELECT RAISE(ABORT,'immutable currency history'); END;
CREATE TRIGGER currency_history_no_delete BEFORE DELETE ON currency_history BEGIN SELECT RAISE(ABORT,'immutable currency history'); END;
CREATE TRIGGER currency_history_insert BEFORE INSERT ON currency_history
 WHEN EXISTS(SELECT 1 FROM currency_history WHERE owner=NEW.owner AND code=NEW.code AND revision=NEW.revision)
 OR NOT EXISTS(SELECT 1 FROM currency_registry WHERE owner=NEW.owner AND code=NEW.code AND minor_unit=NEW.minor_unit AND enabled=NEW.enabled AND revision=NEW.revision AND changed_ms=NEW.changed_ms)
 BEGIN SELECT RAISE(ABORT,'invalid currency history'); END;

CREATE TRIGGER account_insert BEFORE INSERT ON cash_accounts
 WHEN NEW.state<>'draft' OR NEW.revision<>1 OR EXISTS(SELECT 1 FROM cash_accounts WHERE owner=NEW.owner AND account=NEW.account)
 OR NOT EXISTS(SELECT 1 FROM currency_registry WHERE owner=NEW.owner AND code=NEW.currency AND enabled=1 AND revision=NEW.currency_revision)
 BEGIN SELECT RAISE(ABORT,'invalid account opening'); END;
CREATE TRIGGER account_update BEFORE UPDATE ON cash_accounts
 WHEN NEW.owner<>OLD.owner OR NEW.account<>OLD.account OR NEW.currency<>OLD.currency OR NEW.revision<>OLD.revision+1
 OR NOT ((OLD.state='draft' AND NEW.state IN ('active','closed')) OR (OLD.state='active' AND NEW.state='closed'))
 OR NOT EXISTS(SELECT 1 FROM currency_registry WHERE owner=NEW.owner AND code=NEW.currency AND revision=NEW.currency_revision AND (NEW.state='closed' OR enabled=1))
 BEGIN SELECT RAISE(ABORT,'invalid account transition'); END;
CREATE TRIGGER account_no_delete BEFORE DELETE ON cash_accounts BEGIN SELECT RAISE(ABORT,'account history retained'); END;
CREATE TRIGGER account_insert_history AFTER INSERT ON cash_accounts BEGIN
 INSERT INTO account_history VALUES(NEW.owner,NEW.account,NEW.currency,NEW.state,NEW.revision,NEW.currency_revision,NEW.changed_ms); END;
CREATE TRIGGER account_update_history AFTER UPDATE ON cash_accounts BEGIN
 INSERT INTO account_history VALUES(NEW.owner,NEW.account,NEW.currency,NEW.state,NEW.revision,NEW.currency_revision,NEW.changed_ms); END;
CREATE TRIGGER account_history_no_update BEFORE UPDATE ON account_history BEGIN SELECT RAISE(ABORT,'immutable account history'); END;
CREATE TRIGGER account_history_no_delete BEFORE DELETE ON account_history BEGIN SELECT RAISE(ABORT,'immutable account history'); END;
CREATE TRIGGER account_history_insert BEFORE INSERT ON account_history
 WHEN EXISTS(SELECT 1 FROM account_history WHERE owner=NEW.owner AND account=NEW.account AND revision=NEW.revision)
 OR NOT EXISTS(SELECT 1 FROM cash_accounts WHERE owner=NEW.owner AND account=NEW.account AND currency=NEW.currency AND state=NEW.state AND revision=NEW.revision AND currency_revision=NEW.currency_revision AND changed_ms=NEW.changed_ms)
 BEGIN SELECT RAISE(ABORT,'invalid account history'); END;

CREATE TRIGGER cash_command_registry_gate BEFORE INSERT ON cash_commands
 WHEN NOT EXISTS(SELECT 1 FROM cash_accounts a JOIN currency_registry c ON c.owner=a.owner AND c.code=a.currency WHERE a.owner=NEW.owner AND a.account=NEW.account AND a.state='active' AND c.enabled=1)
 BEGIN SELECT RAISE(ABORT,'inactive cash context'); END;
CREATE TRIGGER cash_event_registry_gate BEFORE INSERT ON cash_events
 WHEN NOT EXISTS(SELECT 1 FROM cash_accounts a JOIN currency_registry c ON c.owner=a.owner AND c.code=a.currency WHERE a.owner=NEW.owner AND a.account=NEW.account AND a.state='active' AND c.enabled=1 AND a.revision=NEW.account_revision AND c.revision=NEW.currency_revision AND (NEW.currency IS NULL OR NEW.currency=a.currency))
 BEGIN SELECT RAISE(ABORT,'invalid cash context version'); END;
