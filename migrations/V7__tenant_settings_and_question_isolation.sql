-- V7: Per-Tenant Scoring Settings & Question Ownership Isolation

CREATE TABLE IF NOT EXISTS company_setting (
    company_id TEXT NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    setting_key TEXT NOT NULL,
    setting_value TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (company_id, setting_key)
);

CREATE INDEX IF NOT EXISTS idx_company_setting_co ON company_setting(company_id);
