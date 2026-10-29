CREATE TABLE fund_orders(
    id TEXT PRIMARY KEY NOT NULL CHECK(length(id)=32),
    owner TEXT NOT NULL CHECK(length(owner)=32),
    account TEXT NOT NULL CHECK(length(account)=32),
    source TEXT NOT NULL,
    source_dedup TEXT NOT NULL,
    reverses TEXT CHECK(reverses IS NULL OR length(reverses)=32),
    order_json BLOB NOT NULL,
    order_sha256 TEXT NOT NULL CHECK(length(order_sha256)=64),
    UNIQUE(owner,account,source,source_dedup),
    FOREIGN KEY(reverses) REFERENCES fund_orders(id)
);
CREATE TABLE fund_order_confirmations(
    id TEXT PRIMARY KEY NOT NULL CHECK(length(id)=32),
    order_id TEXT NOT NULL UNIQUE CHECK(length(order_id)=32),
    confirmation_json BLOB NOT NULL,
    confirmation_sha256 TEXT NOT NULL CHECK(length(confirmation_sha256)=64),
    FOREIGN KEY(order_id) REFERENCES fund_orders(id)
);
CREATE TRIGGER fund_orders_no_update BEFORE UPDATE ON fund_orders
BEGIN SELECT RAISE(ABORT,'immutable fund order'); END;
CREATE TRIGGER fund_orders_no_delete BEFORE DELETE ON fund_orders
BEGIN SELECT RAISE(ABORT,'immutable fund order'); END;
CREATE TRIGGER fund_orders_no_replace BEFORE INSERT ON fund_orders
WHEN EXISTS(SELECT 1 FROM fund_orders WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable fund order'); END;
CREATE TRIGGER fund_order_confirmations_no_update BEFORE UPDATE ON fund_order_confirmations
BEGIN SELECT RAISE(ABORT,'immutable fund confirmation'); END;
CREATE TRIGGER fund_order_confirmations_no_delete BEFORE DELETE ON fund_order_confirmations
BEGIN SELECT RAISE(ABORT,'immutable fund confirmation'); END;
CREATE TRIGGER fund_order_confirmations_no_replace BEFORE INSERT ON fund_order_confirmations
WHEN EXISTS(SELECT 1 FROM fund_order_confirmations WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable fund confirmation'); END;