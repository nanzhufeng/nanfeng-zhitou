CREATE TABLE fund_nav_resolution_cache(
    catalog TEXT NOT NULL CHECK(length(catalog)=32),
    fund TEXT NOT NULL CHECK(length(fund)=32),
    currency TEXT NOT NULL CHECK(length(currency)=3),
    as_of_ms INTEGER NOT NULL CHECK(as_of_ms BETWEEN 0 AND 253402300799999),
    resolution_json BLOB NOT NULL,
    resolution_sha256 TEXT NOT NULL CHECK(length(resolution_sha256)=64),
    PRIMARY KEY(catalog,fund,currency,as_of_ms)
);
CREATE TRIGGER fund_nav_resolution_cache_no_delete
BEFORE DELETE ON fund_nav_resolution_cache
BEGIN SELECT RAISE(ABORT,'derivable fund nav resolution cache retained by replacement only'); END;
