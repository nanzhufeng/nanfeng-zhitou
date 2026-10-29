CREATE TABLE market_tool_notes (
 tool_id TEXT PRIMARY KEY,
 owner TEXT NOT NULL,
 revision INTEGER NOT NULL CHECK(revision > 0),
 updated_ms INTEGER NOT NULL CHECK(updated_ms >= 0),
 body_json BLOB NOT NULL,
 body_sha256 TEXT NOT NULL
);
