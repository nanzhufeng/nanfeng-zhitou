CREATE TABLE position_projection_cache(
 owner TEXT NOT NULL, account TEXT NOT NULL, catalog TEXT NOT NULL, instrument TEXT NOT NULL, currency TEXT NOT NULL,
 as_of_ms INTEGER NOT NULL CHECK(as_of_ms BETWEEN 0 AND 253402300799999), input_fingerprint TEXT NOT NULL CHECK(length(input_fingerprint)=64 AND input_fingerprint NOT GLOB '*[^0-9a-f]*'), input_count INTEGER NOT NULL CHECK(input_count>=0), cost_basis_version TEXT NOT NULL,
 projection_json BLOB NOT NULL, projection_sha256 TEXT NOT NULL CHECK(length(projection_sha256)=64 AND projection_sha256 NOT GLOB '*[^0-9a-f]*'),
 PRIMARY KEY(owner,account,catalog,instrument,currency,as_of_ms),
 FOREIGN KEY(owner,account) REFERENCES cash_accounts(owner,account), FOREIGN KEY(catalog,instrument) REFERENCES instruments(catalog,id)
);
CREATE TRIGGER position_projection_cache_no_delete BEFORE DELETE ON position_projection_cache BEGIN SELECT RAISE(ABORT,'derivable projection cache retained by replacement only'); END;
