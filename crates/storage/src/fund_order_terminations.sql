CREATE TABLE fund_order_terminations(
 id TEXT PRIMARY KEY NOT NULL CHECK(length(id)=32),
 order_id TEXT NOT NULL UNIQUE REFERENCES fund_orders(id),
 owner TEXT NOT NULL,source TEXT NOT NULL,source_ref TEXT NOT NULL,
 body BLOB NOT NULL,sha256 TEXT NOT NULL CHECK(length(sha256)=64),
 UNIQUE(owner,order_id,source,source_ref)
);
CREATE TRIGGER fund_termination_no_update BEFORE UPDATE ON fund_order_terminations BEGIN SELECT RAISE(ABORT,'immutable fund termination'); END;
CREATE TRIGGER fund_termination_no_delete BEFORE DELETE ON fund_order_terminations BEGIN SELECT RAISE(ABORT,'immutable fund termination'); END;
CREATE TRIGGER fund_termination_no_replace BEFORE INSERT ON fund_order_terminations WHEN EXISTS(SELECT 1 FROM fund_order_terminations WHERE id=NEW.id OR order_id=NEW.order_id) BEGIN SELECT RAISE(ABORT,'immutable fund termination'); END;
CREATE TRIGGER fund_termination_no_confirmed BEFORE INSERT ON fund_order_terminations WHEN EXISTS(SELECT 1 FROM fund_order_confirmations WHERE order_id=NEW.order_id) BEGIN SELECT RAISE(ABORT,'confirmed order cannot terminate'); END;
CREATE TRIGGER fund_confirmation_no_terminated BEFORE INSERT ON fund_order_confirmations WHEN EXISTS(SELECT 1 FROM fund_order_terminations WHERE order_id=NEW.order_id) BEGIN SELECT RAISE(ABORT,'terminated order cannot confirm'); END;
