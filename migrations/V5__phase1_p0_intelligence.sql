-- V5: Phase 1 P0 — JD Blueprints, Structured Evidence Engine, Multi-Interviewer Panels

CREATE TABLE IF NOT EXISTS jd_blueprint (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    created_by TEXT REFERENCES interviewer(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    target_role TEXT NOT NULL DEFAULT 'senior',
    raw_jd_text TEXT NOT NULL,
    competencies_json TEXT NOT NULL DEFAULT '[]',
    suggested_plan_json TEXT NOT NULL DEFAULT '{}',
    gaps_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_jd_blueprint_company ON jd_blueprint(company_id, created_at DESC);

-- P0-B: Structured Candidate Evidence columns on answer_evaluation
ALTER TABLE answer_evaluation ADD COLUMN evidence_quote TEXT NOT NULL DEFAULT '';
ALTER TABLE answer_evaluation ADD COLUMN misconception TEXT NOT NULL DEFAULT '';
ALTER TABLE answer_evaluation ADD COLUMN next_validation TEXT NOT NULL DEFAULT '';

-- P0-D: Multi-Interviewer Panel & Blind Debrief
CREATE TABLE IF NOT EXISTS panel_interview (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    candidate_id TEXT NOT NULL REFERENCES candidate(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    target_role TEXT NOT NULL DEFAULT 'senior',
    status TEXT NOT NULL DEFAULT 'open', -- open | debrief | closed
    final_decision TEXT NOT NULL DEFAULT '',
    final_summary TEXT NOT NULL DEFAULT '',
    created_by TEXT REFERENCES interviewer(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL,
    closed_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_panel_company ON panel_interview(company_id, created_at DESC);

CREATE TABLE IF NOT EXISTS panel_assignment (
    id TEXT PRIMARY KEY,
    panel_id TEXT NOT NULL REFERENCES panel_interview(id) ON DELETE CASCADE,
    interviewer_id TEXT NOT NULL REFERENCES interviewer(id) ON DELETE CASCADE,
    focus_area TEXT NOT NULL,
    topic_slugs_json TEXT NOT NULL DEFAULT '[]',
    session_id TEXT REFERENCES interview_session(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- pending | submitted
    score_summary REAL,
    recommendation TEXT NOT NULL DEFAULT '',
    rationale TEXT NOT NULL DEFAULT '',
    submitted_at TEXT,
    UNIQUE(panel_id, interviewer_id)
);

CREATE INDEX IF NOT EXISTS idx_panel_assign_panel ON panel_assignment(panel_id);
