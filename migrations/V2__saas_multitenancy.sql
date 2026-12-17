-- V2: Multi-Tenant SaaS Support (Company isolation + Interviewer attribution)
-- Standard ANSI SQL compatible with SQLite & PostgreSQL

CREATE TABLE IF NOT EXISTS company (
    id TEXT PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    plan TEXT NOT NULL DEFAULT 'standard',
    created_at TEXT NOT NULL
);

INSERT OR IGNORE INTO company (id, slug, name, plan, created_at)
VALUES ('default-company', 'acme-tech', 'Acme Engineering', 'enterprise', '2026-01-01T00:00:00Z');

ALTER TABLE interviewer ADD COLUMN company_id TEXT NOT NULL DEFAULT 'default-company';
ALTER TABLE interviewer ADD COLUMN email TEXT NOT NULL DEFAULT '';
ALTER TABLE interviewer ADD COLUMN role TEXT NOT NULL DEFAULT 'lead';

ALTER TABLE candidate ADD COLUMN company_id TEXT NOT NULL DEFAULT 'default-company';
ALTER TABLE interview_session ADD COLUMN company_id TEXT NOT NULL DEFAULT 'default-company';
ALTER TABLE question ADD COLUMN company_id TEXT NOT NULL DEFAULT 'global';
ALTER TABLE topic ADD COLUMN company_id TEXT NOT NULL DEFAULT 'global';

CREATE INDEX IF NOT EXISTS idx_interviewer_company ON interviewer(company_id);
CREATE INDEX IF NOT EXISTS idx_candidate_company ON candidate(company_id);
CREATE INDEX IF NOT EXISTS idx_session_company ON interview_session(company_id);
CREATE INDEX IF NOT EXISTS idx_question_company ON question(company_id);
