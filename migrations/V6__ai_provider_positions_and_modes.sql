-- V6: Configurable Multi-Provider AI, Job Positions, Candidate Resumes, Interview Modes & Scheduling

CREATE TABLE IF NOT EXISTS company_ai_config (
    company_id TEXT PRIMARY KEY REFERENCES company(id) ON DELETE CASCADE,
    provider TEXT NOT NULL DEFAULT 'disabled', -- disabled | ollama | openai | gemini
    base_url TEXT NOT NULL DEFAULT 'http://127.0.0.1:11434',
    model TEXT NOT NULL DEFAULT 'llama3.1',
    api_key TEXT NOT NULL DEFAULT '',
    temperature REAL NOT NULL DEFAULT 0.2,
    timeout_sec INTEGER NOT NULL DEFAULT 25,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS job_position (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    department TEXT NOT NULL DEFAULT 'Engineering',
    target_role TEXT NOT NULL DEFAULT 'senior',
    status TEXT NOT NULL DEFAULT 'open', -- open | paused | closed
    jd_text TEXT NOT NULL DEFAULT '',
    blueprint_id TEXT REFERENCES jd_blueprint(id) ON DELETE SET NULL,
    created_by TEXT REFERENCES interviewer(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_job_position_company ON job_position(company_id, created_at DESC);

ALTER TABLE candidate ADD COLUMN resume_text TEXT NOT NULL DEFAULT '';
ALTER TABLE candidate ADD COLUMN skills_json TEXT NOT NULL DEFAULT '[]';
ALTER TABLE candidate ADD COLUMN position_id TEXT REFERENCES job_position(id) ON DELETE SET NULL;

ALTER TABLE interview_session ADD COLUMN interview_mode TEXT NOT NULL DEFAULT 'combined'; -- theory | coding | behavioral | combined
ALTER TABLE interview_session ADD COLUMN scheduled_at TEXT;
ALTER TABLE interview_session ADD COLUMN meeting_link TEXT NOT NULL DEFAULT '';
