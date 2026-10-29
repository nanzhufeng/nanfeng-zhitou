CREATE TABLE trade_cash_effect_view_cache(
 owner TEXT NOT NULL, account TEXT NOT NULL, currency TEXT NOT NULL,
 as_of_ms INTEGER NOT NULL CHECK(as_of_ms BETWEEN 0 AND 253402300799999), opening_amount TEXT NOT NULL,
 trade_input_sha256 TEXT NOT NULL CHECK(length(trade_input_sha256)=64 AND trade_input_sha256 NOT GLOB '*[^0-9a-f]*'),
 cash_journal_sha256 TEXT NOT NULL CHECK(length(cash_journal_sha256)=64 AND cash_journal_sha256 NOT GLOB '*[^0-9a-f]*'), cash_journal_known_seq INTEGER NOT NULL CHECK(cash_journal_known_seq>=0),
 effect_json BLOB NOT NULL, effect_sha256 TEXT NOT NULL CHECK(length(effect_sha256)=64 AND effect_sha256 NOT GLOB '*[^0-9a-f]*'),
 PRIMARY KEY(owner,account,currency,as_of_ms,opening_amount),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account)
);
CREATE TRIGGER trade_cash_effect_view_cache_no_delete BEFORE DELETE ON trade_cash_effect_view_cache BEGIN SELECT RAISE(ABORT,'derivable cash effect view retained by replacement only'); END;
