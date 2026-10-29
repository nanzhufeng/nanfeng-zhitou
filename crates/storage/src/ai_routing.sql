-- Frozen planning metadata only: no key, endpoint URL, prompt body, evidence body or provider request.
CREATE TABLE ai_frozen_plans(id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'), plan_json BLOB NOT NULL, plan_sha256 TEXT NOT NULL CHECK(length(plan_sha256)=64 AND plan_sha256 NOT GLOB '*[^0-9a-f]*'), created_ms INTEGER NOT NULL CHECK(created_ms BETWEEN 0 AND 253402300799999));
CREATE TRIGGER ai_frozen_plans_no_update BEFORE UPDATE ON ai_frozen_plans BEGIN SELECT RAISE(ABORT,'immutable AI plan'); END;
CREATE TRIGGER ai_frozen_plans_no_delete BEFORE DELETE ON ai_frozen_plans BEGIN SELECT RAISE(ABORT,'immutable AI plan'); END;
CREATE TRIGGER ai_frozen_plans_no_replace BEFORE INSERT ON ai_frozen_plans WHEN EXISTS(SELECT 1 FROM ai_frozen_plans WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable AI plan'); END;
