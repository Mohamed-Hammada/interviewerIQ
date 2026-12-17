-- V4: Multi-Company User Memberships for Enterprise SaaS IAM

CREATE TABLE IF NOT EXISTS user_company_access (
    user_id TEXT NOT NULL REFERENCES interviewer(id) ON DELETE CASCADE,
    company_id TEXT NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    role TEXT NOT NULL DEFAULT 'interviewer',
    created_at TEXT NOT NULL,
    PRIMARY KEY (user_id, company_id)
);

CREATE INDEX IF NOT EXISTS idx_uca_user ON user_company_access(user_id);
CREATE INDEX IF NOT EXISTS idx_uca_company ON user_company_access(company_id);

-- Backfill existing users with membership in their primary company
INSERT OR IGNORE INTO user_company_access (user_id, company_id, role, created_at)
SELECT id, company_id, role, created_at FROM interviewer;
