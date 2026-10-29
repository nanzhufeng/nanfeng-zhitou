CREATE TABLE fund_cash_effect_view_cache(
 cutoff_ms INTEGER PRIMARY KEY NOT NULL CHECK(cutoff_ms BETWEEN 0 AND 253402300799999),
 effect_json BLOB NOT NULL,
 effect_sha256 TEXT NOT NULL CHECK(length(effect_sha256)=64)
);
CREATE TRIGGER fund_cash_effect_view_cache_no_delete BEFORE DELETE ON fund_cash_effect_view_cache
BEGIN SELECT RAISE(ABORT,'derivable fund cash effect retained by replacement only'); END;