CREATE TABLE action_projection_cache (
 id TEXT PRIMARY KEY NOT NULL, owner TEXT NOT NULL, account TEXT NOT NULL,
 body_json BLOB NOT NULL, body_sha256 TEXT NOT NULL
);
