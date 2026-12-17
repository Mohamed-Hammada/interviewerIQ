-- V3: Identity & Access Management (IAM) — Auth, Sessions, RBAC, Security Audit Log

ALTER TABLE interviewer ADD COLUMN password_hash TEXT NOT NULL DEFAULT '';
ALTER TABLE interviewer ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;
ALTER TABLE interviewer ADD COLUMN last_login_at TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_interviewer_email_unique
    ON interviewer(lower(email)) WHERE email != '';

CREATE TABLE IF NOT EXISTS auth_session (
    token_hash TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES interviewer(id) ON DELETE CASCADE,
    company_id TEXT NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    revoked_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_auth_session_user ON auth_session(user_id);

CREATE TABLE IF NOT EXISTS audit_log (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    actor_user_id TEXT,
    actor_name TEXT NOT NULL,
    actor_role TEXT NOT NULL,
    action TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id TEXT,
    details TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_log_company_time ON audit_log(company_id, created_at DESC);
