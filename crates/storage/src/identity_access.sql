-- Local identity binding and audit only. No password, OAuth token, recovery
-- code, email address, or live session credential is persisted here.
CREATE TABLE auth_principals(
  id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
  adapter TEXT NOT NULL CHECK(length(adapter) BETWEEN 1 AND 64 AND adapter NOT GLOB '*[^a-z0-9-]*'),
  created_ms INTEGER NOT NULL CHECK(created_ms BETWEEN 0 AND 253402300799999)
);
CREATE TABLE auth_owner_bindings(
  owner TEXT PRIMARY KEY CHECK(length(owner)=32 AND owner NOT GLOB '*[^0-9a-f]*'),
  principal TEXT NOT NULL UNIQUE REFERENCES auth_principals(id),
  registered_ms INTEGER NOT NULL CHECK(registered_ms BETWEEN 0 AND 253402300799999)
);
CREATE TABLE auth_principal_states(
  principal TEXT NOT NULL REFERENCES auth_principals(id),
  revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 4294967295),
  state TEXT NOT NULL CHECK(state IN ('active','revoked')),
  changed_ms INTEGER NOT NULL CHECK(changed_ms BETWEEN 0 AND 253402300799999),
  PRIMARY KEY(principal,revision)
);
CREATE TABLE auth_access_records(
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  owner TEXT NOT NULL,
  principal TEXT NOT NULL,
  action TEXT NOT NULL CHECK(action IN ('bound','authenticated','signed_out','revoked')),
  session_reference TEXT CHECK(session_reference IS NULL OR (length(session_reference)=32 AND session_reference NOT GLOB '*[^0-9a-f]*')),
  recorded_ms INTEGER NOT NULL CHECK(recorded_ms BETWEEN 0 AND 253402300799999)
);

CREATE TRIGGER auth_principal_state_transition BEFORE INSERT ON auth_principal_states
WHEN NOT (
  (NEW.revision=1 AND NEW.state='active' AND EXISTS(SELECT 1 FROM auth_principals p WHERE p.id=NEW.principal AND NEW.changed_ms>=p.created_ms))
  OR
  (NEW.revision=2 AND NEW.state='revoked' AND EXISTS(SELECT 1 FROM auth_principal_states p WHERE p.principal=NEW.principal AND p.revision=1 AND p.state='active' AND NEW.changed_ms>=p.changed_ms))
) BEGIN SELECT RAISE(ABORT,'invalid immutable principal transition'); END;
CREATE TRIGGER auth_access_binding BEFORE INSERT ON auth_access_records
WHEN NOT EXISTS(SELECT 1 FROM auth_owner_bindings b WHERE b.owner=NEW.owner AND b.principal=NEW.principal)
BEGIN SELECT RAISE(ABORT,'identity owner binding required'); END;
CREATE TRIGGER auth_access_shape BEFORE INSERT ON auth_access_records
WHEN (NEW.action IN ('bound','revoked') AND NEW.session_reference IS NOT NULL)
  OR (NEW.action IN ('authenticated','signed_out') AND NEW.session_reference IS NULL)
BEGIN SELECT RAISE(ABORT,'invalid identity audit shape'); END;
CREATE TRIGGER auth_access_authentication BEFORE INSERT ON auth_access_records
WHEN NEW.action='authenticated' AND NOT EXISTS(SELECT 1 FROM auth_principal_states s WHERE s.principal=NEW.principal AND s.revision=(SELECT MAX(revision) FROM auth_principal_states WHERE principal=NEW.principal) AND s.state='active')
BEGIN SELECT RAISE(ABORT,'revoked principal cannot authenticate'); END;
CREATE TRIGGER auth_access_bound BEFORE INSERT ON auth_access_records
WHEN NEW.action='bound' AND NOT EXISTS(SELECT 1 FROM auth_principals p WHERE p.id=NEW.principal AND NEW.recorded_ms>=p.created_ms)
BEGIN SELECT RAISE(ABORT,'invalid identity registration audit'); END;
CREATE TRIGGER auth_access_revoked BEFORE INSERT ON auth_access_records
WHEN NEW.action='revoked' AND NOT EXISTS(SELECT 1 FROM auth_principal_states s WHERE s.principal=NEW.principal AND s.revision=2 AND s.state='revoked' AND NEW.recorded_ms>=s.changed_ms)
BEGIN SELECT RAISE(ABORT,'invalid identity revocation audit'); END;

CREATE TRIGGER auth_principals_no_update BEFORE UPDATE ON auth_principals BEGIN SELECT RAISE(ABORT,'immutable identity principal'); END;
CREATE TRIGGER auth_principals_no_delete BEFORE DELETE ON auth_principals BEGIN SELECT RAISE(ABORT,'immutable identity principal'); END;
CREATE TRIGGER auth_principals_no_replace BEFORE INSERT ON auth_principals WHEN EXISTS(SELECT 1 FROM auth_principals WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable identity key'); END;
CREATE TRIGGER auth_owner_bindings_no_update BEFORE UPDATE ON auth_owner_bindings BEGIN SELECT RAISE(ABORT,'immutable identity binding'); END;
CREATE TRIGGER auth_owner_bindings_no_delete BEFORE DELETE ON auth_owner_bindings BEGIN SELECT RAISE(ABORT,'immutable identity binding'); END;
CREATE TRIGGER auth_owner_bindings_no_replace BEFORE INSERT ON auth_owner_bindings WHEN EXISTS(SELECT 1 FROM auth_owner_bindings WHERE owner=NEW.owner) OR EXISTS(SELECT 1 FROM auth_owner_bindings WHERE principal=NEW.principal) BEGIN SELECT RAISE(ABORT,'immutable identity binding'); END;
CREATE TRIGGER auth_principal_states_no_update BEFORE UPDATE ON auth_principal_states BEGIN SELECT RAISE(ABORT,'immutable identity state'); END;
CREATE TRIGGER auth_principal_states_no_delete BEFORE DELETE ON auth_principal_states BEGIN SELECT RAISE(ABORT,'immutable identity state'); END;
CREATE TRIGGER auth_principal_states_no_replace BEFORE INSERT ON auth_principal_states WHEN EXISTS(SELECT 1 FROM auth_principal_states WHERE principal=NEW.principal AND revision=NEW.revision) BEGIN SELECT RAISE(ABORT,'immutable identity state'); END;
CREATE TRIGGER auth_access_records_no_update BEFORE UPDATE ON auth_access_records BEGIN SELECT RAISE(ABORT,'immutable identity audit'); END;
CREATE TRIGGER auth_access_records_no_delete BEFORE DELETE ON auth_access_records BEGIN SELECT RAISE(ABORT,'immutable identity audit'); END;
CREATE TRIGGER auth_access_records_no_replace BEFORE INSERT ON auth_access_records WHEN EXISTS(SELECT 1 FROM auth_access_records WHERE seq=NEW.seq) BEGIN SELECT RAISE(ABORT,'immutable identity audit'); END;
