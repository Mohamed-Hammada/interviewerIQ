-- V8: AI Blueprint Provenance & Interviewer Review/Edit Metadata (Additive, Non-Destructive)

ALTER TABLE jd_blueprint ADD COLUMN analysis_mode TEXT NOT NULL DEFAULT 'deterministic_fallback';
ALTER TABLE jd_blueprint ADD COLUMN ai_powered INTEGER NOT NULL DEFAULT 0;
ALTER TABLE jd_blueprint ADD COLUMN ai_provider TEXT NOT NULL DEFAULT '';
ALTER TABLE jd_blueprint ADD COLUMN ai_model TEXT NOT NULL DEFAULT '';
ALTER TABLE jd_blueprint ADD COLUMN prompt_version TEXT NOT NULL DEFAULT 'jd-blueprint-v2';
ALTER TABLE jd_blueprint ADD COLUMN ai_insights_json TEXT NOT NULL DEFAULT '{}';
ALTER TABLE jd_blueprint ADD COLUMN updated_at TEXT;
