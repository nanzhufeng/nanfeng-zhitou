-- New identity-finance-v1 catalogs only; migrations 1-5 reuse the shared workflow.
CREATE TABLE financial_identity(singleton INTEGER PRIMARY KEY CHECK(singleton=1), authority TEXT NOT NULL, principal TEXT NOT NULL, owner TEXT NOT NULL CHECK(owner=principal));
CREATE TRIGGER financial_identity_no_update BEFORE UPDATE ON financial_identity BEGIN SELECT RAISE(ABORT,'immutable identity'); END;
CREATE TRIGGER financial_identity_no_delete BEFORE DELETE ON financial_identity BEGIN SELECT RAISE(ABORT,'immutable identity'); END;
CREATE TRIGGER financial_identity_no_replace BEFORE INSERT ON financial_identity WHEN EXISTS(SELECT 1 FROM financial_identity) BEGIN SELECT RAISE(ABORT,'immutable identity'); END;
