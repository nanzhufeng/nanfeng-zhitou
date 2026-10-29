CREATE TABLE ai_workflow_report_cache (
    task_id TEXT PRIMARY KEY NOT NULL,
    report_json BLOB NOT NULL,report_sha256 TEXT NOT NULL CHECK(length(report_sha256)=64)
);
