CREATE TABLE local_sync_config(singleton INTEGER PRIMARY KEY CHECK(singleton=1),owner TEXT NOT NULL,group_id TEXT NOT NULL,device TEXT NOT NULL,peer TEXT NOT NULL,source_json BLOB NOT NULL,secret BLOB NOT NULL CHECK(length(secret)=32));
CREATE TABLE local_sync_ops(seq INTEGER PRIMARY KEY AUTOINCREMENT,id TEXT NOT NULL UNIQUE,operation_json BLOB NOT NULL,envelope_json BLOB NOT NULL);
CREATE TABLE local_sync_cursor(singleton INTEGER PRIMARY KEY CHECK(singleton=1),position INTEGER NOT NULL CHECK(position>=0));
INSERT INTO local_sync_cursor VALUES(1,0);
