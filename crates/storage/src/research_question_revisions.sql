CREATE TABLE research_question_revisions (
    id TEXT PRIMARY KEY,
    question_id TEXT NOT NULL REFERENCES research_questions(id),
    previous_id TEXT NOT NULL,
    revision_json BLOB NOT NULL,
    revision_sha256 TEXT NOT NULL CHECK(length(revision_sha256)=64),
    UNIQUE(question_id,previous_id)
);
CREATE TRIGGER research_question_revisions_no_update BEFORE UPDATE ON research_question_revisions
BEGIN SELECT RAISE(ABORT,'immutable research question revision'); END;
CREATE TRIGGER research_question_revisions_no_delete BEFORE DELETE ON research_question_revisions
BEGIN SELECT RAISE(ABORT,'immutable research question revision'); END;
CREATE TRIGGER research_question_revisions_no_replace BEFORE INSERT ON research_question_revisions
WHEN EXISTS(SELECT 1 FROM research_question_revisions WHERE id=NEW.id)
BEGIN SELECT RAISE(ABORT,'immutable research question revision'); END;
