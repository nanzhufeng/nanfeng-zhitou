CREATE TABLE fund_position_projection_cache(
    owner TEXT NOT NULL CHECK(length(owner)=32),
    account TEXT NOT NULL CHECK(length(account)=32),
    catalog TEXT NOT NULL CHECK(length(catalog)=32),
    fund TEXT NOT NULL CHECK(length(fund)=32),
    as_of_ms INTEGER NOT NULL CHECK(as_of_ms BETWEEN 0 AND 253402300799999),
    projection_json BLOB NOT NULL,
    projection_sha256 TEXT NOT NULL CHECK(length(projection_sha256)=64),
    PRIMARY KEY(owner,account,catalog,fund,as_of_ms)
);
CREATE TRIGGER fund_position_projection_cache_no_delete
BEFORE DELETE ON fund_position_projection_cache
BEGIN SELECT RAISE(ABORT,'derivable fund projection cache retained by replacement only'); END;