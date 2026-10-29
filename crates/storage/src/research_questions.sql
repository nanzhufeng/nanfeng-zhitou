CREATE TABLE research_questions (
    id TEXT PRIMARY KEY,
    owner TEXT NOT NULL,
    catalog TEXT NOT NULL REFERENCES security_catalogs(id),
    entity TEXT NOT NULL,
    body TEXT NOT NULL,
    source_fact_id TEXT REFERENCES research_facts(id),
    created_ms INTEGER NOT NULL,
    question_sha256 TEXT NOT NULL CHECK(length(question_sha256)=64)
);
CREATE INDEX research_questions_scope ON research_questions(owner,catalog,entity,created_ms,id);
CREATE TRIGGER research_questions_no_update BEFORE UPDATE ON research_questions
BEGIN SELECT RAISE(ABORT,'immutable research question'); END;
CREATE TRIGGER research_questions_no_delete BEFORE DELETE ON research_questions
BEGIN SELECT RAISE(ABORT,'immutable research question'); END;
CREATE TRIGGER research_questions_no_replace BEFORE INSERT ON research_questions
WHEN EXISTS(SELECT 1 FROM research_questions WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable research question'); END;
